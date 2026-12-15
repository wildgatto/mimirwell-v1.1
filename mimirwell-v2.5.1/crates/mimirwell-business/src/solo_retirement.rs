use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloBusinessInput {
    pub net_schedule_c_profit: f64,
    pub age: u32,
    pub w2_employee_401k_deferrals_elsewhere: f64,
    pub contractor_1099_payments: f64,
    pub billable_hours_unbilled: f64,
    pub hourly_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloBusinessResult {
    pub se_tax_deduction: f64,
    pub net_adjusted_business_income: f64,
    pub solo_401k_employee_max: f64,
    pub solo_401k_employer_max: f64,
    pub solo_401k_total_max: f64,
    pub sep_ira_max: f64,
    pub unbilled_invoice_value: f64,
    pub contractor_1099_nec_required: bool,
}

pub fn analyze_solo_business_bridge(input: &SoloBusinessInput) -> SoloBusinessResult {
    let profit = input.net_schedule_c_profit.max(0.0);
    // 92.35% * 15.3% = 14.13% SE tax, half is deductible (7.065%)
    let se_tax_deduction = profit * 0.9235 * 0.153 * 0.5;
    let net_adj = (profit - se_tax_deduction).max(0.0);

    let base_elective = 24_500.0_f64;
    let catchup = if input.age >= 60 && input.age <= 63 {
        11_250.0
    } else if input.age >= 50 {
        8_000.0
    } else {
        0.0
    };
    let overall_limit = 72_000.0 + catchup;

    let remaining_elective_room =
        (base_elective - input.w2_employee_401k_deferrals_elsewhere.max(0.0)).max(0.0);
    let employee_max = (remaining_elective_room + catchup).min(net_adj);
    let employer_max = (net_adj * 0.20).max(0.0);
    let total_401k = (employee_max + employer_max).min(overall_limit).min(net_adj);
    let sep_max = (net_adj * 0.20).min(72_000.0);

    SoloBusinessResult {
        se_tax_deduction,
        net_adjusted_business_income: net_adj,
        solo_401k_employee_max: employee_max,
        solo_401k_employer_max: employer_max,
        solo_401k_total_max: total_401k,
        sep_ira_max: sep_max,
        unbilled_invoice_value: input.billable_hours_unbilled.max(0.0) * input.hourly_rate.max(0.0),
        contractor_1099_nec_required: input.contractor_1099_payments >= 600.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_solo_401k_and_sep_limits() {
        let res = analyze_solo_business_bridge(&SoloBusinessInput {
            net_schedule_c_profit: 150_000.0,
            age: 42,
            w2_employee_401k_deferrals_elsewhere: 0.0,
            contractor_1099_payments: 2_400.0,
            billable_hours_unbilled: 12.5,
            hourly_rate: 200.0,
        });
        assert!(res.solo_401k_total_max > 45_000.0);
        assert!(res.contractor_1099_nec_required);
        assert!((res.unbilled_invoice_value - 2_500.0).abs() < 1e-6);
    }
}
