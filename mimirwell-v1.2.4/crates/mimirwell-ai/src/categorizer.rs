use crate::provider::AiClient;
use mimirwell_core::models::{
    AiAccountOption, AiCategoryInput, AiCategorySuggestion, AiConfig,
};
use serde_json::Value;

fn extract_json_array(raw: &str) -> Option<Vec<Value>> {
    let trimmed = raw.trim();
    if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(trimmed) {
        return Some(arr);
    }
    let start = trimmed.find('[')?;
    let end = trimmed.rfind(']')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<Value>(&trimmed[start..=end])
        .ok()
        .and_then(|v| v.as_array().cloned())
}

fn heuristic_category(item: &AiCategoryInput, accounts: &[AiAccountOption], allow_auto_create: bool) -> AiCategorySuggestion {
    let hay = format!("{} {}", item.description, item.memo).to_lowercase();
    let amt: f64 = item.amount.parse().unwrap_or(0.0);
    let is_income = amt > 0.0
        && (hay.contains("payroll")
            || hay.contains("direct dep")
            || hay.contains("dividend")
            || hay.contains("interest")
            || hay.contains("salary")
            || hay.contains("refund"));

    let keyword_groups: &[(&[&str], &str, &str)] = &[
        (&["publix", "kroger", "aldi", "trader joe", "whole foods", "grocery", "market", "walmart supercenter"], "Groceries", "Expense"),
        (&["shell", "chevron", "exxon", "bp ", "wawa", "racetrac", "fuel", "gas station"], "Auto & Fuel", "Expense"),
        (&["starbucks", "dunkin", "chipotle", "mcdonald", "wendy", "taco bell", "pizza", "restaurant", "cafe", "pub", "grill", "tavern"], "Dining & Restaurants", "Expense"),
        (&["amazon", "amzn", "target", "costco", "best buy"], "Shopping", "Expense"),
        (&["home depot", "lowe's", "lowes", "ace hardware"], "Home Improvement", "Expense"),
        (&["netflix", "hulu", "disney", "youtube", "spotify", "paramount", "peacock", "hbo"], "Streaming & Subscriptions", "Expense"),
        (&["electric", "water", "utility", "frontier", "comcast", "at&t", "verizon", "t-mobile", "internet"], "Utilities & Telecom", "Expense"),
        (&["insurance", "geico", "progressive", "state farm", "allstate"], "Insurance", "Expense"),
        (&["pharmacy", "cvs", "walgreens", "clinic", "hospital", "dental", "medical", "doctor"], "Healthcare", "Expense"),
        (&["airline", "southwest", "delta", "hotel", "hilton", "marriott", "airbnb", "motel"], "Travel", "Expense"),
        (&["payroll", "direct dep", "salary"], "Salary & Wages", "Income"),
        (&["dividend", "interest"], "Interest & Dividends", "Income"),
    ];

    let mut guessed_label: Option<(&str, &str)> = None;
    for (kws, label, acct_type) in keyword_groups {
        if kws.iter().any(|k| hay.contains(k)) {
            guessed_label = Some((*label, *acct_type));
            break;
        }
    }

    if let Some((label, acct_type)) = guessed_label {
        let label_lc = label.to_lowercase();
        let first_word = label_lc.split_whitespace().next().unwrap_or("");
        if let Some(found) = accounts.iter().find(|a| {
            let name_lc = a.name.to_lowercase();
            a.account_type.eq_ignore_ascii_case(acct_type)
                && (name_lc.contains(&label_lc) || (!first_word.is_empty() && name_lc.contains(first_word)))
        }) {
            return AiCategorySuggestion {
                item_id: item.item_id.clone(),
                matched_account_id: Some(found.id.clone()),
                matched_account_name: Some(found.name.clone()),
                proposed_new_account_name: None,
                proposed_account_type: acct_type.to_string(),
                normalized_payee: None,
                confidence: 0.72,
                reason: format!("Offline keyword match -> {}", found.name),
                source: "Offline Heuristics".to_string(),
            };
        }
        if allow_auto_create {
            return AiCategorySuggestion {
                item_id: item.item_id.clone(),
                matched_account_id: None,
                matched_account_name: None,
                proposed_new_account_name: Some(label.to_string()),
                proposed_account_type: acct_type.to_string(),
                normalized_payee: None,
                confidence: 0.68,
                reason: format!("Offline keyword match (new category: {label})"),
                source: "Offline Heuristics".to_string(),
            };
        }
    }

    let fallback_type = if is_income { "Income" } else { "Expense" };
    let fallback_acct = accounts.iter().find(|a| {
        let n = a.name.to_lowercase();
        a.account_type.eq_ignore_ascii_case(fallback_type)
            && (n.contains("uncategorized") || n.contains("misc") || n.contains("deposits"))
    });

    AiCategorySuggestion {
        item_id: item.item_id.clone(),
        matched_account_id: fallback_acct.map(|a| a.id.clone()),
        matched_account_name: fallback_acct.map(|a| a.name.clone()),
        proposed_new_account_name: None,
        proposed_account_type: fallback_type.to_string(),
        normalized_payee: None,
        confidence: 0.35,
        reason: "Default offline fallback".to_string(),
        source: "Offline Heuristics".to_string(),
    }
}

pub fn suggest_categories(
    cfg: &AiConfig,
    items: &[AiCategoryInput],
    accounts: &[AiAccountOption],
    allow_auto_create: bool,
) -> Vec<AiCategorySuggestion> {
    if items.is_empty() {
        return Vec::new();
    }

    let cat_accounts: Vec<&AiAccountOption> = accounts
        .iter()
        .filter(|a| {
            a.account_type.eq_ignore_ascii_case("Expense")
                || a.account_type.eq_ignore_ascii_case("Income")
        })
        .collect();

    if cfg.enabled && !cfg.model.trim().is_empty() {
        if let Ok(client) = AiClient::new(cfg.clone()) {
            let mut results: Vec<AiCategorySuggestion> = Vec::with_capacity(items.len());
            let acct_json = serde_json::to_string(&cat_accounts).unwrap_or_else(|_| "[]".into());
            let sys = "You are a double-entry personal finance categorization engine. Return ONLY a valid JSON array (no markdown fences, no commentary).";

            for chunk in items.chunks(25) {
                let tx_json = serde_json::to_string(chunk).unwrap_or_else(|_| "[]".into());
                let create_rule = if allow_auto_create {
                    "If no existing account fits well, set matched_account_id to null and set proposed_new_account_name to a clean category name (e.g., 'Groceries', 'Dining', 'Utilities') and proposed_account_type to 'Expense' or 'Income'."
                } else {
                    "Always pick the best matching existing account id from existing_accounts; set proposed_new_account_name to null."
                };
                let usr = format!(
                    "Categorize each transaction using existing_accounts.\n{create_rule}\n\
                     For each item return an object with keys:\n\
                     item_id (string), matched_account_id (string or null), proposed_new_account_name (string or null), \
                     proposed_account_type ('Expense' or 'Income'), normalized_payee (string or null), confidence (0.0-1.0), reason (short string).\n\n\
                     existing_accounts:\n{acct_json}\n\ntransactions:\n{tx_json}"
                );

                let parsed_opt = client
                    .complete(sys, &usr)
                    .ok()
                    .and_then(|raw| extract_json_array(&raw));

                if let Some(arr) = parsed_opt {
                    for item in chunk {
                        if let Some(obj) = arr.iter().find(|v| v["item_id"].as_str() == Some(item.item_id.as_str())) {
                            let matched_id = obj["matched_account_id"]
                                .as_str()
                                .filter(|s| !s.trim().is_empty() && accounts.iter().any(|a| a.id == *s))
                                .map(String::from);
                            let matched_name = matched_id
                                .as_ref()
                                .and_then(|id| accounts.iter().find(|a| &a.id == id))
                                .map(|a| a.name.clone());
                            let proposed_new = if matched_id.is_none() && allow_auto_create {
                                obj["proposed_new_account_name"]
                                    .as_str()
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty())
                            } else {
                                None
                            };
                            let acct_type = match obj["proposed_account_type"].as_str() {
                                Some(t) if t.eq_ignore_ascii_case("Income") => "Income".to_string(),
                                _ => "Expense".to_string(),
                            };
                            results.push(AiCategorySuggestion {
                                item_id: item.item_id.clone(),
                                matched_account_id: matched_id,
                                matched_account_name: matched_name,
                                proposed_new_account_name: proposed_new,
                                proposed_account_type: acct_type,
                                normalized_payee: obj["normalized_payee"]
                                    .as_str()
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty()),
                                confidence: obj["confidence"].as_f64().unwrap_or(0.8).clamp(0.0, 1.0),
                                reason: obj["reason"].as_str().unwrap_or("AI suggestion").to_string(),
                                source: format!("{} ({})", cfg.provider, cfg.model),
                            });
                            continue;
                        }
                        results.push(heuristic_category(item, accounts, allow_auto_create));
                    }
                } else {
                    for item in chunk {
                        results.push(heuristic_category(item, accounts, allow_auto_create));
                    }
                }
            }
            return results;
        }
    }

    items
        .iter()
        .map(|it| heuristic_category(it, accounts, allow_auto_create))
        .collect()
}
