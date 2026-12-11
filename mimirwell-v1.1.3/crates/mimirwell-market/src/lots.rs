use mimirwell_core::{Database, Result, TaxBucket};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

pub const IRMAA_MFJ_TIER1_2026: f64 = 218_000.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreTradeRequest {
    pub account_id: String,
    pub ticker: String,
    pub action: String, // "BUY" or "SELL"
    pub shares: Decimal,
    pub price: Decimal,
    pub estimated_magi_before: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreTradeSimulation {
    pub ticker: String,
    pub action: String,
    pub trade_value: Decimal,
    pub target_bucket: String,
    pub tax_placement_advice: String,
    pub wash_sale_risk: bool,
    pub wash_sale_note: String,
    pub estimated_realized_gain: Decimal,
    pub projected_magi: f64,
    pub irmaa_headroom_after: f64,
    pub irmaa_breached: bool,
    pub post_trade_ticker_weight_pct: f64,
}

pub fn simulate_pre_trade(db: &Database, req: &PreTradeRequest) -> Result<PreTradeSimulation> {
    let holdings = db.list_holdings()?;
    let accounts = db.list_accounts()?;
    let target_acct = accounts.iter().find(|a| a.id == req.account_id);
    let bucket = target_acct.map(|a| a.tax_bucket).unwrap_or(TaxBucket::Taxable);

    let trade_value = (req.shares * req.price).round_dp(2);
    let total_portfolio: Decimal = holdings.iter().map(|h| h.market_value).sum();
    let current_ticker_val: Decimal = holdings
        .iter()
        .filter(|h| h.ticker.eq_ignore_ascii_case(&req.ticker))
        .map(|h| h.market_value)
        .sum();

    let is_buy = req.action.eq_ignore_ascii_case("BUY");
    let new_ticker_val = if is_buy {
        current_ticker_val + trade_value
    } else {
        (current_ticker_val - trade_value).max(Decimal::ZERO)
    };
    let new_total = if is_buy {
        total_portfolio + trade_value
    } else {
        (total_portfolio - trade_value).max(Decimal::ONE)
    };
    let post_weight = if new_total.is_zero() {
        0.0
    } else {
        (new_ticker_val.to_f64().unwrap_or(0.0) / new_total.to_f64().unwrap_or(1.0)) * 100.0
    };

    // Estimate realized gain if selling in a taxable account
    let mut est_gain = Decimal::ZERO;
    let mut wash_sale_risk = false;
    let mut wash_sale_note = "No 30-day wash-sale conflict detected.".to_string();

    if !is_buy {
        if let Some(h) = holdings
            .iter()
            .find(|h| h.account_id == req.account_id && h.ticker.eq_ignore_ascii_case(&req.ticker))
        {
            if h.shares > Decimal::ZERO {
                let avg_cost = h.cost_basis / h.shares;
                est_gain = ((req.price - avg_cost) * req.shares).round_dp(2);
                if est_gain < Decimal::ZERO && bucket == TaxBucket::Taxable {
                    let held_in_ira = holdings.iter().any(|other| {
                        other.ticker.eq_ignore_ascii_case(&req.ticker)
                            && matches!(other.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth)
                    });
                    if held_in_ira {
                        wash_sale_risk = true;
                        wash_sale_note = format!(
                            "WARNING: {} is also held in an IRA/401(k). Disable DRIP / avoid buying for 30 days to prevent permanent wash-sale disallowance.",
                            req.ticker
                        );
                    } else {
                        wash_sale_note = "Selling at a loss in Taxable: avoid repurchasing substantially identical security for 30 days.".into();
                    }
                }
            }
        }
    }

    let taxable_delta = if bucket == TaxBucket::Taxable {
        est_gain.to_f64().unwrap_or(0.0)
    } else {
        0.0
    };
    let projected_magi = (req.estimated_magi_before + taxable_delta).max(0.0);
    let irmaa_headroom = IRMAA_MFJ_TIER1_2026 - projected_magi;

    let tax_placement_advice = match bucket {
        TaxBucket::Taxable => "Taxable Brokerage: best for low-turnover index ETFs & qualified dividends; watch realized gains against 2026 IRMAA cliff.".into(),
        TaxBucket::Traditional => "Traditional 401(k)/IRA: tax-deferred growth; ideal for bonds, REITs, and high-turnover positions.".into(),
        TaxBucket::Roth => "Roth IRA: tax-free compounding; best reserved for highest long-term growth equities.".into(),
        TaxBucket::Hsa => "HSA: triple-tax-advantaged; prioritize broad equity growth.".into(),
        TaxBucket::Exempt => "Tax-exempt account.".into(),
    };

    Ok(PreTradeSimulation {
        ticker: req.ticker.to_uppercase(),
        action: req.action.to_uppercase(),
        trade_value,
        target_bucket: bucket.as_str().into(),
        tax_placement_advice,
        wash_sale_risk,
        wash_sale_note,
        estimated_realized_gain: est_gain,
        projected_magi: (projected_magi * 100.0).round() / 100.0,
        irmaa_headroom_after: (irmaa_headroom * 100.0).round() / 100.0,
        irmaa_breached: projected_magi > IRMAA_MFJ_TIER1_2026,
        post_trade_ticker_weight_pct: (post_weight * 10.0).round() / 10.0,
    })
}
