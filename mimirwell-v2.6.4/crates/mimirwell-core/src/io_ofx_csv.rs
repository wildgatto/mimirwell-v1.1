use crate::db::Database;
use crate::error::Result;
use crate::models::{Split, Transaction};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;
use uuid::Uuid;

pub fn export_splits_csv(db: &Database, path: &Path) -> Result<usize> {
    let txs = db.list_all_transactions(None, true, None)?;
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
    crate::restrict_file_perms(path);
    Ok(rows)
}

fn beancount_account_name(acct_type: &crate::models::AccountType, raw_name: &str) -> String {
    let root = match acct_type {
        crate::models::AccountType::Asset => "Assets",
        crate::models::AccountType::Liability => "Liabilities",
        crate::models::AccountType::Income => "Income",
        crate::models::AccountType::Expense => "Expenses",
        crate::models::AccountType::Equity => "Equity",
    };
    let mut seg = String::new();
    let mut prev_dash = false;
    for ch in raw_name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            seg.push(ch);
            prev_dash = false;
        } else if !prev_dash && !seg.is_empty() {
            seg.push('-');
            prev_dash = true;
        }
    }
    while seg.ends_with('-') {
        seg.pop();
    }
    if seg.is_empty() {
        seg = "Unspecified".to_string();
    }
    let mut chars = seg.chars();
    let sanitized = match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {
            format!("{}{}", first.to_ascii_uppercase(), chars.as_str())
        }
        _ => format!("A-{seg}"),
    };
    format!("{root}:{sanitized}")
}

pub fn export_beancount(db: &Database, path: &Path) -> Result<usize> {
    use std::collections::HashMap;
    use std::fmt::Write as _;

    let accounts = db.list_accounts()?;
    let mut acct_map: HashMap<String, (String, String)> = HashMap::new();
    let mut out = String::new();
    let _ = writeln!(out, ";; MimirWell Beancount Ledger Archive");
    let _ = writeln!(out, ";; Generated: {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
    let _ = writeln!(out, "option \"title\" \"MimirWell Ledger Archive\"");
    let _ = writeln!(out, "option \"operating_currency\" \"USD\"\n");

    let mut open_date = "1970-01-01".to_string();
    let mut txs = db.list_all_transactions(None, true, None)?;
    txs.sort_by(|a, b| a.date.cmp(&b.date));
    if let Some(first_tx) = txs.first() {
        if first_tx.date.len() >= 10 {
            open_date = first_tx.date[..10].to_string();
        }
    }

    for a in &accounts {
        let bc_name = beancount_account_name(&a.account_type, &a.name);
        let cur = if a.currency.trim().is_empty() {
            "USD".to_string()
        } else {
            a.currency.trim().to_ascii_uppercase()
        };
        let _ = writeln!(out, "{open_date} open {bc_name} {cur}");
        acct_map.insert(a.id.clone(), (bc_name, cur));
    }
    out.push('\n');

    let mut exported = 0usize;
    for t in &txs {
        if t.splits.is_empty() {
            continue;
        }
        let dt = if t.date.len() >= 10 { &t.date[..10] } else { &t.date };
        let desc = t.description.replace('"', "\\\"");
        let _ = writeln!(out, "{dt} * \"{desc}\"");
        for s in &t.splits {
            let (bc_name, cur) = acct_map
                .get(&s.account_id)
                .cloned()
                .unwrap_or_else(|| (format!("Assets:{}", s.account_name.replace(' ', "-")), "USD".to_string()));
            let _ = writeln!(out, "  {bc_name}  {:.2} {cur}", s.amount);
        }
        out.push('\n');
        exported += 1;
    }

    std::fs::write(path, out)?;
    crate::restrict_file_perms(path);
    Ok(exported)
}

pub fn export_ledger_audit_csv(db: &Database, path: &Path) -> Result<usize> {
    let entries = db.list_ledger_audit_log(None, None, 500)?;
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record(["Timestamp", "Action", "EntityType", "EntityId", "Summary", "DetailsJson"])?;
    for e in &entries {
        wtr.write_record([
            &e.created_at,
            &e.action,
            &e.entity_type,
            &e.entity_id,
            &e.summary,
            &e.details_json,
        ])?;
    }
    wtr.flush()?;
    crate::restrict_file_perms(path);
    Ok(entries.len())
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
    crate::restrict_file_perms(path);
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
    let rows = parse_ofx_rows(path)?;
    let descendant_ids = db.get_descendant_ids(target_account_id)?;
    let child_accounts: Vec<crate::models::Account> = db
        .list_accounts()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a.id != target_account_id && !a.closed && descendant_ids.contains(&a.id))
        .collect();
    let descendant_holdings: Vec<crate::models::Holding> = if child_accounts.is_empty() {
        Vec::new()
    } else {
        db.list_holdings()
            .unwrap_or_default()
            .into_iter()
            .filter(|h| descendant_ids.contains(&h.account_id))
            .collect()
    };
    let mut imported = 0usize;
    for row in rows {
        if row.amount.is_zero() {
            continue;
        }
        let matched_child = if child_accounts.is_empty() {
            None
        } else {
            match_statement_row_child_subaccount(
                &child_accounts,
                &descendant_holdings,
                &row.description,
                &row.memo,
            )
        };
        let row_target_id = matched_child.map(|a| a.id.as_str()).unwrap_or(target_account_id);
        let row_amount = normalize_amount_for_matched_subaccount(
            matched_child,
            &row.description,
            &row.memo,
            row.amount,
        );
        let tx_id = Uuid::new_v4().to_string();
        let tx = Transaction {
            id: tx_id.clone(),
            date: row.date,
            description: if row.description.is_empty() {
                "OFX Transaction".into()
            } else {
                row.description
            },
            fitid: row.fitid,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: row_target_id.into(),
                    account_name: String::new(),
                    amount: row_amount,
                    memo: if row.memo.is_empty() {
                        "OFX Import".into()
                    } else {
                        row.memo
                    },
                    reconcile_state: "C".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id,
                    account_id: offset_account_id.into(),
                    account_name: String::new(),
                    amount: -row_amount,
                    memo: "OFX Offset".into(),
                    reconcile_state: "N".into(),
                },
            ],
        };
        if db.insert_transaction_with_review(&tx, true).is_ok() {
            imported += 1;
            if let (Some(ref tkr), Some(qty)) = (&row.ticker, row.shares) {
                let _ = db.mark_holding_tx_synced(&tx.id);
                let _ = db.apply_imported_holding_delta(
                    row_target_id,
                    tkr,
                    &tx.date,
                    qty,
                    row_amount,
                    row.unit_price,
                );
            }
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
    let s = raw.split_whitespace().next()?;
    let head10: String = s.chars().take(10).collect();
    let b = head10.as_bytes();
    if b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b[0..4].iter().all(u8::is_ascii_digit) {
        return Some(head10);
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
    let mut s = raw.trim().replace(['$', ',', ' ', '+'], "");
    if s.is_empty() || s == "--" || s.eq_ignore_ascii_case("n/a") {
        return None;
    }
    let neg_parens = s.starts_with('(') && s.ends_with(')');
    if neg_parens {
        s = format!("-{}", &s[1..s.len() - 1]);
    }
    Decimal::from_str(&s).ok()
}

/// Strips UTF-8 BOMs and skips leading blank or single-column preamble lines
/// (such as Fidelity's leading BOM line or bank export title banners) so the
/// real multi-column CSV header sits at row 0.
pub fn preprocess_csv_text(raw: &str) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let mut start = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        let cleaned = line.trim_start_matches('\u{feff}').trim();
        if cleaned.is_empty() {
            continue;
        }
        if parse_csv_line(cleaned).len() >= 2 {
            start = idx;
            break;
        }
        // Single-column preamble line: keep scanning for a multi-column header
        start = idx;
    }
    lines[start..]
        .iter()
        .map(|l| l.trim_start_matches('\u{feff}'))
        .collect::<Vec<_>>()
        .join("\n")
}

fn find_header_col(lower: &[String], needles: &[&str]) -> Option<usize> {
    needles
        .iter()
        .find_map(|n| lower.iter().position(|h| h == n || h.contains(n)))
}

/// Detects common brokerage and bank CSV formats (Fidelity, Schwab, Vanguard,
/// Chase, Bank of America, Capital One, Citi, Discover, Wells Fargo, Amex)
/// and falls back to smart column heuristics.
pub fn detect_csv_preset(
    headers: &[String],
    sample_rows: &[Vec<String>],
) -> (Option<String>, String, Option<crate::models::CsvColumnMapping>) {
    if headers.is_empty() {
        return (None, "transactions".to_string(), None);
    }
    let lower: Vec<String> = headers.iter().map(|h| h.trim().to_ascii_lowercase()).collect();
    let has = |k: &str| lower.iter().any(|h| h == k || h.contains(k));

    // 1. Fidelity Positions CSV
    if has("symbol") && has("quantity") && (has("last price") || has("current value")) && (has("account number") || has("cost basis total")) {
        return (Some("Fidelity Positions".to_string()), "positions".to_string(), None);
    }

    // 2. Charles Schwab Positions CSV
    if has("symbol") && has("quantity") && has("price") && has("market value") {
        return (Some("Charles Schwab Positions".to_string()), "positions".to_string(), None);
    }

    // 3. Fidelity Brokerage History CSV
    if has("run date") && has("action") && has("symbol") && has("amount") {
        let date_col = find_header_col(&lower, &["run date"]).unwrap_or(0);
        let desc_col = find_header_col(&lower, &["action", "description"]).unwrap_or(1);
        let amount_col = find_header_col(&lower, &["amount ($)", "amount"]);
        let memo_col = find_header_col(&lower, &["description", "symbol"]);
        return (
            Some("Fidelity Brokerage History".to_string()),
            "transactions".to_string(),
            Some(crate::models::CsvColumnMapping {
                date_col,
                desc_col,
                amount_col,
                debit_col: None,
                credit_col: None,
                memo_col,
                negate_amount: false,
                has_header: true,
            }),
        );
    }

    // 4. Charles Schwab History CSV
    if has("date") && has("action") && has("symbol") && has("amount") {
        let date_col = find_header_col(&lower, &["date"]).unwrap_or(0);
        let desc_col = find_header_col(&lower, &["description", "action"]).unwrap_or(1);
        let amount_col = find_header_col(&lower, &["amount"]);
        let memo_col = find_header_col(&lower, &["symbol", "action"]);
        return (
            Some("Charles Schwab History".to_string()),
            "transactions".to_string(),
            Some(crate::models::CsvColumnMapping {
                date_col,
                desc_col,
                amount_col,
                debit_col: None,
                credit_col: None,
                memo_col,
                negate_amount: false,
                has_header: true,
            }),
        );
    }

    // 5. Vanguard History CSV
    if (has("trade date") || has("settlement date")) && has("transaction type") && has("net amount") {
        let date_col = find_header_col(&lower, &["trade date", "settlement date"]).unwrap_or(0);
        let desc_col = find_header_col(&lower, &["transaction description", "transaction type"]).unwrap_or(1);
        let amount_col = find_header_col(&lower, &["net amount"]);
        let memo_col = find_header_col(&lower, &["symbol", "investment name"]);
        return (
            Some("Vanguard History".to_string()),
            "transactions".to_string(),
            Some(crate::models::CsvColumnMapping {
                date_col,
                desc_col,
                amount_col,
                debit_col: None,
                credit_col: None,
                memo_col,
                negate_amount: false,
                has_header: true,
            }),
        );
    }

    // 6. Capital One / Citi (Split Debit & Credit)
    if has("debit") && has("credit") {
        let preset = if has("card no.") {
            "Capital One"
        } else if has("status") {
            "Citi"
        } else {
            "Split Debit/Credit Bank CSV"
        };
        let date_col = find_header_col(&lower, &["transaction date", "posted date", "date"]).unwrap_or(0);
        let desc_col = find_header_col(&lower, &["description", "payee", "merchant"]).unwrap_or(1);
        let debit_col = find_header_col(&lower, &["debit"]);
        let credit_col = find_header_col(&lower, &["credit"]);
        let memo_col = find_header_col(&lower, &["category", "memo"]);
        return (
            Some(preset.to_string()),
            "transactions".to_string(),
            Some(crate::models::CsvColumnMapping {
                date_col,
                desc_col,
                amount_col: None,
                debit_col,
                credit_col,
                memo_col,
                negate_amount: false,
                has_header: true,
            }),
        );
    }

    // 7. Chase / Discover / Bank of America / Amex
    let preset = if has("transaction date") && has("post date") && has("description") && has("amount") {
        Some("Chase".to_string())
    } else if has("trans. date") && has("post date") && has("description") && has("amount") {
        Some("Discover".to_string())
    } else if has("posted date") && has("payee") && has("amount") {
        Some("Bank of America".to_string())
    } else if has("date") && has("description") && has("amount") && (has("card member") || has("account #")) {
        Some("American Express".to_string())
    } else {
        None
    };

    // Smart heuristic fallback using headers + sample rows
    let date_col = find_header_col(&lower, &["run date", "transaction date", "trans. date", "trade date", "posted date", "date"])
        .or_else(|| {
            (0..headers.len()).find(|&c| {
                sample_rows
                    .iter()
                    .filter_map(|r| r.get(c))
                    .any(|v| normalize_csv_date(v).is_some())
            })
        })
        .unwrap_or(0);

    let debit_col = find_header_col(&lower, &["debit", "withdraw", "outflow"]);
    let credit_col = find_header_col(&lower, &["credit", "deposit", "inflow"]);
    let amount_col = find_header_col(&lower, &["amount ($)", "net amount", "amount"]);
    let use_split = amount_col.is_none() && debit_col.is_some() && credit_col.is_some();

    let resolved_amt = if use_split {
        None
    } else {
        amount_col.or_else(|| {
            (0..headers.len()).find(|&c| {
                c != date_col
                    && sample_rows
                        .iter()
                        .filter_map(|r| r.get(c))
                        .any(|v| parse_csv_decimal(v).is_some())
            })
        })
    };

    let desc_col = find_header_col(&lower, &["description", "action", "payee", "merchant", "name"])
        .unwrap_or_else(|| {
            (0..headers.len())
                .find(|&c| c != date_col && Some(c) != resolved_amt)
                .unwrap_or(0)
        });
    let memo_col = find_header_col(&lower, &["memo", "note", "category", "symbol"]);
    let negate_amount = preset.as_deref() == Some("American Express");

    (
        preset,
        "transactions".to_string(),
        Some(crate::models::CsvColumnMapping {
            date_col,
            desc_col,
            amount_col: resolved_amt,
            debit_col: if use_split { debit_col } else { None },
            credit_col: if use_split { credit_col } else { None },
            memo_col,
            negate_amount,
            has_header: true,
        }),
    )
}

pub fn preview_csv_file(path: &Path) -> Result<crate::models::CsvPreview> {
    let raw = std::fs::read_to_string(path)?;
    let cleaned = preprocess_csv_text(&raw);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(cleaned.as_bytes());
    let mut records = rdr.records();
    let headers: Vec<String> = match records.next() {
        Some(Ok(r)) => r.iter().map(|s| s.trim().to_string()).collect(),
        _ => Vec::new(),
    };
    let expected_cols = headers.len().max(2);
    let mut sample_rows = Vec::new();
    for rec in records.flatten() {
        let cols: Vec<String> = rec.iter().map(|s| s.trim().to_string()).collect();
        // Skip trailing disclaimer/footer lines that don't match table structure
        if cols.len() < 2 || (expected_cols >= 3 && cols.len() == 1) {
            continue;
        }
        sample_rows.push(cols);
        if sample_rows.len() >= 5 {
            break;
        }
    }
    let (detected_preset, csv_kind, suggested_mapping) = detect_csv_preset(&headers, &sample_rows);
    Ok(crate::models::CsvPreview {
        headers,
        sample_rows,
        detected_preset,
        csv_kind,
        suggested_mapping,
    })
}

struct ParsedPositionRow {
    ticker: String,
    description: String,
    asset_class: String,
    sector: String,
    is_money_market: bool,
    shares: Decimal,
    price: Decimal,
    value: Decimal,
    cost_basis: Decimal,
}

struct ParsedPositionsCsv {
    detected_account_number: Option<String>,
    detected_account_name: Option<String>,
    statement_date: String,
    rows: Vec<ParsedPositionRow>,
    skipped_count: usize,
}

fn parse_positions_csv(raw: &str) -> Result<ParsedPositionsCsv> {
    let cleaned = preprocess_csv_text(raw);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(cleaned.as_bytes());
    let mut records = rdr.records();
    let headers: Vec<String> = match records.next() {
        Some(Ok(r)) => r.iter().map(|s| s.trim().to_ascii_lowercase()).collect(),
        _ => {
            return Err(crate::error::LedgerError::InvalidInput(
                "Positions CSV is empty.".into(),
            ))
        }
    };

    let sym_col = find_header_col(&headers, &["symbol"]).ok_or_else(|| {
        crate::error::LedgerError::InvalidInput("Positions CSV missing Symbol column.".into())
    })?;
    let acct_num_col = find_header_col(&headers, &["account number", "account #"]);
    let acct_name_col = find_header_col(&headers, &["account name"]);
    let qty_col = find_header_col(&headers, &["quantity"]);
    let price_col = find_header_col(&headers, &["last price", "price"]);
    let val_col = find_header_col(&headers, &["current value", "market value"]);
    let basis_col = find_header_col(&headers, &["cost basis total", "cost basis"]);
    let desc_col = find_header_col(&headers, &["description"]);

    let mut detected_account_number: Option<String> = None;
    let mut detected_account_name: Option<String> = None;
    let mut rows = Vec::new();
    let mut skipped_count = 0usize;

    for rec in records.flatten() {
        let cols: Vec<String> = rec.iter().map(|s| s.trim().to_string()).collect();
        if cols.len() < 3 {
            continue;
        }
        let first = cols.first().map(|s| s.trim()).unwrap_or("");
        if first.starts_with("The data and information")
            || first.starts_with("Brokerage services")
            || first.starts_with("Date downloaded")
        {
            continue;
        }
        let raw_sym = cols.get(sym_col).map(|s| s.trim()).unwrap_or("");
        if raw_sym.is_empty() || raw_sym.starts_with("The data and information") {
            continue;
        }
        let ticker = raw_sym.trim_end_matches('*').to_ascii_uppercase();
        if ticker.is_empty() {
            skipped_count += 1;
            continue;
        }

        if detected_account_number.is_none() {
            if let Some(c) = acct_num_col.and_then(|i| cols.get(i)).map(|s| s.trim()).filter(|s| !s.is_empty()) {
                detected_account_number = Some(c.to_string());
            }
        }
        if detected_account_name.is_none() {
            if let Some(c) = acct_name_col.and_then(|i| cols.get(i)).map(|s| s.trim()).filter(|s| !s.is_empty()) {
                detected_account_name = Some(c.to_string());
            }
        }

        let raw_desc = desc_col.and_then(|i| cols.get(i)).map(|s| s.trim()).unwrap_or("");
        let desc = raw_desc.to_ascii_uppercase();
        let is_money_market = raw_sym.ends_with("**") || desc.contains("MONEY MARKET");

        let cur_val = val_col
            .and_then(|i| cols.get(i))
            .and_then(|v| parse_csv_decimal(v));
        let mut price = price_col
            .and_then(|i| cols.get(i))
            .and_then(|v| parse_csv_decimal(v))
            .unwrap_or(Decimal::ZERO);
        let mut shares = qty_col
            .and_then(|i| cols.get(i))
            .and_then(|v| parse_csv_decimal(v))
            .unwrap_or(Decimal::ZERO);

        if is_money_market && shares.is_zero() {
            if let Some(v) = cur_val {
                shares = v;
                price = Decimal::ONE;
            }
        }
        if shares.is_zero() && cur_val.is_none() {
            skipped_count += 1;
            continue;
        }
        if price.is_zero() {
            if let Some(v) = cur_val {
                if !shares.is_zero() {
                    price = (v / shares).round_dp(4);
                }
            }
        }
        let value = cur_val.unwrap_or_else(|| (shares * price).round_dp(2));
        let cost_basis = basis_col
            .and_then(|i| cols.get(i))
            .and_then(|v| parse_csv_decimal(v))
            .unwrap_or_else(|| value.round_dp(2));

        let asset_class = if is_money_market {
            "Cash / Core"
        } else if desc.contains("BOND") || desc.contains("INCOME") || desc.contains("INFLATION") {
            "Fixed Income"
        } else if desc.contains("INTL") || desc.contains("INTERNATIONAL") {
            "Intl Equity"
        } else {
            "US Equity"
        };

        rows.push(ParsedPositionRow {
            ticker,
            description: raw_desc.to_string(),
            asset_class: asset_class.to_string(),
            sector: if is_money_market { "Cash" } else { "Broad Market" }.to_string(),
            is_money_market,
            shares,
            price,
            value,
            cost_basis,
        });
    }

    Ok(ParsedPositionsCsv {
        detected_account_number,
        detected_account_name,
        statement_date: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        rows,
        skipped_count,
    })
}

/// Imports a Brokerage Positions CSV (e.g., Fidelity Positions or Schwab Positions)
/// directly into `holdings` for `target_account_id`.
pub fn import_positions_csv(
    db: &Database,
    path: &Path,
    target_account_id: &str,
) -> Result<crate::models::CsvPositionsImportResult> {
    let raw = std::fs::read_to_string(path)?;
    let parsed = parse_positions_csv(&raw)?;
    let existing: Vec<_> = db
        .list_holdings()?
        .into_iter()
        .filter(|h| h.account_id == target_account_id)
        .collect();
    let mut imported_count = 0usize;
    let mut updated_count = 0usize;

    for row in parsed.rows {
        let was_existing = existing.iter().any(|h| h.ticker.eq_ignore_ascii_case(&row.ticker));
        db.upsert_holding(
            target_account_id,
            &row.ticker,
            &row.asset_class,
            &row.sector,
            row.shares,
            row.cost_basis,
            row.price,
            0.05,
            if row.is_money_market { 4.0 } else { 1.5 },
        )?;
        if was_existing {
            updated_count += 1;
        } else {
            imported_count += 1;
        }
    }

    Ok(crate::models::CsvPositionsImportResult {
        imported_count,
        updated_count,
        skipped_count: parsed.skipped_count,
    })
}

fn match_child_subaccount<'a>(
    child_accounts: &'a [crate::models::Account],
    ticker: &str,
    description: &str,
    is_money_market: bool,
) -> Option<&'a crate::models::Account> {
    if is_money_market {
        if let Some(c) = child_accounts.iter().find(|a| {
            let n = a.name.to_ascii_lowercase();
            n == "cash" || n.contains("money market") || n.contains("spaxx") || n.contains("core cash")
        }) {
            return Some(c);
        }
    }
    let t_low = ticker.to_ascii_lowercase();
    let d_low = description.to_ascii_lowercase();
    // 1. Exact ticker or exact description match
    if let Some(c) = child_accounts.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        (!t_low.is_empty() && n == t_low) || (!d_low.is_empty() && n == d_low)
    }) {
        return Some(c);
    }
    // 2. Substring match (e.g. GnuCash security name is prefix of Fidelity description or vice versa)
    if let Some(c) = child_accounts.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        (!t_low.is_empty() && n.contains(&t_low))
            || (!d_low.is_empty() && (d_low.contains(&n) || n.contains(&d_low)))
    }) {
        return Some(c);
    }
    // 3. Word-overlap match for long fund names
    if !d_low.is_empty() {
        let desc_words: Vec<&str> = d_low
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() >= 3)
            .collect();
        if desc_words.len() >= 2 {
            let mut best: Option<(&crate::models::Account, usize)> = None;
            for a in child_accounts {
                let n = a.name.to_ascii_lowercase();
                let hits = desc_words.iter().filter(|w| n.contains(**w)).count();
                if hits >= 2 && best.map(|b| hits > b.1).unwrap_or(true) {
                    best = Some((a, hits));
                }
            }
            if let Some((a, _)) = best {
                return Some(a);
            }
        }
    }
    None
}

/// Attempts to match a statement transaction row (e.g., QFX/OFX investment row like
/// `BUYOTHER — VFIAX — Vanguard 500 Index` or `REINVEST — Principal MidCap`) to an
/// existing child sub-account under the selected parent account.
fn match_statement_row_child_subaccount<'a>(
    child_accounts: &'a [crate::models::Account],
    holdings: &[crate::models::Holding],
    description: &str,
    memo: &str,
) -> Option<&'a crate::models::Account> {
    if child_accounts.is_empty() {
        return None;
    }
    const OFX_PREFIXES: &[&str] = &[
        "BUYOTHER", "SELLOTHER", "BUYMF", "SELLMF", "BUYSTOCK", "SELLSTOCK",
        "BUYDEBT", "SELLDEBT", "BUYOPT", "SELLOPT", "REINVEST", "INCOME",
        "TRANSFER", "INVEXPENSE", "RETOFCAP", "JRNLFUND", "JRNLSEC",
        "DIV", "BUY", "SELL",
    ];
    let mut body = description.trim();
    for sep in [" — ", " - ", ": "] {
        if let Some((head, rest)) = body.split_once(sep) {
            let h_up = head.trim().to_ascii_uppercase();
            if OFX_PREFIXES.contains(&h_up.as_str()) {
                body = rest.trim();
                break;
            }
        }
    }
    let (ticker_cand, name_cand) = if let Some((first, rest)) = body.split_once(" — ").or_else(|| body.split_once(" - ")) {
        let f = first.trim();
        let looks_like_ticker = !f.is_empty()
            && f.len() <= 10
            && !f.contains(' ')
            && f.chars().all(|c| c.is_ascii_alphanumeric() || c == '.');
        if looks_like_ticker {
            (f, rest.trim())
        } else {
            ("", body)
        }
    } else {
        let looks_like_ticker = !body.is_empty()
            && body.len() <= 10
            && !body.contains(' ')
            && body.chars().all(|c| c.is_ascii_alphanumeric() || c == '.');
        if looks_like_ticker {
            (body, "")
        } else {
            ("", body)
        }
    };

    // 1. Direct holding ticker match under the selected parent account
    if !ticker_cand.is_empty() {
        if let Some(h) = holdings.iter().find(|h| h.ticker.eq_ignore_ascii_case(ticker_cand)) {
            if let Some(c) = child_accounts.iter().find(|a| a.id == h.account_id) {
                return Some(c);
            }
        }
    }
    let combined_lc = format!("{} {}", body, memo).to_ascii_lowercase();
    for h in holdings {
        let t_lc = h.ticker.trim().to_ascii_lowercase();
        if t_lc.len() >= 2
            && combined_lc
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w == t_lc)
        {
            if let Some(c) = child_accounts.iter().find(|a| a.id == h.account_id) {
                return Some(c);
            }
        }
    }

    let is_money_market = combined_lc.contains("money market")
        || combined_lc.contains("spaxx")
        || combined_lc.contains("fdrxx")
        || combined_lc.contains("vmfxx")
        || combined_lc.contains("swvxx")
        || combined_lc.contains("core cash")
        || combined_lc.contains("sweep")
        || combined_lc.contains("stable value")
        || combined_lc
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w == "cash");

    // 2. Standard child sub-account matcher on parsed ticker + fund name
    if !ticker_cand.is_empty() || !name_cand.is_empty() || is_money_market {
        if let Some(c) = match_child_subaccount(child_accounts, ticker_cand, name_cand, is_money_market) {
            return Some(c);
        }
    }
    // 3. Fallback on memo text (many 401(k)/brokerage QFX files put the fund name in <MEMO>)
    let memo_trim = memo.trim();
    if !memo_trim.is_empty() {
        if let Some(c) = match_child_subaccount(child_accounts, ticker_cand, memo_trim, is_money_market) {
            return Some(c);
        }
    }
    // 4. Unique distinctive word fallback (len >= 4, excluding generic finance stopwords)
    const STOPWORDS: &[&str] = &[
        "fund", "funds", "trust", "class", "index", "share", "shares", "plan",
        "account", "investment", "investments", "retirement", "contribution",
        "contributions", "dividend", "dividends", "transfer", "reinvest",
        "reinvestment", "purchase", "sale", "expense", "income", "principal",
        "vanguard", "fidelity", "schwab", "employer", "employee", "match",
        "deferral", "payroll", "401k", "inst", "institutional", "admiral",
        "select", "series", "portfolio", "core", "target", "date", "auto",
    ];
    let tokens: Vec<&str> = combined_lc
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 4 && !STOPWORDS.contains(w))
        .collect();
    if !tokens.is_empty() {
        let mut best: Option<(&crate::models::Account, usize)> = None;
        let mut tied = false;
        for a in child_accounts {
            let n_lc = a.name.to_ascii_lowercase();
            let hits = tokens.iter().filter(|w| n_lc.contains(**w)).count();
            if hits == 0 {
                continue;
            }
            match best {
                None => {
                    best = Some((a, hits));
                    tied = false;
                }
                Some((_, bh)) if hits > bh => {
                    best = Some((a, hits));
                    tied = false;
                }
                Some((_, bh)) if hits == bh => {
                    tied = true;
                }
                _ => {}
            }
        }
        if !tied {
            if let Some((a, _)) = best {
                return Some(a);
            }
        }
    }
    None
}

fn is_cash_or_mm_account_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == "cash"
        || n.contains("money market")
        || n.contains("spaxx")
        || n.contains("fdrxx")
        || n.contains("vmfxx")
        || n.contains("swvxx")
        || n.contains("core cash")
        || n.contains("sweep")
}

/// OFX `<INVTRANLIST>` encodes `BUY*` as negative and `SELL*` as positive (cash-leg perspective).
/// When a row is routed directly into a non-cash security/fund child sub-account, flip `BUY*` to
/// positive (fund asset increases) and `SELL*` to negative (fund asset decreases).
fn normalize_amount_for_matched_subaccount(
    matched_child: Option<&crate::models::Account>,
    description: &str,
    memo: &str,
    amount: Decimal,
) -> Decimal {
    let Some(acct) = matched_child else {
        return amount;
    };
    if is_cash_or_mm_account_name(&acct.name) {
        return amount;
    }
    let d_up = description.trim().to_ascii_uppercase();
    let m_up = memo.trim().to_ascii_uppercase();
    let is_buy = d_up.starts_with("BUY")
        || m_up == "OFX BUYOTHER"
        || m_up == "OFX BUYMF"
        || m_up == "OFX BUYSTOCK"
        || m_up == "OFX BUYDEBT"
        || m_up == "OFX BUYOPT";
    let is_sell = d_up.starts_with("SELL")
        || m_up == "OFX SELLOTHER"
        || m_up == "OFX SELLMF"
        || m_up == "OFX SELLSTOCK"
        || m_up == "OFX SELLDEBT"
        || m_up == "OFX SELLOPT";
    if is_buy && amount < Decimal::ZERO {
        -amount
    } else if is_sell && amount > Decimal::ZERO {
        -amount
    } else {
        amount
    }
}

/// Compares a Brokerage Positions CSV (e.g., Fidelity Positions export) against
/// existing `holdings` in `target_account_id` (and any child sub-accounts under it)
/// without mutating the database.
pub fn preview_positions_reconcile(
    db: &Database,
    path: &Path,
    target_account_id: &str,
) -> Result<crate::models::PositionsReconcilePreview> {
    let raw = std::fs::read_to_string(path)?;
    let parsed = parse_positions_csv(&raw)?;
    let descendant_ids = db.get_descendant_ids(target_account_id)?;
    let all_accounts = db.list_accounts()?;
    let target_acct_name = all_accounts
        .iter()
        .find(|a| a.id == target_account_id)
        .map(|a| a.name.clone())
        .unwrap_or_default();
    let child_accounts: Vec<crate::models::Account> = all_accounts
        .into_iter()
        .filter(|a| a.id != target_account_id && descendant_ids.contains(&a.id))
        .collect();
    let is_rollup_parent = !child_accounts.is_empty();

    let existing: Vec<_> = db
        .list_holdings()?
        .into_iter()
        .filter(|h| descendant_ids.contains(&h.account_id))
        .collect();

    let mut items = Vec::new();
    let mut seen_holding_ids = std::collections::HashSet::new();
    let mut seen_tickers = std::collections::HashSet::new();
    let mut statement_total_value = Decimal::ZERO;
    let mut current_total_value = Decimal::ZERO;
    let mut new_count = 0usize;
    let mut changed_count = 0usize;
    let mut matched_count = 0usize;
    let mut missing_count = 0usize;

    let eps_shares = Decimal::new(1, 4); // 0.0001
    let eps_val = Decimal::new(2, 2); // $0.02

    for row in &parsed.rows {
        seen_tickers.insert(row.ticker.to_ascii_uppercase());
        statement_total_value += row.value;

        let matched_child = if is_rollup_parent {
            match_child_subaccount(&child_accounts, &row.ticker, &row.description, row.is_money_market)
        } else {
            None
        };

        // Prefer matching existing holding by ticker, or by matched child account
        let cur_opt = existing
            .iter()
            .find(|h| h.ticker.eq_ignore_ascii_case(&row.ticker))
            .or_else(|| {
                matched_child.and_then(|c| existing.iter().find(|h| h.account_id == c.id))
            });

        if let Some(cur) = cur_opt {
            seen_holding_ids.insert(cur.id.clone());
            let cur_val = (cur.shares * cur.current_price).round_dp(2);
            let shares_diff = (row.shares - cur.shares).abs();
            let val_diff = (row.value - cur_val).abs();
            let basis_diff = (row.cost_basis - cur.cost_basis).abs();
            let status = if shares_diff <= eps_shares && val_diff <= eps_val && basis_diff <= eps_val {
                matched_count += 1;
                "matched"
            } else {
                changed_count += 1;
                "changed"
            };
            items.push(crate::models::PositionsReconcileItem {
                ticker: row.ticker.clone(),
                description: row.description.clone(),
                asset_class: row.asset_class.clone(),
                sector: row.sector.clone(),
                is_money_market: row.is_money_market,
                status: status.to_string(),
                resolved_account_id: Some(cur.account_id.clone()),
                resolved_account_name: cur.account_name.clone(),
                needs_new_subaccount: false,
                suggested_subaccount_name: cur.account_name.clone(),
                stmt_shares: row.shares,
                stmt_price: row.price,
                stmt_value: row.value,
                stmt_cost_basis: row.cost_basis,
                cur_holding_id: Some(cur.id.clone()),
                cur_shares: cur.shares,
                cur_price: cur.current_price,
                cur_value: cur_val,
                cur_cost_basis: cur.cost_basis,
                delta_shares: row.shares - cur.shares,
                delta_value: row.value - cur_val,
            });
        } else {
            new_count += 1;
            let (res_id, res_name, needs_new, suggested) = if let Some(c) = matched_child {
                (Some(c.id.clone()), c.name.clone(), false, c.name.clone())
            } else if is_rollup_parent {
                let sug = if row.is_money_market {
                    "Cash".to_string()
                } else if !row.description.is_empty() {
                    row.description.clone()
                } else {
                    row.ticker.clone()
                };
                (None, String::new(), true, sug)
            } else {
                (Some(target_account_id.to_string()), target_acct_name.clone(), false, target_acct_name.clone())
            };
            items.push(crate::models::PositionsReconcileItem {
                ticker: row.ticker.clone(),
                description: row.description.clone(),
                asset_class: row.asset_class.clone(),
                sector: row.sector.clone(),
                is_money_market: row.is_money_market,
                status: "new".to_string(),
                resolved_account_id: res_id,
                resolved_account_name: res_name,
                needs_new_subaccount: needs_new,
                suggested_subaccount_name: suggested,
                stmt_shares: row.shares,
                stmt_price: row.price,
                stmt_value: row.value,
                stmt_cost_basis: row.cost_basis,
                cur_holding_id: None,
                cur_shares: Decimal::ZERO,
                cur_price: Decimal::ZERO,
                cur_value: Decimal::ZERO,
                cur_cost_basis: Decimal::ZERO,
                delta_shares: row.shares,
                delta_value: row.value,
            });
        }
    }

    for cur in &existing {
        let cur_val = (cur.shares * cur.current_price).round_dp(2);
        current_total_value += cur_val;
        if !seen_holding_ids.contains(&cur.id) && !seen_tickers.contains(&cur.ticker.to_ascii_uppercase()) {
            missing_count += 1;
            items.push(crate::models::PositionsReconcileItem {
                ticker: cur.ticker.clone(),
                description: "Not in statement (sold/closed?)".to_string(),
                asset_class: cur.asset_class.clone(),
                sector: cur.sector.clone(),
                is_money_market: cur.asset_class.to_ascii_lowercase().contains("cash"),
                status: "missing_on_statement".to_string(),
                resolved_account_id: Some(cur.account_id.clone()),
                resolved_account_name: cur.account_name.clone(),
                needs_new_subaccount: false,
                suggested_subaccount_name: cur.account_name.clone(),
                stmt_shares: Decimal::ZERO,
                stmt_price: Decimal::ZERO,
                stmt_value: Decimal::ZERO,
                stmt_cost_basis: Decimal::ZERO,
                cur_holding_id: Some(cur.id.clone()),
                cur_shares: cur.shares,
                cur_price: cur.current_price,
                cur_value: cur_val,
                cur_cost_basis: cur.cost_basis,
                delta_shares: -cur.shares,
                delta_value: -cur_val,
            });
        }
    }

    Ok(crate::models::PositionsReconcilePreview {
        target_account_id: target_account_id.to_string(),
        is_rollup_parent,
        detected_account_number: parsed.detected_account_number,
        detected_account_name: parsed.detected_account_name,
        statement_date: parsed.statement_date,
        statement_total_value: statement_total_value.round_dp(2),
        current_total_value: current_total_value.round_dp(2),
        delta_total_value: (statement_total_value - current_total_value).round_dp(2),
        new_count,
        changed_count,
        matched_count,
        missing_count,
        items,
    })
}

/// Applies selected position updates/additions (routing to child sub-accounts or creating
/// new sub-accounts under `target_account_id` when requested) and removals, then logs a
/// reconciliation session.
pub fn apply_positions_reconcile(
    db: &Database,
    target_account_id: &str,
    statement_date: &str,
    statement_total_value: Decimal,
    items_to_apply: Vec<crate::models::PositionsReconcileApplyItem>,
    holding_ids_to_remove: Vec<String>,
) -> Result<crate::models::PositionsReconcileResult> {
    let mut all_accounts = db.list_accounts()?;
    let parent_acct = all_accounts
        .iter()
        .find(|a| a.id == target_account_id)
        .cloned();
    let mut upserted_count = 0usize;

    for item in &items_to_apply {
        let acct_id = if let Some(ref sub_id) = item.target_subaccount_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            sub_id.to_string()
        } else if let Some(sub_name) = item.create_subaccount_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            if let Some(existing_child) = all_accounts.iter().find(|a| {
                a.parent_id.as_deref() == Some(target_account_id)
                    && a.name.eq_ignore_ascii_case(sub_name)
            }) {
                existing_child.id.clone()
            } else {
                let new_id = uuid::Uuid::new_v4().to_string();
                let new_acct = crate::models::Account {
                    id: new_id.clone(),
                    parent_id: Some(target_account_id.to_string()),
                    name: sub_name.to_string(),
                    account_type: parent_acct
                        .as_ref()
                        .map(|p| p.account_type)
                        .unwrap_or(crate::models::AccountType::Asset),
                    tax_bucket: parent_acct
                        .as_ref()
                        .map(|p| p.tax_bucket)
                        .unwrap_or(crate::models::TaxBucket::Taxable),
                    currency: parent_acct
                        .as_ref()
                        .map(|p| p.currency.clone())
                        .unwrap_or_else(|| "USD".to_string()),
                    owner: parent_acct
                        .as_ref()
                        .map(|p| p.owner.clone())
                        .unwrap_or_default(),
                    is_liquid: true,
                    asset_category: parent_acct
                        .as_ref()
                        .map(|p| p.asset_category.clone())
                        .unwrap_or_else(|| "Investment".to_string()),
                    linked_asset_id: None,
                    hidden: false,
                    closed: false,
                    beneficiary: String::new(),
                };
                db.upsert_account(&new_acct)?;
                all_accounts.push(new_acct);
                new_id
            }
        } else {
            target_account_id.to_string()
        };

        db.upsert_holding(
            &acct_id,
            &item.ticker,
            &item.asset_class,
            &item.sector,
            item.shares,
            item.cost_basis,
            item.price,
            0.05,
            if item.is_money_market { 4.0 } else { 1.5 },
        )?;
        upserted_count += 1;
    }
    let mut removed_count = 0usize;
    for hid in &holding_ids_to_remove {
        db.delete_holding(hid)?;
        removed_count += 1;
    }
    let total_cleared = upserted_count + removed_count;
    db.record_reconciliation_session(
        target_account_id,
        statement_date,
        statement_total_value,
        total_cleared,
        &format!(
            "Reconciled portfolio positions: {} updated/added, {} removed (statement value ${})",
            upserted_count,
            removed_count,
            statement_total_value.round_dp(2)
        ),
    )?;
    Ok(crate::models::PositionsReconcileResult {
        upserted_count,
        removed_count,
        statement_total_value: statement_total_value.round_dp(2),
    })
}

/// Installs predefined Smart Rules for common brokerage and bank transaction descriptions
/// (Fidelity, Schwab, Vanguard, Chase, BofA, etc.) mapped to matching accounts in the ledger.
pub fn install_predefined_firm_rules(db: &Database) -> Result<usize> {
    let accts = db.list_accounts()?;
    let find_acct = |needles: &[&str], acct_type: Option<crate::models::AccountType>| -> Option<String> {
        accts
            .iter()
            .find(|a| {
                if let Some(ref t) = acct_type {
                    if &a.account_type != t {
                        return false;
                    }
                }
                let low = a.name.to_ascii_lowercase();
                needles.iter().any(|n| low.contains(n))
            })
            .map(|a| a.id.clone())
    };

    let div_acct = find_acct(&["dividend", "interest", "investment income"], Some(crate::models::AccountType::Income))
        .or_else(|| find_acct(&["income"], Some(crate::models::AccountType::Income)));
    let salary_acct = find_acct(&["salary", "payroll", "wages", "income"], Some(crate::models::AccountType::Income));
    let transfer_acct = find_acct(&["transfer", "cash", "checking"], Some(crate::models::AccountType::Asset));
    let equity_acct = find_acct(&["investment funding", "opening", "equity"], Some(crate::models::AccountType::Equity))
        .or_else(|| transfer_acct.clone());
    let fee_acct = find_acct(&["fee", "bank", "service", "misc", "expense"], Some(crate::models::AccountType::Expense));
    let dining_acct = find_acct(&["dining", "restaurant", "food", "grocer"], Some(crate::models::AccountType::Expense));
    let util_acct = find_acct(&["utilit", "electric", "internet", "phone"], Some(crate::models::AccountType::Expense));

    let candidates: Vec<(&str, &str, Option<&String>)> = vec![
        ("DIVIDEND RECEIVED", "Dividend Income", div_acct.as_ref()),
        ("REINVESTMENT", "Dividend Reinvestment", equity_acct.as_ref()),
        ("YOU BOUGHT", "Security Purchase", equity_acct.as_ref()),
        ("YOU SOLD", "Security Sale", equity_acct.as_ref()),
        ("CASH CONTRIBUTION", "Account Contribution", transfer_acct.as_ref()),
        ("TRANSFER OF ASSETS", "ACAT / Asset Transfer", transfer_acct.as_ref()),
        ("INTEREST EARNED", "Interest Income", div_acct.as_ref()),
        ("DIRECT DEPOSIT", "Direct Deposit", salary_acct.as_ref()),
        ("PAYROLL", "Payroll Deposit", salary_acct.as_ref()),
        ("FOREIGN TAX PAID", "Foreign Tax / Fee", fee_acct.as_ref()),
        ("SERVICE CHARGE", "Bank Fee", fee_acct.as_ref()),
        ("GROCERY", "Groceries", dining_acct.as_ref()),
        ("ELECTRIC", "Utilities", util_acct.as_ref()),
    ];

    let existing_rules = db.list_smart_rules()?;
    let mut created = 0usize;
    for (pattern, payee, acct_opt) in candidates {
        let Some(target_id) = acct_opt else { continue; };
        if existing_rules
            .iter()
            .any(|r| r.pattern.eq_ignore_ascii_case(pattern))
        {
            continue;
        }
        db.upsert_smart_rule(None, pattern, payee, target_id, 90)?;
        created += 1;
    }
    Ok(created)
}

pub fn import_csv_mapped(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    offset_account_id: &str,
    mapping: &crate::models::CsvColumnMapping,
) -> Result<usize> {
    let raw = std::fs::read_to_string(path)?;
    let clean_raw = preprocess_csv_text(&raw);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(clean_raw.as_bytes());
    let mut imported = 0usize;
    let start_idx = if mapping.has_header { 1 } else { 0 };
    let mut seen_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    // Detect optional brokerage trade columns from header (Symbol, Quantity, Price, Description/Name)
    let mut sym_col: Option<usize> = None;
    let mut qty_col: Option<usize> = None;
    let mut price_col: Option<usize> = None;
    let mut name_col: Option<usize> = None;
    if mapping.has_header {
        if let Some(first_line) = clean_raw.lines().next() {
            let mut hrdr = csv::ReaderBuilder::new().has_headers(false).from_reader(first_line.as_bytes());
            if let Some(Ok(hrec)) = hrdr.records().next() {
                for (i, h) in hrec.iter().enumerate() {
                    let hl = h.trim().to_ascii_lowercase();
                    if hl == "symbol" || hl == "ticker" {
                        sym_col = Some(i);
                    } else if hl == "quantity" || hl == "shares" {
                        qty_col = Some(i);
                    } else if hl.starts_with("price") {
                        price_col = Some(i);
                    } else if hl == "description" || hl == "security name" {
                        name_col = Some(i);
                    }
                }
            }
        }
    }

    // Ensure offset_account_id != target_account_id so splits never cancel to $0.00
    let effective_offset_id = if offset_account_id == target_account_id {
        db.list_accounts()
            .unwrap_or_default()
            .into_iter()
            .find(|a| a.id != target_account_id && matches!(a.account_type, crate::models::AccountType::Equity | crate::models::AccountType::Expense | crate::models::AccountType::Income))
            .map(|a| a.id)
            .unwrap_or_else(|| offset_account_id.to_string())
    } else {
        offset_account_id.to_string()
    };

    for (row_idx, rec_res) in rdr.records().enumerate() {
        if row_idx < start_idx {
            continue;
        }
        let rec = match rec_res {
            Ok(r) => r,
            Err(_) => continue,
        };
        let cols: Vec<String> = rec.iter().map(|s| s.trim().to_string()).collect();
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
        let sig = format!("{target_account_id}:{date}:{amt}:{description}");
        let occ = seen_counts.entry(sig.clone()).and_modify(|c| *c += 1).or_insert(1);
        let fitid = format!("csv:{sig}#{occ}");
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
                    account_id: effective_offset_id.clone(),
                    account_name: String::new(),
                    amount: -amt,
                    memo,
                    reconcile_state: "N".to_string(),
                },
            ],
        };
        if db.insert_transaction_with_review(&tx, true).is_ok() {
            imported += 1;
            if let (Some(sc), Some(qc)) = (sym_col, qty_col) {
                let sym = cols.get(sc).map(|s| s.trim().to_uppercase()).unwrap_or_default();
                let qty_str = cols.get(qc).map(|s| s.replace(',', "")).unwrap_or_default();
                if !sym.is_empty() {
                    if let Ok(qty) = qty_str.trim().parse::<Decimal>() {
                        if !qty.is_zero() {
                            let price = price_col
                                .and_then(|pc| cols.get(pc))
                                .and_then(|s| s.replace(['$', ','], "").trim().parse::<Decimal>().ok())
                                .unwrap_or(Decimal::ZERO);
                            let sec_name = name_col
                                .and_then(|nc| cols.get(nc))
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| sym.clone());
                            // Auto-add to Ticker DB if missing
                            let _ = db.ensure_ticker_in_db(
                                &sym,
                                Some(&sec_name),
                                if price > Decimal::ZERO { Some(price) } else { None },
                                Some("Equity"),
                                Some("Unknown"),
                            );
                            // Resolve matching sub-account or parent account for this ticker
                            let holding_acct_id = db
                                .resolve_holding_account(target_account_id, &sym)
                                .unwrap_or_else(|_| target_account_id.to_string());
                            let holdings = db.list_holdings().unwrap_or_default();
                            if let Some(h) = holdings.into_iter().find(|h| h.account_id == holding_acct_id && h.ticker.eq_ignore_ascii_case(&sym)) {
                                let new_shares = (h.shares + qty).max(Decimal::ZERO);
                                let new_cb = if qty > Decimal::ZERO {
                                    h.cost_basis + amt.abs()
                                } else if !h.shares.is_zero() {
                                    let ratio = (new_shares / h.shares).max(Decimal::ZERO);
                                    (h.cost_basis * ratio).round_dp(2)
                                } else {
                                    h.cost_basis
                                };
                                let eff_price = if price > Decimal::ZERO { price } else { h.current_price };
                                let _ = db.upsert_holding(
                                    &holding_acct_id,
                                    &sym,
                                    &h.asset_class,
                                    &h.sector,
                                    new_shares,
                                    new_cb,
                                    eff_price,
                                    h.expense_ratio_pct,
                                    h.dividend_yield_pct,
                                );
                                if qty > Decimal::ZERO {
                                    let bps = (amt.abs() / qty).round_dp(4);
                                    let _ = db.add_tax_lot(&holding_acct_id, &sym, &tx.date, qty, bps);
                                } else {
                                    let sell_qty = qty.abs();
                                    let _ = db.dispose_tax_lots(&holding_acct_id, &sym, &tx.date, sell_qty, eff_price, "fifo", None);
                                }
                            } else if qty > Decimal::ZERO {
                                let _ = db.upsert_holding(
                                    &holding_acct_id,
                                    &sym,
                                    "Equity",
                                    "Unknown",
                                    qty,
                                    amt.abs(),
                                    price,
                                    0.0,
                                    0.0,
                                );
                                let bps = (amt.abs() / qty).round_dp(4);
                                let _ = db.add_tax_lot(&holding_acct_id, &sym, &tx.date, qty, bps);
                            }
                        }
                    }
                }
            }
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
    ticker: Option<String>,
    shares: Option<Decimal>,
    unit_price: Option<Decimal>,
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
                    ticker: None,
                    shares: None,
                    unit_price: None,
                });
            }
            amount = Decimal::ZERO;
            payee.clear();
            memo.clear();
            continue;
        }
        let mut ch = line.chars();
        if let Some(code_ch) = ch.next() {
            let rest = ch.as_str().trim();
            match code_ch {
                'D' => date = rest.to_string(),
                'T' => amount = Decimal::from_str(&rest.replace(',', "")).unwrap_or(Decimal::ZERO),
                'P' => payee = rest.to_string(),
                'M' => memo = rest.to_string(),
                _ => {}
            }
        }
    }
    if !amount.is_zero() {
        let norm_date = normalize_csv_date(&date).unwrap_or_else(|| date.clone());
        rows.push(ParsedStatementRow {
            date: norm_date,
            description: if payee.is_empty() { "QIF Transaction".into() } else { payee },
            amount,
            memo,
            fitid: None,
            ticker: None,
            shares: None,
            unit_price: None,
        });
    }
    Ok(rows)
}

fn format_ofx_yyyymmdd(dt: &str) -> Option<String> {
    let digits: String = dt.trim().chars().filter(|c| c.is_ascii_digit()).take(8).collect();
    if digits.len() == 8 {
        Some(format!("{}-{}-{}", &digits[0..4], &digits[4..6], &digits[6..8]))
    } else {
        None
    }
}

fn unescape_ofx_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
}

fn extract_ofx_field(chunk: &str, tag: &str) -> String {
    let up = chunk.to_ascii_uppercase();
    let needle = format!("<{}>", tag.to_ascii_uppercase());
    if let Some(pos) = up.find(&needle) {
        let rest = &chunk[pos + needle.len()..];
        rest.split(['<', '\r', '\n']).next().unwrap_or("").trim().to_string()
    } else {
        String::new()
    }
}

fn read_ofx_text_lossy(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn parse_ofx_decimal(raw: &str) -> Decimal {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| !matches!(c, ',' | '$' | ' ' | '\t'))
        .collect();
    Decimal::from_str(&cleaned).unwrap_or(Decimal::ZERO)
}

fn floor_char_boundary_safe(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn build_ofx_security_map(raw: &str, up_raw: &str) -> std::collections::HashMap<String, (String, String)> {
    let mut map = std::collections::HashMap::new();
    let mut idx = 0usize;
    while let Some(rel) = up_raw[idx..].find("<SECINFO>") {
        let cs = idx + rel + "<SECINFO>".len();
        let ce = up_raw[cs..]
            .find("</SECINFO>")
            .or_else(|| up_raw[cs..].find("<SECINFO>"))
            .map(|p| cs + p)
            .unwrap_or_else(|| floor_char_boundary_safe(raw, cs + 1000));
        let chunk = &raw[cs..ce];
        idx = ce;

        let uid = extract_ofx_field(chunk, "UNIQUEID");
        let ticker = unescape_ofx_xml(&extract_ofx_field(chunk, "TICKER"));
        let name = unescape_ofx_xml(&extract_ofx_field(chunk, "SECNAME"));
        if !uid.is_empty() {
            let label = match (ticker.is_empty(), name.is_empty()) {
                (false, false) => format!("{ticker} — {name}"),
                (false, true) => ticker.clone(),
                (true, false) => name,
                (true, true) => continue,
            };
            map.insert(uid, (ticker, label));
        }
    }
    map
}

fn parse_ofx_rows(path: &Path) -> Result<Vec<ParsedStatementRow>> {
    let raw = read_ofx_text_lossy(path)?;
    let mut rows = Vec::new();
    let up_raw = raw.to_ascii_uppercase();
    let sec_map = build_ofx_security_map(&raw, &up_raw);

    // 1. Standard Bank / Credit Card / Investment Bank <STMTTRN> blocks (case-insensitive)
    let mut start = 0usize;
    while let Some(rel) = up_raw[start..].find("<STMTTRN>") {
        let chunk_start = start + rel + "<STMTTRN>".len();
        let next_end = up_raw[chunk_start..]
            .find("</STMTTRN>")
            .or_else(|| up_raw[chunk_start..].find("<STMTTRN>"))
            .map(|p| chunk_start + p)
            .unwrap_or(raw.len());
        let chunk = &raw[chunk_start..next_end];
        start = next_end;

        let fitid = extract_ofx_field(chunk, "FITID");
        let amt_s = extract_ofx_field(chunk, "TRNAMT");
        let name = unescape_ofx_xml(&extract_ofx_field(chunk, "NAME"));
        let memo = unescape_ofx_xml(&extract_ofx_field(chunk, "MEMO"));
        let dt = {
            let d1 = extract_ofx_field(chunk, "DTPOSTED");
            if d1.len() >= 8 { d1 } else { extract_ofx_field(chunk, "DTUSER") }
        };
        let date = format_ofx_yyyymmdd(&dt).unwrap_or_else(|| chrono::Utc::now().format("%Y-%m-%d").to_string());
        let amt = parse_ofx_decimal(&amt_s);
        if amt.is_zero() {
            continue;
        }
        let desc = if !name.is_empty() {
            name
        } else if !memo.is_empty() {
            memo.clone()
        } else {
            "OFX Transaction".into()
        };
        rows.push(ParsedStatementRow {
            date,
            description: desc,
            amount: amt,
            memo: if memo.is_empty() { "OFX Import".into() } else { memo },
            fitid: if fitid.is_empty() { None } else { Some(fitid) },
            ticker: None,
            shares: None,
            unit_price: None,
        });
    }

    // 2. Investment & Retirement (401k/IRA/Brokerage) OFX transaction blocks
    for inv_tag in [
        "BUYSTOCK",
        "SELLSTOCK",
        "BUYMF",
        "SELLMF",
        "BUYOTHER",
        "SELLOTHER",
        "BUYDEBT",
        "SELLDEBT",
        "BUYOPT",
        "SELLOPT",
        "REINVEST",
        "INCOME",
        "TRANSFER",
        "INVEXPENSE",
        "RETOFCAP",
        "JRNLFUND",
        "JRNLSEC",
    ] {
        let open_needle = format!("<{inv_tag}>");
        let close_needle = format!("</{inv_tag}>");
        let mut idx = 0usize;
        while let Some(rel) = up_raw[idx..].find(&open_needle) {
            let cs = idx + rel + open_needle.len();
            let ce = up_raw[cs..]
                .find(&close_needle)
                .or_else(|| up_raw[cs..].find(&open_needle))
                .or_else(|| up_raw[cs..].find("</INVTRANLIST>"))
                .map(|p| cs + p)
                .unwrap_or_else(|| floor_char_boundary_safe(&raw, cs + 1200));
            let chunk = &raw[cs..ce];
            idx = ce;

            let fitid = extract_ofx_field(chunk, "FITID");
            let mut amt = parse_ofx_decimal(&extract_ofx_field(chunk, "TOTAL"));
            if amt.is_zero() {
                let units = parse_ofx_decimal(&extract_ofx_field(chunk, "UNITS"));
                let px = parse_ofx_decimal(&extract_ofx_field(chunk, "UNITPRICE"));
                amt = (units * px).round_dp(2);
            }
            if amt.is_zero() {
                continue;
            }
            if (inv_tag.starts_with("BUY") || inv_tag == "INVEXPENSE") && amt > Decimal::ZERO {
                amt = -amt;
            } else if (inv_tag.starts_with("SELL") || inv_tag == "REINVEST" || inv_tag == "INCOME") && amt < Decimal::ZERO {
                amt = -amt;
            }
            let dt = {
                let d1 = extract_ofx_field(chunk, "DTTRADE");
                if d1.len() >= 8 {
                    d1
                } else {
                    let d2 = extract_ofx_field(chunk, "DTSETTLE");
                    if d2.len() >= 8 {
                        d2
                    } else {
                        extract_ofx_field(chunk, "DTPOSTED")
                    }
                }
            };
            let date = format_ofx_yyyymmdd(&dt).unwrap_or_else(|| chrono::Utc::now().format("%Y-%m-%d").to_string());
            let sec_id = extract_ofx_field(chunk, "UNIQUEID");
            let (sec_ticker, sec_label) = sec_map
                .get(&sec_id)
                .cloned()
                .unwrap_or_else(|| (String::new(), sec_id.clone()));
            let units_s = extract_ofx_field(chunk, "UNITS");
            let mut units_dec = parse_ofx_decimal(&units_s);
            if (inv_tag.starts_with("BUY") || inv_tag == "REINVEST") && units_dec < Decimal::ZERO {
                units_dec = -units_dec;
            } else if inv_tag.starts_with("SELL") && units_dec > Decimal::ZERO {
                units_dec = -units_dec;
            }
            let unit_price_dec = parse_ofx_decimal(&extract_ofx_field(chunk, "UNITPRICE"));
            let row_ticker = if !sec_ticker.trim().is_empty() {
                Some(sec_ticker.trim().to_ascii_uppercase())
            } else if !sec_id.trim().is_empty() {
                Some(sec_id.trim().to_ascii_uppercase())
            } else {
                None
            };
            let row_shares = if !units_dec.is_zero() { Some(units_dec) } else { None };
            let row_unit_price = if unit_price_dec > Decimal::ZERO {
                Some(unit_price_dec)
            } else if !units_dec.is_zero() && !amt.is_zero() {
                Some((amt.abs() / units_dec.abs()).round_dp(4))
            } else {
                None
            };
            let memo = unescape_ofx_xml(&extract_ofx_field(chunk, "MEMO"));
            let desc = if !memo.is_empty() && !sec_label.is_empty() && !memo.contains(&sec_label) {
                format!("{memo} ({sec_label})")
            } else if !memo.is_empty() {
                memo.clone()
            } else if !sec_label.is_empty() && !units_s.is_empty() {
                format!("{inv_tag} {units_s} sh — {sec_label}")
            } else if !sec_label.is_empty() {
                format!("{inv_tag} — {sec_label}")
            } else {
                format!("Investment {inv_tag}")
            };
            rows.push(ParsedStatementRow {
                date,
                description: desc,
                amount: amt,
                memo: if memo.is_empty() { format!("OFX {inv_tag}") } else { memo },
                fitid: if fitid.is_empty() { None } else { Some(fitid) },
                ticker: row_ticker,
                shares: row_shares,
                unit_price: row_unit_price,
            });
        }
    }
    Ok(rows)
}

fn parse_csv_rows(
    path: &Path,
    target_account_id: &str,
    mapping: &crate::models::CsvColumnMapping,
) -> Result<Vec<ParsedStatementRow>> {
    let raw = std::fs::read_to_string(path)?;
    let trimmed = preprocess_csv_text(&raw);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(mapping.has_header)
        .flexible(true)
        .from_reader(trimmed.as_bytes());
    let mut rows = Vec::new();
    let mut occ_counts: std::collections::HashMap<(String, String, String), usize> =
        std::collections::HashMap::new();
    for rec in rdr.records() {
        let Ok(cols) = rec else { continue; };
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
            match cols.get(ac).and_then(parse_csv_decimal) {
                Some(a) => a,
                None => continue,
            }
        } else {
            let debit = mapping
                .debit_col
                .and_then(|idx| cols.get(idx))
                .and_then(parse_csv_decimal)
                .unwrap_or(Decimal::ZERO)
                .abs();
            let credit = mapping
                .credit_col
                .and_then(|idx| cols.get(idx))
                .and_then(parse_csv_decimal)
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
        let key = (date.clone(), amt.to_string(), description.clone());
        let occ = occ_counts.entry(key).and_modify(|c| *c += 1).or_insert(1);
        let fitid = format!("csv:{target_account_id}:{date}:{amt}:{description}:{occ}");
        rows.push(ParsedStatementRow {
            date,
            description,
            amount: amt,
            memo,
            fitid: Some(fitid),
            ticker: None,
            shares: None,
            unit_price: None,
        });
    }
    Ok(rows)
}

fn date_diff_days(a: &str, b: &str) -> Option<i64> {
    let da = chrono::NaiveDate::parse_from_str(a, "%Y-%m-%d").ok()?;
    let db = chrono::NaiveDate::parse_from_str(b, "%Y-%m-%d").ok()?;
    Some((da - db).num_days().abs())
}


fn extract_ofx_tag_global(raw: &str, tag: &str) -> String {
    extract_ofx_field(raw, tag)
}

pub fn inspect_statement_metadata(path: &Path) -> Result<crate::models::OfxAccountMetadata> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported Account").to_string();
    if ext != "qfx" && ext != "ofx" {
        return Ok(crate::models::OfxAccountMetadata {
            suggested_name: stem,
            org: String::new(),
            acct_id_masked: String::new(),
            account_type: "Asset".into(),
            asset_category: "Cash".into(),
            currency: "USD".into(),
            ledger_balance: None,
            balance_as_of: None,
        });
    }
    let raw = read_ofx_text_lossy(path)?;
    let up_raw = raw.to_ascii_uppercase();
    let raw_org = unescape_ofx_xml(&extract_ofx_tag_global(&raw, "ORG"));
    let org = if raw_org.eq_ignore_ascii_case("GWRS") || raw.to_ascii_lowercase().contains("<brokerid>gwrs.com") {
        "Empower".to_string()
    } else {
        raw_org
    };
    let acct_id = extract_ofx_tag_global(&raw, "ACCTID");
    let acct_type_raw = extract_ofx_tag_global(&raw, "ACCTTYPE").to_ascii_uppercase();
    let cur = extract_ofx_tag_global(&raw, "CURDEF");
    let currency = if cur.is_empty() { "USD".to_string() } else { cur };

    let is_cc = up_raw.contains("<CCACCTFROM>") || up_raw.contains("<CREDITCARDMSGSRSV1>") || acct_type_raw == "CREDITLINE";
    let is_inv = up_raw.contains("<INVACCTFROM>") || up_raw.contains("<INVSTMTMSGSRSV1>");

    let (account_type, asset_category, label_kind) = if is_cc {
        ("Liability".to_string(), "Debt".to_string(), "Credit Card")
    } else if is_inv {
        ("Asset".to_string(), "Investments".to_string(), "Investment")
    } else if acct_type_raw == "SAVINGS" || acct_type_raw == "MONEYMRKT" {
        ("Asset".to_string(), "Cash".to_string(), "Savings")
    } else {
        ("Asset".to_string(), "Cash".to_string(), "Checking")
    };

    let acct_alnum: String = acct_id.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let masked = if acct_alnum.len() >= 4 {
        format!("****{}", &acct_alnum[acct_alnum.len() - 4..])
    } else if acct_id.len() >= 4 {
        format!("****{}", &acct_id[acct_id.len() - 4..])
    } else {
        acct_id.clone()
    };

    let suggested_name = match (org.is_empty(), masked.is_empty()) {
        (false, false) => format!("{org} {label_kind} ({masked})"),
        (false, true) => format!("{org} {label_kind}"),
        (true, false) => format!("{label_kind} ({masked})"),
        (true, true) => stem,
    };

    let bal_pos = up_raw
        .find("<LEDGERBAL>")
        .map(|p| p + "<LEDGERBAL>".len())
        .or_else(|| up_raw.find("<AVAILBAL>").map(|p| p + "<AVAILBAL>".len()));
    let (ledger_balance, balance_as_of) = if let Some(pos) = bal_pos {
        let sec = &raw[pos..];
        let amt_s = extract_ofx_tag_global(sec, "BALAMT");
        let dt_s = extract_ofx_tag_global(sec, "DTASOF");
        let bal = if amt_s.is_empty() { None } else { Some(parse_ofx_decimal(&amt_s)) };
        let as_of = format_ofx_yyyymmdd(&dt_s);
        (bal, as_of)
    } else if is_inv {
        // Sum <MKTVAL> across <INVPOSLIST> positions (plus <AVAILCASH> if present) for 401k/brokerage QFX
        let mut total = Decimal::ZERO;
        let mut found_any = false;
        let mut idx = 0usize;
        while let Some(rel) = up_raw[idx..].find("<MKTVAL>") {
            let cs = idx + rel + "<MKTVAL>".len();
            let val_s = raw[cs..].split(['<', '\r', '\n']).next().unwrap_or("");
            let v = parse_ofx_decimal(val_s);
            if !v.is_zero() {
                total += v;
                found_any = true;
            }
            idx = cs;
        }
        let cash_s = extract_ofx_tag_global(&raw, "AVAILCASH");
        if !cash_s.is_empty() {
            let c = parse_ofx_decimal(&cash_s);
            if !c.is_zero() {
                total += c;
                found_any = true;
            }
        }
        let as_of = format_ofx_yyyymmdd(&extract_ofx_tag_global(&raw, "DTASOF"));
        (if found_any { Some(total.round_dp(2)) } else { None }, as_of)
    } else {
        (None, None)
    };

    Ok(crate::models::OfxAccountMetadata {
        suggested_name,
        org,
        acct_id_masked: masked,
        account_type,
        asset_category,
        currency,
        ledger_balance,
        balance_as_of,
    })
}


pub fn export_bills_ics(db: &Database, path: &Path) -> Result<String> {
    let bills = db.list_recurring_bills()?;
    let mut ics = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//MimirWell//Wealth OS//EN\r\nCALSCALE:GREGORIAN\r\n",
    );
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    for b in bills {
        let dt = b.next_due_date.replace('-', "");
        if dt.len() != 8 {
            continue;
        }
        let kind = if b.is_income { "Income" } else { "Bill Due" };
        let rrule = match b.cadence_days {
            7 => "FREQ=WEEKLY",
            14 => "FREQ=WEEKLY;INTERVAL=2",
            90 => "FREQ=MONTHLY;INTERVAL=3",
            365 => "FREQ=YEARLY",
            _ => "FREQ=MONTHLY",
        };
        ics.push_str(&format!(
            "BEGIN:VEVENT\r\nUID:mimirwell-bill-{}@local\r\nDTSTAMP:{}\r\nDTSTART;VALUE=DATE:{}\r\nSUMMARY:{} - {} (${})\r\nDESCRIPTION:Category: {}\r\nRRULE:{}\r\nEND:VEVENT\r\n",
            b.id, stamp, dt, kind, b.description, b.amount.round_dp(2), b.category, rrule
        ));
    }
    ics.push_str("END:VCALENDAR\r\n");
    std::fs::write(path, ics)?;
    crate::restrict_file_perms(path);
    Ok(format!("Bill calendar exported to {}", path.display()))
}

fn extract_pdf_text_pure_rust(bytes: &[u8]) -> String {
    use flate2::read::ZlibDecoder;
    use std::io::Read;

    let mut collected = String::new();
    let mut pos = 0usize;
    while let Some(s_off) = bytes[pos..].windows(6).position(|w| w == b"stream") {
        let mut start = pos + s_off + 6;
        if bytes.get(start) == Some(&b'\r') { start += 1; }
        if bytes.get(start) == Some(&b'\n') { start += 1; }
        if let Some(e_off) = bytes[start..].windows(9).position(|w| w == b"endstream") {
            let raw_stream = &bytes[start..start + e_off];
            let mut dec = ZlibDecoder::new(raw_stream);
            let mut out = Vec::new();
            let text_bytes: Vec<u8> = if dec.read_to_end(&mut out).is_ok() && !out.is_empty() {
                out
            } else {
                raw_stream.to_vec()
            };
            let s = String::from_utf8_lossy(&text_bytes);
            // Pull parenthesized PDF string literals
            let mut in_paren = false;
            let mut esc = false;
            let mut cur = String::new();
            for ch in s.chars() {
                if !in_paren {
                    if ch == '(' { in_paren = true; cur.clear(); }
                } else if esc {
                    cur.push(ch);
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == ')' {
                    in_paren = false;
                    if !cur.trim().is_empty() {
                        collected.push_str(&cur);
                        collected.push(' ');
                    }
                } else {
                    cur.push(ch);
                }
            }
            collected.push('\n');
            pos = start + e_off + 9;
        } else {
            break;
        }
    }
    if collected.trim().is_empty() {
        String::from_utf8_lossy(bytes).to_string()
    } else {
        collected
    }
}

fn parse_pdf_rows(path: &Path) -> Result<Vec<ParsedStatementRow>> {
    let mut pdf_cmd = std::process::Command::new("pdftotext");
    crate::configure_background_command(&mut pdf_cmd);
    let text = match pdf_cmd.arg("-layout").arg("--").arg(path).arg("-").output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).to_string(),
        _ => {
            let bytes = std::fs::read(path)?;
            extract_pdf_text_pure_rust(&bytes)
        }
    };
    let mut rows = Vec::new();
    let mut occ_counts: std::collections::HashMap<(String, String, String), usize> =
        std::collections::HashMap::new();
    for line in text.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 3 {
            continue;
        }
        let Some((date_idx, date)) = tokens.iter().enumerate().find_map(|(i, t)| normalize_csv_date(t).map(|d| (i, d))) else {
            continue;
        };
        let num_tokens: Vec<(usize, Decimal)> = tokens
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if i <= date_idx || !(t.contains('.') && t.chars().any(|c| c.is_ascii_digit())) {
                    return None;
                }
                parse_csv_decimal(t).filter(|v| !v.is_zero()).map(|v| (i, v))
            })
            .collect();
        if num_tokens.is_empty() {
            continue;
        }
        // When both an Amount and a trailing Running Balance appear, pick the Amount (second-to-last)
        let (amt_idx, amount) = if num_tokens.len() >= 2 {
            num_tokens[num_tokens.len() - 2]
        } else {
            num_tokens[0]
        };
        let desc = tokens
            .iter()
            .enumerate()
            .filter(|(i, _)| *i > date_idx && *i < amt_idx)
            .map(|(_, t)| *t)
            .collect::<Vec<_>>()
            .join(" ");
        let description = if desc.is_empty() { "PDF Statement Row".to_string() } else { desc };
        let key = (date.clone(), amount.to_string(), description.clone());
        let occ = occ_counts.entry(key).and_modify(|c| *c += 1).or_insert(1);
        let fitid = format!("pdf:{date}:{amount}:{description}:{occ}");
        rows.push(ParsedStatementRow {
            date,
            description,
            amount,
            memo: "PDF Extracted".into(),
            fitid: Some(fitid),
            ticker: None,
            shares: None,
            unit_price: None,
        });
    }
    Ok(rows)
}

pub fn preview_statement_import(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    csv_mapping: Option<&crate::models::CsvColumnMapping>,
) -> Result<crate::models::StatementImportPreview> {
    preview_statement_import_filtered(db, path, target_account_id, csv_mapping, None, None)
}

pub fn preview_statement_import_filtered(
    db: &Database,
    path: &Path,
    target_account_id: &str,
    csv_mapping: Option<&crate::models::CsvColumnMapping>,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Result<crate::models::StatementImportPreview> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let (format, raw_rows) = match ext.as_str() {
        "qfx" | "ofx" => ("OFX/QFX".to_string(), parse_ofx_rows(path)?),
        "qif" => ("QIF".to_string(), parse_qif_rows(path)?),
        "pdf" => ("PDF".to_string(), parse_pdf_rows(path)?),
        "csv" => {
            let m = csv_mapping.ok_or_else(|| {
                crate::error::LedgerError::InvalidInput("CSV column mapping is required for .csv files.".into())
            })?;
            ("CSV".to_string(), parse_csv_rows(path, target_account_id, m)?)
        }
        _ => {
            return Err(crate::error::LedgerError::InvalidInput(
                "Unsupported file type. Select a .qfx, .ofx, .qif, .csv, or .pdf statement.".into(),
            ))
        }
    };

    let df = date_from.map(|d| d.trim()).filter(|d| !d.is_empty());
    let dt = date_to.map(|d| d.trim()).filter(|d| !d.is_empty());
    let mut filtered_out_count = 0usize;
    let mut rows = Vec::with_capacity(raw_rows.len());
    for row in raw_rows {
        let in_start = df.map(|d| row.date.as_str() >= d).unwrap_or(true);
        let in_end = dt.map(|d| row.date.as_str() <= d).unwrap_or(true);
        if in_start && in_end {
            rows.push(row);
        } else {
            filtered_out_count += 1;
        }
    }

    let descendant_ids = db.get_descendant_ids(target_account_id)?;
    let all_accounts = db.list_accounts().unwrap_or_default();
    let child_accounts: Vec<crate::models::Account> = all_accounts
        .iter()
        .filter(|a| a.id != target_account_id && !a.closed && descendant_ids.contains(&a.id))
        .cloned()
        .collect();
    let acct_name_map: std::collections::HashMap<String, String> = child_accounts
        .iter()
        .map(|a| (a.id.clone(), a.name.clone()))
        .collect();
    let descendant_holdings: Vec<crate::models::Holding> = if child_accounts.is_empty() {
        Vec::new()
    } else {
        db.list_holdings()
            .unwrap_or_default()
            .into_iter()
            .filter(|h| descendant_ids.contains(&h.account_id))
            .collect()
    };

    let existing = db.list_accounts_transactions_for_matching(&descendant_ids)?;
    let all_fitids = db.list_all_fitids()?;
    let rules = db.list_smart_rules().unwrap_or_default();
    let mut claimed_ids = std::collections::HashSet::<String>::new();
    let mut seen_file_fitids = std::collections::HashSet::<String>::new();
    let mut candidates = Vec::with_capacity(rows.len());
    let mut new_count = 0usize;
    let mut matched_count = 0usize;
    let mut duplicate_count = 0usize;

    for (idx, mut row) in rows.into_iter().enumerate() {
        let matched_child = if child_accounts.is_empty() {
            None
        } else {
            match_statement_row_child_subaccount(
                &child_accounts,
                &descendant_holdings,
                &row.description,
                &row.memo,
            )
        };
        row.amount = normalize_amount_for_matched_subaccount(
            matched_child,
            &row.description,
            &row.memo,
            row.amount,
        );
        let child_id = matched_child.map(|a| a.id.clone());
        let child_name = matched_child.map(|a| a.name.clone());

        // 1. Exact FITID duplicate check (across target + child accounts, entire ledger, and within this file)
        let exact_target = row.fitid.as_ref().and_then(|fid| {
            existing.iter().find(|(_, _, _, f, _, _, _)| f.as_deref() == Some(fid.as_str()))
        });

        if let Some((etx_id, etx_date, etx_desc, _, etx_amt, etx_rec, etx_acct_id)) = exact_target {
            duplicate_count += 1;
            claimed_ids.insert(etx_id.clone());
            if let Some(ref fid) = row.fitid { seen_file_fitids.insert(fid.clone()); }
            let row_child_id = if etx_acct_id != target_account_id {
                Some(etx_acct_id.clone())
            } else {
                child_id
            };
            let row_child_name = row_child_id
                .as_ref()
                .and_then(|id| acct_name_map.get(id).cloned())
                .or(child_name);
            candidates.push(crate::models::StatementImportCandidate {
                row_index: idx,
                date: row.date,
                description: row.description,
                amount: row.amount,
                memo: row.memo,
                fitid: row.fitid,
                match_status: "exact_fitid".into(),
                matched_tx_id: Some(etx_id.clone()),
                matched_date: Some(etx_date.clone()),
                matched_description: Some(etx_desc.clone()),
                matched_amount: Some(*etx_amt),
                matched_reconcile_state: Some(etx_rec.clone()),
                default_action: "skip".into(),
                suggested_account_id: None,
                suggested_account_name: None,
                suggested_payee: None,
                matched_rule_pattern: None,
                has_split_template: false,
                matched_target_account_id: row_child_id,
                matched_target_account_name: row_child_name,
                ticker: row.ticker,
                shares: row.shares,
                unit_price: row.unit_price,
            });
            continue;
        }

        let exact_global = row.fitid.as_ref().and_then(|fid| all_fitids.get(fid));
        if let Some((etx_id, etx_date, etx_desc)) = exact_global {
            duplicate_count += 1;
            if let Some(ref fid) = row.fitid { seen_file_fitids.insert(fid.clone()); }
            candidates.push(crate::models::StatementImportCandidate {
                row_index: idx,
                date: row.date,
                description: row.description,
                amount: row.amount,
                memo: row.memo,
                fitid: row.fitid,
                match_status: "exact_fitid".into(),
                matched_tx_id: Some(etx_id.clone()),
                matched_date: Some(etx_date.clone()),
                matched_description: Some(etx_desc.clone()),
                matched_amount: Some(row.amount),
                matched_reconcile_state: Some("C".into()),
                default_action: "skip".into(),
                suggested_account_id: None,
                suggested_account_name: None,
                suggested_payee: None,
                matched_rule_pattern: None,
                has_split_template: false,
                matched_target_account_id: child_id,
                matched_target_account_name: child_name,
                ticker: row.ticker,
                shares: row.shares,
                unit_price: row.unit_price,
            });
            continue;
        }

        if let Some(ref fid) = row.fitid {
            if !seen_file_fitids.insert(fid.clone()) {
                duplicate_count += 1;
                candidates.push(crate::models::StatementImportCandidate {
                    row_index: idx,
                    date: row.date,
                    description: row.description,
                    amount: row.amount,
                    memo: row.memo,
                    fitid: row.fitid,
                    match_status: "exact_fitid".into(),
                    matched_tx_id: None,
                    matched_date: None,
                    matched_description: None,
                    matched_amount: Some(row.amount),
                    matched_reconcile_state: None,
                    default_action: "skip".into(),
                    suggested_account_id: None,
                    suggested_account_name: None,
                    suggested_payee: None,
                    matched_rule_pattern: None,
                    has_split_template: false,
                    matched_target_account_id: child_id,
                    matched_target_account_name: child_name,
                    ticker: row.ticker,
                    shares: row.shares,
                    unit_price: row.unit_price,
                });
                continue;
            }
        }

        // 2. Potential match: same amount on target account (or child sub-account) within +/- 4 days
        let mut best: Option<(i64, bool, &(String, String, String, Option<String>, Decimal, String, String))> = None;
        let row_desc_lc = row.description.to_ascii_lowercase();
        for etx in &existing {
            if claimed_ids.contains(&etx.0) || etx.4 != row.amount {
                continue;
            }
            let Some(days) = date_diff_days(&row.date, &etx.1) else {
                continue;
            };
            if days <= 4 {
                let etx_desc_lc = etx.2.to_ascii_lowercase();
                let desc_hit = !row_desc_lc.is_empty()
                    && (etx_desc_lc.contains(&row_desc_lc) || row_desc_lc.contains(&etx_desc_lc));
                let better = match best {
                    None => true,
                    Some((bd, bh, _)) => days < bd || (days == bd && desc_hit && !bh),
                };
                if better {
                    best = Some((days, desc_hit, etx));
                }
            }
        }

        let matched_rule = rules
            .iter()
            .find(|r| Database::smart_rule_matches(r, &row.description, Some(row.amount)));
        let suggested_account_id = matched_rule.map(|r| r.target_account_id.clone());
        let suggested_account_name = matched_rule.map(|r| r.target_account_name.clone());
        let suggested_payee = matched_rule
            .map(|r| r.normalized_payee.trim())
            .filter(|s| !s.is_empty())
            .map(String::from);
        let matched_rule_pattern = matched_rule.map(|r| r.pattern.clone());
        let has_split_template = matched_rule.map(|r| !r.split_template.is_empty()).unwrap_or(false);

        if let Some((_, _, etx)) = best {
            matched_count += 1;
            claimed_ids.insert(etx.0.clone());
            let row_child_id = if etx.6 != target_account_id {
                Some(etx.6.clone())
            } else {
                child_id
            };
            let row_child_name = row_child_id
                .as_ref()
                .and_then(|id| acct_name_map.get(id).cloned())
                .or(child_name);
            candidates.push(crate::models::StatementImportCandidate {
                row_index: idx,
                date: row.date,
                description: row.description,
                amount: row.amount,
                memo: row.memo,
                fitid: row.fitid,
                match_status: "potential_match".into(),
                matched_tx_id: Some(etx.0.clone()),
                matched_date: Some(etx.1.clone()),
                matched_description: Some(etx.2.clone()),
                matched_amount: Some(etx.4),
                matched_reconcile_state: Some(etx.5.clone()),
                default_action: "match".into(),
                suggested_account_id,
                suggested_account_name,
                suggested_payee,
                matched_rule_pattern,
                has_split_template,
                matched_target_account_id: row_child_id,
                matched_target_account_name: row_child_name,
                ticker: row.ticker,
                shares: row.shares,
                unit_price: row.unit_price,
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
                suggested_account_id,
                suggested_account_name,
                suggested_payee,
                matched_rule_pattern,
                has_split_template,
                matched_target_account_id: child_id,
                matched_target_account_name: child_name,
                ticker: row.ticker,
                shares: row.shares,
                unit_price: row.unit_price,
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
        detected_account: inspect_statement_metadata(path).ok(),
        file_name,
        format,
        total_rows,
        filtered_out_count,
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
    db.commit_statement_decisions_batch(target_account_id, offset_account_id, decisions)
}

/// Parse Fidelity/Schwab 1099-B or unrealized/realized cost-basis lot CSV into `tax_lots` and `lot_disposals`.
/// Returns `(open_lots_imported, disposals_imported)`.
pub fn import_brokerage_1099b_lots_csv(
    db: &Database,
    account_id: &str,
    csv_text: &str,
) -> Result<(usize, usize)> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(csv_text.as_bytes());
    let headers = rdr
        .headers()?
        .iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect::<Vec<_>>();

    let find_col = |names: &[&str]| -> Option<usize> {
        headers.iter().position(|h| names.iter().any(|n| h.contains(n)))
    };

    let parse_dec = |s: &str| -> Option<Decimal> {
        s.replace(['$', ',', ' '], "").parse::<Decimal>().ok()
    };

    let sym_idx = find_col(&["symbol", "ticker"]).unwrap_or(0);
    let acq_idx = find_col(&["acquired", "purchase date"]);
    let sold_idx = find_col(&["sold", "disposal", "close date"]);
    let qty_idx = find_col(&["quantity", "shares", "qty"]);
    let basis_idx = find_col(&["cost basis", "cost_basis", "basis"]);
    let proc_idx = find_col(&["proceeds", "sale amount"]);

    let mut lots_count = 0usize;
    let mut disp_count = 0usize;

    for rec in rdr.records() {
        let rec = match rec {
            Ok(r) => r,
            Err(_) => continue,
        };
        let ticker = rec.get(sym_idx).unwrap_or("").trim().to_ascii_uppercase();
        if ticker.is_empty() {
            continue;
        }
        let acquired_date = acq_idx
            .and_then(|i| rec.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "2025-01-01".to_string());
        let sold_date = sold_idx
            .and_then(|i| rec.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let shares = qty_idx
            .and_then(|i| rec.get(i))
            .and_then(parse_dec)
            .unwrap_or(Decimal::ONE)
            .abs();
        let cost_basis = basis_idx
            .and_then(|i| rec.get(i))
            .and_then(parse_dec)
            .unwrap_or(Decimal::ZERO)
            .abs();
        let proceeds = proc_idx
            .and_then(|i| rec.get(i))
            .and_then(parse_dec)
            .unwrap_or(Decimal::ZERO);

        let basis_ps = if shares > Decimal::ZERO {
            (cost_basis / shares).round_dp(4)
        } else {
            Decimal::ZERO
        };

        db.add_tax_lot(account_id, &ticker, &acquired_date, shares, basis_ps)?;

        if sold_date.is_empty() {
            lots_count += 1;
        } else {
            let sale_ps = if shares > Decimal::ZERO {
                (proceeds / shares).round_dp(4)
            } else {
                Decimal::ZERO
            };
            let _ = db.dispose_tax_lots(account_id, &ticker, &sold_date, sale_ps, shares, "FIFO", None);
            disp_count += 1;
        }
    }
    Ok((lots_count, disp_count))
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
                offset_account_id: None,
                create_account_name: None,
                create_account_type: None,
                normalized_payee: None,
                target_account_id: None,
                ticker: c.ticker.clone(),
                shares: c.shares,
                unit_price: c.unit_price,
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

    #[test]
    fn test_ofx_401k_buyother_reinvest_transfer_and_seclist() {
        let tmp = std::env::temp_dir().join(format!("mw_ofx_401k_{}.qfx", Uuid::new_v4()));
        let ofx = concat!(
            "OFXHEADER:100\nCHARSET:1252\n\n",
            "<OFX><SIGNONMSGSRSV1><SONRS><FI><ORG>Principal</ORG></FI></SONRS></SIGNONMSGSRSV1>",
            "<INVSTMTMSGSRSV1><INVSTMTTRNRS><INVSTMTRS><INVACCTFROM><ACCTID>401K-98765</ACCTID></INVACCTFROM>",
            "<INVTRANLIST>",
            "<BUYOTHER><INVBUY><INVTRAN><FITID>P-1<DTTRADE>20261115</INVTRAN><SECID><UNIQUEID>74255L100</SECID><UNITS>10.5000<UNITPRICE>50.00<TOTAL>-525.00</INVBUY></BUYOTHER>",
            "<REINVEST><INVTRAN><FITID>P-2<DTTRADE>20261201<MEMO>Dividend Reinvest</INVTRAN><SECID><UNIQUEID>74255L100</SECID><TOTAL>42.15<UNITS>0.843</REINVEST>",
            "<TRANSFER><INVTRAN><FITID>P-3<DTTRADE>20261205<MEMO>Employer Match</INVTRAN><SECID><UNIQUEID>74255L100</SECID><UNITS>5.0<UNITPRICE>51.00</TRANSFER>",
            "<INVEXPENSE><INVTRAN><FITID>P-4<DTTRADE>20261210<MEMO>Plan Admin Fee</INVTRAN><TOTAL>12.50</INVEXPENSE>",
            "</INVTRANLIST>",
            "<INVPOSLIST><POSOTHER><INVPOS><SECID><UNIQUEID>74255L100</SECID><MKTVAL>12,345.67</INVPOS></POSOTHER></INVPOSLIST>",
            "<DTASOF>20261215</DTASOF>",
            "</INVSTMTRS></INVSTMTTRNRS></INVSTMTMSGSRSV1>",
            "<SECLISTMSGSRSV1><SECLIST><OTHERINFO><SECINFO><SECID><UNIQUEID>74255L100</SECID><SECNAME>Principal LargeCap S&amp;P 500 Index<TICKER>PLFIX</SECINFO></OTHERINFO></SECLIST></SECLISTMSGSRSV1>",
            "</OFX>"
        );
        std::fs::write(&tmp, ofx).unwrap();
        let rows = parse_ofx_rows(&tmp).unwrap();
        let meta = inspect_statement_metadata(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(meta.org, "Principal");
        assert_eq!(meta.asset_category, "Investments");
        assert_eq!(meta.ledger_balance, Some(Decimal::from_str("12345.67").unwrap()));
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("P-1") && r.amount == Decimal::from_str("-525.00").unwrap() && r.description.contains("PLFIX")));
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("P-2") && r.amount == Decimal::from_str("42.15").unwrap()));
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("P-3") && r.amount == Decimal::from_str("255.00").unwrap()));
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("P-4") && r.amount == Decimal::from_str("-12.50").unwrap()));
    }

    #[test]
    fn test_ofx_investment_tags_case_insensitive() {
        let tmp = std::env::temp_dir().join(format!("mw_ofx_inv_{}.ofx", Uuid::new_v4()));
        let ofx_data = concat!(
            "<ofx><invstmtmsgsrsv1><invstmttrnrs><invstmtrs><invtranlist>",
            "<stmttrn><dtposted>20260401<trnamt>-15.00<fitid>FIT-BANK-1<name>Margin Fee</stmttrn>",
            "<buystock><invtran><fitid>INV-BUY-1</fitid><dttrade>20260402</dttrade><memo>Buy 10 VTI</memo></invtran><secid><uniqueid>VTI</uniqueid></secid><units>10</units><unitprice>250</unitprice><total>2500.00</total></buystock>",
            "<sellmf><invtran><fitid>INV-SELL-1</fitid><dttrade>20260403</dttrade><memo>Sell VFIAX</memo></invtran><units>2</units><unitprice>450</unitprice></sellmf>",
            "<income><invtran><fitid>INV-DIV-1</fitid><dttrade>20260404</dttrade><memo>Dividend</memo></invtran><total>42.50</total></income>",
            "</invtranlist></invstmtrs></invstmttrnrs></invstmtmsgsrsv1></ofx>"
        );
        std::fs::write(&tmp, ofx_data).unwrap();
        let rows = parse_ofx_rows(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(rows.len(), 4);
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("FIT-BANK-1") && r.amount == Decimal::from_str("-15.00").unwrap()));
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("INV-BUY-1") && r.amount == Decimal::from_str("-2500.00").unwrap()));
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("INV-SELL-1") && r.amount == Decimal::from_str("900.00").unwrap()));
        assert!(rows.iter().any(|r| r.fitid.as_deref() == Some("INV-DIV-1") && r.amount == Decimal::from_str("42.50").unwrap()));
    }

    #[test]
    fn test_export_beancount_and_audit_csv() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_account(&crate::models::Account {
            id: "chk".into(), parent_id: None, name: "Checking".into(),
            account_type: crate::models::AccountType::Asset, tax_bucket: crate::models::TaxBucket::Taxable,
            currency: "USD".into(), owner: "Primary".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&crate::models::Account {
            id: "exp".into(), parent_id: None, name: "Dining Out".into(),
            account_type: crate::models::AccountType::Expense, tax_bucket: crate::models::TaxBucket::Exempt,
            currency: "USD".into(), owner: "Primary".into(), is_liquid: false,
            asset_category: "Other".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        let tx_id = Uuid::new_v4().to_string();
        db.insert_transaction(&Transaction {
            id: tx_id.clone(),
            date: "2026-05-01".into(),
            description: "Bistro Lunch".into(),
            fitid: None,
            splits: vec![
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx_id.clone(), account_id: "chk".into(), account_name: String::new(), amount: Decimal::from(-45), memo: String::new(), reconcile_state: "N".into() },
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx_id.clone(), account_id: "exp".into(), account_name: String::new(), amount: Decimal::from(45), memo: String::new(), reconcile_state: "N".into() },
            ],
        }).unwrap();

        let bc_path = std::env::temp_dir().join(format!("mw_test_{}.beancount", Uuid::new_v4()));
        let count = export_beancount(&db, &bc_path).unwrap();
        let bc_text = std::fs::read_to_string(&bc_path).unwrap();
        let _ = std::fs::remove_file(&bc_path);
        assert_eq!(count, 1);
        assert!(bc_text.contains("open Assets:Checking USD"));
        assert!(bc_text.contains("open Expenses:Dining-Out USD"));
        assert!(bc_text.contains("2026-05-01 * \"Bistro Lunch\""));

        let csv_path = std::env::temp_dir().join(format!("mw_audit_{}.csv", Uuid::new_v4()));
        let audit_n = export_ledger_audit_csv(&db, &csv_path).unwrap();
        let csv_text = std::fs::read_to_string(&csv_path).unwrap();
        let _ = std::fs::remove_file(&csv_path);
        assert!(audit_n >= 1);
        assert!(csv_text.contains("Timestamp,Action,EntityType,EntityId,Summary,DetailsJson"));
    }

    #[test]
    fn test_statement_import_matches_child_subaccounts_under_parent() {
        let db = Database::open_in_memory().unwrap();
        let parent = "test_p401k_parent".to_string();
        let child_v500 = "test_p401k_v500".to_string();
        let child_midcap = "test_p401k_midcap".to_string();
        let offset = "test_p401k_offset".to_string();
        db.upsert_account(&crate::models::Account {
            id: parent.clone(),
            name: "Principal 401(k)".into(),
            account_type: crate::models::AccountType::Asset,
            parent_id: None,
            currency: "USD".into(),
            tax_bucket: crate::models::TaxBucket::Traditional,
            owner: "Primary".into(),
            is_liquid: false,
            asset_category: "Retirement".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        })
        .unwrap();
        db.upsert_account(&crate::models::Account {
            id: child_v500.clone(),
            name: "Vanguard 500 Index".into(),
            account_type: crate::models::AccountType::Asset,
            parent_id: Some(parent.clone()),
            currency: "USD".into(),
            tax_bucket: crate::models::TaxBucket::Traditional,
            owner: "Primary".into(),
            is_liquid: false,
            asset_category: "Retirement".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        })
        .unwrap();
        db.upsert_account(&crate::models::Account {
            id: child_midcap.clone(),
            name: "Principal MidCap".into(),
            account_type: crate::models::AccountType::Asset,
            parent_id: Some(parent.clone()),
            currency: "USD".into(),
            tax_bucket: crate::models::TaxBucket::Traditional,
            owner: "Primary".into(),
            is_liquid: false,
            asset_category: "Retirement".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        })
        .unwrap();
        db.upsert_account(&crate::models::Account {
            id: offset.clone(),
            name: "401(k) Contributions".into(),
            account_type: crate::models::AccountType::Income,
            parent_id: None,
            currency: "USD".into(),
            tax_bucket: crate::models::TaxBucket::Taxable,
            owner: "Primary".into(),
            is_liquid: true,
            asset_category: "Income".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        })
        .unwrap();

        let qfx = r#"OFXHEADER:100
DATA:OFXSGML
VERSION:102
CHARSET:1252

<OFX>
<INVSTMTMSGSRSV1><INVSTMTTRNRS><INVSTMTRS>
<INVACCTFROM><BROKERID>principal.com<ACCTID>401K-9999</INVACCTFROM>
<INVTRANLIST>
<BUYOTHER><INVBUY><INVTRAN><FITID>P401K-CHILD-1<DTTRADE>20261201120000<MEMO></INVTRAN><SECID><UNIQUEID>922908710<UNIQUEIDTYPE>CUSIP</SECID><UNITS>10.0000<UNITPRICE>50.00<TOTAL>-500.00</INVBUY></BUYOTHER>
<REINVEST><INVTRAN><FITID>P401K-CHILD-2<DTTRADE>20261205120000<MEMO></INVTRAN><SECID><UNIQUEID>74253Q747<UNIQUEIDTYPE>CUSIP</SECID><UNITS>1.2500<UNITPRICE>34.00<TOTAL>-42.50</REINVEST>
<INVEXPENSE><INVTRAN><FITID>P401K-CHILD-3<DTTRADE>20261210120000<MEMO>Quarterly Plan Admin Fee</INVTRAN><TOTAL>-10.00</INVEXPENSE>
</INVTRANLIST>
</INVSTMTRS></INVSTMTTRNRS></INVSTMTMSGSRSV1>
<SECLISTMSGSRSV1><SECLIST>
<MFINFO><SECINFO><SECID><UNIQUEID>922908710<UNIQUEIDTYPE>CUSIP</SECID><SECNAME>Vanguard 500 Index Institutional<TICKER>VFIAX</SECINFO></MFINFO>
<MFINFO><SECINFO><SECID><UNIQUEID>74253Q747<UNIQUEIDTYPE>CUSIP</SECID><SECNAME>Principal MidCap R6<TICKER>PMAQX</SECINFO></MFINFO>
</SECLIST></SECLISTMSGSRSV1>
</OFX>"#;
        let tmp = std::env::temp_dir().join("mimirwell_test_child_subaccount_match.qfx");
        std::fs::write(&tmp, qfx).unwrap();

        let preview = preview_statement_import(&db, &tmp, &parent, None).unwrap();
        assert_eq!(preview.total_rows, 3);
        assert_eq!(preview.candidates[0].matched_target_account_id.as_deref(), Some(child_v500.as_str()));
        assert_eq!(preview.candidates[0].amount, Decimal::from_str("500.00").unwrap());
        assert_eq!(preview.candidates[1].matched_target_account_id.as_deref(), Some(child_midcap.as_str()));
        assert_eq!(preview.candidates[1].amount, Decimal::from_str("42.50").unwrap());
        assert_eq!(preview.candidates[2].matched_target_account_id, None);
        assert_eq!(preview.candidates[2].amount, Decimal::from_str("-10.00").unwrap());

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
                offset_account_id: None,
                create_account_name: None,
                create_account_type: None,
                normalized_payee: None,
                target_account_id: c.matched_target_account_id.clone(),
                ticker: c.ticker.clone(),
                shares: c.shares,
                unit_price: c.unit_price,
            })
            .collect();
        let res = commit_statement_import(&db, &parent, &offset, &decisions).unwrap();
        assert_eq!(res.imported, 3);
        assert_eq!(res.failed, 0);

        let v500_rows = db.get_account_register(Some(&child_v500), false, None).unwrap();
        assert_eq!(v500_rows.len(), 1);
        let midcap_rows = db.get_account_register(Some(&child_midcap), false, None).unwrap();
        assert_eq!(midcap_rows.len(), 1);

        // Verify holdings & share counts updated for both matched child sub-accounts
        let holdings = db.list_holdings().unwrap();
        let h_v500 = holdings.iter().find(|h| h.account_id == child_v500 && h.ticker == "VFIAX").unwrap();
        assert_eq!(h_v500.shares, Decimal::from_str("10.0000").unwrap());
        let h_midcap = holdings.iter().find(|h| h.account_id == child_midcap && h.ticker == "PMAQX").unwrap();
        assert_eq!(h_midcap.shares, Decimal::from_str("1.2500").unwrap());

        // Verify QFX unit prices were pulled into the Ticker DB and manual locks are respected
        let tickers = db.list_tickers().unwrap();
        let t_vfiax = tickers.iter().find(|t| t.symbol == "VFIAX").unwrap();
        assert_eq!(t_vfiax.last_price, Decimal::from_str("50.00").unwrap());
        assert_eq!(t_vfiax.price_source, "qfx_import");
        db.set_ticker_manual_price("VFIAX", Decimal::from_str("99.99").unwrap(), true).unwrap();
        db.apply_imported_holding_delta(
            &child_v500,
            "VFIAX",
            "2026-12-12",
            Decimal::from_str("0.5000").unwrap(),
            Decimal::from_str("25.00").unwrap(),
            Some(Decimal::from_str("50.00").unwrap()),
        )
        .unwrap();
        let t_vfiax_locked = db.list_tickers().unwrap().into_iter().find(|t| t.symbol == "VFIAX").unwrap();
        assert!(t_vfiax_locked.manual_override);
        assert_eq!(t_vfiax_locked.last_price, Decimal::from_str("99.99").unwrap());

        // Verify Sync Ledger to Holdings backfills already-imported QFX share rows idempotently
        let pre_tx_id = "pre_patch_reinvest_tx".to_string();
        db.insert_transaction(&crate::models::Transaction {
            id: pre_tx_id.clone(),
            date: "2026-12-11".into(),
            description: "REINVEST 2.5000 sh — VFIAX — Vanguard 500 Index".into(),
            fitid: Some("P401K-PRE-SYNC-1".into()),
            splits: vec![
                crate::models::Split {
                    id: uuid::Uuid::new_v4().to_string(),
                    transaction_id: pre_tx_id.clone(),
                    account_id: child_v500.clone(),
                    account_name: String::new(),
                    amount: Decimal::from_str("125.00").unwrap(),
                    memo: "OFX REINVEST".into(),
                    reconcile_state: "C".into(),
                },
                crate::models::Split {
                    id: uuid::Uuid::new_v4().to_string(),
                    transaction_id: pre_tx_id,
                    account_id: offset.clone(),
                    account_name: String::new(),
                    amount: Decimal::from_str("-125.00").unwrap(),
                    memo: "OFX REINVEST".into(),
                    reconcile_state: "N".into(),
                },
            ],
        })
        .unwrap();
        let synced1 = db.sync_investment_portfolios().unwrap();
        assert!(synced1 >= 1);
        let synced2 = db.sync_investment_portfolios().unwrap();
        assert_eq!(synced2, 0);
        let holdings_after = db.list_holdings().unwrap();
        let h_v500_after = holdings_after.iter().find(|h| h.account_id == child_v500 && h.ticker == "VFIAX").unwrap();
        assert_eq!(h_v500_after.shares, Decimal::from_str("13.0000").unwrap());

        // Re-previewing should detect all 3 as exact_fitid duplicates across parent + child accounts
        let preview2 = preview_statement_import(&db, &tmp, &parent, None).unwrap();
        assert_eq!(preview2.duplicate_count, 3);
        assert_eq!(preview2.new_count, 0);
        let _ = std::fs::remove_file(&tmp);
    }
}
