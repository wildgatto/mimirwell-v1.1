use crate::db::Database;
use crate::error::Result;
use crate::models::{Split, Transaction};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;
use uuid::Uuid;

pub fn export_splits_csv(db: &Database, path: &Path) -> Result<usize> {
    let txs = db.list_transactions(None, true, None)?;
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record(["Date", "Description", "Account", "Amount", "Reconciled", "Memo"])?;
    let mut rows = 0usize;
    for t in txs {
        for s in t.splits {
            wtr.write_record([
                &t.date,
                &t.description,
                &s.account_name,
                &s.amount.to_string(),
                &s.reconcile_state,
                &s.memo,
            ])?;
            rows += 1;
        }
    }
    wtr.flush()?;
    Ok(rows)
}

pub fn export_ice_binder_markdown(db: &Database, path: &Path) -> Result<String> {
    let summary = db.get_command_center_summary(None)?;
    let accts = db.list_accounts()?;
    let docs = db.list_estate_documents()?;
    let bills = db.list_recurring_bills()?;

    let mut md = String::new();
    md.push_str("# In Case of Emergency (ICE) — Household Wealth & Estate Binder\n\n");
    md.push_str(&format!("**Generated:** {}  \n", chrono::Utc::now().format("%Y-%m-%d %H:%M UTC")));
    md.push_str(&format!("**Net Worth:** ${} (Liquid: ${} | Illiquid: ${})\n\n",
        summary.net_worth, summary.liquid_net_worth, summary.illiquid_net_worth));

    md.push_str("## 1. Active Accounts & Beneficiary Designations\n");
    md.push_str("| Account | Type | Owner | Tax Bucket | Beneficiary / POD / TOD |\n|---|---|---|---|---|\n");
    for a in accts.iter().filter(|a| !a.hidden && !a.closed) {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            a.name,
            a.account_type.as_str(),
            a.owner,
            a.tax_bucket.as_str(),
            if a.beneficiary.is_empty() { "—" } else { &a.beneficiary }
        ));
    }

    md.push_str("\n## 2. Recurring Bills & Obligations\n");
    md.push_str("| Bill | Amount | Cadence (Days) | Next Due |\n|---|---:|---:|---|\n");
    for b in bills.iter().filter(|b| !b.is_income) {
        md.push_str(&format!("| {} | ${} | {} | {} |\n", b.description, b.amount, b.cadence_days, b.next_due_date));
    }

    md.push_str("\n## 3. Estate Documents & Insurance Checklist\n");
    md.push_str("| Document / Policy | Category | Location | Verified | Notes |\n|---|---|---|---|---|\n");
    for d in docs {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            d.title,
            d.category,
            d.location,
            if d.verified { "Yes" } else { "Pending" },
            d.notes
        ));
    }

    std::fs::write(path, &md)?;
    Ok(format!("ICE Estate Binder exported to {}", path.display()))
}

pub fn import_qif_file(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    offset_account_id: &str,
) -> Result<usize> {
    let raw = std::fs::read_to_string(path)?;
    let mut imported = 0usize;
    let mut date = String::from("2026-12-10");
    let mut amount = Decimal::ZERO;
    let mut payee = String::new();
    let mut memo = String::new();

    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('!') {
            continue;
        }
        if line == "^" {
            if !amount.is_zero() {
                let tx_id = Uuid::new_v4().to_string();
                let tx = Transaction {
                    id: tx_id.clone(),
                    date: date.clone(),
                    description: if payee.is_empty() { "QIF Transaction".into() } else { payee.clone() },
                    fitid: None,
                    splits: vec![
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id.clone(),
                            account_id: target_account_id.into(),
                            account_name: String::new(),
                            amount,
                            memo: memo.clone(),
                            reconcile_state: "C".into(),
                        },
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id,
                            account_id: offset_account_id.into(),
                            account_name: String::new(),
                            amount: -amount,
                            memo: "QIF Offset".into(),
                            reconcile_state: "N".into(),
                        },
                    ],
                };
                if db.insert_transaction_with_review(&tx, true).is_ok() {
                    imported += 1;
                }
            }
            amount = Decimal::ZERO;
            payee.clear();
            memo.clear();
            continue;
        }
        let (code, rest) = line.split_at(1);
        match code {
            "D" => date = rest.replace('/', "-"),
            "T" => amount = Decimal::from_str(&rest.replace(',', "")).unwrap_or(Decimal::ZERO),
            "P" => payee = rest.to_string(),
            "M" => memo = rest.to_string(),
            _ => {}
        }
    }
    Ok(imported)
}

pub fn import_ofx_file(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    offset_account_id: &str,
) -> Result<usize> {
    let raw = std::fs::read_to_string(path)?;
    let mut imported = 0usize;
    for chunk in raw.split("<STMTTRN>").skip(1) {
        let extract = |tag: &str| -> String {
            let needle = format!("<{tag}>");
            if let Some(pos) = chunk.find(&needle) {
                let rest = &chunk[pos + needle.len()..];
                rest.split(['<', '\r', '\n']).next().unwrap_or("").trim().to_string()
            } else {
                String::new()
            }
        };
        let fitid = extract("FITID");
        let amt_s = extract("TRNAMT");
        let name = extract("NAME");
        let dt = extract("DTPOSTED");
        let date = if dt.len() >= 8 {
            format!("{}-{}-{}", &dt[0..4], &dt[4..6], &dt[6..8])
        } else {
            "2026-12-10".into()
        };
        let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
        if amt.is_zero() {
            continue;
        }
        let tx_id = Uuid::new_v4().to_string();
        let tx = Transaction {
            id: tx_id.clone(),
            date,
            description: if name.is_empty() { "OFX Transaction".into() } else { name },
            fitid: if fitid.is_empty() { None } else { Some(fitid) },
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: target_account_id.into(),
                    account_name: String::new(),
                    amount: amt,
                    memo: "OFX Import".into(),
                    reconcile_state: "C".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id,
                    account_id: offset_account_id.into(),
                    account_name: String::new(),
                    amount: -amt,
                    memo: "OFX Offset".into(),
                    reconcile_state: "N".into(),
                },
            ],
        };
        if db.insert_transaction_with_review(&tx, true).is_ok() {
            imported += 1;
        }
    }
    Ok(imported)
}


fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    fields.push(cur.trim().to_string());
    fields
}

fn normalize_csv_date(raw: &str) -> Option<String> {
    let s = raw.trim().split_whitespace().next()?;
    if s.len() >= 10 && s.as_bytes().get(4) == Some(&b'-') && s.as_bytes().get(7) == Some(&b'-') {
        return Some(s[..10].to_string());
    }
    let sep = if s.contains('/') { '/' } else if s.contains('-') { '-' } else { return None };
    let parts: Vec<&str> = s.split(sep).collect();
    if parts.len() != 3 {
        return None;
    }
    if parts[0].len() == 4 {
        let y: u32 = parts[0].parse().ok()?;
        let m: u32 = parts[1].parse().ok()?;
        let d: u32 = parts[2].parse().ok()?;
        return Some(format!("{y:04}-{m:02}-{d:02}"));
    }
    let m: u32 = parts[0].parse().ok()?;
    let d: u32 = parts[1].parse().ok()?;
    let mut y: u32 = parts[2].parse().ok()?;
    if y < 100 {
        y += 2000;
    }
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

fn parse_csv_decimal(raw: &str) -> Option<Decimal> {
    let mut s = raw.trim().replace(['$', ',', ' '], "");
    if s.is_empty() {
        return None;
    }
    let neg_parens = s.starts_with('(') && s.ends_with(')');
    if neg_parens {
        s = format!("-{}", &s[1..s.len() - 1]);
    }
    Decimal::from_str(&s).ok()
}

pub fn preview_csv_file(path: &Path) -> Result<crate::models::CsvPreview> {
    let raw = std::fs::read_to_string(path)?;
    let mut lines = raw.lines().filter(|l| !l.trim().is_empty());
    let headers = lines.next().map(parse_csv_line).unwrap_or_default();
    let sample_rows: Vec<Vec<String>> = lines.take(5).map(parse_csv_line).collect();
    Ok(crate::models::CsvPreview { headers, sample_rows })
}

pub fn import_csv_mapped(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    offset_account_id: &str,
    mapping: &crate::models::CsvColumnMapping,
) -> Result<usize> {
    let raw = std::fs::read_to_string(path)?;
    let mut imported = 0usize;
    let start_idx = if mapping.has_header { 1 } else { 0 };

    for (line_no, line) in raw.lines().filter(|l| !l.trim().is_empty()).enumerate().skip(start_idx) {
        let cols = parse_csv_line(line);
        let date_raw = match cols.get(mapping.date_col) {
            Some(v) => v,
            None => continue,
        };
        let date = match normalize_csv_date(date_raw) {
            Some(d) => d,
            None => continue,
        };
        let description = cols
            .get(mapping.desc_col)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "CSV Imported Transaction".to_string());
        let memo = mapping
            .memo_col
            .and_then(|idx| cols.get(idx))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let mut amt = if let Some(ac) = mapping.amount_col {
            match cols.get(ac).and_then(|v| parse_csv_decimal(v)) {
                Some(a) => a,
                None => continue,
            }
        } else {
            let debit = mapping
                .debit_col
                .and_then(|idx| cols.get(idx))
                .and_then(|v| parse_csv_decimal(v))
                .unwrap_or(Decimal::ZERO)
                .abs();
            let credit = mapping
                .credit_col
                .and_then(|idx| cols.get(idx))
                .and_then(|v| parse_csv_decimal(v))
                .unwrap_or(Decimal::ZERO)
                .abs();
            credit - debit
        };

        if mapping.negate_amount {
            amt = -amt;
        }
        if amt.is_zero() {
            continue;
        }

        let tx_id = uuid::Uuid::new_v4().to_string();
        let fitid = format!("csv:{target_account_id}:{line_no}:{date}:{amt}:{description}");
        let tx = Transaction {
            id: tx_id.clone(),
            date,
            description,
            fitid: Some(fitid),
            splits: vec![
                Split {
                    id: uuid::Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: target_account_id.to_string(),
                    account_name: String::new(),
                    amount: amt,
                    memo: memo.clone(),
                    reconcile_state: "C".to_string(),
                },
                Split {
                    id: uuid::Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: offset_account_id.to_string(),
                    account_name: String::new(),
                    amount: -amt,
                    memo,
                    reconcile_state: "N".to_string(),
                },
            ],
        };
        if db.insert_transaction_with_review(&tx, true).is_ok() {
            imported += 1;
        }
    }
    Ok(imported)
}


#[derive(Debug, Clone)]
struct ParsedStatementRow {
    date: String,
    description: String,
    amount: Decimal,
    memo: String,
    fitid: Option<String>,
}

fn parse_qif_rows(path: &Path) -> Result<Vec<ParsedStatementRow>> {
    let raw = std::fs::read_to_string(path)?;
    let mut rows = Vec::new();
    let mut date = String::from("2026-12-10");
    let mut amount = Decimal::ZERO;
    let mut payee = String::new();
    let mut memo = String::new();

    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('!') {
            continue;
        }
        if line == "^" {
            if !amount.is_zero() {
                let norm_date = normalize_csv_date(&date).unwrap_or_else(|| date.clone());
                rows.push(ParsedStatementRow {
                    date: norm_date,
                    description: if payee.is_empty() { "QIF Transaction".into() } else { payee.clone() },
                    amount,
                    memo: memo.clone(),
                    fitid: None,
                });
            }
            amount = Decimal::ZERO;
            payee.clear();
            memo.clear();
            continue;
        }
        let (code, rest) = line.split_at(1);
        match code {
            "D" => date = rest.trim().to_string(),
            "T" => amount = Decimal::from_str(&rest.replace(',', "")).unwrap_or(Decimal::ZERO),
            "P" => payee = rest.trim().to_string(),
            "M" => memo = rest.trim().to_string(),
            _ => {}
        }
    }
    Ok(rows)
}

fn parse_ofx_rows(path: &Path) -> Result<Vec<ParsedStatementRow>> {
    let raw = std::fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for chunk in raw.split("<STMTTRN>").skip(1) {
        let extract = |tag: &str| -> String {
            let needle = format!("<{tag}>");
            if let Some(pos) = chunk.find(&needle) {
                let rest = &chunk[pos + needle.len()..];
                rest.split(['<', '\r', '\n']).next().unwrap_or("").trim().to_string()
            } else {
                String::new()
            }
        };
        let fitid = extract("FITID");
        let amt_s = extract("TRNAMT");
        let name = extract("NAME");
        let memo = extract("MEMO");
        let dt = extract("DTPOSTED");
        let date = if dt.len() >= 8 {
            format!("{}-{}-{}", &dt[0..4], &dt[4..6], &dt[6..8])
        } else {
            "2026-12-10".into()
        };
        let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
        if amt.is_zero() {
            continue;
        }
        rows.push(ParsedStatementRow {
            date,
            description: if name.is_empty() { "OFX Transaction".into() } else { name },
            amount: amt,
            memo: if memo.is_empty() { "OFX Import".into() } else { memo },
            fitid: if fitid.is_empty() { None } else { Some(fitid) },
        });
    }
    Ok(rows)
}

fn parse_csv_rows(
    path: &Path,
    target_account_id: &str,
    mapping: &crate::models::CsvColumnMapping,
) -> Result<Vec<ParsedStatementRow>> {
    let raw = std::fs::read_to_string(path)?;
    let mut rows = Vec::new();
    let start_idx = if mapping.has_header { 1 } else { 0 };
    for (line_no, line) in raw.lines().filter(|l| !l.trim().is_empty()).enumerate().skip(start_idx) {
        let cols = parse_csv_line(line);
        let date_raw = match cols.get(mapping.date_col) {
            Some(v) => v,
            None => continue,
        };
        let date = match normalize_csv_date(date_raw) {
            Some(d) => d,
            None => continue,
        };
        let description = cols
            .get(mapping.desc_col)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "CSV Imported Transaction".to_string());
        let memo = mapping
            .memo_col
            .and_then(|idx| cols.get(idx))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let mut amt = if let Some(ac) = mapping.amount_col {
            match cols.get(ac).and_then(|v| parse_csv_decimal(v)) {
                Some(a) => a,
                None => continue,
            }
        } else {
            let debit = mapping
                .debit_col
                .and_then(|idx| cols.get(idx))
                .and_then(|v| parse_csv_decimal(v))
                .unwrap_or(Decimal::ZERO)
                .abs();
            let credit = mapping
                .credit_col
                .and_then(|idx| cols.get(idx))
                .and_then(|v| parse_csv_decimal(v))
                .unwrap_or(Decimal::ZERO)
                .abs();
            credit - debit
        };

        if mapping.negate_amount {
            amt = -amt;
        }
        if amt.is_zero() {
            continue;
        }
        let fitid = format!("csv:{target_account_id}:{line_no}:{date}:{amt}:{description}");
        rows.push(ParsedStatementRow {
            date,
            description,
            amount: amt,
            memo,
            fitid: Some(fitid),
        });
    }
    Ok(rows)
}

fn date_diff_days(a: &str, b: &str) -> Option<i64> {
    let da = chrono::NaiveDate::parse_from_str(a, "%Y-%m-%d").ok()?;
    let db = chrono::NaiveDate::parse_from_str(b, "%Y-%m-%d").ok()?;
    Some((da - db).num_days().abs())
}

pub fn preview_statement_import(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    csv_mapping: Option<&crate::models::CsvColumnMapping>,
) -> Result<crate::models::StatementImportPreview> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let (format, rows) = match ext.as_str() {
        "qfx" | "ofx" => ("OFX/QFX".to_string(), parse_ofx_rows(path)?),
        "qif" => ("QIF".to_string(), parse_qif_rows(path)?),
        "csv" => {
            let m = csv_mapping.ok_or_else(|| {
                crate::error::LedgerError::InvalidInput("CSV column mapping is required for .csv files.".into())
            })?;
            ("CSV".to_string(), parse_csv_rows(path, target_account_id, m)?)
        }
        _ => {
            return Err(crate::error::LedgerError::InvalidInput(
                "Unsupported file type. Select a .qfx, .ofx, .qif, or .csv statement.".into(),
            ))
        }
    };

    let existing = db.list_transactions(Some(target_account_id), false, None)?;
    let mut claimed_ids = std::collections::HashSet::<String>::new();
    let mut candidates = Vec::with_capacity(rows.len());
    let mut new_count = 0usize;
    let mut matched_count = 0usize;
    let mut duplicate_count = 0usize;

    for (idx, row) in rows.into_iter().enumerate() {
        // 1. Exact FITID duplicate check
        let exact = row.fitid.as_ref().and_then(|fid| {
            existing.iter().find(|tx| tx.fitid.as_deref() == Some(fid.as_str()))
        });

        if let Some(etx) = exact {
            let split = etx.splits.iter().find(|s| s.account_id == target_account_id);
            duplicate_count += 1;
            claimed_ids.insert(etx.id.clone());
            candidates.push(crate::models::StatementImportCandidate {
                row_index: idx,
                date: row.date,
                description: row.description,
                amount: row.amount,
                memo: row.memo,
                fitid: row.fitid,
                match_status: "exact_fitid".into(),
                matched_tx_id: Some(etx.id.clone()),
                matched_date: Some(etx.date.clone()),
                matched_description: Some(etx.description.clone()),
                matched_amount: split.map(|s| s.amount),
                matched_reconcile_state: split.map(|s| s.reconcile_state.clone()),
                default_action: "skip".into(),
            });
            continue;
        }

        // 2. Potential match: same amount on target account within +/- 4 days
        let mut best: Option<(i64, bool, &Transaction, &Split)> = None;
        let row_desc_lc = row.description.to_ascii_lowercase();
        for etx in &existing {
            if claimed_ids.contains(&etx.id) {
                continue;
            }
            let Some(split) = etx.splits.iter().find(|s| s.account_id == target_account_id && s.amount == row.amount) else {
                continue;
            };
            let Some(days) = date_diff_days(&row.date, &etx.date) else {
                continue;
            };
            if days <= 4 {
                let etx_desc_lc = etx.description.to_ascii_lowercase();
                let desc_hit = !row_desc_lc.is_empty()
                    && (etx_desc_lc.contains(&row_desc_lc) || row_desc_lc.contains(&etx_desc_lc));
                let better = match best {
                    None => true,
                    Some((bd, bh, _, _)) => days < bd || (days == bd && desc_hit && !bh),
                };
                if better {
                    best = Some((days, desc_hit, etx, split));
                }
            }
        }

        if let Some((_, _, etx, split)) = best {
            matched_count += 1;
            claimed_ids.insert(etx.id.clone());
            candidates.push(crate::models::StatementImportCandidate {
                row_index: idx,
                date: row.date,
                description: row.description,
                amount: row.amount,
                memo: row.memo,
                fitid: row.fitid,
                match_status: "potential_match".into(),
                matched_tx_id: Some(etx.id.clone()),
                matched_date: Some(etx.date.clone()),
                matched_description: Some(etx.description.clone()),
                matched_amount: Some(split.amount),
                matched_reconcile_state: Some(split.reconcile_state.clone()),
                default_action: "match".into(),
            });
        } else {
            new_count += 1;
            candidates.push(crate::models::StatementImportCandidate {
                row_index: idx,
                date: row.date,
                description: row.description,
                amount: row.amount,
                memo: row.memo,
                fitid: row.fitid,
                match_status: "new".into(),
                matched_tx_id: None,
                matched_date: None,
                matched_description: None,
                matched_amount: None,
                matched_reconcile_state: None,
                default_action: "import".into(),
            });
        }
    }

    let total_rows = candidates.len();
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("statement")
        .to_string();

    Ok(crate::models::StatementImportPreview {
        file_name,
        format,
        total_rows,
        new_count,
        matched_count,
        duplicate_count,
        candidates,
    })
}

pub fn commit_statement_import(
    db: &Database,
    target_account_id: &str,
    offset_account_id: &str,
    decisions: &[crate::models::StatementImportDecision],
) -> Result<crate::models::StatementImportCommitResult> {
    let mut imported = 0usize;
    let mut matched = 0usize;
    let mut skipped = 0usize;

    for d in decisions {
        match d.action.as_str() {
            "skip" => {
                skipped += 1;
            }
            "match" => {
                if let Some(ref tx_id) = d.matched_tx_id {
                    db.mark_statement_match(tx_id, target_account_id, d.fitid.as_deref())?;
                    matched += 1;
                } else {
                    skipped += 1;
                }
            }
            "import" => {
                if d.amount.is_zero() {
                    skipped += 1;
                    continue;
                }
                let tx_id = Uuid::new_v4().to_string();
                let tx = Transaction {
                    id: tx_id.clone(),
                    date: d.date.clone(),
                    description: if d.description.trim().is_empty() {
                        "Statement Transaction".into()
                    } else {
                        d.description.clone()
                    },
                    fitid: d.fitid.clone(),
                    splits: vec![
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id.clone(),
                            account_id: target_account_id.to_string(),
                            account_name: String::new(),
                            amount: d.amount,
                            memo: d.memo.clone(),
                            reconcile_state: "C".into(),
                        },
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id,
                            account_id: offset_account_id.to_string(),
                            account_name: String::new(),
                            amount: -d.amount,
                            memo: d.memo.clone(),
                            reconcile_state: "N".into(),
                        },
                    ],
                };
                if db.insert_transaction_with_review(&tx, true).is_ok() {
                    imported += 1;
                } else {
                    skipped += 1;
                }
            }
            _ => {
                skipped += 1;
            }
        }
    }

    Ok(crate::models::StatementImportCommitResult {
        imported,
        matched,
        skipped,
    })
}

#[cfg(test)]
mod csv_import_tests {
    use super::*;

    #[test]
    fn test_preview_and_import_csv_mapped() {
        let db = Database::open_in_memory().unwrap();
        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let exp = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();

        let tmp = std::env::temp_dir().join("mimirwell_test_v116.csv");
        let csv_data = concat!(
            "Date,Description,Amount,Memo\n",
            "02/14/2026,\"Coffee, Shop\",-12.75,Latte\n",
            "02/15/2026,Payroll,1500.00,Direct Deposit\n"
        );
        std::fs::write(&tmp, csv_data).unwrap();

        let prev = preview_csv_file(&tmp).unwrap();
        assert_eq!(prev.headers, vec!["Date", "Description", "Amount", "Memo"]);
        assert_eq!(prev.sample_rows.len(), 2);

        let n = import_csv_mapped(
            &db,
            &tmp,
            &chk,
            &exp,
            &crate::models::CsvColumnMapping {
                date_col: 0,
                desc_col: 1,
                amount_col: Some(2),
                debit_col: None,
                credit_col: None,
                memo_col: Some(3),
                negate_amount: false,
                has_header: true,
            },
        )
        .unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(n, 2);

        let rows = db.get_account_register(Some(&chk), false, None).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].running_balance, Some(Decimal::from_str("1487.25").unwrap()));
    }

    #[test]
    fn test_statement_preview_match_and_commit() {
        let db = Database::open_in_memory().unwrap();
        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let exp = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();

        // Pre-existing manual entry (uncleared, no FITID) + pre-existing OFX entry (with FITID)
        let manual_id = Uuid::new_v4().to_string();
        db.insert_transaction_with_review(&Transaction {
            id: manual_id.clone(),
            date: "2026-03-01".into(),
            description: "Local Grocery".into(),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: manual_id.clone(),
                    account_id: chk.clone(),
                    account_name: String::new(),
                    amount: Decimal::from_str("-54.20").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: manual_id.clone(),
                    account_id: exp.clone(),
                    account_name: String::new(),
                    amount: Decimal::from_str("54.20").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
            ],
        }, false).unwrap();

        let dup_id = Uuid::new_v4().to_string();
        db.insert_transaction_with_review(&Transaction {
            id: dup_id.clone(),
            date: "2026-03-02".into(),
            description: "Utility Co".into(),
            fitid: Some("FIT-DUP-1".into()),
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: dup_id.clone(),
                    account_id: chk.clone(),
                    account_name: String::new(),
                    amount: Decimal::from_str("-120.00").unwrap(),
                    memo: String::new(),
                    reconcile_state: "C".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: dup_id.clone(),
                    account_id: exp.clone(),
                    account_name: String::new(),
                    amount: Decimal::from_str("120.00").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
            ],
        }, false).unwrap();

        let tmp = std::env::temp_dir().join("mimirwell_test_v120.ofx");
        let ofx_data = concat!(
            "<OFX><BANKMSGSRSV1><STMTTRNRS><STMTRS><BANKTRANLIST>",
            "<STMTTRN><DTPOSTED>20260302<TRNAMT>-54.20<FITID>FIT-MATCH-1<NAME>LOCAL GROCERY #12</STMTTRN>",
            "<STMTTRN><DTPOSTED>20260302<TRNAMT>-120.00<FITID>FIT-DUP-1<NAME>UTILITY CO</STMTTRN>",
            "<STMTTRN><DTPOSTED>20260305<TRNAMT>-18.50<FITID>FIT-NEW-1<NAME>CAFE ROASTERS</STMTTRN>",
            "</BANKTRANLIST></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>"
        );
        std::fs::write(&tmp, ofx_data).unwrap();

        let preview = preview_statement_import(&db, &tmp, &chk, None).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(preview.total_rows, 3);
        assert_eq!(preview.matched_count, 1);
        assert_eq!(preview.duplicate_count, 1);
        assert_eq!(preview.new_count, 1);
        assert_eq!(preview.candidates[0].match_status, "potential_match");
        assert_eq!(preview.candidates[0].matched_tx_id.as_deref(), Some(manual_id.as_str()));
        assert_eq!(preview.candidates[1].match_status, "exact_fitid");
        assert_eq!(preview.candidates[2].match_status, "new");

        let decisions: Vec<crate::models::StatementImportDecision> = preview
            .candidates
            .iter()
            .map(|c| crate::models::StatementImportDecision {
                date: c.date.clone(),
                description: c.description.clone(),
                amount: c.amount,
                memo: c.memo.clone(),
                fitid: c.fitid.clone(),
                action: c.default_action.clone(),
                matched_tx_id: c.matched_tx_id.clone(),
            })
            .collect();

        let res = commit_statement_import(&db, &chk, &exp, &decisions).unwrap();
        assert_eq!(res.matched, 1);
        assert_eq!(res.skipped, 1);
        assert_eq!(res.imported, 1);

        let rows = db.get_account_register(Some(&chk), false, None).unwrap();
        assert_eq!(rows.len(), 3);
        let cleared = rows.iter().find(|r| r.id == manual_id).unwrap();
        let chk_split = cleared.splits.iter().find(|s| s.account_id == chk).unwrap();
        assert_eq!(chk_split.reconcile_state, "C");
    }
}
