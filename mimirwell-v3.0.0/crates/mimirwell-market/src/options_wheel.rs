use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionWheelTrade {
    pub symbol: String,
    pub strategy: String, // "csp" | "cc"
    #[serde(with = "rust_decimal::serde::float")]
    pub strike: Decimal,
    pub contracts: u32,
    pub dte: u32,
    #[serde(with = "rust_decimal::serde::float")]
    pub premium_collected: Decimal,
    pub status: String, // "open" | "expired" | "assigned" | "closed"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendYocHolding {
    pub symbol: String,
    #[serde(with = "rust_decimal::serde::float")]
    pub shares: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub avg_cost_basis: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub current_price: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub annual_dividend_per_share: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendYocRow {
    pub symbol: String,
    #[serde(with = "rust_decimal::serde::float")]
    pub annual_income: Decimal,
    pub current_yield_pct: f64,
    pub yield_on_cost_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionsWheelAndYocResult {
    #[serde(with = "rust_decimal::serde::float")]
    pub total_premium_collected: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub open_collateral_at_risk: Decimal,
    pub annualized_wheel_yield_pct: f64,
    #[serde(with = "rust_decimal::serde::float")]
    pub total_annual_dividends: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub combined_income_annualized: Decimal,
    pub dividend_rows: Vec<DividendYocRow>,
}

pub fn analyze_options_wheel_and_yoc(
    trades: &[OptionWheelTrade],
    dividends: &[DividendYocHolding],
) -> OptionsWheelAndYocResult {
    let hundred = Decimal::from(100);
    let mut total_premium = Decimal::ZERO;
    let mut open_collateral = Decimal::ZERO;
    let mut weighted_ann_sum = 0.0;
    let mut total_collateral = Decimal::ZERO;

    for t in trades {
        let prem = t.premium_collected.max(Decimal::ZERO);
        let collateral =
            t.strike.max(Decimal::ZERO) * hundred * Decimal::from(t.contracts.max(1));
        total_premium += prem;
        total_collateral += collateral;
        if t.status.eq_ignore_ascii_case("open") {
            open_collateral += collateral;
        }
        if collateral > Decimal::ZERO && t.dte > 0 {
            let prem_f = prem.to_f64().unwrap_or(0.0);
            let col_f = collateral.to_f64().unwrap_or(0.0);
            if col_f > 0.0 {
                let ann = (prem_f / col_f) * (365.0 / (t.dte as f64)) * 100.0;
                weighted_ann_sum += ann * col_f;
            }
        }
    }

    let total_col_f = total_collateral.to_f64().unwrap_or(0.0);
    let ann_wheel_yield = if total_col_f > 0.0 {
        weighted_ann_sum / total_col_f
    } else {
        0.0
    };

    let mut total_divs = Decimal::ZERO;
    let dividend_rows = dividends
        .iter()
        .map(|d| {
            let annual_income =
                (d.shares.max(Decimal::ZERO) * d.annual_dividend_per_share.max(Decimal::ZERO))
                    .round_dp(2);
            total_divs += annual_income;
            let div_f = d.annual_dividend_per_share.to_f64().unwrap_or(0.0);
            let price_f = d.current_price.to_f64().unwrap_or(0.0);
            let basis_f = d.avg_cost_basis.to_f64().unwrap_or(0.0);
            let current_yield_pct = if price_f > 0.0 {
                (div_f / price_f) * 100.0
            } else {
                0.0
            };
            let yield_on_cost_pct = if basis_f > 0.0 {
                (div_f / basis_f) * 100.0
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
        total_premium_collected: total_premium.round_dp(2),
        open_collateral_at_risk: open_collateral.round_dp(2),
        annualized_wheel_yield_pct: ann_wheel_yield,
        total_annual_dividends: total_divs.round_dp(2),
        combined_income_annualized: (total_premium + total_divs).round_dp(2),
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
                strike: Decimal::from(200),
                contracts: 1,
                dte: 30,
                premium_collected: Decimal::from(300),
                status: "open".into(),
            }],
            &[DividendYocHolding {
                symbol: "SCHD".into(),
                shares: Decimal::from(100),
                avg_cost_basis: Decimal::from(70),
                current_price: Decimal::from(84),
                annual_dividend_per_share: Decimal::new(280, 2),
            }],
        );
        assert_eq!(res.total_premium_collected, Decimal::from(300));
        assert_eq!(res.total_annual_dividends, Decimal::from(280));
        assert!((res.dividend_rows[0].yield_on_cost_pct - 4.0).abs() < 1e-6);
    }
}
