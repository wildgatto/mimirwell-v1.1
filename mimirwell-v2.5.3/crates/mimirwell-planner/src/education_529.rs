use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education529Child {
    pub name: String,
    pub current_age: u32,
    #[serde(default = "default_college_start")]
    pub college_start_age: u32,
    #[serde(default = "default_college_years")]
    pub years_in_college: u32,
    pub current_balance: f64,
    pub monthly_contribution: f64,
    pub annual_tuition_today: f64,
    #[serde(default)]
    pub account_opened_years_ago: u32,
    #[serde(default)]
    pub prior_roth_rollovers: f64,
}

fn default_college_start() -> u32 { 18 }
fn default_college_years() -> u32 { 4 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education529Input {
    pub children: Vec<Education529Child>,
    #[serde(default = "default_return_pct")]
    pub expected_return_pct: f64,
    #[serde(default = "default_tuition_infl")]
    pub tuition_inflation_pct: f64,
    #[serde(default = "default_state_tax")]
    pub state_tax_rate_pct: f64,
    #[serde(default = "default_deduction_cap")]
    pub annual_state_deduction_cap: f64,
    #[serde(default = "default_annual_roth_limit")]
    pub annual_roth_ira_limit: f64,
}

fn default_return_pct() -> f64 { 6.5 }
fn default_tuition_infl() -> f64 { 5.0 }
fn default_state_tax() -> f64 { 5.0 }
fn default_deduction_cap() -> f64 { 10_000.0 }
fn default_annual_roth_limit() -> f64 { 7_500.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education529YearPoint {
    pub child_age: u32,
    pub start_balance: f64,
    pub contribution: f64,
    pub tuition_draw: f64,
    pub end_balance: f64,
    pub roth_rollover_eligible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education529ChildResult {
    pub name: String,
    pub current_age: u32,
    pub years_to_college: u32,
    pub projected_balance_at_college: f64,
    pub projected_total_college_cost: f64,
    pub projected_ending_surplus: f64,
    pub funding_coverage_pct: f64,
    pub annual_state_tax_savings: f64,
    pub secure2_years_until_15yr_rule: u32,
    pub secure2_remaining_lifetime_cap: f64,
    pub secure2_max_rollover_from_surplus: f64,
    pub estimated_rollover_years: u32,
    pub schedule: Vec<Education529YearPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education529Result {
    pub children: Vec<Education529ChildResult>,
    pub total_current_balance: f64,
    pub total_projected_college_cost: f64,
    pub total_projected_surplus: f64,
    pub total_annual_state_tax_savings: f64,
    pub total_secure2_roth_capacity: f64,
}

pub fn analyze_education_529(input: &Education529Input) -> Education529Result {
    let ret = input.expected_return_pct / 100.0;
    let infl = input.tuition_inflation_pct / 100.0;
    let state_rate = input.state_tax_rate_pct / 100.0;
    let roth_annual = input.annual_roth_ira_limit.max(1.0);

    let mut results = Vec::with_capacity(input.children.len());
    let mut total_current_balance = 0.0;
    let mut total_projected_college_cost = 0.0;
    let mut total_projected_surplus = 0.0;
    let mut total_annual_state_tax_savings = 0.0;
    let mut total_secure2_roth_capacity = 0.0;

    for child in &input.children {
        total_current_balance += child.current_balance;
        let years_to_college = child.college_start_age.saturating_sub(child.current_age);
        let college_end_age = child.college_start_age + child.years_in_college;
        let horizon = college_end_age.saturating_sub(child.current_age).max(1);

        let mut bal = child.current_balance;
        let mut bal_at_college = bal;
        let mut total_cost = 0.0;
        let mut schedule = Vec::new();

        for yr in 0..horizon {
            let age = child.current_age + yr;
            if age == child.college_start_age {
                bal_at_college = bal;
            }
            let start_bal = bal;
            let in_college = age >= child.college_start_age && age < college_end_age;
            let contrib = if age < child.college_start_age {
                child.monthly_contribution * 12.0
            } else {
                0.0
            };
            let tuition_draw = if in_college {
                let cost = child.annual_tuition_today * (1.0 + infl).powi(yr as i32);
                total_cost += cost;
                cost
            } else {
                0.0
            };
            let after_cf = (start_bal + contrib - tuition_draw).max(0.0);
            bal = after_cf * (1.0 + ret);

            let seasoned = child.account_opened_years_ago + yr >= 15;
            schedule.push(Education529YearPoint {
                child_age: age,
                start_balance: start_bal.round(),
                contribution: contrib.round(),
                tuition_draw: tuition_draw.round(),
                end_balance: bal.round(),
                roth_rollover_eligible: seasoned,
            });
        }
        if years_to_college == 0 {
            bal_at_college = child.current_balance;
        }

        let annual_contrib = child.monthly_contribution * 12.0;
        let deductible = annual_contrib.min(input.annual_state_deduction_cap);
        let annual_state_tax_savings = (deductible * state_rate).round();

        let coverage_pct = if total_cost > 0.0 {
            ((bal_at_college / total_cost) * 100.0).min(200.0)
        } else {
            100.0
        };

        let secure2_years_until_15yr_rule = 15u32.saturating_sub(child.account_opened_years_ago);
        let remaining_cap = (35_000.0 - child.prior_roth_rollovers).max(0.0);
        let max_rollover = bal.min(remaining_cap);
        let est_years = if max_rollover > 0.0 {
            (max_rollover / roth_annual).ceil() as u32
        } else {
            0
        };

        total_projected_college_cost += total_cost.round();
        total_projected_surplus += bal.round();
        total_annual_state_tax_savings += annual_state_tax_savings;
        total_secure2_roth_capacity += max_rollover.round();

        results.push(Education529ChildResult {
            name: child.name.clone(),
            current_age: child.current_age,
            years_to_college,
            projected_balance_at_college: bal_at_college.round(),
            projected_total_college_cost: total_cost.round(),
            projected_ending_surplus: bal.round(),
            funding_coverage_pct: (coverage_pct * 10.0).round() / 10.0,
            annual_state_tax_savings,
            secure2_years_until_15yr_rule,
            secure2_remaining_lifetime_cap: remaining_cap.round(),
            secure2_max_rollover_from_surplus: max_rollover.round(),
            estimated_rollover_years: est_years,
            schedule,
        });
    }

    Education529Result {
        children: results,
        total_current_balance: total_current_balance.round(),
        total_projected_college_cost: total_projected_college_cost.round(),
        total_projected_surplus: total_projected_surplus.round(),
        total_annual_state_tax_savings: total_annual_state_tax_savings.round(),
        total_secure2_roth_capacity: total_secure2_roth_capacity.round(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn education_529_models_college_and_secure2_cap() {
        let res = analyze_education_529(&Education529Input {
            children: vec![Education529Child {
                name: "Child 1".into(),
                current_age: 10,
                college_start_age: 18,
                years_in_college: 4,
                current_balance: 80_000.0,
                monthly_contribution: 600.0,
                annual_tuition_today: 25_000.0,
                account_opened_years_ago: 9,
                prior_roth_rollovers: 0.0,
            }],
            expected_return_pct: 6.5,
            tuition_inflation_pct: 5.0,
            state_tax_rate_pct: 5.0,
            annual_state_deduction_cap: 10_000.0,
            annual_roth_ira_limit: 7_500.0,
        });
        assert_eq!(res.children.len(), 1);
        assert_eq!(res.children[0].secure2_years_until_15yr_rule, 6);
        assert_eq!(res.children[0].secure2_remaining_lifetime_cap, 35_000.0);
        assert!(res.children[0].projected_balance_at_college > 150_000.0);
    }
}
