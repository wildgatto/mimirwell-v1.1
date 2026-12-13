pub mod categorizer;
pub mod provider;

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

pub fn ask_wealth_assistant_with_config(
    question: &str,
    context_summary: &str,
    cfg: &AiConfig,
) -> String {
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
