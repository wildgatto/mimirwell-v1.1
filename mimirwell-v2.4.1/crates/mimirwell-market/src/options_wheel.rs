use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionWheelTrade {
    pub symbol: String,
    pub strategy: String, // "csp" | "cc"
    pub strike: f64,
    pub contracts: u32,
    pub dte: u32,
    pub premium_collected: f64,
    pub status: String, // "open" | "expired" | "assigned" | "closed"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendYocHolding {
    pub symbol: String,
    pub shares: f64,
    pub avg_cost_basis: f64,
    pub current_price: f64,
    pub annual_dividend_per_share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendYocRow {
    pub symbol: String,
    pub annual_income: f64,
    pub current_yield_pct: f64,
    pub yield_on_cost_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionsWheelAndYocResult {
    pub total_premium_collected: f64,
    pub open_collateral_at_risk: f64,
    pub annualized_wheel_yield_pct: f64,
    pub total_annual_dividends: f64,
    pub combined_income_annualized: f64,
    pub dividend_rows: Vec<DividendYocRow>,
}

pub fn analyze_options_wheel_and_yoc(
    trades: &[OptionWheelTrade],
    dividends: &[DividendYocHolding],
) -> OptionsWheelAndYocResult {
    let mut total_premium = 0.0;
    let mut open_collateral = 0.0;
    let mut weighted_ann_sum = 0.0;

    for t in trades {
        let prem = t.premium_collected.max(0.0);
        let collateral = t.strike.max(0.0) * 100.0 * (t.contracts.max(1) as f64);
        total_premium += prem;
        if t.status.eq_ignore_ascii_case("open") {
            open_collateral += collateral;
        }
        if collateral > 0.0 && t.dte > 0 {
            let ann = (prem / collateral) * (365.0 / (t.dte as f64)) * 100.0;
            weighted_ann_sum += ann * collateral;
        }
    }

    let total_collateral: f64 = trades
        .iter()
        .map(|t| t.strike.max(0.0) * 100.0 * (t.contracts.max(1) as f64))
        .sum();
    let ann_wheel_yield = if total_collateral > 0.0 {
        weighted_ann_sum / total_collateral
    } else {
        0.0
    };

    let mut total_divs = 0.0;
    let dividend_rows = dividends
        .iter()
        .map(|d| {
            let annual_income = d.shares.max(0.0) * d.annual_dividend_per_share.max(0.0);
            total_divs += annual_income;
            let current_yield_pct = if d.current_price > 0.0 {
                (d.annual_dividend_per_share / d.current_price) * 100.0
            } else {
                0.0
            };
            let yield_on_cost_pct = if d.avg_cost_basis > 0.0 {
                (d.annual_dividend_per_share / d.avg_cost_basis) * 100.0
            } else {
                0.0
            };
            DividendYocRow {
                symbol: d.symbol.clone(),
                annual_income,
                current_yield_pct,
                yield_on_cost_pct,
            }
        })
        .collect();

    OptionsWheelAndYocResult {
        total_premium_collected: total_premium,
        open_collateral_at_risk: open_collateral,
        annualized_wheel_yield_pct: ann_wheel_yield,
        total_annual_dividends: total_divs,
        combined_income_annualized: total_premium + total_divs,
        dividend_rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_wheel_yield_and_yoc() {
        let res = analyze_options_wheel_and_yoc(
            &[OptionWheelTrade {
                symbol: "AAPL".into(),
                strategy: "csp".into(),
                strike: 200.0,
                contracts: 1,
                dte: 30,
                premium_collected: 300.0,
                status: "open".into(),
            }],
            &[DividendYocHolding {
                symbol: "SCHD".into(),
                shares: 100.0,
                avg_cost_basis: 70.0,
                current_price: 84.0,
                annual_dividend_per_share: 2.80,
            }],
        );
        assert!((res.total_premium_collected - 300.0).abs() < 1e-6);
        assert!((res.total_annual_dividends - 280.0).abs() < 1e-6);
        assert!((res.dividend_rows[0].yield_on_cost_pct - 4.0).abs() < 1e-6);
    }
}
