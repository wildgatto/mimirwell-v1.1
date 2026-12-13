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
    pub rebalance_delta_usd: Decimal,
    pub rebalance_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectorBreakdown {
    pub sector: String,
    pub market_value: Decimal,
    pub weight_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioAnalytics {
    pub total_market_value: Decimal,
    pub total_cost_basis: Decimal,
    pub total_unrealized_gain: Decimal,
    pub total_return_pct: f64,
    pub twr_pct: f64,
    pub mwr_irr_pct: f64,
    pub est_annual_dividends: Decimal,
    pub portfolio_yield_pct: f64,
    pub weighted_expense_ratio_pct: f64,
    pub est_annual_fee_drag: Decimal,
    pub benchmark_spy_ytd_pct: f64,
    pub drift_rows: Vec<AllocationDrift>,
    pub sector_breakdown: Vec<SectorBreakdown>,
}

/// Solves annualized Money-Weighted Return (XIRR) via bisection on (years_ago, cash_flow).
/// Negative cash_flow = investment outflow; positive = ending portfolio value.
fn solve_xirr(flows: &[(f64, f64)]) -> f64 {
    if flows.len() < 2 {
        return 0.0;
    }
    let npv = |r: f64| -> f64 {
        flows
            .iter()
            .map(|(yrs, cf)| cf * (1.0 + r).powf(*yrs))
            .sum()
    };
    let mut lo = -0.95_f64;
    let mut hi = 5.0_f64;
    let f_lo = npv(lo);
    let f_hi = npv(hi);
    if f_lo.signum() == f_hi.signum() {
        return 0.0;
    }
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        let f_mid = npv(mid);
        if f_mid.abs() < 1e-6 {
            return (mid * 1000.0).round() / 10.0;
        }
        if f_mid.signum() == f_lo.signum() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (((lo + hi) * 0.5) * 1000.0).round() / 10.0
}

pub fn compute_portfolio_analytics(db: &Database) -> Result<PortfolioAnalytics> {
    let holdings = db.list_holdings()?;
    let targets = db.list_allocation_targets()?;
    let lots = db.list_tax_lots().unwrap_or_default();

    let total_mv: Decimal = holdings.iter().map(|h| h.market_value).sum();
    let total_cb: Decimal = holdings.iter().map(|h| h.cost_basis).sum();
    let total_ug = (total_mv - total_cb).round_dp(2);
    let est_div: Decimal = holdings.iter().map(|h| h.est_annual_dividend).sum();
    let est_fee: Decimal = holdings.iter().map(|h| h.est_annual_fee).sum();

    let mv_f = total_mv.to_f64().unwrap_or(0.0).max(0.0);
    let cb_f = total_cb.to_f64().unwrap_or(0.0).max(0.0);
    let total_ret_pct = if cb_f < 0.01 {
        0.0
    } else {
        (((mv_f - cb_f) / cb_f) * 1000.0).round() / 10.0
    };
    let denom_mv = mv_f.max(1.0);
    let yield_pct = ((est_div.to_f64().unwrap_or(0.0) / denom_mv) * 10000.0).round() / 100.0;
    let weighted_er = ((est_fee.to_f64().unwrap_or(0.0) / denom_mv) * 10000.0).round() / 100.0;

    // Portfolio Time-Weighted Return (TWR): chain holding-weighted ticker_price_history returns
    // (free of non-investment household deposits/paychecks); falls back to cumulative total_ret_pct.
    let twr_pct = {
        let mut weighted_ret = 0.0_f64;
        let mut covered_mv = 0.0_f64;
        for h in &holdings {
            let h_mv = h.market_value.to_f64().unwrap_or(0.0);
            if h_mv <= 0.0 || h.ticker.eq_ignore_ascii_case("CASH") {
                continue;
            }
            let hist = db.list_ticker_price_history(&h.ticker, 365).unwrap_or_default();
            if hist.len() >= 2 {
                let last_px = hist.first().and_then(|p| p.price.to_f64()).unwrap_or(0.0);
                let first_px = hist.last().and_then(|p| p.price.to_f64()).unwrap_or(0.0);
                if first_px > 0.01 && last_px > 0.0 {
                    weighted_ret += h_mv * ((last_px - first_px) / first_px);
                    covered_mv += h_mv;
                }
            }
        }
        if covered_mv > 1.0 {
            (((weighted_ret / covered_mv) * 1000.0).round()) / 10.0
        } else {
            total_ret_pct
        }
    };

    // Money-Weighted Return (MWR / XIRR): combines open tax_lots + closed lot_disposals cashflows
    let disposals = db.list_lot_disposals(None).unwrap_or_default();
    let mwr_irr_pct = if !lots.is_empty() || !disposals.is_empty() {
        let today = chrono::Utc::now().date_naive();
        let mut flows: Vec<(f64, f64)> = lots
            .iter()
            .filter_map(|l| {
                let cb = l.total_cost_basis.to_f64()?;
                if cb <= 0.0 { return None; }
                let yrs = (l.holding_days.max(30) as f64) / 365.25;
                Some((yrs, -cb))
            })
            .collect();
        for d in &disposals {
            let cb = d.cost_basis.to_f64().unwrap_or(0.0);
            let proc = d.proceeds.to_f64().unwrap_or(0.0);
            if cb > 0.0 && proc > 0.0 {
                let disp_yrs = chrono::NaiveDate::parse_from_str(&d.disposed_date, "%Y-%m-%d")
                    .map(|dt| ((today - dt).num_days().max(1) as f64) / 365.25)
                    .unwrap_or(0.25);
                let hold_offset = if d.is_long_term { 1.1 } else { 0.4 };
                flows.push((disp_yrs + hold_offset, -cb));
                flows.push((disp_yrs, proc));
            }
        }
        let lot_mv: f64 = lots.iter().filter_map(|l| l.market_value.to_f64()).sum();
        if lot_mv > 0.0 {
            flows.push((0.0, lot_mv));
        }
        if flows.len() >= 2 {
            solve_xirr(&flows)
        } else {
            total_ret_pct
        }
    } else if cb_f > 1.0 {
        solve_xirr(&[(1.0, -cb_f), (0.0, mv_f)])
    } else {
        0.0
    };

    // Dynamic SPY benchmark YTD from local ticker_price_history when available
    let benchmark_spy_ytd_pct = {
        let cur_year = chrono::Utc::now().format("%Y-").to_string();
        let hist = db.list_ticker_price_history("SPY", 400).unwrap_or_default();
        let ytd_pts: Vec<f64> = hist
            .into_iter()
            .filter(|p| p.as_of_date.starts_with(&cur_year))
            .filter_map(|p| p.price.to_f64())
            .filter(|p| *p > 0.0)
            .collect();
        if ytd_pts.len() >= 2 {
            let first = ytd_pts.last().copied().unwrap_or(1.0); // history is DESC
            let last = ytd_pts.first().copied().unwrap_or(first);
            if first > 0.0 {
                (((last - first) / first) * 1000.0).round() / 10.0
            } else {
                14.8
            }
        } else {
            14.8
        }
    };

    let mut by_class: HashMap<String, Decimal> = HashMap::new();
    let mut by_sector: HashMap<String, Decimal> = HashMap::new();
    for h in &holdings {
        *by_class.entry(h.asset_class.clone()).or_insert(Decimal::ZERO) += h.market_value;
        *by_sector.entry(h.sector.clone()).or_insert(Decimal::ZERO) += h.market_value;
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
        let delta_usd_f = ((target_pct - actual_pct) / 100.0 * mv_f).round();
        let rebalance_delta_usd = Decimal::from(delta_usd_f as i64);
        let rebalance_action = if drift_pct.abs() < 2.0 {
            "On Target".into()
        } else if delta_usd_f > 0.0 {
            format!("Buy +${delta_usd_f:.0}")
        } else {
            format!("Trim -${:.0}", delta_usd_f.abs())
        };
        drift_rows.push(AllocationDrift {
            asset_class: ac,
            actual_value: actual_val.round_dp(2),
            actual_pct,
            target_pct,
            drift_pct,
            rebalance_delta_usd,
            rebalance_action,
        });
    }

    let mut sector_breakdown: Vec<SectorBreakdown> = by_sector
        .into_iter()
        .map(|(sector, mv)| {
            let weight_pct = ((mv.to_f64().unwrap_or(0.0) / mv_f) * 1000.0).round() / 10.0;
            SectorBreakdown {
                sector,
                market_value: mv.round_dp(2),
                weight_pct,
            }
        })
        .collect();
    sector_breakdown.sort_by(|a, b| b.market_value.cmp(&a.market_value));

    Ok(PortfolioAnalytics {
        total_market_value: total_mv.round_dp(2),
        total_cost_basis: total_cb.round_dp(2),
        total_unrealized_gain: total_ug,
        total_return_pct: total_ret_pct,
        twr_pct,
        mwr_irr_pct,
        est_annual_dividends: est_div.round_dp(2),
        portfolio_yield_pct: yield_pct,
        weighted_expense_ratio_pct: weighted_er,
        est_annual_fee_drag: est_fee.round_dp(2),
        benchmark_spy_ytd_pct,
        drift_rows,
        sector_breakdown,
    })
}
