use crate::db::Database;
use crate::error::{LedgerError, Result};
use crate::models::*;
use flate2::read::GzDecoder;
use quick_xml::events::Event;
use quick_xml::Reader;
use rusqlite::{Connection, OpenFlags};
use rust_decimal::Decimal;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone)]
struct RawAccount {
    guid: String,
    name: String,
    acct_type: String,
    parent_guid: Option<String>,
    hidden: bool,
    closed: bool,
}

#[derive(Debug, Clone)]
struct RawSplit {
    account_guid: String,
    value: Decimal,
    memo: String,
    reconcile_state: String,
}

#[derive(Debug, Clone)]
struct RawTx {
    guid: String,
    date: String,
    description: String,
    splits: Vec<RawSplit>,
}

fn normalize_reconcile_state(raw: &str) -> String {
    match raw.trim().to_ascii_uppercase().as_str() {
        "Y" | "R" => "R".to_string(),
        "C" => "C".to_string(),
        _ => "N".to_string(),
    }
}

fn parse_rational(s: &str) -> Decimal {
    if let Some((num_s, den_s)) = s.trim().split_once('/') {
        let num = num_s.trim().parse::<i128>().unwrap_or(0);
        let den = den_s.trim().parse::<i128>().unwrap_or(1);
        if den == 0 {
            return Decimal::ZERO;
        }
        let d_num = Decimal::from(num);
        let d_den = Decimal::from(den);
        (d_num / d_den).round_dp(2)
    } else {
        s.trim().parse::<Decimal>().unwrap_or(Decimal::ZERO)
    }
}

fn infer_tax_bucket(name: &str) -> TaxBucket {
    let lower = name.to_lowercase();
    if lower.contains("roth") {
        TaxBucket::Roth
    } else if lower.contains("401k") || lower.contains("401(k)") || lower.contains("ira") || lower.contains("403b") {
        TaxBucket::Traditional
    } else if lower.contains("hsa") {
        TaxBucket::Hsa
    } else {
        TaxBucket::Taxable
    }
}

pub fn import_gnucash_file(
    db: &Database,
    path: &Path,
    opts: GnuCashImportOptions,
) -> Result<ImportSummary> {
    let lock_path = format!("{}.LCK", path.display());
    if Path::new(&lock_path).exists() {
        return Err(LedgerError::GnuCashLocked(lock_path));
    }

    let mut head = [0u8; 16];
    {
        let mut f = File::open(path)?;
        let _ = f.read(&mut head)?;
    }

    let (raw_accounts, raw_txs) = if &head[0..15] == b"SQLite format 3" {
        parse_sqlite(path)?
    } else {
        let mut bytes = Vec::new();
        let mut f = File::open(path)?;
        f.read_to_end(&mut bytes)?;
        let xml = if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
            let mut dec = GzDecoder::new(&bytes[..]);
            let mut out = String::new();
            dec.read_to_string(&mut out)?;
            out
        } else {
            String::from_utf8_lossy(&bytes).into_owned()
        };
        parse_xml(&xml)?
    };

    // Track skipped GUIDs (ROOT, TEMPLATE, hidden, closed) so active children promote cleanly
    let mut skipped_guids: HashSet<String> = HashSet::new();
    let mut active_accounts: Vec<RawAccount> = Vec::new();
    let mut skipped_count = 0usize;

    for a in raw_accounts {
        let upper = a.acct_type.to_uppercase();
        if upper == "ROOT" || upper == "TEMPLATE" {
            skipped_guids.insert(a.guid);
            continue;
        }
        if (opts.skip_hidden && a.hidden) || (opts.skip_closed && a.closed) {
            skipped_guids.insert(a.guid);
            skipped_count += 1;
            continue;
        }
        active_accounts.push(a);
    }

    // Parent-first topological sort
    let mut imported_guids: HashSet<String> = HashSet::new();
    let mut remaining = active_accounts;
    let mut imported_count = 0usize;

    loop {
        let mut progressed = false;
        let mut next_round = Vec::new();
        for a in remaining {
            let resolved_parent = match &a.parent_guid {
                Some(pg) if skipped_guids.contains(pg) => None,
                Some(pg) if imported_guids.contains(pg) => Some(pg.clone()),
                None => None,
                Some(_) => {
                    next_round.push(a);
                    continue;
                }
            };
            db.upsert_account(&Account {
                id: a.guid.clone(),
                parent_id: resolved_parent,
                name: a.name.clone(),
                account_type: AccountType::from_str(&a.acct_type),
                tax_bucket: infer_tax_bucket(&a.name),
                currency: "USD".into(),
                owner: "Joint".into(),
                is_liquid: true,
                asset_category: infer_asset_category(&a.acct_type, &a.name),
                linked_asset_id: None,
                hidden: a.hidden,
                closed: a.closed,
                beneficiary: String::new(),
            })?;
            imported_guids.insert(a.guid);
            imported_count += 1;
            progressed = true;
        }
        remaining = next_round;
        if remaining.is_empty() || !progressed {
            // Fallback for any orphaned accounts
            for a in remaining {
                db.upsert_account(&Account {
                    id: a.guid.clone(),
                    parent_id: None,
                    name: a.name.clone(),
                    account_type: AccountType::from_str(&a.acct_type),
                    tax_bucket: infer_tax_bucket(&a.name),
                    currency: "USD".into(),
                    owner: "Joint".into(),
                    is_liquid: true,
                    asset_category: infer_asset_category(&a.acct_type, &a.name),
                    linked_asset_id: None,
                    hidden: a.hidden,
                    closed: a.closed,
                    beneficiary: String::new(),
                })?;
                imported_guids.insert(a.guid);
                imported_count += 1;
            }
            break;
        }
    }

    // Import balanced transactions whose splits all belong to imported accounts
    let mut tx_imported = 0usize;
    for t in raw_txs {
        if t.splits.len() < 2 {
            continue;
        }
        if !t.splits.iter().all(|s| imported_guids.contains(&s.account_guid)) {
            continue;
        }
        let sum: Decimal = t.splits.iter().map(|s| s.value).sum();
        if !sum.is_zero() {
            continue;
        }
        let tx = Transaction {
            id: t.guid,
            date: t.date,
            description: t.description,
            fitid: None,
            splits: t
                .splits
                .into_iter()
                .map(|s| Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: String::new(),
                    account_id: s.account_guid,
                    account_name: String::new(),
                    amount: s.value,
                    memo: s.memo,
                    reconcile_state: s.reconcile_state,
                })
                .collect(),
        };
        if db.insert_transaction(&tx).is_ok() {
            tx_imported += 1;
        }
    }

    let _ = db.sync_investment_portfolios();

    Ok(ImportSummary {
        accounts_imported: imported_count,
        accounts_skipped: skipped_count,
        transactions_imported: tx_imported,
        message: format!(
            "Imported {imported_count} accounts (skipped {skipped_count} hidden/closed) and {tx_imported} balanced transactions."
        ),
    })
}

fn infer_asset_category(acct_type: &str, name: &str) -> String {
    let t = acct_type.trim().to_uppercase();
    let lower = name.to_lowercase();
    if t == "STOCK"
        || t == "MUTUAL"
        || lower.contains("investment")
        || lower.contains("brokerage")
        || lower.contains("401k")
        || lower.contains("ira")
        || lower.contains("roth")
        || lower.contains("hsa")
        || lower.contains("529")
    {
        "Investments".into()
    } else {
        "Other".into()
    }
}

fn parse_sqlite(path: &Path) -> Result<(Vec<RawAccount>, Vec<RawTx>)> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut closed_guids: HashSet<String> = HashSet::new();
    let mut hidden_slot_guids: HashSet<String> = HashSet::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT obj_guid, name, string_val FROM slots WHERE name IN ('hidden', 'closed')",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        }) {
            for r in rows.flatten() {
                if r.2.as_deref() == Some("true") {
                    if r.1 == "hidden" {
                        hidden_slot_guids.insert(r.0);
                    } else {
                        closed_guids.insert(r.0);
                    }
                }
            }
        }
    }

    let mut accounts = Vec::new();
    let mut stmt = conn.prepare("SELECT guid, name, account_type, parent_guid, hidden FROM accounts")?;
    let rows = stmt.query_map([], |r| {
        let guid: String = r.get(0)?;
        let hidden_col: i32 = r.get(4)?;
        Ok(RawAccount {
            hidden: hidden_col != 0 || hidden_slot_guids.contains(&guid),
            closed: closed_guids.contains(&guid),
            guid,
            name: r.get(1)?,
            acct_type: r.get(2)?,
            parent_guid: r.get(3)?,
        })
    })?;
    for r in rows {
        accounts.push(r?);
    }

    let mut tx_map: HashMap<String, RawTx> = HashMap::new();
    let mut tstmt = conn.prepare("SELECT guid, post_date, description FROM transactions")?;
    for r in tstmt.query_map([], |r| {
        let raw_date: String = r.get(1)?;
        let date = if raw_date.len() >= 10 {
            raw_date[0..10].to_string()
        } else {
            raw_date
        };
        Ok(RawTx {
            guid: r.get(0)?,
            date,
            description: r.get(2)?,
            splits: Vec::new(),
        })
    })? {
        let tx = r?;
        tx_map.insert(tx.guid.clone(), tx);
    }

    let mut sstmt = conn.prepare(
        "SELECT tx_guid, account_guid, value_num, value_denom, memo, reconcile_state FROM splits",
    )?;
    for r in sstmt.query_map([], |r| {
        let tx_guid: String = r.get(0)?;
        let account_guid: String = r.get(1)?;
        let num: i64 = r.get(2)?;
        let den: i64 = r.get(3)?;
        let memo: String = r.get::<_, Option<String>>(4)?.unwrap_or_default();
        let rec: String = normalize_reconcile_state(&r.get::<_, Option<String>>(5)?.unwrap_or_else(|| "N".into()));
        Ok((tx_guid, account_guid, num, den, memo, rec))
    })? {
        let (tx_guid, account_guid, num, den, memo, rec) = r?;
        if let Some(tx) = tx_map.get_mut(&tx_guid) {
            let val = if den == 0 {
                Decimal::ZERO
            } else {
                (Decimal::from(num) / Decimal::from(den)).round_dp(2)
            };
            tx.splits.push(RawSplit {
                account_guid,
                value: val,
                memo,
                reconcile_state: rec,
            });
        }
    }

    Ok((accounts, tx_map.into_values().collect()))
}

fn parse_xml(xml: &str) -> Result<(Vec<RawAccount>, Vec<RawTx>)> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let mut accounts = Vec::new();
    let mut txs = Vec::new();

    let mut cur_acct: Option<RawAccount> = None;
    let mut cur_tx: Option<RawTx> = None;
    let mut cur_split: Option<RawSplit> = None;
    let mut current_tag = String::new();
    let mut slot_key = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                current_tag = tag.clone();
                match tag.as_str() {
                    "gnc:account" => {
                        cur_acct = Some(RawAccount {
                            guid: String::new(),
                            name: String::new(),
                            acct_type: String::new(),
                            parent_guid: None,
                            hidden: false,
                            closed: false,
                        });
                    }
                    "gnc:transaction" => {
                        cur_tx = Some(RawTx {
                            guid: String::new(),
                            date: String::new(),
                            description: String::new(),
                            splits: Vec::new(),
                        });
                    }
                    "trn:split" => {
                        cur_split = Some(RawSplit {
                            account_guid: String::new(),
                            value: Decimal::ZERO,
                            memo: String::new(),
                            reconcile_state: "N".into(),
                        });
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                let txt = e.unescape().unwrap_or_default().into_owned();
                if let Some(ref mut a) = cur_acct {
                    match current_tag.as_str() {
                        "act:id" => a.guid = txt,
                        "act:name" => a.name = txt,
                        "act:type" => a.acct_type = txt,
                        "act:parent" => a.parent_guid = Some(txt),
                        "slot:key" => slot_key = txt,
                        "slot:value" => {
                            if txt.eq_ignore_ascii_case("true") {
                                if slot_key == "hidden" {
                                    a.hidden = true;
                                } else if slot_key == "closed" {
                                    a.closed = true;
                                }
                            }
                        }
                        _ => {}
                    }
                } else if let Some(ref mut s) = cur_split {
                    match current_tag.as_str() {
                        "split:account" => s.account_guid = txt,
                        "split:value" => s.value = parse_rational(&txt),
                        "split:memo" => s.memo = txt,
                        "split:reconciled-state" => s.reconcile_state = normalize_reconcile_state(&txt),
                        _ => {}
                    }
                } else if let Some(ref mut t) = cur_tx {
                    match current_tag.as_str() {
                        "trn:id" => t.guid = txt,
                        "ts:date" if t.date.is_empty() => {
                            t.date = txt.chars().take(10).collect();
                        }
                        "trn:description" => t.description = txt,
                        _ => {}
                    }
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                match tag.as_str() {
                    "gnc:account" => {
                        if let Some(a) = cur_acct.take() {
                            accounts.push(a);
                        }
                    }
                    "trn:split" => {
                        if let (Some(s), Some(ref mut t)) = (cur_split.take(), &mut cur_tx) {
                            t.splits.push(s);
                        }
                    }
                    "gnc:transaction" => {
                        if let Some(t) = cur_tx.take() {
                            txs.push(t);
                        }
                    }
                    "slot" => slot_key.clear(),
                    _ => {}
                }
                current_tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(LedgerError::Xml(e.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok((accounts, txs))
}
