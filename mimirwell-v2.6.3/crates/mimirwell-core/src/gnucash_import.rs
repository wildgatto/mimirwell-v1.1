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
    commodity_id: String,
    hidden: bool,
    closed: bool,
}

#[derive(Debug, Clone)]
struct RawSplit {
    account_guid: String,
    value: Decimal,
    quantity: Decimal,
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
        (d_num / d_den).round_dp(6)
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

    let (raw_accounts, raw_txs, price_map) = if &head[0..15] == b"SQLite format 3" {
        parse_sqlite(path)?
    } else {
        let mut bytes = Vec::new();
        let mut f = File::open(path)?;
        f.read_to_end(&mut bytes)?;
        const MAX_GNUCASH_XML_BYTES: u64 = 256 * 1024 * 1024;
        let xml = if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
            let mut dec = GzDecoder::new(&bytes[..]).take(MAX_GNUCASH_XML_BYTES + 1);
            let mut out = String::new();
            dec.read_to_string(&mut out)?;
            if out.len() as u64 > MAX_GNUCASH_XML_BYTES {
                return Err(LedgerError::InvalidInput("GnuCash XML exceeds 256 MiB safety limit.".into()));
            }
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
    let mut acct_commodities: HashMap<String, (String, String)> = HashMap::new();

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
        acct_commodities.insert(a.guid.clone(), (a.commodity_id.clone(), upper));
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
            let cur = if a.commodity_id.len() == 3 && a.commodity_id.chars().all(|c| c.is_ascii_alphabetic()) {
                a.commodity_id.to_ascii_uppercase()
            } else {
                "USD".to_string()
            };
            db.upsert_account(&Account {
                id: a.guid.clone(),
                parent_id: resolved_parent,
                name: a.name.clone(),
                account_type: AccountType::from_str(&a.acct_type),
                tax_bucket: infer_tax_bucket(&a.name),
                currency: cur,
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
                    currency: if a.commodity_id.trim().is_empty() { "USD".into() } else { a.commodity_id.clone() },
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

    // Import balanced transactions; route skipped closed/hidden legs to an Equity placeholder so active accounts keep exact balances
    let mut tx_imported = 0usize;
    let mut placeholder_created = false;
    let placeholder_id = "gnc_closed_equity".to_string();
    let mut sec_shares: HashMap<String, (Decimal, Decimal)> = HashMap::new(); // account_guid -> (shares, cost_basis)
    let mut imported_lots: Vec<(String, String, String, Decimal, Decimal)> = Vec::new();

    for t in raw_txs {
        if t.splits.len() < 2 {
            continue;
        }
        let has_any_active = t.splits.iter().any(|s| imported_guids.contains(&s.account_guid));
        if !has_any_active {
            continue;
        }
        let has_skipped = t.splits.iter().any(|s| !imported_guids.contains(&s.account_guid));
        if has_skipped && !placeholder_created {
            let _ = db.upsert_account(&Account {
                id: placeholder_id.clone(),
                parent_id: None,
                name: "Closed / Hidden Account Balances".into(),
                account_type: AccountType::Equity,
                tax_bucket: TaxBucket::Exempt,
                currency: "USD".into(),
                owner: "Joint".into(),
                is_liquid: false,
                asset_category: "Other".into(),
                linked_asset_id: None,
                hidden: false,
                closed: false,
                beneficiary: String::new(),
            });
            placeholder_created = true;
        }
        let sum: Decimal = t.splits.iter().map(|s| s.value).sum();
        if !sum.round_dp(2).is_zero() {
            continue;
        }
        for s in &t.splits {
            if let Some((cmdty, atype)) = acct_commodities.get(&s.account_guid) {
                if matches!(atype.as_str(), "STOCK" | "MUTUAL") && !cmdty.is_empty() && cmdty != "USD" {
                    let e = sec_shares.entry(s.account_guid.clone()).or_insert((Decimal::ZERO, Decimal::ZERO));
                    e.0 += s.quantity;
                    e.1 += s.value;
                    if s.quantity > Decimal::ZERO && s.value > Decimal::ZERO {
                        let px = (s.value / s.quantity).round_dp(4);
                        imported_lots.push((
                            s.account_guid.clone(),
                            cmdty.to_ascii_uppercase(),
                            t.date.clone(),
                            s.quantity.round_dp(6),
                            px,
                        ));
                    }
                }
            }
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
                    account_id: if imported_guids.contains(&s.account_guid) { s.account_guid } else { placeholder_id.clone() },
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

    // Populate real GnuCash security holdings & pricedb quotes before falling back to sync_investment_portfolios
    for (aid, (sh, cb)) in sec_shares {
        if sh > Decimal::ZERO {
            if let Some((sym, _)) = acct_commodities.get(&aid) {
                let px = price_map
                    .get(&sym.to_ascii_uppercase())
                    .copied()
                    .filter(|p| *p > Decimal::ZERO)
                    .unwrap_or_else(|| if cb > Decimal::ZERO { (cb / sh).round_dp(4) } else { Decimal::ONE });
                let _ = db.upsert_holding(&aid, &sym.to_ascii_uppercase(), "US Equity", "Broad Market", sh.round_dp(6), cb.max(Decimal::ZERO).round_dp(2), px, 0.05, 1.50);
                let _ = db.update_symbol_price_with_source(&sym.to_ascii_uppercase(), px, "gnucash_pricedb", false);
            }
        }
    }
    for (aid, sym, acq_date, sh, px) in imported_lots {
        let _ = db.add_tax_lot(&aid, &sym, &acq_date, sh, px);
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

fn parse_sqlite(path: &Path) -> Result<(Vec<RawAccount>, Vec<RawTx>, HashMap<String, Decimal>)> {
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

    let mut cmdty_mnemonic: HashMap<String, String> = HashMap::new();
    if let Ok(mut cstmt) = conn.prepare("SELECT guid, mnemonic FROM commodities") {
        if let Ok(crows) = cstmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for r in crows.flatten() {
                cmdty_mnemonic.insert(r.0, r.1);
            }
        }
    }

    let mut price_map: HashMap<String, Decimal> = HashMap::new();
    if let Ok(mut pstmt) = conn.prepare("SELECT commodity_guid, value_num, value_denom FROM prices ORDER BY date ASC") {
        if let Ok(prows) = pstmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))) {
            for (cguid, num, den) in prows.flatten() {
                if den != 0 {
                    if let Some(sym) = cmdty_mnemonic.get(&cguid) {
                        let px = (Decimal::from(num) / Decimal::from(den)).round_dp(4);
                        if px > Decimal::ZERO {
                            price_map.insert(sym.to_ascii_uppercase(), px);
                        }
                    }
                }
            }
        }
    }

    let mut accounts = Vec::new();
    let mut stmt = conn.prepare("SELECT guid, name, account_type, parent_guid, hidden, commodity_guid FROM accounts")?;
    let rows = stmt.query_map([], |r| {
        let guid: String = r.get(0)?;
        let hidden_col: i32 = r.get(4)?;
        let cguid: String = r.get::<_, Option<String>>(5)?.unwrap_or_default();
        let cmdty = cmdty_mnemonic.get(&cguid).cloned().unwrap_or_else(|| "USD".into());
        Ok(RawAccount {
            hidden: hidden_col != 0 || hidden_slot_guids.contains(&guid),
            closed: closed_guids.contains(&guid),
            guid,
            name: r.get(1)?,
            acct_type: r.get(2)?,
            parent_guid: r.get(3)?,
            commodity_id: cmdty,
        })
    })?;
    for r in rows {
        accounts.push(r?);
    }

    let mut tx_map: HashMap<String, RawTx> = HashMap::new();
    let mut tstmt = conn.prepare("SELECT guid, post_date, description FROM transactions")?;
    for r in tstmt.query_map([], |r| {
        let raw_date: String = r.get(1)?;
        let date: String = raw_date.chars().take(10).collect();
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
        "SELECT tx_guid, account_guid, value_num, value_denom, quantity_num, quantity_denom, memo, reconcile_state FROM splits",
    )?;
    for r in sstmt.query_map([], |r| {
        let tx_guid: String = r.get(0)?;
        let account_guid: String = r.get(1)?;
        let num: i64 = r.get(2)?;
        let den: i64 = r.get(3)?;
        let qnum: i64 = r.get(4)?;
        let qden: i64 = r.get(5)?;
        let memo: String = r.get::<_, Option<String>>(6)?.unwrap_or_default();
        let rec: String = normalize_reconcile_state(&r.get::<_, Option<String>>(7)?.unwrap_or_else(|| "N".into()));
        Ok((tx_guid, account_guid, num, den, qnum, qden, memo, rec))
    })? {
        let (tx_guid, account_guid, num, den, qnum, qden, memo, rec) = r?;
        if let Some(tx) = tx_map.get_mut(&tx_guid) {
            let val = if den == 0 {
                Decimal::ZERO
            } else {
                (Decimal::from(num) / Decimal::from(den)).round_dp(2)
            };
            let qty = if qden == 0 {
                val
            } else {
                (Decimal::from(qnum) / Decimal::from(qden)).round_dp(6)
            };
            tx.splits.push(RawSplit {
                account_guid,
                value: val,
                quantity: qty,
                memo,
                reconcile_state: rec,
            });
        }
    }

    Ok((accounts, tx_map.into_values().collect(), price_map))
}

fn parse_xml(xml: &str) -> Result<(Vec<RawAccount>, Vec<RawTx>, HashMap<String, Decimal>)> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let mut accounts = Vec::new();
    let mut txs = Vec::new();
    let mut price_map: HashMap<String, Decimal> = HashMap::new();

    let mut cur_acct: Option<RawAccount> = None;
    let mut cur_tx: Option<RawTx> = None;
    let mut cur_split: Option<RawSplit> = None;
    let mut in_price = false;
    let mut price_sym = String::new();
    let mut price_val = Decimal::ZERO;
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
                            commodity_id: "USD".into(),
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
                            quantity: Decimal::ZERO,
                            memo: String::new(),
                            reconcile_state: "N".into(),
                        });
                    }
                    "price" => {
                        in_price = true;
                        price_sym.clear();
                        price_val = Decimal::ZERO;
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                let txt = e.unescape().unwrap_or_default().into_owned();
                if in_price {
                    match current_tag.as_str() {
                        "cmdty:id" if price_sym.is_empty() => price_sym = txt,
                        "price:value" => price_val = parse_rational(&txt),
                        _ => {}
                    }
                } else if let Some(ref mut a) = cur_acct {
                    match current_tag.as_str() {
                        "act:id" => a.guid = txt,
                        "act:name" => a.name = txt,
                        "act:type" => a.acct_type = txt,
                        "act:parent" => a.parent_guid = Some(txt),
                        "cmdty:id" => a.commodity_id = txt,
                        "slot:key" => slot_key = txt,
                        "slot:value"
                            if txt.eq_ignore_ascii_case("true") => {
                                if slot_key == "hidden" {
                                    a.hidden = true;
                                } else if slot_key == "closed" {
                                    a.closed = true;
                                }
                            }
                        _ => {}
                    }
                } else if let Some(ref mut s) = cur_split {
                    match current_tag.as_str() {
                        "split:account" => s.account_guid = txt,
                        "split:value" => s.value = parse_rational(&txt),
                        "split:quantity" => {
                            if let Some((n_s, d_s)) = txt.trim().split_once('/') {
                                let num = n_s.trim().parse::<i128>().unwrap_or(0);
                                let den = d_s.trim().parse::<i128>().unwrap_or(1);
                                if den != 0 {
                                    s.quantity = (Decimal::from(num) / Decimal::from(den)).round_dp(6);
                                }
                            }
                        }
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
                    "price" => {
                        if in_price && !price_sym.is_empty() && price_val > Decimal::ZERO {
                            price_map.insert(price_sym.to_ascii_uppercase(), price_val);
                        }
                        in_price = false;
                    }
                    "gnc:account" => {
                        if let Some(a) = cur_acct.take() {
                            accounts.push(a);
                        }
                    }
                    "trn:split" => {
                        if let (Some(mut s), Some(ref mut t)) = (cur_split.take(), &mut cur_tx) {
                            if s.quantity.is_zero() {
                                s.quantity = s.value;
                            }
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

    Ok((accounts, txs, price_map))
}

#[cfg(test)]
mod gnucash_v150_tests {
    use super::*;
    use crate::db::Database;
    use crate::models::GnuCashImportOptions;

    #[test]
    fn imports_gnucash_quantities_prices_and_preserves_closed_equity() {
        let db = Database::open_in_memory().unwrap();
        let tmp = std::env::temp_dir().join(format!("mw_gnc_v150_{}.gnucash", Uuid::new_v4()));
        let xml = r#"<?xml version="1.0" encoding="utf-8" ?>
<gnc-v2>
<gnc:book version="2.0.0">
  <gnc:pricedb version="1">
    <price>
      <price:commodity><cmdty:id>VTI</cmdty:id></price:commodity>
      <price:value>28000/100</price:value>
    </price>
  </gnc:pricedb>
  <gnc:account version="2.0.0">
    <act:id>acct-chk</act:id>
    <act:name>Checking</act:name>
    <act:type>BANK</act:type>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:id>acct-vti</act:id>
    <act:name>VTI Brokerage</act:name>
    <act:type>STOCK</act:type>
    <cmdty:id>VTI</cmdty:id>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:id>acct-closed</act:id>
    <act:name>Old Card</act:name>
    <act:type>CREDIT</act:type>
    <act:slots><slot><slot:key>closed</slot:key><slot:value type="string">true</slot:value></slot></act:slots>
  </gnc:account>
  <gnc:transaction version="2.0.0">
    <trn:id>tx-buy-vti</trn:id>
    <trn:date-posted><ts:date>2026-05-01 00:00:00 +0000</ts:date></trn:date-posted>
    <trn:description>Buy 5 VTI</trn:description>
    <trn:splits>
      <trn:split>
        <split:account>acct-chk</split:account>
        <split:value>-125000/100</split:value>
        <split:quantity>-125000/100</split:quantity>
      </trn:split>
      <trn:split>
        <split:account>acct-vti</split:account>
        <split:value>125000/100</split:value>
        <split:quantity>5/1</split:quantity>
      </trn:split>
    </trn:splits>
  </gnc:transaction>
  <gnc:transaction version="2.0.0">
    <trn:id>tx-closed-leg</trn:id>
    <trn:date-posted><ts:date>2026-05-02 00:00:00 +0000</ts:date></trn:date-posted>
    <trn:description>Legacy Card Payment</trn:description>
    <trn:splits>
      <trn:split>
        <split:account>acct-chk</split:account>
        <split:value>-5000/100</split:value>
        <split:quantity>-5000/100</split:quantity>
      </trn:split>
      <trn:split>
        <split:account>acct-closed</split:account>
        <split:value>5000/100</split:value>
        <split:quantity>5000/100</split:quantity>
      </trn:split>
    </trn:splits>
  </gnc:transaction>
</gnc:book>
</gnc-v2>"#;
        std::fs::write(&tmp, xml).unwrap();
        let summary = import_gnucash_file(&db, &tmp, GnuCashImportOptions { skip_hidden: true, skip_closed: true }).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(summary.transactions_imported, 2);
        let accts = db.list_accounts().unwrap();
        assert!(accts.iter().any(|a| a.id == "gnc_closed_equity"));
        let holdings = db.list_holdings().unwrap();
        let vti = holdings.iter().find(|h| h.ticker == "VTI").expect("VTI holding imported");
        assert_eq!(vti.shares, Decimal::from(5));
        assert_eq!(vti.current_price, Decimal::from(280));
    }
}
