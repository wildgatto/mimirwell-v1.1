pub mod categorizer;
pub mod provider;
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

pub fn generate_stock_thesis(
    cand: &ScreenerResult,
    ollama_url: &str,
    model: &str,
) -> AiThesisCard {
    let prompt = format!(
        "Analyze {} ({}) in sector {}. Price: ${}. Score: {}/100 ({}). Metrics: {}.          Respond in strict JSON with keys: bull_case, bear_case, key_risks, portfolio_fit (each 1-2 concise sentences).",
        cand.ticker, cand.name, cand.sector, cand.price, cand.total_score, cand.signal, cand.rationale
    );

    let endpoint = format!("{}/api/generate", ollama_url.trim_end_matches('/'));
    let payload = serde_json::json!({
        "model": model,
        "prompt": prompt,
        "format": "json",
        "stream": false
    });

    if let Ok(resp) = ureq::post(&endpoint)
        .timeout(std::time::Duration::from_secs(20))
        .send_json(payload)
    {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(raw_text) = val["response"].as_str() {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(raw_text) {
                    return AiThesisCard {
                        ticker: cand.ticker.clone(),
                        bull_case: parsed["bull_case"].as_str().unwrap_or("Strong quantitative factor alignment.").into(),
                        bear_case: parsed["bear_case"].as_str().unwrap_or("Valuation or sector cyclicality warrants position sizing discipline.").into(),
                        key_risks: parsed["key_risks"].as_str().unwrap_or("Macro rate sensitivity and margin compression.").into(),
                        portfolio_fit: parsed["portfolio_fit"].as_str().unwrap_or("Review sector overlap and tax bucket placement before buying.").into(),
                        source: format!("Ollama ({model})"),
                    };
                }
            }
        }
    }

    // Deterministic offline heuristic fallback when Ollama is offline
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
        source: "Offline Quantitative Fallback (Ollama unreachable)".into(),
    }
}


pub fn ask_wealth_assistant(
    question: &str,
    context_summary: &str,
    ollama_url: &str,
    model: &str,
) -> String {
    let prompt = format!(
        "You are MimirWell's local-first personal wealth assistant. Be concise, concrete, and numbers-driven.\n\nHousehold Financial Context:\n{context_summary}\n\nUser Question: {question}"
    );
    let endpoint = format!("{}/api/generate", ollama_url.trim_end_matches('/'));
    let payload = serde_json::json!({
        "model": model,
        "prompt": prompt,
        "stream": false
    });
    if let Ok(resp) = ureq::post(&endpoint)
        .timeout(std::time::Duration::from_secs(25))
        .send_json(payload)
    {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(txt) = val["response"].as_str() {
                return txt.trim().to_string();
            }
        }
    }
    format!(
        "Local Ollama ({model} at {ollama_url}) is currently unreachable. Here is your live snapshot for '{question}':\n{context_summary}"
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedReceipt {
    pub merchant: String,
    pub total: String,
    pub notes: String,
    pub source: String,
}

pub fn extract_receipt_details(file_name: &str, raw_text_hint: &str, ollama_url: &str, model: &str) -> ExtractedReceipt {
    let prompt = format!(
        "Extract merchant name and total amount from this receipt filename/text. Respond in strict JSON with keys: merchant, total, notes.\nFilename: {file_name}\nText: {raw_text_hint}"
    );
    let endpoint = format!("{}/api/generate", ollama_url.trim_end_matches('/'));
    let payload = serde_json::json!({
        "model": model,
        "prompt": prompt,
        "format": "json",
        "stream": false
    });
    if let Ok(resp) = ureq::post(&endpoint)
        .timeout(std::time::Duration::from_secs(12))
        .send_json(payload)
    {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(raw) = val["response"].as_str() {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(raw) {
                    return ExtractedReceipt {
                        merchant: parsed["merchant"].as_str().unwrap_or(file_name).to_string(),
                        total: parsed["total"].as_str().unwrap_or("").to_string(),
                        notes: parsed["notes"].as_str().unwrap_or("Extracted via local Ollama").to_string(),
                        source: format!("Ollama ({model})"),
                    };
                }
            }
        }
    }
    let stem = file_name.split('.').next().unwrap_or("Receipt").replace(['_', '-'], " ");
    ExtractedReceipt {
        merchant: stem,
        total: String::new(),
        notes: "Saved offline (Ollama unreachable)".into(),
        source: "Offline Fallback".into(),
    }
}
