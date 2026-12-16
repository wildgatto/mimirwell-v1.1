use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiTrackerInput {
    pub liquid_investable_net_worth: f64,
    pub annual_spending: f64,
    pub annual_income: f64,
    pub swr_pct: f64,            // e.g. 4.0 (3.25 - 4.5)
    pub expected_real_return_pct: f64, // e.g. 5.5
    pub current_age: u32,
    pub target_retirement_age: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiSensitivityRow {
    pub label: String,
    pub savings_rate_pct: f64,
    pub annual_savings: f64,
    pub years_to_regular_fi: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiTrackerResult {
    pub lean_fi_number: f64,
    pub regular_fi_number: f64,
    pub fat_fi_number: f64,
    pub coast_fi_number: f64,
    pub lean_fi_pct: f64,
    pub regular_fi_pct: f64,
    pub fat_fi_pct: f64,
    pub coast_fi_pct: f64,
    pub coast_fi_reached: bool,
    pub current_annual_savings: f64,
    pub current_savings_rate_pct: f64,
    pub years_to_regular_fi: f64,
    pub sensitivity: Vec<FiSensitivityRow>,
}

fn years_to_target(current_nw: f64, annual_save: f64, target: f64, real_r: f64) -> f64 {
    if current_nw >= target {
        return 0.0;
    }
    if annual_save <= 0.0 && real_r <= 0.0 {
        return 99.0;
    }
    let mut bal = current_nw.max(0.0);
    for yr in 1..=60 {
        bal = bal * (1.0 + real_r) + annual_save;
        if bal >= target {
            return yr as f64;
        }
    }
    60.0
}

pub fn analyze_fi_tracker(input: &FiTrackerInput) -> FiTrackerResult {
    let swr = (input.swr_pct / 100.0).clamp(0.025, 0.06);
    let r = (input.expected_real_return_pct / 100.0).clamp(0.01, 0.12);
    let spend = input.annual_spending.max(1_000.0);
    let income = input.annual_income.max(spend);
    let nw = input.liquid_investable_net_worth.max(0.0);

    let regular_fi = (spend / swr).round();
    let lean_fi = ((spend * 0.75) / swr).round();
    let fat_fi = ((spend * 1.50) / swr).round();
    let yrs_to_retire = input.target_retirement_age.saturating_sub(input.current_age) as i32;
    let coast_fi = (regular_fi / (1.0 + r).powi(yrs_to_retire)).round();

    let pct = |target: f64| ((nw / target.max(1.0)) * 1000.0).round() / 10.0;
    let cur_save = (income - spend).max(0.0);
    let cur_sr = (cur_save / income) * 100.0;
    let yrs_reg = years_to_target(nw, cur_save, regular_fi, r);

    let mut sensitivity = Vec::new();
    for (label, delta_sr) in [
        ("Current Savings Rate", 0.0),
        ("+5% Savings Rate", 5.0),
        ("+10% Savings Rate", 10.0),
        ("+15% Savings Rate", 15.0),
    ] {
        let sr = (cur_sr + delta_sr).clamp(0.0, 90.0);
        let save = income * (sr / 100.0);
        sensitivity.push(FiSensitivityRow {
            label: label.to_string(),
            savings_rate_pct: (sr * 10.0).round() / 10.0,
            annual_savings: save.round(),
            years_to_regular_fi: years_to_target(nw, save, regular_fi, r),
        });
    }

    FiTrackerResult {
        lean_fi_number: lean_fi,
        regular_fi_number: regular_fi,
        fat_fi_number: fat_fi,
        coast_fi_number: coast_fi,
        lean_fi_pct: pct(lean_fi),
        regular_fi_pct: pct(regular_fi),
        fat_fi_pct: pct(fat_fi),
        coast_fi_pct: pct(coast_fi),
        coast_fi_reached: nw >= coast_fi,
        current_annual_savings: cur_save.round(),
        current_savings_rate_pct: (cur_sr * 10.0).round() / 10.0,
        years_to_regular_fi: yrs_reg,
        sensitivity,
    }
}
