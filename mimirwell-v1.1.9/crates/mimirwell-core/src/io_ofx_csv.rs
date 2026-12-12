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
}
