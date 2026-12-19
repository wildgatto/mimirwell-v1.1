use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineMilestone {
    pub age: u32,
    pub label: String,
    /// Positive = cash inflow (e.g. inheritance/downsize), Negative = cash outflow (e.g. home purchase/sabbatical)
    pub net_cashflow: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifetimeTimelineInput {
    pub current_age: u32,
    pub retirement_age: u32,
    pub life_expectancy: u32,
    pub current_portfolio: Decimal,
    pub annual_salary: Decimal,
    pub annual_spending: Decimal,
    pub ss_start_age: u32,
    pub ss_annual_benefit: Decimal,
    pub rmd_start_age: u32,
    pub filing_status: String,
    pub current_state: String,
    pub relocate_state: Option<String>,
    pub relocate_age: Option<u32>,
    pub expected_return_pct: f64,
    pub inflation_pct: f64,
    pub use_guyton_klinger: bool,
    pub milestones: Vec<TimelineMilestone>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifetimeYearRow {
    pub age: u32,
    pub calendar_year: u32,
    pub salary_income: Decimal,
    pub ss_income: Decimal,
    pub portfolio_withdrawal: Decimal,
    pub rmd_amount: Decimal,
    pub milestone_cashflow: Decimal,
    pub federal_tax: Decimal,
    pub state_tax: Decimal,
    pub effective_tax_rate_pct: f64,
    pub marginal_bracket_pct: f64,
    pub ending_portfolio: Decimal,
    pub guardrail_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CohortStressResult {
    pub cohort_name: String,
    pub start_year: u32,
    pub survived_to_end: bool,
    pub depletion_age: Option<u32>,
    pub ending_portfolio: Decimal,
    pub worst_drawdown_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTaxArbitrage {
    pub from_state: String,
    pub to_state: String,
    pub relocate_age: u32,
    pub cumulative_state_tax_from: Decimal,
    pub cumulative_state_tax_to: Decimal,
    pub lifetime_tax_savings: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifetimeTimelineResult {
    pub rows: Vec<LifetimeYearRow>,
    pub cohort_stress_tests: Vec<CohortStressResult>,
    pub state_tax_arbitrage: Option<StateTaxArbitrage>,
    pub projected_ending_portfolio: Decimal,
    pub total_lifetime_federal_tax: Decimal,
    pub total_lifetime_state_tax: Decimal,
}

fn state_effective_rate(state: &str) -> f64 {
    match state.trim().to_uppercase().as_str() {
        "CA" => 0.093,
        "NY" => 0.0685,
        "NJ" => 0.0637,
        "MA" => 0.05,
        "IL" => 0.0495,
        "CO" => 0.044,
        "FL" | "TX" | "WA" | "NV" | "WY" | "SD" | "AK" | "TN" | "NH" => 0.0,
        _ => 0.045,
    }
}

fn estimate_federal_tax(taxable_income: f64, filing_status: &str) -> (f64, f64) {
    let is_mfj = filing_status.eq_ignore_ascii_case("MFJ");
    let std_ded = if is_mfj { 30_000.0 } else { 15_000.0 };
    let ti = (taxable_income - std_ded).max(0.0);
    let brackets: &[(f64, f64)] = if is_mfj {
        &[
            (23_850.0, 0.10),
            (96_950.0, 0.12),
            (206_700.0, 0.22),
            (394_600.0, 0.24),
            (501_050.0, 0.32),
            (751_600.0, 0.35),
            (f64::INFINITY, 0.37),
        ]
    } else {
        &[
            (11_925.0, 0.10),
            (48_475.0, 0.12),
            (103_350.0, 0.22),
            (197_300.0, 0.24),
            (250_525.0, 0.32),
            (626_350.0, 0.35),
            (f64::INFINITY, 0.37),
        ]
    };

    let mut tax = 0.0;
    let mut prev = 0.0;
    let mut marginal = 0.10;
    for &(cap, rate) in brackets {
        if ti > prev {
            let slice = (ti.min(cap) - prev).max(0.0);
            tax += slice * rate;
            marginal = rate;
            prev = cap;
        } else {
            break;
        }
    }
    (tax, marginal * 100.0)
}

fn to_dec(val: f64) -> Decimal {
    Decimal::from_f64(val.round()).unwrap_or(Decimal::ZERO)
}

fn run_single_path(
    input: &LifetimeTimelineInput,
    return_sequence: Option<&[f64]>,
    override_state: Option<&str>,
) -> (Vec<LifetimeYearRow>, Option<u32>, f64) {
    let start_year = 2026u32;
    let end_age = input.life_expectancy.max(input.current_age + 1).min(105);
    let mut portfolio = input.current_portfolio.to_f64().unwrap_or(0.0).max(0.0);
    let mut spending = input.annual_spending.to_f64().unwrap_or(0.0).max(0.0);
    let base_salary = input.annual_salary.to_f64().unwrap_or(0.0).max(0.0);
    let base_ss = input.ss_annual_benefit.to_f64().unwrap_or(0.0).max(0.0);
    let infl = (input.inflation_pct / 100.0).clamp(0.0, 0.12);
    let default_ret = (input.expected_return_pct / 100.0).clamp(-0.5, 0.30);

    let mut rows = Vec::new();
    let mut depletion_age = None;
    let mut peak_portfolio = portfolio;
    let mut worst_drawdown_pct = 0.0_f64;

    for idx in 0..=(end_age - input.current_age) {
        let age = input.current_age + idx;
        let cal_year = start_year + idx;
        let infl_factor = (1.0 + infl).powi(idx as i32);

        if idx > 0 {
            spending *= 1.0 + infl;
        }

        let salary = if age < input.retirement_age {
            base_salary * infl_factor
        } else {
            0.0
        };
        let ss = if age >= input.ss_start_age {
            base_ss * infl_factor
        } else {
            0.0
        };
        let milestone_cf: f64 = input
            .milestones
            .iter()
            .filter(|m| m.age == age)
            .map(|m| m.net_cashflow.to_f64().unwrap_or(0.0))
            .sum();

        let rmd = if age >= input.rmd_start_age && portfolio > 0.0 {
            let divisor = (115.0 - age as f64).max(8.0);
            portfolio / divisor
        } else {
            0.0
        };

        let mut guardrail_action = "None".to_string();
        let mut adjusted_spending = spending;
        if input.use_guyton_klinger && age >= input.retirement_age && portfolio > 0.0 {
            let wr = spending / portfolio;
            if wr > 0.055 {
                adjusted_spending *= 0.90;
                guardrail_action = "Cut 10%".to_string();
            } else if wr < 0.032 {
                adjusted_spending *= 1.10;
                guardrail_action = "Raise 10%".to_string();
            }
        }

        let needed_from_portfolio =
            (adjusted_spending - salary - ss - milestone_cf).max(0.0);
        let withdrawal = needed_from_portfolio.max(rmd).min(portfolio);

        let taxable_income = salary + withdrawal + ss * 0.85;
        let (fed_tax, marginal_pct) = estimate_federal_tax(taxable_income, &input.filing_status);

        let active_state = if let Some(ov) = override_state {
            ov
        } else if let (Some(rel_state), Some(rel_age)) =
            (&input.relocate_state, input.relocate_age)
        {
            if age >= rel_age {
                rel_state.as_str()
            } else {
                input.current_state.as_str()
            }
        } else {
            input.current_state.as_str()
        };
        let st_tax = (taxable_income - ss * 0.85).max(0.0) * state_effective_rate(active_state);
        let eff_rate = if taxable_income > 0.0 {
            ((fed_tax + st_tax) / taxable_income) * 100.0
        } else {
            0.0
        };

        let ret = return_sequence
            .map(|seq| seq[idx as usize % seq.len()])
            .unwrap_or(default_ret);
        let surplus = (salary + ss + milestone_cf - adjusted_spending - fed_tax - st_tax).max(0.0);
        portfolio = ((portfolio - withdrawal + surplus) * (1.0 + ret)).max(0.0);

        if portfolio > peak_portfolio {
            peak_portfolio = portfolio;
        } else if peak_portfolio > 0.0 {
            let dd = ((peak_portfolio - portfolio) / peak_portfolio) * 100.0;
            if dd > worst_drawdown_pct {
                worst_drawdown_pct = dd;
            }
        }

        if portfolio <= 0.0 && depletion_age.is_none() {
            depletion_age = Some(age);
        }

        rows.push(LifetimeYearRow {
            age,
            calendar_year: cal_year,
            salary_income: to_dec(salary),
            ss_income: to_dec(ss),
            portfolio_withdrawal: to_dec(withdrawal),
            rmd_amount: to_dec(rmd),
            milestone_cashflow: to_dec(milestone_cf),
            federal_tax: to_dec(fed_tax),
            state_tax: to_dec(st_tax),
            effective_tax_rate_pct: (eff_rate * 10.0).round() / 10.0,
            marginal_bracket_pct: marginal_pct,
            ending_portfolio: to_dec(portfolio),
            guardrail_action,
        });
    }

    (rows, depletion_age, (worst_drawdown_pct * 10.0).round() / 10.0)
}

pub fn simulate_lifetime_timeline(input: &LifetimeTimelineInput) -> LifetimeTimelineResult {
    let (rows, _, _) = run_single_path(input, None, None);

    // Historical Sequence-of-Returns stress cohorts (first 10-12 years of real returns, then 6.5% nominal)
    let cohorts: &[(&str, u32, &[f64])] = &[
        (
            "1929 Great Depression",
            1929,
            &[-0.08, -0.25, -0.43, -0.08, 0.50, 0.01, 0.46, 0.32, -0.35, 0.29, 0.065],
        ),
        (
            "1966 Stagflation",
            1966,
            &[-0.10, 0.20, 0.08, -0.09, 0.01, 0.11, 0.15, -0.17, -0.29, 0.31, 0.065],
        ),
        (
            "1973 Oil Shock",
            1973,
            &[-0.17, -0.29, 0.31, 0.19, -0.09, 0.04, 0.12, 0.25, -0.07, 0.16, 0.065],
        ),
        (
            "2000 Dot-Com Bust",
            2000,
            &[-0.09, -0.12, -0.22, 0.26, 0.09, 0.03, 0.14, 0.04, -0.37, 0.23, 0.065],
        ),
        (
            "2008 Global Financial Crisis",
            2008,
            &[-0.37, 0.23, 0.13, 0.00, 0.13, 0.30, 0.11, -0.01, 0.10, 0.19, 0.065],
        ),
    ];

    let cohort_stress_tests = cohorts
        .iter()
        .map(|&(name, start_yr, seq)| {
            let (c_rows, dep_age, dd) = run_single_path(input, Some(seq), None);
            let ending = c_rows
                .last()
                .map(|r| r.ending_portfolio)
                .unwrap_or(Decimal::ZERO);
            CohortStressResult {
                cohort_name: name.to_string(),
                start_year: start_yr,
                survived_to_end: dep_age.is_none(),
                depletion_age: dep_age,
                ending_portfolio: ending,
                worst_drawdown_pct: dd,
            }
        })
        .collect();

    let state_tax_arbitrage = if let (Some(to_st), Some(rel_age)) =
        (&input.relocate_state, input.relocate_age)
    {
        let (from_rows, _, _) = run_single_path(input, None, Some(&input.current_state));
        let (to_rows, _, _) = run_single_path(input, None, None);
        let cum_from: Decimal = from_rows.iter().map(|r| r.state_tax).sum();
        let cum_to: Decimal = to_rows.iter().map(|r| r.state_tax).sum();
        Some(StateTaxArbitrage {
            from_state: input.current_state.clone(),
            to_state: to_st.clone(),
            relocate_age: rel_age,
            cumulative_state_tax_from: cum_from,
            cumulative_state_tax_to: cum_to,
            lifetime_tax_savings: cum_from - cum_to,
        })
    } else {
        None
    };

    let projected_ending_portfolio = rows
        .last()
        .map(|r| r.ending_portfolio)
        .unwrap_or(Decimal::ZERO);
    let total_lifetime_federal_tax: Decimal = rows.iter().map(|r| r.federal_tax).sum();
    let total_lifetime_state_tax: Decimal = rows.iter().map(|r| r.state_tax).sum();

    LifetimeTimelineResult {
        rows,
        cohort_stress_tests,
        state_tax_arbitrage,
        projected_ending_portfolio,
        total_lifetime_federal_tax,
        total_lifetime_state_tax,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifetime_timeline_projects_to_95_and_computes_state_arbitrage() {
        let input = LifetimeTimelineInput {
            current_age: 45,
            retirement_age: 60,
            life_expectancy: 95,
            current_portfolio: Decimal::new(1_500_000, 0),
            annual_salary: Decimal::new(180_000, 0),
            annual_spending: Decimal::new(95_000, 0),
            ss_start_age: 67,
            ss_annual_benefit: Decimal::new(36_000, 0),
            rmd_start_age: 73,
            filing_status: "MFJ".to_string(),
            current_state: "CA".to_string(),
            relocate_state: Some("FL".to_string()),
            relocate_age: Some(60),
            expected_return_pct: 6.5,
            inflation_pct: 2.5,
            use_guyton_klinger: true,
            milestones: vec![TimelineMilestone {
                age: 55,
                label: "Sabbatical".to_string(),
                net_cashflow: Decimal::new(-40_000, 0),
            }],
        };

        let res = simulate_lifetime_timeline(&input);
        assert_eq!(res.rows.len(), 51);
        assert_eq!(res.cohort_stress_tests.len(), 5);
        let arb = res.state_tax_arbitrage.expect("state arbitrage");
        assert!(arb.lifetime_tax_savings > Decimal::ZERO);
    }
}
