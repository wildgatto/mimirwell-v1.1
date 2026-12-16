use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoldingWeightInput {
    pub ticker: String,
    pub market_value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnderlyingOverlapRow {
    pub underlying_ticker: String,
    pub effective_exposure_value: Decimal,
    pub effective_weight_pct: f64,
    pub contributing_etfs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtfFeeDragRow {
    pub ticker: String,
    pub market_value: Decimal,
    pub expense_ratio_bps: f64,
    pub annual_fee_dollars: Decimal,
    pub twenty_year_drag_dollars: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtfOverlapAndFeeReport {
    pub total_portfolio_value: Decimal,
    pub weighted_avg_expense_ratio_bps: f64,
    pub total_annual_fee_dollars: Decimal,
    pub total_twenty_year_fee_drag: Decimal,
    pub top_underlying_overlaps: Vec<UnderlyingOverlapRow>,
    pub fee_drag_breakdown: Vec<EtfFeeDragRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlhReplacementPair {
    pub sold_ticker: String,
    pub replacement_tickers: Vec<String>,
    pub asset_class: String,
    pub wash_sale_safe_rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashSweepRecommendation {
    pub account_name: String,
    pub idle_cash: Decimal,
    pub reserve_floor: Decimal,
    pub sweepable_excess: Decimal,
    pub target_ticker: String,
}

fn etf_constituents(ticker: &str) -> (&'static [(&'static str, f64)], f64) {
    match ticker.trim().to_uppercase().as_str() {
        "VTI" | "ITOT" | "SCHB" => (
            &[
                ("AAPL", 0.065),
                ("MSFT", 0.062),
                ("NVDA", 0.055),
                ("AMZN", 0.036),
                ("META", 0.024),
                ("GOOGL", 0.020),
            ],
            3.0, // 0.03% = 3 bps
        ),
        "VOO" | "SPY" | "IVV" => (
            &[
                ("AAPL", 0.071),
                ("MSFT", 0.068),
                ("NVDA", 0.061),
                ("AMZN", 0.039),
                ("META", 0.026),
                ("GOOGL", 0.022),
            ],
            if ticker.eq_ignore_ascii_case("SPY") { 9.45 } else { 3.0 },
        ),
        "QQQ" | "QQQM" => (
            &[
                ("AAPL", 0.089),
                ("MSFT", 0.082),
                ("NVDA", 0.078),
                ("AMZN", 0.052),
                ("META", 0.048),
                ("GOOGL", 0.046),
            ],
            if ticker.eq_ignore_ascii_case("QQQ") { 20.0 } else { 15.0 },
        ),
        "VXUS" | "IXUS" => (
            &[("TSM", 0.025), ("ASML", 0.015), ("SAP", 0.012), ("NVO", 0.014)],
            7.0,
        ),
        "BND" | "AGG" => (&[("UST", 0.42), ("MBS", 0.26), ("CORP", 0.24)], 3.0),
        _ => (&[], 0.0),
    }
}

pub fn analyze_etf_overlap_and_fees(holdings: &[HoldingWeightInput]) -> EtfOverlapAndFeeReport {
    let total_val: Decimal = holdings.iter().map(|h| h.market_value.max(Decimal::ZERO)).sum();
    let total_f64 = total_val.to_f64().unwrap_or(0.0);

    let mut underlying_map: HashMap<String, (f64, Vec<String>)> = HashMap::new();
    let mut fee_rows = Vec::new();
    let mut total_annual_fee = 0.0_f64;
    let mut total_20yr_drag = 0.0_f64;

    for h in holdings {
        let mv = h.market_value.max(Decimal::ZERO);
        let mv_f64 = mv.to_f64().unwrap_or(0.0);
        if mv_f64 <= 0.0 {
            continue;
        }
        let upper = h.ticker.trim().to_uppercase();
        let (weights, bps) = etf_constituents(&upper);

        if weights.is_empty() {
            let entry = underlying_map.entry(upper.clone()).or_insert((0.0, Vec::new()));
            entry.0 += mv_f64;
            if !entry.1.contains(&upper) {
                entry.1.push(upper.clone());
            }
        } else {
            for &(u, w) in weights {
                let entry = underlying_map.entry(u.to_string()).or_insert((0.0, Vec::new()));
                entry.0 += mv_f64 * w;
                if !entry.1.contains(&upper) {
                    entry.1.push(upper.clone());
                }
            }
        }

        let er = bps / 10_000.0;
        let annual_fee = mv_f64 * er;
        // 20-year compounded drag at 7% gross return
        let gross_fv = mv_f64 * 1.07_f64.powi(20);
        let net_fv = mv_f64 * (1.07_f64 - er).powi(20);
        let drag_20 = (gross_fv - net_fv).max(0.0);

        total_annual_fee += annual_fee;
        total_20yr_drag += drag_20;

        fee_rows.push(EtfFeeDragRow {
            ticker: upper,
            market_value: mv,
            expense_ratio_bps: bps,
            annual_fee_dollars: Decimal::from_f64_retain((annual_fee * 100.0).round() / 100.0)
                .unwrap_or(Decimal::ZERO),
            twenty_year_drag_dollars: Decimal::from_f64_retain((drag_20 * 100.0).round() / 100.0)
                .unwrap_or(Decimal::ZERO),
        });
    }

    let mut overlaps: Vec<UnderlyingOverlapRow> = underlying_map
        .into_iter()
        .map(|(u, (exp, mut etfs))| {
            etfs.sort();
            let wt = if total_f64 > 0.0 {
                (exp / total_f64) * 100.0
            } else {
                0.0
            };
            UnderlyingOverlapRow {
                underlying_ticker: u,
                effective_exposure_value: Decimal::from_f64_retain((exp * 100.0).round() / 100.0)
                    .unwrap_or(Decimal::ZERO),
                effective_weight_pct: (wt * 100.0).round() / 100.0,
                contributing_etfs: etfs,
            }
        })
        .collect();
    overlaps.sort_by(|a, b| {
        b.effective_exposure_value
            .cmp(&a.effective_exposure_value)
    });
    overlaps.truncate(12);

    let weighted_bps = if total_f64 > 0.0 {
        ((total_annual_fee / total_f64) * 10_000.0 * 100.0).round() / 100.0
    } else {
        0.0
    };

    EtfOverlapAndFeeReport {
        total_portfolio_value: total_val,
        weighted_avg_expense_ratio_bps: weighted_bps,
        total_annual_fee_dollars: Decimal::from_f64_retain(
            (total_annual_fee * 100.0).round() / 100.0,
        )
        .unwrap_or(Decimal::ZERO),
        total_twenty_year_fee_drag: Decimal::from_f64_retain(
            (total_20yr_drag * 100.0).round() / 100.0,
        )
        .unwrap_or(Decimal::ZERO),
        top_underlying_overlaps: overlaps,
        fee_drag_breakdown: fee_rows,
    }
}

pub fn get_tlh_replacement_pairs(sold_ticker: &str) -> Option<TlhReplacementPair> {
    match sold_ticker.trim().to_uppercase().as_str() {
        "VTI" => Some(TlhReplacementPair {
            sold_ticker: "VTI".to_string(),
            replacement_tickers: vec!["ITOT".to_string(), "SCHB".to_string()],
            asset_class: "US Total Stock Market".to_string(),
            wash_sale_safe_rationale: "Tracks CRSP US Total Market vs S&P/Dow Jones indices."
                .to_string(),
        }),
        "ITOT" => Some(TlhReplacementPair {
            sold_ticker: "ITOT".to_string(),
            replacement_tickers: vec!["VTI".to_string(), "SCHB".to_string()],
            asset_class: "US Total Stock Market".to_string(),
            wash_sale_safe_rationale: "Distinct index provider from CRSP/Dow Jones.".to_string(),
        }),
        "SCHB" => Some(TlhReplacementPair {
            sold_ticker: "SCHB".to_string(),
            replacement_tickers: vec!["VTI".to_string(), "ITOT".to_string()],
            asset_class: "US Total Stock Market".to_string(),
            wash_sale_safe_rationale: "Distinct index provider from CRSP/S&P.".to_string(),
        }),
        "VXUS" => Some(TlhReplacementPair {
            sold_ticker: "VXUS".to_string(),
            replacement_tickers: vec!["IXUS".to_string()],
            asset_class: "International Developed + EM".to_string(),
            wash_sale_safe_rationale: "FTSE Global All Cap ex US vs MSCI ACWI ex USA IMI."
                .to_string(),
        }),
        "IXUS" => Some(TlhReplacementPair {
            sold_ticker: "IXUS".to_string(),
            replacement_tickers: vec!["VXUS".to_string()],
            asset_class: "International Developed + EM".to_string(),
            wash_sale_safe_rationale: "MSCI ACWI ex USA IMI vs FTSE Global All Cap ex US."
                .to_string(),
        }),
        _ => None,
    }
}

pub fn evaluate_cash_sweep_rules(
    accounts: &[(String, Decimal)],
    reserve_floor: Decimal,
    target_ticker: &str,
) -> Vec<CashSweepRecommendation> {
    accounts
        .iter()
        .filter_map(|(name, cash)| {
            let excess = *cash - reserve_floor;
            if excess > Decimal::ZERO {
                Some(CashSweepRecommendation {
                    account_name: name.clone(),
                    idle_cash: *cash,
                    reserve_floor,
                    sweepable_excess: excess,
                    target_ticker: target_ticker.to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etf_overlap_detects_aapl_across_vti_qqq_and_direct() {
        let report = analyze_etf_overlap_and_fees(&[
            HoldingWeightInput {
                ticker: "VTI".to_string(),
                market_value: Decimal::new(100_000, 0),
            },
            HoldingWeightInput {
                ticker: "QQQ".to_string(),
                market_value: Decimal::new(50_000, 0),
            },
            HoldingWeightInput {
                ticker: "AAPL".to_string(),
                market_value: Decimal::new(10_000, 0),
            },
        ]);
        let aapl = report
            .top_underlying_overlaps
            .iter()
            .find(|r| r.underlying_ticker == "AAPL")
            .expect("AAPL overlap");
        assert_eq!(aapl.contributing_etfs, vec!["AAPL", "QQQ", "VTI"]);
        assert!(report.total_twenty_year_fee_drag > Decimal::ZERO);
    }

    #[test]
    fn tlh_pairs_and_cash_sweep_work() {
        let pair = get_tlh_replacement_pairs("VTI").expect("VTI pair");
        assert_eq!(pair.replacement_tickers, vec!["ITOT", "SCHB"]);
        let vxus = get_tlh_replacement_pairs("VXUS").expect("VXUS pair");
        assert_eq!(vxus.replacement_tickers, vec!["IXUS"]);

        let sweeps = evaluate_cash_sweep_rules(
            &[("Brokerage".to_string(), Decimal::new(25_000, 0))],
            Decimal::new(10_000, 0),
            "SGOV",
        );
        assert_eq!(sweeps.len(), 1);
        assert_eq!(sweeps[0].sweepable_excess, Decimal::new(15_000, 0));
    }
}
