pub mod categorizer;
pub mod provider;
pub mod wealth_memo;

pub use wealth_memo::{generate_executive_wealth_memo, WealthMemoInput, WealthMemoResult};

use crate::provider::AiClient;
use mimirwell_core::models::AiConfig;
use mimirwell_core::ScreenerResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiThesisCard {
    pub ticker: String,
    pub bull_case: String,
    pub bear_case: String,
    pub key_risks: String,
    pub portfolio_fit: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedReceipt {
    pub merchant: String,
    pub total: String,
    pub notes: String,
    pub source: String,
}

fn extract_json_object(raw: &str) -> Option<serde_json::Value> {
    let trimmed = raw.trim();
    if let Ok(v @ serde_json::Value::Object(_)) = serde_json::from_str::<serde_json::Value>(trimmed) {
        return Some(v);
    }
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<serde_json::Value>(&trimmed[start..=end]).ok()
}

pub fn generate_stock_thesis_with_config(cand: &ScreenerResult, cfg: &AiConfig) -> AiThesisCard {
    let sys = "You are a disciplined equity research analyst. Return ONLY a valid JSON object (no markdown fences) with keys: bull_case, bear_case, key_risks, portfolio_fit (each 1-2 concise sentences).";
    let usr = format!(
        "Analyze {} ({}) in sector {}. Price: ${}. Score: {:.1}/100 ({}). Metrics: {}.",
        cand.ticker, cand.name, cand.sector, cand.price, cand.total_score, cand.signal, cand.rationale
    );

    if cfg.enabled && !cfg.model.trim().is_empty() {
        if let Ok(client) = AiClient::new(cfg.clone()) {
            if let Ok(raw) = client.complete_json(sys, &usr) {
                if let Some(parsed) = extract_json_object(&raw) {
                    return AiThesisCard {
                        ticker: cand.ticker.clone(),
                        bull_case: parsed["bull_case"]
                            .as_str()
                            .unwrap_or("Strong quantitative factor alignment.")
                            .into(),
                        bear_case: parsed["bear_case"]
                            .as_str()
                            .unwrap_or("Valuation or sector cyclicality warrants position sizing discipline.")
                            .into(),
                        key_risks: parsed["key_risks"]
                            .as_str()
                            .unwrap_or("Macro rate sensitivity and margin compression.")
                            .into(),
                        portfolio_fit: parsed["portfolio_fit"]
                            .as_str()
                            .unwrap_or("Review sector overlap and tax bucket placement before buying.")
                            .into(),
                        source: format!("{} ({})", cfg.provider, cfg.model),
                    };
                }
            }
        }
    }

    AiThesisCard {
        ticker: cand.ticker.clone(),
        bull_case: format!(
            "{} scores {:.1}/100 ({}) with Value {:.0} and Quality {:.0} ({}).",
            cand.ticker, cand.total_score, cand.signal, cand.value_score, cand.quality_score, cand.rationale
        ),
        bear_case: format!(
            "Monitor {} sector concentration and verify earnings durability before scaling above 5% portfolio weight.",
            cand.sector
        ),
        key_risks: "Multiple contraction, dividend payout pressure in a downturn, or short-term momentum reversal.".into(),
        portfolio_fit: if cand.income_score >= 70.0 {
            "Strong income profile — check qualified dividend status for Taxable or hold in Traditional/Roth.".into()
        } else {
            "Growth/core profile — prioritize Roth IRA for tax-free compounding or Taxable for long-term LTCG.".into()
        },
        source: if cfg.enabled {
            format!("Offline Quantitative Fallback ({} unreachable)", cfg.provider)
        } else {
            "Offline Quantitative Fallback (AI disabled)".into()
        },
    }
}

pub fn generate_stock_thesis(cand: &ScreenerResult, ollama_url: &str, model: &str) -> AiThesisCard {
    let cfg = AiConfig {
        enabled: !ollama_url.trim().is_empty() && !model.trim().is_empty(),
        provider: "ollama".into(),
        base_url: ollama_url.trim().to_string(),
        model: model.trim().to_string(),
        api_key: String::new(),
        timeout_secs: 25,
        allow_auto_create_accounts: false,
    };
    generate_stock_thesis_with_config(cand, &cfg)
}

pub trait ReadOnlyFinanceToolHost {
    fn execute_tool(&self, tool_name: &str, args: &serde_json::Value) -> Result<String, String>;
}

fn format_bounded_history(history: &[(String, String)]) -> String {
    let start = history.len().saturating_sub(6);
    let mut out = String::new();
    for (role, text) in &history[start..] {
        let clip: String = text.trim().chars().take(600).collect();
        if !clip.is_empty() {
            out.push_str(&format!("{role}: {clip}\n"));
        }
    }
    out
}

pub fn ask_wealth_assistant_with_tools<H: ReadOnlyFinanceToolHost>(
    question: &str,
    context_summary: &str,
    history: &[(String, String)],
    host: &H,
    cfg: &AiConfig,
) -> String {
    if !cfg.enabled || cfg.model.trim().is_empty() {
        return format!(
            "AI is currently disabled (enable in Vault & Data Hub -> AI Settings). Live snapshot for '{question}':\n{context_summary}"
        );
    }
    let client = match AiClient::new(cfg.clone()) {
        Ok(c) => c,
        Err(_) => {
            return format!(
                "AI client unavailable. Live snapshot for '{question}':\n{context_summary}"
            )
        }
    };

    let tool_spec = concat!(
        "Available read-only tools (call at most 1 per step):\n",
        "- {\"tool\": \"get_accounts_and_net_worth\", \"args\": {\"owner\": \"All\"}}\n",
        "- {\"tool\": \"get_cashflow_and_spending\", \"args\": {\"months\": 6}}\n",
        "- {\"tool\": \"get_budgets_bills_debts_goals\", \"args\": {}}\n",
        "- {\"tool\": \"get_portfolio_lots_and_tlh\", \"args\": {\"ticker\": null}}\n",
        "- {\"tool\": \"search_transactions\", \"args\": {\"query\": \"...\", \"limit\": 20}}\n",
        "- {\"tool\": \"get_insurance_and_alerts\", \"args\": {}}\n",
        "- {\"tool\": \"simulate_retirement_what_if\", \"args\": {\"annual_spending\": 90000}}\n",
        "Respond ONLY with JSON matching EITHER {\"tool\": \"...\", \"args\": {...}} OR {\"final_answer\": \"...\"}."
    );
    let sys = "You are MimirWell's personal CFO and wealth strategist. Verify facts using the read-only ledger/planner tools whenever exact accounts, transactions, tax lots, debts, or retirement projections are asked. Never fabricate balances.";
    let hist_block = format_bounded_history(history);
    let mut scratch = String::new();

    for _step in 0..4 {
        let prompt = format!(
            "Household Financial Snapshot:\n{context_summary}\n\nRecent Chat:\n{hist_block}\nTool Findings:\n{scratch}\n\n{tool_spec}\n\nUser Question: {question}"
        );
        match client.complete_json(sys, &prompt) {
            Ok(raw) => {
                if let Some(obj) = extract_json_object(&raw) {
                    if let Some(ans) = obj["final_answer"].as_str() {
                        let clean = ans.trim();
                        if !clean.is_empty() {
                            return clean.to_string();
                        }
                    }
                    if let Some(tool_name) = obj["tool"].as_str() {
                        let args = obj.get("args").cloned().unwrap_or_else(|| serde_json::json!({}));
                        let res_str = match host.execute_tool(tool_name, &args) {
                            Ok(v) => v,
                            Err(e) => format!("Tool error: {e}"),
                        };
                        let clipped: String = res_str.chars().take(2400).collect();
                        scratch.push_str(&format!("[{tool_name}] -> {clipped}\n"));
                        continue;
                    }
                }
                let trimmed = raw.trim();
                if !trimmed.is_empty() && !trimmed.starts_with('{') {
                    return trimmed.to_string();
                }
            }
            Err(_) => {
                if scratch.is_empty() {
                    return format!(
                        "AI provider ({} / {}) is currently unreachable. Here is your live snapshot for '{question}':\n{context_summary}",
                        cfg.provider, cfg.model
                    );
                }
                break;
            }
        }
    }

    let synth_prompt = format!(
        "Household Context:\n{context_summary}\n\nRecent Chat:\n{hist_block}\nGathered Tool Data:\n{scratch}\n\nAnswer cleanly for the user (plain prose/bullets, concrete numbers): {question}"
    );
    if let Ok(ans) = client.complete(sys, &synth_prompt) {
        let clean = ans.trim();
        if !clean.is_empty() {
            return clean.to_string();
        }
    }
    format!("Live snapshot + gathered details for '{question}':\n{context_summary}\n{scratch}")
}

pub fn ask_wealth_assistant_with_config(
    question: &str,
    context_summary: &str,
    cfg: &AiConfig,
) -> String {
    struct NoopHost;
    impl ReadOnlyFinanceToolHost for NoopHost {
        fn execute_tool(&self, tool_name: &str, _: &serde_json::Value) -> Result<String, String> {
            Err(format!("No tool host attached for {tool_name}"))
        }
    }
    let sys = "You are MimirWell's personal CFO and wealth strategist. Use the live household snapshot (net worth, cashflow, budgets, bills, holdings, tax lots, TLH) to answer accurately with concrete numbers and actionable next steps. Never invent balances not present in the context.";
    let usr = format!("Household Financial Context:\n{context_summary}\n\nUser Question: {question}");

    if cfg.enabled && !cfg.model.trim().is_empty() {
        if let Ok(client) = AiClient::new(cfg.clone()) {
            if let Ok(txt) = client.complete(sys, &usr) {
                let clean = txt.trim();
                if !clean.is_empty() {
                    return clean.to_string();
                }
            }
        }
        return format!(
            "AI provider ({} / {}) is currently unreachable. Here is your live snapshot for '{question}':\n{context_summary}",
            cfg.provider, cfg.model
        );
    }

    let _ = NoopHost;
    format!(
        "AI is currently disabled (enable in Vault & Data Hub -> AI Settings). Live snapshot for '{question}':\n{context_summary}"
    )
}

pub fn ask_wealth_assistant(
    question: &str,
    context_summary: &str,
    ollama_url: &str,
    model: &str,
) -> String {
    let cfg = AiConfig {
        enabled: !ollama_url.trim().is_empty() && !model.trim().is_empty(),
        provider: "ollama".into(),
        base_url: ollama_url.trim().to_string(),
        model: model.trim().to_string(),
        api_key: String::new(),
        timeout_secs: 25,
        allow_auto_create_accounts: false,
    };
    ask_wealth_assistant_with_config(question, context_summary, &cfg)
}

pub fn extract_receipt_details_with_image(
    file_name: &str,
    raw_text_hint: &str,
    image_bytes: Option<(&[u8], &str)>,
    cfg: &AiConfig,
) -> ExtractedReceipt {
    let sys = "Extract merchant name and total amount from this receipt. Return ONLY a valid JSON object with keys: merchant, total, notes.";
    let usr = format!("Filename: {file_name}\nText: {raw_text_hint}");

    if cfg.enabled && !cfg.model.trim().is_empty() {
        if let Ok(client) = AiClient::new(cfg.clone()) {
            let res = match image_bytes {
                Some((bytes, mime)) => client.complete_json_with_image(sys, &usr, bytes, mime),
                None => client.complete_json(sys, &usr),
            };
            if let Ok(raw) = res {
                if let Some(parsed) = extract_json_object(&raw) {
                    return ExtractedReceipt {
                        merchant: parsed["merchant"].as_str().unwrap_or(file_name).to_string(),
                        total: parsed["total"].as_str().unwrap_or("").to_string(),
                        notes: parsed["notes"]
                            .as_str()
                            .unwrap_or("Extracted via AI")
                            .to_string(),
                        source: format!("{} ({})", cfg.provider, cfg.model),
                    };
                }
            }
        }
    }

    extract_receipt_details_with_config(file_name, raw_text_hint, cfg)
}

pub fn extract_receipt_details_with_config(
    file_name: &str,
    raw_text_hint: &str,
    cfg: &AiConfig,
) -> ExtractedReceipt {
    let sys = "Extract merchant name and total amount from this receipt filename/text. Return ONLY a valid JSON object with keys: merchant, total, notes.";
    let usr = format!("Filename: {file_name}\nText: {raw_text_hint}");

    if cfg.enabled && !cfg.model.trim().is_empty() {
        if let Ok(client) = AiClient::new(cfg.clone()) {
            if let Ok(raw) = client.complete_json(sys, &usr) {
                if let Some(parsed) = extract_json_object(&raw) {
                    return ExtractedReceipt {
                        merchant: parsed["merchant"].as_str().unwrap_or(file_name).to_string(),
                        total: parsed["total"].as_str().unwrap_or("").to_string(),
                        notes: parsed["notes"]
                            .as_str()
                            .unwrap_or("Extracted via AI")
                            .to_string(),
                        source: format!("{} ({})", cfg.provider, cfg.model),
                    };
                }
            }
        }
    }

    let stem = file_name
        .split('.')
        .next()
        .unwrap_or("Receipt")
        .replace(['_', '-'], " ");
    ExtractedReceipt {
        merchant: stem,
        total: String::new(),
        notes: if cfg.enabled {
            format!("Saved offline ({} unreachable)", cfg.provider)
        } else {
            "Saved offline (AI disabled)".into()
        },
        source: "Offline Fallback".into(),
    }
}

pub fn extract_receipt_details(
    file_name: &str,
    raw_text_hint: &str,
    ollama_url: &str,
    model: &str,
) -> ExtractedReceipt {
    let cfg = AiConfig {
        enabled: !ollama_url.trim().is_empty() && !model.trim().is_empty(),
        provider: "ollama".into(),
        base_url: ollama_url.trim().to_string(),
        model: model.trim().to_string(),
        api_key: String::new(),
        timeout_secs: 15,
        allow_auto_create_accounts: false,
    };
    extract_receipt_details_with_config(file_name, raw_text_hint, &cfg)
}


pub fn run_budget_health_audit_with_config(
    base: &mimirwell_core::models::BudgetHealthAudit,
    context_summary: &str,
    cfg: &AiConfig,
) -> mimirwell_core::models::BudgetHealthAudit {
    let mut out = base.clone();
    if !cfg.enabled || cfg.model.trim().is_empty() {
        return out;
    }
    let sys = "You are MimirWell's personal budget optimizer. Return ONLY a JSON object with keys: headline (string), recommendations (array of 3 concise actionable strings).";
    let usr = format!(
        "Current Score: {}/100\nStrengths: {:?}\nWarnings: {:?}\nLedger Snapshot:\n{}",
        base.score, base.strengths, base.warnings, context_summary
    );
    if let Ok(client) = AiClient::new(cfg.clone()) {
        if let Ok(raw) = client.complete_json(sys, &usr) {
            if let Some(val) = extract_json_object(&raw).or_else(|| serde_json::from_str::<serde_json::Value>(&raw).ok()) {
                if let Some(h) = val.get("headline").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
                    out.headline = h.to_string();
                }
                if let Some(arr) = val.get("recommendations").and_then(|v| v.as_array()) {
                    let recs: Vec<String> = arr.iter().filter_map(|v| v.as_str().map(|s| s.trim().to_string())).filter(|s| !s.is_empty()).collect();
                    if !recs.is_empty() {
                        out.recommendations = recs;
                    }
                }
                out.used_ai = true;
            }
        }
    }
    out
}

#[cfg(test)]
mod ai_tool_host_tests {
    use super::*;

    #[test]
    fn offline_tool_host_fallback_and_history_bounds_work() {
        struct MockHost;
        impl ReadOnlyFinanceToolHost for MockHost {
            fn execute_tool(&self, tool_name: &str, _args: &serde_json::Value) -> Result<String, String> {
                Ok(format!("mock_data_for_{tool_name}"))
            }
        }
        let hist: Vec<(String, String)> = (0..10)
            .map(|i| ("User".into(), format!("Message {i}")))
            .collect();
        let bounded = format_bounded_history(&hist);
        assert!(!bounded.contains("Message 0"));
        assert!(bounded.contains("Message 9"));

        let reply = ask_wealth_assistant_with_tools("Net worth?", "NetWorth $500k", &hist, &MockHost, &AiConfig::default());
        assert!(reply.contains("AI is currently disabled"));
        assert_eq!(MockHost.execute_tool("get_accounts_and_net_worth", &serde_json::json!({})).unwrap(), "mock_data_for_get_accounts_and_net_worth");
    }
}
