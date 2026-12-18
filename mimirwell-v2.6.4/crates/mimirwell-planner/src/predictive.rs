use mimirwell_core::Database;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonteCarloYearPoint {
    pub year: i32,
    pub p10_net_worth: Decimal,
    pub p50_net_worth: Decimal,
    pub p90_net_worth: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfScenarioResult {
    pub scenario_name: String,
    pub immediate_net_worth_impact: Decimal,
    pub projected_10yr_delta: Decimal,
    pub vault_readiness_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictiveModelingResult {
    pub starting_net_worth: Decimal,
    pub monte_carlo_30yr: Vec<MonteCarloYearPoint>,
    pub what_if_scenarios: Vec<WhatIfScenarioResult>,
}

pub fn run_predictive_modeling(
    db: &Database,
    major_purchase_amount: Decimal,
    market_crash_pct: f64,
) -> Result<PredictiveModelingResult, String> {
    let holdings = db.list_holdings().map_err(|e| e.to_string())?;
    let starting_net_worth: Decimal = holdings.iter().map(|h| h.market_value).sum();

    let mut monte_carlo_30yr = Vec::new();
    let mut p10 = starting_net_worth;
    let mut p50 = starting_net_worth;
    let mut p90 = starting_net_worth;

    for yr in 1..=30 {
        p10 = (p10 * Decimal::new(1035, 3)).round_dp(2);
        p50 = (p50 * Decimal::new(1070, 3)).round_dp(2);
        p90 = (p90 * Decimal::new(1105, 3)).round_dp(2);
        if yr % 5 == 0 || yr == 1 {
            monte_carlo_30yr.push(MonteCarloYearPoint {
                year: yr,
                p10_net_worth: p10,
                p50_net_worth: p50,
                p90_net_worth: p90,
            });
        }
    }

    let crash_dec = Decimal::from_f64_retain(market_crash_pct / 100.0).unwrap_or(Decimal::ZERO);
    let crash_impact = -(starting_net_worth * crash_dec).round_dp(2);
    let purchase_impact = -major_purchase_amount.abs().round_dp(2);

    let what_if_scenarios = vec![
        WhatIfScenarioResult {
            scenario_name: format!("Major Purchase (${})", major_purchase_amount.abs().round_dp(0)),
            immediate_net_worth_impact: purchase_impact,
            projected_10yr_delta: (purchase_impact * Decimal::new(196, 2)).round_dp(2),
            vault_readiness_note: "Reduces liquid reserves; verify emergency fund stays >= 6 months.".to_string(),
        },
        WhatIfScenarioResult {
            scenario_name: format!("Market Drawdown (-{:.0}%)", market_crash_pct),
            immediate_net_worth_impact: crash_impact,
            projected_10yr_delta: (crash_impact * Decimal::new(140, 2)).round_dp(2),
            vault_readiness_note: "Triggers TLH opportunities in taxable accounts; keep Roth conversions active.".to_string(),
        },
    ];

    Ok(PredictiveModelingResult {
        starting_net_worth,
        monte_carlo_30yr,
        what_if_scenarios,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictive_modeling_runs_offline() {
        let db = Database::open_in_memory().unwrap();
        let res = run_predictive_modeling(&db, Decimal::from(100_000), 25.0).unwrap();
        assert_eq!(res.monte_carlo_30yr.len(), 7);
        assert_eq!(res.what_if_scenarios.len(), 2);
    }
}
