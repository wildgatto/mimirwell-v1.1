use crate::provider::AiClient;
use mimirwell_core::models::{
    AiAccountOption, AiCategoryInput, AiCategorySuggestion, AiConfig,
};
use serde_json::Value;

pub const STANDARD_CATEGORIES: &[(&str, &str)] = &[
    ("Groceries", "Expense"),
    ("Dining & Restaurants", "Expense"),
    ("Coffee & Cafes", "Expense"),
    ("Auto & Fuel", "Expense"),
    ("Auto Maintenance & Parts", "Expense"),
    ("Utilities & Electric", "Expense"),
    ("Internet & Telecom", "Expense"),
    ("Housing & Mortgage", "Expense"),
    ("Home Improvement", "Expense"),
    ("HOA & Property Tax", "Expense"),
    ("Insurance", "Expense"),
    ("Healthcare & Pharmacy", "Expense"),
    ("Streaming & Subscriptions", "Expense"),
    ("Software & Cloud", "Expense"),
    ("Shopping & Retail", "Expense"),
    ("Clothing & Apparel", "Expense"),
    ("Travel & Lodging", "Expense"),
    ("Entertainment & Recreation", "Expense"),
    ("Fitness & Wellness", "Expense"),
    ("Pets & Veterinary", "Expense"),
    ("Education", "Expense"),
    ("Personal Care", "Expense"),
    ("Gifts & Charity", "Expense"),
    ("Bank Fees & Interest", "Expense"),
    ("Taxes", "Expense"),
    ("Uncategorized Expenses", "Expense"),
    ("Salary & Wages", "Income"),
    ("Interest & Dividends", "Income"),
    ("Retirement & Pension", "Income"),
    ("Refunds & Reimbursements", "Income"),
    ("Brokerage Contributions", "Investment"),
    ("Credit Card Payment", "Liability"),
    ("Bank Transfer", "Asset"),
];

pub fn list_standard_categories() -> Vec<(String, String)> {
    STANDARD_CATEGORIES
        .iter()
        .map(|(n, t)| ((*n).to_string(), (*t).to_string()))
        .collect()
}

fn extract_json_array(raw: &str) -> Option<Vec<Value>> {
    let trimmed = raw.trim();
    if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(trimmed) {
        return Some(arr);
    }
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) {
        for key in ["items", "suggestions", "categories", "results", "data"] {
            if let Some(Value::Array(arr)) = map.get(key) {
                return Some(arr.clone());
            }
        }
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

fn heuristic_category(
    item: &AiCategoryInput,
    accounts: &[AiAccountOption],
    allow_auto_create: bool,
    fallback_note: Option<&str>,
) -> AiCategorySuggestion {
    let hay = format!("{} {}", item.description, item.memo).to_lowercase();
    let amt: f64 = item.amount.parse().unwrap_or(0.0);

    let keyword_groups: &[(&[&str], &str, &str)] = &[
        (&["publix", "kroger", "aldi", "trader joe", "whole foods", "grocery", "supermarket", "sprouts", "heb ", "safeway", "wegmans", "walmart supercenter", "food lion", "winn-dixie"], "Groceries", "Expense"),
        (&["starbucks", "dunkin", "peet's", "coffee", "cafe ", "espresso", "bakery"], "Coffee & Cafes", "Expense"),
        (&["chipotle", "mcdonald", "wendy", "taco bell", "chick-fil-a", "subway", "panera", "pizza", "restaurant", "grill", "tavern", "cantina", "steakhouse", "bistro", "kitchen", "bbq", "doordash", "ubereats", "grubhub"], "Dining & Restaurants", "Expense"),
        (&["shell", "chevron", "exxon", "mobil", "bp ", "wawa", "racetrac", "circle k", "valero", "sunoco", "fuel", "gas station", "buc-ee"], "Auto & Fuel", "Expense"),
        (&["autozone", "advance auto", "o'reilly", "carparts", "jiffy lube", "tire", "brake", "dealer", "motor", "car wash", "mechanic", "smog"], "Auto Maintenance & Parts", "Expense"),
        (&["home depot", "lowe's", "lowes", "ace hardware", "menards", "harbor freight", "sherwin", "lumber"], "Home Improvement", "Expense"),
        (&["hoa", "homeowner", "property tax", "county tax", "tax collector"], "HOA & Property Tax", "Expense"),
        (&["mortgage", "rent ", "lease", "escrow", "quicken loans", "rocket mortgage", "pennymac"], "Housing & Mortgage", "Expense"),
        (&["electric", "power", "duke energy", "teco", "fpl", "water dept", "sewer", "waste", "trash", "gas co", "utility"], "Utilities & Electric", "Expense"),
        (&["frontier", "comcast", "xfinity", "spectrum", "at&t", "att ", "verizon", "t-mobile", "mint mobile", "google fi", "internet", "fiber"], "Internet & Telecom", "Expense"),
        (&["netflix", "hulu", "disney", "youtube", "spotify", "paramount", "peacock", "hbo", "max.com", "apple.com/bill", "prime video", "audible", "sirius"], "Streaming & Subscriptions", "Expense"),
        (&["github", "aws", "digitalocean", "cloudflare", "microsoft 365", "adobe", "openai", "anthropic", "google one", "icloud", "proton", "1password"], "Software & Cloud", "Expense"),
        (&["insurance", "geico", "progressive", "state farm", "allstate", "usaa", "liberty mutual", "chubb", "aetna", "cigna", "blue cross", "unitedhealth"], "Insurance", "Expense"),
        (&["pharmacy", "cvs", "walgreens", "clinic", "hospital", "dental", "dentist", "medical", "doctor", "urgent care", "optometr", "quest diag", "labcorp"], "Healthcare & Pharmacy", "Expense"),
        (&["vet ", "veterinar", "animal hospital", "chewy", "petsmart", "petco", "pet "], "Pets & Veterinary", "Expense"),
        (&["planet fitness", "ymca", "gym", "fitness", "peloton", "crossfit"], "Fitness & Wellness", "Expense"),
        (&["airline", "southwest", "delta", "united air", "american air", "hotel", "hilton", "marriott", "hyatt", "airbnb", "vrbo", "motel", "campground", "koa ", "rv resort", "toll", "sunpass", "ezpass", "uber ", "lyft"], "Travel & Lodging", "Expense"),
        (&["ticketmaster", "fever", "cinema", "theater", "museum", "opera", "speedway", "raceway", "steam", "steampowered", "xbox", "playstation", "nintendo", "bowling", "golf"], "Entertainment & Recreation", "Expense"),
        (&["amazon", "amzn", "target", "costco", "sam's club", "best buy", "walmart", "aliexpress", "ebay", "etsy", "ikea"], "Shopping & Retail", "Expense"),
        (&["nike", "nordstrom", "macy", "old navy", "gap ", "kohls", "tj maxx", "marshalls", "ross ", "apparel", "shoe"], "Clothing & Apparel", "Expense"),
        (&["tuition", "university", "college", "coursera", "udemy", "bookstore"], "Education", "Expense"),
        (&["barber", "salon", "spa ", "haircut", "sephora", "ulta"], "Personal Care", "Expense"),
        (&["charity", "donation", "church", "red cross", "goodwill", "salvation army", "gofundme"], "Gifts & Charity", "Expense"),
        (&["overdraft", "monthly fee", "service charge", "atm fee", "wire fee", "late fee", "finance charge", "interest charge"], "Bank Fees & Interest", "Expense"),
        (&["irs ", "usataxpymt", "eftps", "turbotax", "h&r block", "state tax"], "Taxes", "Expense"),
        (&["payroll", "direct dep", "salary", "paycheck"], "Salary & Wages", "Income"),
        (&["pension", "dfas", "social security", "ssa treas", "annuity", "401k dist", "ira dist"], "Retirement & Pension", "Income"),
        (&["dividend", "interest paid", "interest credit", "apy ", "yield"], "Interest & Dividends", "Income"),
        (&["refund", "rebate", "cashback", "cash back", "reimbursement", "credit adj"], "Refunds & Reimbursements", "Income"),
        (&["fidelity", "vanguard", "schwab", "principal", "etrade", "robinhood", "brokerage", "ira contrib", "roth contrib"], "Brokerage Contributions", "Investment"),
        (&["credit card pmt", "card payment", "autopay", "payment thank you", "chase card", "amex epayment", "citi card", "discover e-payment", "capital one pmt"], "Credit Card Payment", "Liability"),
        (&["transfer", "xfer", "zelle", "venmo", "ach pull", "ach push", "online transfer"], "Bank Transfer", "Asset"),
    ];

    let mut guessed_label: Option<(&str, &str)> = None;
    for (kws, label, acct_type) in keyword_groups {
        if kws.iter().any(|k| hay.contains(k)) {
            guessed_label = Some((*label, *acct_type));
            break;
        }
    }

    let source_label = match fallback_note {
        Some(note) => format!("Offline Heuristics ({note})"),
        None => "Offline Heuristics".to_string(),
    };

    if let Some((label, acct_type)) = guessed_label {
        let label_lc = label.to_lowercase();
        let first_word = label_lc.split_whitespace().next().unwrap_or("");
        let match_type = if acct_type.eq_ignore_ascii_case("Investment") {
            "Asset"
        } else {
            acct_type
        };
        if let Some(found) = accounts.iter().find(|a| {
            let name_lc = a.name.to_lowercase();
            a.account_type.eq_ignore_ascii_case(match_type)
                && (name_lc.contains(&label_lc)
                    || (!first_word.is_empty() && first_word.len() >= 4 && name_lc.contains(first_word)))
        }) {
            return AiCategorySuggestion {
                item_id: item.item_id.clone(),
                matched_account_id: Some(found.id.clone()),
                matched_account_name: Some(found.name.clone()),
                proposed_new_account_name: None,
                proposed_account_type: acct_type.to_string(),
                normalized_payee: None,
                confidence: 0.76,
                reason: format!("Offline keyword match -> {}", found.name),
                source: source_label,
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
                confidence: 0.70,
                reason: format!("Offline keyword match (+ new {acct_type}: {label})"),
                source: source_label,
            };
        }
    }

    let is_income = amt > 0.0;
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
        source: source_label,
    }
}

pub fn suggest_categories(
    cfg: &AiConfig,
    items: &[AiCategoryInput],
    accounts: &[AiAccountOption],
    allow_auto_create: bool,
) -> Vec<AiCategorySuggestion> {
    suggest_categories_with_options(cfg, items, accounts, allow_auto_create, false)
}

pub fn suggest_categories_with_options(
    cfg: &AiConfig,
    items: &[AiCategoryInput],
    accounts: &[AiAccountOption],
    allow_auto_create: bool,
    force_offline: bool,
) -> Vec<AiCategorySuggestion> {
    if items.is_empty() {
        return Vec::new();
    }

    let candidate_accounts: Vec<&AiAccountOption> = accounts
        .iter()
        .filter(|a| {
            a.account_type.eq_ignore_ascii_case("Expense")
                || a.account_type.eq_ignore_ascii_case("Income")
                || a.account_type.eq_ignore_ascii_case("Asset")
                || a.account_type.eq_ignore_ascii_case("Liability")
        })
        .collect();

    if !force_offline && cfg.enabled && !cfg.model.trim().is_empty() {
        if let Ok(client) = AiClient::new(cfg.clone()) {
            let mut results: Vec<AiCategorySuggestion> = Vec::with_capacity(items.len());
            let acct_json = serde_json::to_string(&candidate_accounts).unwrap_or_else(|_| "[]".into());
            let sys = "You are a double-entry personal finance categorization engine. Return ONLY a valid JSON array (no markdown fences, no commentary).";

            let mut circuit_open_reason: Option<String> = None;

            for chunk in items.chunks(15) {
                if let Some(ref reason) = circuit_open_reason {
                    for item in chunk {
                        results.push(heuristic_category(item, accounts, allow_auto_create, Some(reason)));
                    }
                    continue;
                }

                let tx_json = serde_json::to_string(chunk).unwrap_or_else(|_| "[]".into());
                let create_rule = if allow_auto_create {
                    "If no existing account fits well, set matched_account_id to null and set proposed_new_account_name to a clean category name (e.g., 'Groceries', 'Dining & Restaurants', 'Utilities & Electric') and proposed_account_type to 'Expense', 'Income', 'Investment', 'Asset', or 'Liability'."
                } else {
                    "Always pick the best matching existing account id from existing_accounts; set proposed_new_account_name to null."
                };
                let usr = format!(
                    "Categorize each transaction using existing_accounts (including transfers to Asset/Liability accounts when appropriate).\n{create_rule}\n\
                     For each item return an object with keys:\n\
                     item_id (string), matched_account_id (string or null), proposed_new_account_name (string or null), \
                     proposed_account_type ('Expense' | 'Income' | 'Investment' | 'Asset' | 'Liability'), normalized_payee (string or null), confidence (0.0-1.0), reason (short string).\n\n\
                     existing_accounts:\n{acct_json}\n\ntransactions:\n{tx_json}"
                );

                match client.complete_json(sys, &usr) {
                    Ok(raw) => {
                        if let Some(arr) = extract_json_array(&raw) {
                            for item in chunk {
                                if let Some(obj) = arr
                                    .iter()
                                    .find(|v| v["item_id"].as_str() == Some(item.item_id.as_str()))
                                {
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
                                        Some(t) if t.eq_ignore_ascii_case("Investment") => "Investment".to_string(),
                                        Some(t) if t.eq_ignore_ascii_case("Asset") => "Asset".to_string(),
                                        Some(t) if t.eq_ignore_ascii_case("Liability") => "Liability".to_string(),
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
                                results.push(heuristic_category(item, accounts, allow_auto_create, None));
                            }
                        } else {
                            for item in chunk {
                                results.push(heuristic_category(
                                    item,
                                    accounts,
                                    allow_auto_create,
                                    Some("unparseable AI JSON"),
                                ));
                            }
                        }
                    }
                    Err(err) => {
                        let short_err: String = err.chars().take(60).collect();
                        circuit_open_reason = Some(format!("AI fallback: {short_err}"));
                        for item in chunk {
                            results.push(heuristic_category(
                                item,
                                accounts,
                                allow_auto_create,
                                circuit_open_reason.as_deref(),
                            ));
                        }
                    }
                }
            }
            return results;
        }
    }

    items
        .iter()
        .map(|it| heuristic_category(it, accounts, allow_auto_create, None))
        .collect()
}
