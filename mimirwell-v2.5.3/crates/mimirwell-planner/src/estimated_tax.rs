use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstimatedTaxInput {
    pub tax_year: u32,
    pub filing_status: String, // "single" | "mfj"
    pub prior_year_agi: f64,
    pub prior_year_total_tax: f64,
    pub projected_current_tax: f64,
    pub ytd_w2_withholding: f64,
    pub projected_remaining_w2_withholding: f64,
    pub q1_paid: f64,
    pub q2_paid: f64,
    pub q3_paid: f64,
    pub q4_paid: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarterlyInstallment {
    pub quarter: String,
    pub due_date: String,
    pub target_cumulative: f64,
    pub paid: f64,
    pub remaining_due: f64,
    pub status: String, // "paid" | "due" | "upcoming"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstimatedTaxResult {
    pub safe_harbor_prior_pct: f64,
    pub safe_harbor_prior_amount: f64,
    pub safe_harbor_current_amount: f64,
    pub required_annual_payment: f64,
    pub total_w2_withholding: f64,
    pub net_estimated_tax_needed: f64,
    pub total_estimated_paid: f64,
    pub remaining_reserve_needed: f64,
    pub installments: Vec<QuarterlyInstallment>,
}

pub fn analyze_estimated_tax(input: &EstimatedTaxInput) -> EstimatedTaxResult {
    let high_earner_threshold = if input.filing_status.eq_ignore_ascii_case("mfs") {
        75_000.0
    } else {
        150_000.0
    };
    let prior_pct = if input.prior_year_agi > high_earner_threshold {
        1.10
    } else {
        1.00
    };

    let safe_harbor_prior = (input.prior_year_total_tax * prior_pct).max(0.0);
    let safe_harbor_current = (input.projected_current_tax * 0.90).max(0.0);
    let required_annual = safe_harbor_prior.min(safe_harbor_current);

    let total_w2 = (input.ytd_w2_withholding + input.projected_remaining_w2_withholding).max(0.0);
    let net_needed = (required_annual - total_w2).max(0.0);
    let quarterly_target = net_needed / 4.0;

    let paid = [input.q1_paid, input.q2_paid, input.q3_paid, input.q4_paid];
    let total_paid: f64 = paid.iter().map(|v| v.max(0.0)).sum();
    let remaining_reserve = (net_needed - total_paid).max(0.0);

    let due_dates = [
        ("Q1", format!("{}-04-15", input.tax_year)),
        ("Q2", format!("{}-06-15", input.tax_year)),
        ("Q3", format!("{}-09-15", input.tax_year)),
        ("Q4", format!("{}-01-15", input.tax_year + 1)),
    ];

    let mut installments = Vec::with_capacity(4);
    for (idx, (q, due)) in due_dates.iter().enumerate() {
        let p = paid[idx].max(0.0);
        let rem = (quarterly_target - p).max(0.0);
        let status = if rem <= 1.0 {
            "paid".to_string()
        } else if idx == 0 {
            "due".to_string()
        } else {
            "upcoming".to_string()
        };
        installments.push(QuarterlyInstallment {
            quarter: (*q).to_string(),
            due_date: due.clone(),
            target_cumulative: quarterly_target * ((idx + 1) as f64),
            paid: p,
            remaining_due: rem,
            status,
        });
    }

    EstimatedTaxResult {
        safe_harbor_prior_pct: prior_pct * 100.0,
        safe_harbor_prior_amount: safe_harbor_prior,
        safe_harbor_current_amount: safe_harbor_current,
        required_annual_payment: required_annual,
        total_w2_withholding: total_w2,
        net_estimated_tax_needed: net_needed,
        total_estimated_paid: total_paid,
        remaining_reserve_needed: remaining_reserve,
        installments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_earner_uses_110_pct_prior_year_safe_harbor() {
        let res = analyze_estimated_tax(&EstimatedTaxInput {
            tax_year: 2026,
            filing_status: "mfj".into(),
            prior_year_agi: 240_000.0,
            prior_year_total_tax: 40_000.0,
            projected_current_tax: 55_000.0,
            ytd_w2_withholding: 20_000.0,
            projected_remaining_w2_withholding: 10_000.0,
            q1_paid: 3_500.0,
            q2_paid: 3_500.0,
            q3_paid: 0.0,
            q4_paid: 0.0,
        });
        assert!((res.safe_harbor_prior_pct - 110.0).abs() < 1e-6);
        assert!((res.safe_harbor_prior_amount - 44_000.0).abs() < 1e-6);
        assert!((res.required_annual_payment - 44_000.0).abs() < 1e-6);
        assert!((res.net_estimated_tax_needed - 14_000.0).abs() < 1e-6);
        assert!((res.remaining_reserve_needed - 7_000.0).abs() < 1e-6);
    }
}
