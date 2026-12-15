use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WealthMemoInput {
    pub period_label: String,
    pub net_worth: f64,
    pub liquid_net_worth: f64,
    pub monthly_income: f64,
    pub monthly_spending: f64,
    pub savings_rate_pct: f64,
    pub top_spending_category: String,
    pub top_spending_amount: f64,
    pub cash_runway_months: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WealthMemoResult {
    pub title: String,
    pub executive_summary: String,
    pub highlights: Vec<String>,
    pub action_items: Vec<String>,
}

pub fn generate_executive_wealth_memo(input: &WealthMemoInput) -> WealthMemoResult {
    let net_surplus = input.monthly_income - input.monthly_spending;
    let status = if input.savings_rate_pct >= 25.0 {
        "Strong Wealth Velocity"
    } else if input.savings_rate_pct >= 10.0 {
        "Steady Accumulation"
    } else {
        "Cash-Flow Tightening Recommended"
    };

    let executive_summary = format!(
        "{} — Net worth stands at ${:.0} (${:.0} liquid). Monthly surplus is ${:.0} ({:.1}% savings rate) with {:.1} months of cash runway. Status: {}.",
        input.period_label,
        input.net_worth,
        input.liquid_net_worth,
        net_surplus,
        input.savings_rate_pct,
        input.cash_runway_months,
        status
    );

    let highlights = vec![
        format!("Net Worth: ${:.0} | Liquid NW: ${:.0}", input.net_worth, input.liquid_net_worth),
        format!("Monthly Cash Flow: +${:.0} in / -${:.0} out (Net ${:.0})", input.monthly_income, input.monthly_spending, net_surplus),
        format!("Top Expense Category: {} (${:.0})", input.top_spending_category, input.top_spending_amount),
    ];

    let mut action_items = Vec::new();
    if input.cash_runway_months < 6.0 {
        action_items.push("Build liquid cash reserves toward a 6-month emergency runway.".to_string());
    }
    if input.savings_rate_pct < 20.0 {
        action_items.push(format!("Review {} (${:.0}/mo) to lift savings rate above 20%.", input.top_spending_category, input.top_spending_amount));
    }
    if action_items.is_empty() {
        action_items.push("Deploy excess monthly surplus into tax-advantaged or target-allocation buckets.".to_string());
    }

    WealthMemoResult {
        title: format!("Executive Wealth Memo — {}", input.period_label),
        executive_summary,
        highlights,
        action_items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_grounded_memo() {
        let memo = generate_executive_wealth_memo(&WealthMemoInput {
            period_label: "2026-12".into(),
            net_worth: 1_250_000.0,
            liquid_net_worth: 850_000.0,
            monthly_income: 15_000.0,
            monthly_spending: 9_000.0,
            savings_rate_pct: 40.0,
            top_spending_category: "Housing".into(),
            top_spending_amount: 3_200.0,
            cash_runway_months: 8.5,
        });
        assert!(memo.executive_summary.contains("Strong Wealth Velocity"));
        assert_eq!(memo.highlights.len(), 3);
    }
}
