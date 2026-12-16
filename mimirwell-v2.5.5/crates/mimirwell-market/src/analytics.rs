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
pub struct BenchmarkPoint {
    pub date: String,
    pub portfolio_pct: f64,
    pub spy_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendCalendarPayout {
    pub ticker: String,
    pub amount: Decimal,
    pub cadence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendCalendarMonth {
    pub month_index: u32,
    pub month_label: String,
    pub total_payout: Decimal,
    pub payouts: Vec<DividendCalendarPayout>,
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
    #[serde(default)]
    pub benchmark_has_live_data: bool,
    #[serde(default)]
    pub top1_weight_pct: f64,
    #[serde(default)]
    pub top3_weight_pct: f64,
    #[serde(default)]
    pub hhi_score: f64,
    #[serde(default)]
    pub concentration_warnings: Vec<String>,
    #[serde(default)]
    pub volatility_pct: f64,
    #[serde(default)]
    pub sharpe_ratio: f64,
    #[serde(default)]
    pub max_drawdown_pct: f64,
    #[serde(default)]
    pub beta_vs_spy: f64,
    #[serde(default)]
    pub benchmark_series: Vec<BenchmarkPoint>,
    #[serde(default)]
    pub dividend_calendar: Vec<DividendCalendarMonth>,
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

    // Dynamic SPY benchmark YTD & series from local ticker_price_history (never fake 14.8%)
    let spy_hist = db.list_ticker_price_history("SPY", 400).unwrap_or_default();
    let (benchmark_spy_ytd_pct, benchmark_has_live_data) = {
        let cur_year = chrono::Utc::now().format("%Y-").to_string();
        let ytd_pts: Vec<f64> = spy_hist
            .iter()
            .filter(|p| p.as_of_date.starts_with(&cur_year))
            .filter_map(|p| p.price.to_f64())
            .filter(|p| *p > 0.0)
            .collect();
        if ytd_pts.len() >= 2 {
            let first = ytd_pts.last().copied().unwrap_or(1.0);
            let last = ytd_pts.first().copied().unwrap_or(first);
            if first > 0.0 {
                ((((last - first) / first) * 1000.0).round() / 10.0, true)
            } else {
                (0.0, false)
            }
        } else {
            (0.0, false)
        }
    };

    // Concentration Risk (aggregate by ticker excluding CASH)
    let mut by_ticker: HashMap<String, f64> = HashMap::new();
    for h in &holdings {
        if h.ticker.eq_ignore_ascii_case("CASH") {
            continue;
        }
        let h_mv = h.market_value.to_f64().unwrap_or(0.0).max(0.0);
        if h_mv > 0.0 {
            *by_ticker.entry(h.ticker.to_ascii_uppercase()).or_insert(0.0) += h_mv;
        }
    }
    let eq_mv: f64 = by_ticker.values().sum();
    let mut ticker_weights: Vec<(String, f64)> = if eq_mv > 0.01 {
        by_ticker
            .iter()
            .map(|(t, v)| (t.clone(), (v / denom_mv) * 100.0))
            .collect()
    } else {
        Vec::new()
    };
    ticker_weights.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let top1_weight_pct = ticker_weights.first().map(|(_, w)| (w * 10.0).round() / 10.0).unwrap_or(0.0);
    let top3_weight_pct = ((ticker_weights.iter().take(3).map(|(_, w)| *w).sum::<f64>()) * 10.0).round() / 10.0;
    let hhi_score = (ticker_weights.iter().map(|(_, w)| w * w).sum::<f64>()).round();
    let mut concentration_warnings = Vec::new();
    for (t, w) in ticker_weights.iter().take(3) {
        if *w >= 25.0 && ticker_weights.len() > 2 {
            concentration_warnings.push(format!("{t} is {w:.1}% of portfolio (>25% single-position concentration)."));
        } else if *w >= 15.0 && ticker_weights.len() > 4 {
            concentration_warnings.push(format!("{t} is {w:.1}% of portfolio (>15% position limit)."));
        }
    }

    // Portfolio vs SPY Time-Series & Historical Risk (Vol, Sharpe, Max Drawdown, Beta)
    let (benchmark_series, volatility_pct, sharpe_ratio, max_drawdown_pct, beta_vs_spy) = {
        let mut spy_by_date: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
        for p in &spy_hist {
            if let Some(v) = p.price.to_f64().filter(|x| *x > 0.0) {
                spy_by_date.insert(p.as_of_date.clone(), v);
            }
        }
        let mut holding_series: Vec<(f64, std::collections::BTreeMap<String, f64>)> = Vec::new();
        let mut all_dates: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for h in &holdings {
            if h.ticker.eq_ignore_ascii_case("CASH") || h.market_value <= Decimal::ZERO {
                continue;
            }
            let h_mv = h.market_value.to_f64().unwrap_or(0.0);
            let hist = db.list_ticker_price_history(&h.ticker, 260).unwrap_or_default();
            if hist.len() >= 2 {
                let mut m = std::collections::BTreeMap::new();
                for pt in hist {
                    if let Some(px) = pt.price.to_f64().filter(|x| *x > 0.0) {
                        all_dates.insert(pt.as_of_date.clone());
                        m.insert(pt.as_of_date, px);
                    }
                }
                holding_series.push((h_mv, m));
            }
        }
        let dates: Vec<String> = all_dates.into_iter().collect();
        if dates.len() >= 2 && !holding_series.is_empty() {
            // Forward-fill holding prices & compute normalized weighted return index (base 100)
            let mut last_px: Vec<Option<f64>> = vec![None; holding_series.len()];
            let mut base_px: Vec<Option<f64>> = vec![None; holding_series.len()];
            let mut port_idx = Vec::new();
            let mut spy_idx = Vec::new();
            let mut last_spy: Option<f64> = None;
            let mut base_spy: Option<f64> = None;
            let mut curve_dates = Vec::new();

            for dt in &dates {
                let mut w_sum = 0.0;
                let mut val_sum = 0.0;
                for (i, (w, m)) in holding_series.iter().enumerate() {
                    if let Some(px) = m.get(dt).copied() {
                        last_px[i] = Some(px);
                        if base_px[i].is_none() {
                            base_px[i] = Some(px);
                        }
                    }
                    if let (Some(cur), Some(b)) = (last_px[i], base_px[i]) {
                        if b > 0.0 {
                            w_sum += *w;
                            val_sum += *w * (cur / b);
                        }
                    }
                }
                if let Some(spx) = spy_by_date.get(dt).copied() {
                    last_spy = Some(spx);
                    if base_spy.is_none() {
                        base_spy = Some(spx);
                    }
                }
                if w_sum > 0.0 {
                    curve_dates.push(dt.clone());
                    port_idx.push((val_sum / w_sum) * 100.0);
                    let spy_val = match (last_spy, base_spy) {
                        (Some(c), Some(b)) if b > 0.0 => (c / b) * 100.0,
                        _ => 100.0,
                    };
                    spy_idx.push(spy_val);
                }
            }

            let mut series = Vec::new();
            let step = (curve_dates.len() / 60).max(1);
            for i in (0..curve_dates.len()).step_by(step) {
                series.push(BenchmarkPoint {
                    date: curve_dates[i].clone(),
                    portfolio_pct: ((port_idx[i] - 100.0) * 10.0).round() / 10.0,
                    spy_pct: ((spy_idx[i] - 100.0) * 10.0).round() / 10.0,
                });
            }
            if let Some(last_i) = curve_dates.len().checked_sub(1) {
                if series.last().map(|s| s.date.as_str()) != Some(curve_dates[last_i].as_str()) {
                    series.push(BenchmarkPoint {
                        date: curve_dates[last_i].clone(),
                        portfolio_pct: ((port_idx[last_i] - 100.0) * 10.0).round() / 10.0,
                        spy_pct: ((spy_idx[last_i] - 100.0) * 10.0).round() / 10.0,
                    });
                }
            }

            let mut port_rets = Vec::new();
            let mut spy_rets = Vec::new();
            for w in port_idx.windows(2) {
                if w[0] > 0.0 { port_rets.push((w[1] - w[0]) / w[0]); }
            }
            for w in spy_idx.windows(2) {
                if w[0] > 0.0 { spy_rets.push((w[1] - w[0]) / w[0]); }
            }
            let n_r = port_rets.len().max(1) as f64;
            let mean_p = port_rets.iter().sum::<f64>() / n_r;
            let var_p = port_rets.iter().map(|r| (r - mean_p).powi(2)).sum::<f64>() / n_r;
            let ann_vol = var_p.sqrt() * 252.0_f64.sqrt();
            let ann_ret = mean_p * 252.0;
            let sharpe = if ann_vol > 0.005 { ((ann_ret - 0.04) / ann_vol * 100.0).round() / 100.0 } else { 0.0 };

            let mut peak = 100.0_f64;
            let mut max_dd = 0.0_f64;
            for v in &port_idx {
                if *v > peak { peak = *v; }
                let dd = ((peak - *v) / peak) * 100.0;
                if dd > max_dd { max_dd = dd; }
            }

            let beta = if port_rets.len() >= 5 && spy_rets.len() == port_rets.len() {
                let mean_s = spy_rets.iter().sum::<f64>() / n_r;
                let var_s = spy_rets.iter().map(|s| (s - mean_s).powi(2)).sum::<f64>() / n_r;
                let cov: f64 = port_rets.iter().zip(spy_rets.iter()).map(|(p, s)| (p - mean_p) * (s - mean_s)).sum::<f64>() / n_r;
                if var_s > 1e-8 { ((cov / var_s) * 100.0).round() / 100.0 } else { 1.0 }
            } else {
                1.0
            };

            (series, (ann_vol * 1000.0).round() / 10.0, sharpe, (max_dd * 10.0).round() / 10.0, beta)
        } else {
            (Vec::new(), 0.0, 0.0, 0.0, 1.0)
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
        let actual_pct = if mv_f < 0.01 { 0.0 } else { ((actual_val.to_f64().unwrap_or(0.0) / denom_mv) * 1000.0).round() / 10.0 };
        let target_pct = targets.get(&ac).copied().unwrap_or(0.0);
        let drift_pct = ((actual_pct - target_pct) * 10.0).round() / 10.0;
        let delta_usd_f = if mv_f < 0.01 { 0.0 } else { ((target_pct - actual_pct) / 100.0 * mv_f).round() };
        let rebalance_delta_usd = Decimal::from(delta_usd_f as i64);
        let rebalance_action = if mv_f < 0.01 {
            "No Holdings".into()
        } else if drift_pct.abs() < 2.0 {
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
            let weight_pct = if mv_f < 0.01 { 0.0 } else { ((mv.to_f64().unwrap_or(0.0) / denom_mv) * 1000.0).round() / 10.0 };
            SectorBreakdown {
                sector,
                market_value: mv.round_dp(2),
                weight_pct,
            }
        })
        .collect();
    sector_breakdown.sort_by(|a, b| b.market_value.cmp(&a.market_value));

    // 12-Month Dividend Payout Calendar (Jan..Dec)
    const MONTH_NAMES: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut cal_buckets: Vec<Vec<DividendCalendarPayout>> = vec![Vec::new(); 12];
    let mut by_div_ticker: HashMap<String, (Decimal, String, String)> = HashMap::new();
    for h in &holdings {
        if h.est_annual_dividend <= Decimal::ZERO {
            continue;
        }
        let t = h.ticker.to_ascii_uppercase();
        let entry = by_div_ticker
            .entry(t)
            .or_insert((Decimal::ZERO, h.asset_class.clone(), h.sector.clone()));
        entry.0 += h.est_annual_dividend;
    }
    for (ticker, (ann_div, asset_class, sector)) in by_div_ticker {
        let ac_low = asset_class.to_ascii_lowercase();
        let sec_low = sector.to_ascii_lowercase();
        let is_monthly = ac_low.contains("bond")
            || ac_low.contains("fixed")
            || ac_low.contains("cash")
            || sec_low.contains("reit")
            || matches!(
                ticker.as_str(),
                "SPAXX" | "VMFXX" | "SGOV" | "BIL" | "BND" | "AGG" | "O" | "JEPI" | "JEPQ" | "SCHO"
            );
        if is_monthly {
            let per_mo = (ann_div / Decimal::from(12)).round_dp(2);
            for bucket in &mut cal_buckets {
                bucket.push(DividendCalendarPayout {
                    ticker: ticker.clone(),
                    amount: per_mo,
                    cadence: "Monthly".into(),
                });
            }
        } else {
            // Standard quarterly ETF/equity cycle: Mar (2), Jun (5), Sep (8), Dec (11)
            let per_q = (ann_div / Decimal::from(4)).round_dp(2);
            for m_idx in [2usize, 5, 8, 11] {
                cal_buckets[m_idx].push(DividendCalendarPayout {
                    ticker: ticker.clone(),
                    amount: per_q,
                    cadence: "Quarterly".into(),
                });
            }
        }
    }
    let dividend_calendar: Vec<DividendCalendarMonth> = cal_buckets
        .into_iter()
        .enumerate()
        .map(|(i, mut payouts)| {
            payouts.sort_by(|a, b| b.amount.cmp(&a.amount));
            let total_payout = payouts.iter().map(|p| p.amount).sum::<Decimal>().round_dp(2);
            DividendCalendarMonth {
                month_index: (i + 1) as u32,
                month_label: MONTH_NAMES[i].to_string(),
                total_payout,
                payouts,
            }
        })
        .collect();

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
        benchmark_has_live_data,
        top1_weight_pct,
        top3_weight_pct,
        hhi_score,
        concentration_warnings,
        volatility_pct,
        sharpe_ratio,
        max_drawdown_pct,
        beta_vs_spy,
        benchmark_series,
        dividend_calendar,
        drift_rows,
        sector_breakdown,
    })
}

#[cfg(test)]
mod v160_analytics_tests {
    use super::*;
    use mimirwell_core::{Account, AccountType, TaxBucket};

    #[test]
    fn analytics_no_nan_on_empty_and_computes_concentration_risk() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_allocation_target("US Equity", 60.0).unwrap();
        let empty = compute_portfolio_analytics(&db).unwrap();
        assert!(!empty.benchmark_has_live_data);
        assert_eq!(empty.benchmark_spy_ytd_pct, 0.0);
        assert!(empty.drift_rows.iter().all(|r| !r.actual_pct.is_nan() && !r.drift_pct.is_nan()));

        db.upsert_account(&Account {
            id: "inv1".into(), parent_id: None, name: "Brokerage".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Investments".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_holding("inv1", "VTI", "US Equity", "Broad", Decimal::from(100), Decimal::from(20000), Decimal::from(250), 0.03, 1.4).unwrap();
        let pop = compute_portfolio_analytics(&db).unwrap();
        assert_eq!(pop.top1_weight_pct, 100.0);
        assert_eq!(pop.hhi_score, 10_000.0);
    }
}
