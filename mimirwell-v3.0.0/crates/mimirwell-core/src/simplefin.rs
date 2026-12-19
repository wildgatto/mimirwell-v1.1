use crate::db::Database;
use crate::error::{LedgerError, Result};
use crate::models::{Account, AccountType, ImportSummary, Split, TaxBucket, Transaction};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::DateTime;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::time::Duration;
use uuid::Uuid;

fn scrub_url_credentials(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len());
    let mut rest = msg;
    while let Some(idx) = rest.find("://") {
        let prefix_end = idx + 3;
        out.push_str(&rest[..prefix_end]);
        let after = &rest[prefix_end..];
        let stop = after
            .find(|c: char| {
                c.is_whitespace() || matches!(c, '/' | '"' | '\'' | '?' | '#' | ')' | ']' | '>' | ',')
            })
            .unwrap_or(after.len());
        let authority = &after[..stop];
        if let Some(at) = authority.find('@') {
            out.push_str("[REDACTED]@");
            out.push_str(&authority[at + 1..]);
        } else {
            out.push_str(authority);
        }
        rest = &after[stop..];
    }
    out.push_str(rest);
    out
}

fn validate_simplefin_host(authority: &str) -> Result<()> {
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(rest) = host_port.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    }
    .trim()
    .to_ascii_lowercase();
    if host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
    {
        return Err(LedgerError::SimpleFin(
            "Refusing local/loopback SimpleFIN host.".into(),
        ));
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        let disallowed = match ip {
            std::net::IpAddr::V4(v4) => {
                v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified()
            }
            std::net::IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        };
        if disallowed {
            return Err(LedgerError::SimpleFin(
                "Refusing private, loopback, or link-local SimpleFIN IP address.".into(),
            ));
        }
    }
    Ok(())
}

fn split_basic_auth_https_url(access_url: &str) -> Result<(String, Option<String>)> {
    let trimmed = access_url.trim().trim_end_matches('/');
    if !trimmed.starts_with("https://") {
        return Err(LedgerError::SimpleFin(
            "Refusing non-HTTPS SimpleFIN access URL.".into(),
        ));
    }
    let after = &trimmed[8..];
    let slash_idx = after.find('/').unwrap_or(after.len());
    let authority = &after[..slash_idx];
    let path_tail = &after[slash_idx..];
    validate_simplefin_host(authority)?;
    if let Some(at) = authority.find('@') {
        let creds = &authority[..at];
        let host = &authority[at + 1..];
        let auth_hdr = format!("Basic {}", STANDARD.encode(creds.as_bytes()));
        Ok((format!("https://{host}{path_tail}"), Some(auth_hdr)))
    } else {
        Ok((trimmed.to_string(), None))
    }
}

/// Exchanges a one-time base64 SimpleFIN Setup Token (from bridge.simplefin.org)
/// for a persistent read-only Access URL. Never logs the credential.
pub fn claim_setup_token(setup_token: &str) -> Result<String> {
    let decoded = STANDARD
        .decode(setup_token.trim())
        .map_err(|e| LedgerError::SimpleFin(format!("Invalid base64 setup token: {e}")))?;
    let claim_url = String::from_utf8(decoded)
        .map_err(|e| LedgerError::SimpleFin(format!("Invalid UTF-8 claim URL: {e}")))?;
    if !claim_url.starts_with("https://") {
        return Err(LedgerError::SimpleFin(
            "Refusing non-HTTPS SimpleFIN claim URL.".into(),
        ));
    }
    let claim_after = &claim_url[8..];
    let claim_auth = &claim_after[..claim_after.find('/').unwrap_or(claim_after.len())];
    validate_simplefin_host(claim_auth)?;
    let resp = ureq::post(&claim_url)
        .timeout(Duration::from_secs(20))
        .set("Content-Length", "0")
        .call()
        .map_err(|e| LedgerError::SimpleFin(scrub_url_credentials(&format!("Claim request failed: {e}"))))?;
    let access_url = resp
        .into_string()
        .map_err(|e| LedgerError::SimpleFin(format!("Failed reading access URL: {e}")))?
        .trim()
        .to_string();
    if !access_url.starts_with("https://") {
        return Err(LedgerError::SimpleFin(
            "Bridge returned an unexpected non-HTTPS access URL.".into(),
        ));
    }
    Ok(access_url)
}

/// Fetches the raw SimpleFIN accounts payload without touching the database lock.
pub fn fetch_simplefin_payload(access_url: &str, days_back: i64) -> Result<serde_json::Value> {
    let now = chrono::Utc::now().timestamp();
    let start_date = now - (days_back.clamp(1, 90) * 86_400);
    let (clean_base, auth_hdr) = split_basic_auth_https_url(access_url)?;
    let endpoint = format!("{clean_base}/accounts?start-date={start_date}");

    let mut req = ureq::get(&endpoint).timeout(Duration::from_secs(25));
    if let Some(hdr) = auth_hdr {
        req = req.set("Authorization", &hdr);
    }
    let resp = req
        .call()
        .map_err(|e| LedgerError::SimpleFin(scrub_url_credentials(&format!("SimpleFIN sync failed: {e}"))))?;
    let body: serde_json::Value = resp
        .into_json()
        .map_err(|e| LedgerError::SimpleFin(format!("Invalid SimpleFIN JSON: {e}")))?;
    Ok(body)
}

/// Applies a fetched SimpleFIN JSON payload into SQLite cleanly.
pub fn apply_simplefin_payload(db: &Database, body: &serde_json::Value) -> Result<ImportSummary> {
    let now = chrono::Utc::now().timestamp();
    let offset_id = "simplefin_uncat".to_string();
    db.upsert_account(&Account {
        id: offset_id.clone(),
        parent_id: None,
        name: "Uncategorized Sync".into(),
        account_type: AccountType::Expense,
        tax_bucket: TaxBucket::Exempt,
        currency: "USD".into(),
        owner: "Joint".into(),
        is_liquid: true,
        asset_category: "Other".into(),
        linked_asset_id: None,
        hidden: false,
        closed: false,
        beneficiary: String::new(),
    })?;

    let rules = db.list_smart_rules()?;
    let existing_maps: std::collections::HashMap<String, String> = db
        .list_simplefin_mappings()?
        .into_iter()
        .filter_map(|m| m.local_account_id.map(|lid| (m.external_id, lid)))
        .collect();
    let mut accts_imported = 0usize;
    let mut txs_imported = 0usize;
    let mut txs_failed = 0usize;
    let mut err_notes: Vec<String> = Vec::new();
    if let Some(errs) = body["errors"].as_array() {
        for err in errs.iter().take(3) {
            if let Some(s) = err.as_str() {
                if !s.trim().is_empty() {
                    err_notes.push(scrub_url_credentials(s.trim()));
                }
            }
        }
    }

    if let Some(arr) = body["accounts"].as_array() {
        for a in arr {
            let sid = a["id"].as_str().unwrap_or("").to_string();
            if sid.is_empty() {
                continue;
            }
            let name = a["name"].as_str().unwrap_or("Linked Account").to_string();
            let org_name = a["org"]["name"].as_str().unwrap_or("").to_string();
            let mapped_local = existing_maps.get(&sid).cloned();
            let _ = db.upsert_simplefin_mapping(&sid, &name, &org_name, mapped_local.as_deref());
            let acct_id = mapped_local.clone().unwrap_or_else(|| format!("sf_{sid}"));
            let currency = a["currency"].as_str().unwrap_or("USD").to_string();
            let bal = Decimal::from_str(a["balance"].as_str().unwrap_or("0")).unwrap_or(Decimal::ZERO);
            let acct_type = if bal < Decimal::ZERO {
                AccountType::Liability
            } else {
                AccountType::Asset
            };

            if mapped_local.is_none() {
                db.upsert_account(&Account {
                    id: acct_id.clone(),
                    parent_id: None,
                    name,
                    account_type: acct_type,
                    tax_bucket: TaxBucket::Taxable,
                    currency,
                    owner: "Joint".into(),
                    is_liquid: true,
                    asset_category: if acct_type == AccountType::Liability { "Debt".into() } else { "Cash".into() },
                    linked_asset_id: None,
                    hidden: false,
                    closed: false,
                    beneficiary: String::new(),
                })?;
            }
            accts_imported += 1;

            if let Some(txs) = a["transactions"].as_array() {
                for t in txs {
                    let is_pending = t["pending"].as_bool().unwrap_or(false);
                    if is_pending {
                        continue;
                    }
                    let tid = t["id"].as_str().unwrap_or("");
                    let raw_desc = t["description"].as_str().unwrap_or("Bank Transaction").to_string();
                    let amt = Decimal::from_str(t["amount"].as_str().unwrap_or("0")).unwrap_or(Decimal::ZERO);
                    if amt.is_zero() {
                        continue;
                    }
                    let posted = t["posted"].as_i64().unwrap_or(now);
                    let date = DateTime::from_timestamp(posted, 0)
                        .map(|d| d.format("%Y-%m-%d").to_string())
                        .unwrap_or_else(|| chrono::Utc::now().format("%Y-%m-%d").to_string());

                    let lower_desc = raw_desc.to_lowercase();
                    let matched_rule = rules.iter().find(|r| lower_desc.contains(&r.pattern.to_lowercase()));
                    let target_offset = matched_rule
                        .map(|r| r.target_account_id.clone())
                        .unwrap_or_else(|| offset_id.clone());
                    let final_desc = matched_rule
                        .filter(|r| !r.normalized_payee.trim().is_empty())
                        .map(|r| r.normalized_payee.clone())
                        .unwrap_or(raw_desc);

                    let tx_uuid = Uuid::new_v4().to_string();
                    let fitid = if tid.is_empty() { None } else { Some(format!("sf:{sid}:{tid}")) };
                    let memo = t["memo"].as_str().unwrap_or("SimpleFIN Sync").to_string();
                    let tx = Transaction {
                        id: tx_uuid.clone(),
                        date: date.clone(),
                        description: final_desc.clone(),
                        fitid,
                        splits: vec![
                            Split {
                                id: Uuid::new_v4().to_string(),
                                transaction_id: tx_uuid.clone(),
                                account_id: acct_id.clone(),
                                account_name: String::new(),
                                amount: amt,
                                memo,
                                reconcile_state: "C".into(),
                            },
                            Split {
                                id: Uuid::new_v4().to_string(),
                                transaction_id: tx_uuid,
                                account_id: target_offset,
                                account_name: String::new(),
                                amount: -amt,
                                memo: "SimpleFIN Offset".into(),
                                reconcile_state: "N".into(),
                            },
                        ],
                    };
                    match db.insert_transaction_with_review(&tx, matched_rule.is_none()) {
                        Ok(_) => {
                            txs_imported += 1;
                            let _ = db.match_and_advance_recurring_bill(&date, &final_desc, amt);
                        }
                        Err(e) => {
                            let msg = e.to_string();
                            if !msg.contains("Duplicate") && !msg.contains("UNIQUE constraint") {
                                txs_failed += 1;
                                if err_notes.len() < 3 {
                                    err_notes.push(format!("{final_desc}: {msg}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let fail_note = if txs_failed > 0 {
        format!(" ({txs_failed} failed)")
    } else {
        String::new()
    };
    let note = if err_notes.is_empty() {
        String::new()
    } else {
        format!(" Warnings: {}", err_notes.join("; "))
    };
    Ok(ImportSummary {
        accounts_imported: accts_imported,
        accounts_skipped: 0,
        transactions_imported: txs_imported,
        message: format!("SimpleFIN synced {accts_imported} account(s) and {txs_imported} new transaction(s){fail_note}.{note}"),
    })
}

/// Syncs accounts and deduplicated transactions from a SimpleFIN Access URL into local SQLite.
pub fn sync_simplefin(db: &Database, access_url: &str, days_back: i64) -> Result<ImportSummary> {
    let body = fetch_simplefin_payload(access_url, days_back)?;
    apply_simplefin_payload(db, &body)
}

#[cfg(test)]
mod simplefin_v160_tests {
    use super::*;

    #[test]
    fn splits_basic_auth_from_https_url_and_scrubs_errors() {
        let (clean, auth) = split_basic_auth_https_url("https://alice:s3cr3t@bridge.simplefin.org/api").unwrap();
        assert_eq!(clean, "https://bridge.simplefin.org/api");
        assert!(auth.unwrap().starts_with("Basic "));
        assert!(split_basic_auth_https_url("http://alice:pw@insecure.local").is_err());

        let scrubbed = scrub_url_credentials("Failed GET https://u1:topsecret@bridge.org/accounts?k=1, err");
        assert!(!scrubbed.contains("topsecret"));
        assert!(scrubbed.contains("https://[REDACTED]@bridge.org"));
    }
}
