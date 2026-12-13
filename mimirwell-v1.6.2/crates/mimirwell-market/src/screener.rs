use chrono::Utc;
use mimirwell_core::{Database, MarketSnapshot, Result, ScreenerResult};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenerWeights {
    pub value_weight: f64,
    pub quality_weight: f64,
    pub momentum_weight: f64,
    pub income_weight: f64,
}

impl Default for ScreenerWeights {
    fn default() -> Self {
        Self {
            value_weight: 0.30,
            quality_weight: 0.25,
            momentum_weight: 0.20,
            income_weight: 0.25,
        }
    }
}

pub fn score_snapshot(s: &MarketSnapshot, w: &ScreenerWeights) -> ScreenerResult {
    // Value score (0..100): prefers reasonable forward P/E and positive FCF yield
    let pe_component = if s.forward_pe <= 0.0 {
        20.0
    } else if s.forward_pe <= 15.0 {
        95.0
    } else if s.forward_pe <= 22.0 {
        80.0
    } else if s.forward_pe <= 30.0 {
        60.0
    } else {
        35.0
    };
    let fcf_component = (s.fcf_yield_pct * 15.0).clamp(10.0, 100.0);
    let value_score = (pe_component * 0.55 + fcf_component * 0.45).clamp(0.0, 100.0);

    // Quality score (0..100): healthy payout sustainability & FCF coverage
    let payout_score = if s.payout_ratio_pct <= 55.0 {
        92.0
    } else if s.payout_ratio_pct <= 75.0 {
        72.0
    } else {
        40.0
    };
    let quality_score = (payout_score * 0.5 + fcf_component * 0.5).clamp(0.0, 100.0);

    // Momentum score (0..100): above 200-SMA, healthy RSI (40..62), positive 6m return
    let rsi_score = if (40.0..=60.0).contains(&s.rsi_14) {
        90.0
    } else if s.rsi_14 < 40.0 {
        82.0
    } else {
        50.0
    };
    let sma_score = if s.sma_200_ratio >= 1.0 && s.sma_200_ratio <= 1.12 {
        90.0
    } else if s.sma_200_ratio > 1.12 {
        65.0
    } else {
        45.0
    };
    let mom_ret = (50.0 + s.momentum_6m_pct * 2.0).clamp(10.0, 100.0);
    let momentum_score = (rsi_score * 0.35 + sma_score * 0.35 + mom_ret * 0.30).clamp(0.0, 100.0);

    // Income score (0..100): dividend yield balanced with payout safety
    let yield_score = (s.dividend_yield_pct * 24.0).clamp(15.0, 95.0);
    let income_score = (yield_score * 0.65 + payout_score * 0.35).clamp(0.0, 100.0);

    let total_score = (value_score * w.value_weight
        + quality_score * w.quality_weight
        + momentum_score * w.momentum_weight
        + income_score * w.income_weight)
        .clamp(0.0, 100.0);

    let signal = if total_score >= 80.0 {
        "Strong Buy"
    } else if total_score >= 70.0 {
        "Buy"
    } else if total_score >= 58.0 {
        "Watch"
    } else if total_score >= 45.0 {
        "Hold"
    } else {
        "Trim"
    };

    let rationale = format!(
        "Fwd P/E {:.1}x | FCF Yield {:.1}% | Div {:.2}% (Payout {:.0}%) | RSI {:.0}",
        s.forward_pe, s.fcf_yield_pct, s.dividend_yield_pct, s.payout_ratio_pct, s.rsi_14
    );

    ScreenerResult {
        id: Uuid::new_v4().to_string(),
        run_date: Utc::now().format("%Y-%m-%d").to_string(),
        ticker: s.ticker.clone(),
        name: s.name.clone(),
        sector: s.sector.clone(),
        price: s.price,
        total_score: (total_score * 10.0).round() / 10.0,
        value_score: (value_score * 10.0).round() / 10.0,
        quality_score: (quality_score * 10.0).round() / 10.0,
        momentum_score: (momentum_score * 10.0).round() / 10.0,
        income_score: (income_score * 10.0).round() / 10.0,
        signal: signal.into(),
        rationale,
        ai_thesis_json: None,
    }
}

pub fn run_quantitative_screener(db: &Database, weights: ScreenerWeights) -> Result<Vec<ScreenerResult>> {
    let mut snapshots = db.list_market_snapshots()?;
    if snapshots.is_empty() {
        let _ = db.sync_screener_from_tickers();
        snapshots = db.list_market_snapshots()?;
    }
    let existing = db.list_screener_results()?;
    let mut results: Vec<ScreenerResult> = snapshots
        .iter()
        .map(|s| {
            let mut r = score_snapshot(s, &weights);
            if let Some(prev) = existing.iter().find(|e| e.ticker == r.ticker) {
                r.ai_thesis_json = prev.ai_thesis_json.clone();
            }
            r
        })
        .collect();
    results.sort_by(|a, b| b.total_score.partial_cmp(&a.total_score).unwrap_or(std::cmp::Ordering::Equal));
    db.save_screener_results(&results)?;
    Ok(results)
}
