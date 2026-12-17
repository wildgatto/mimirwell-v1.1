use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

fn dec(val: i64, scale: u32) -> Decimal {
    Decimal::new(val, scale)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloBusinessInput {
    #[serde(with = "rust_decimal::serde::float")]
    pub net_schedule_c_profit: Decimal,
    pub age: u32,
    #[serde(with = "rust_decimal::serde::float")]
    pub w2_employee_401k_deferrals_elsewhere: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub contractor_1099_payments: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub billable_hours_unbilled: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub hourly_rate: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloBusinessResult {
    #[serde(with = "rust_decimal::serde::float")]
    pub se_tax_deduction: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub net_adjusted_business_income: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub solo_401k_employee_max: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub solo_401k_employer_max: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub solo_401k_total_max: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub sep_ira_max: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub unbilled_invoice_value: Decimal,
    pub contractor_1099_nec_required: bool,
}

pub fn analyze_solo_business_bridge(input: &SoloBusinessInput) -> SoloBusinessResult {
    let profit = input.net_schedule_c_profit.max(Decimal::ZERO);
    // 92.35% * 15.3% = 14.13% SE tax, half is deductible (7.065%)
    let se_tax_deduction = (profit * dec(9235, 4) * dec(153, 3) * dec(5, 1)).round_dp(2);
    let net_adj = (profit - se_tax_deduction).max(Decimal::ZERO);

    let base_elective = dec(24_500, 0);
    let catchup = if input.age >= 60 && input.age <= 63 {
        dec(11_250, 0)
    } else if input.age >= 50 {
        dec(8_000, 0)
    } else {
        Decimal::ZERO
    };
    let overall_limit = dec(72_000, 0) + catchup;

    let remaining_elective_room =
        (base_elective - input.w2_employee_401k_deferrals_elsewhere.max(Decimal::ZERO))
            .max(Decimal::ZERO);
    let employee_max = (remaining_elective_room + catchup).min(net_adj);
    let employer_max = (net_adj * dec(20, 2)).max(Decimal::ZERO).round_dp(2);
    let total_401k = (employee_max + employer_max)
        .min(overall_limit)
        .min(net_adj);
    let sep_max = (net_adj * dec(20, 2)).round_dp(2).min(dec(72_000, 0));

    SoloBusinessResult {
        se_tax_deduction,
        net_adjusted_business_income: net_adj,
        solo_401k_employee_max: employee_max,
        solo_401k_employer_max: employer_max,
        solo_401k_total_max: total_401k,
        sep_ira_max: sep_max,
        unbilled_invoice_value: (input.billable_hours_unbilled.max(Decimal::ZERO)
            * input.hourly_rate.max(Decimal::ZERO))
        .round_dp(2),
        contractor_1099_nec_required: input.contractor_1099_payments >= dec(600, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_solo_401k_and_sep_limits() {
        let res = analyze_solo_business_bridge(&SoloBusinessInput {
            net_schedule_c_profit: dec(150_000, 0),
            age: 42,
            w2_employee_401k_deferrals_elsewhere: Decimal::ZERO,
            contractor_1099_payments: dec(2_400, 0),
            billable_hours_unbilled: dec(125, 1),
            hourly_rate: dec(200, 0),
        });
        assert!(res.solo_401k_total_max > dec(45_000, 0));
        assert!(res.contractor_1099_nec_required);
        assert_eq!(res.unbilled_invoice_value, dec(2_500, 0));
    }
}
