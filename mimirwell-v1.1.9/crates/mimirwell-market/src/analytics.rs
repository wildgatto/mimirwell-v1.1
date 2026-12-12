use mimirwell_core::{Database, Result};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationDrift {
    pub asset_class: String,
    pub actual_value: Decimal,
    pub actual_pct: f64,
    pub target_pct: f64,
    pub drift_pct: f64,
    pub rebalance_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioAnalytics {
    pub total_market_value: Decimal,
    pub total_cost_basis: Decimal,
    pub total_unrealized_gain: Decimal,
    pub total_return_pct: f64,
    pub est_annual_dividends: Decimal,
    pub portfolio_yield_pct: f64,
    pub weighted_expense_ratio_pct: f64,
    pub est_annual_fee_drag: Decimal,
    pub benchmark_spy_ytd_pct: f64,
    pub drift_rows: Vec<AllocationDrift>,
}

pub fn compute_portfolio_analytics(db: &Database) -> Result<PortfolioAnalytics> {
    let holdings = db.list_holdings()?;
    let targets = db.list_allocation_targets()?;

    let total_mv: Decimal = holdings.iter().map(|h| h.market_value).sum();
    let total_cb: Decimal = holdings.iter().map(|h| h.cost_basis).sum();
    let total_ug = (total_mv - total_cb).round_dp(2);
    let est_div: Decimal = holdings.iter().map(|h| h.est_annual_dividend).sum();
    let est_fee: Decimal = holdings.iter().map(|h| h.est_annual_fee).sum();

    let mv_f = total_mv.to_f64().unwrap_or(1.0).max(1.0);
    let cb_f = total_cb.to_f64().unwrap_or(1.0).max(1.0);
    let total_ret_pct = (((mv_f - cb_f) / cb_f) * 1000.0).round() / 10.0;
    let yield_pct = ((est_div.to_f64().unwrap_or(0.0) / mv_f) * 10000.0).round() / 100.0;
    let weighted_er = ((est_fee.to_f64().unwrap_or(0.0) / mv_f) * 10000.0).round() / 100.0;

    let mut by_class: HashMap<String, Decimal> = HashMap::new();
    for h in &holdings {
        *by_class.entry(h.asset_class.clone()).or_insert(Decimal::ZERO) += h.market_value;
    }

    let mut all_classes: Vec<String> = by_class.keys().cloned().collect();
    for k in targets.keys() {
        if !all_classes.contains(k) {
            all_classes.push(k.clone());
        }
    }
    all_classes.sort();

    let mut drift_rows = Vec::new();
    for ac in all_classes {
        let actual_val = by_class.get(&ac).copied().unwrap_or(Decimal::ZERO);
        let actual_pct = ((actual_val.to_f64().unwrap_or(0.0) / mv_f) * 1000.0).round() / 10.0;
        let target_pct = targets.get(&ac).copied().unwrap_or(0.0);
        let drift_pct = ((actual_pct - target_pct) * 10.0).round() / 10.0;
        let delta_usd = ((target_pct - actual_pct) / 100.0 * mv_f).round();
        let rebalance_action = if drift_pct.abs() < 2.0 {
            "On Target".into()
        } else if delta_usd > 0.0 {
            format!("Buy +${delta_usd:.0}")
        } else {
            format!("Trim -${:.0}", delta_usd.abs())
        };
        drift_rows.push(AllocationDrift {
            asset_class: ac,
            actual_value: actual_val.round_dp(2),
            actual_pct,
            target_pct,
            drift_pct,
            rebalance_action,
        });
    }

    Ok(PortfolioAnalytics {
        total_market_value: total_mv.round_dp(2),
        total_cost_basis: total_cb.round_dp(2),
        total_unrealized_gain: total_ug,
        total_return_pct: total_ret_pct,
        est_annual_dividends: est_div.round_dp(2),
        portfolio_yield_pct: yield_pct,
        weighted_expense_ratio_pct: weighted_er,
        est_annual_fee_drag: est_fee.round_dp(2),
        benchmark_spy_ytd_pct: 14.8,
        drift_rows,
    })
}
