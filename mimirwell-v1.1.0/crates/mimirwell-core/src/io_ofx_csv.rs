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
                if db.insert_transaction(&tx).is_ok() {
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
        if db.insert_transaction(&tx).is_ok() {
            imported += 1;
        }
    }
    Ok(imported)
}
