use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsaVaultInput {
    pub current_hsa_balance: f64,
    pub annual_contribution: f64,
    pub expected_return_pct: f64,
    pub marginal_tax_pct: f64,
    pub unreimbursed_receipts_total: f64,
    pub reimbursed_receipts_total: f64,
    pub annual_new_unreimbursed_medical: f64,
    pub years: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsaYearPoint {
    pub year: u32,
    pub hsa_balance: f64,
    pub shoebox_banked_receipts: f64,
    pub tax_free_headroom: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsaVaultProjection {
    pub current_shoebox_banked: f64,
    pub projected_hsa_balance: f64,
    pub projected_shoebox_receipts: f64,
    pub est_triple_tax_alpha_saved: f64,
    pub schedule: Vec<HsaYearPoint>,
}

pub fn project_hsa_vault(input: &HsaVaultInput) -> HsaVaultProjection {
    let yrs = input.years.clamp(1, 40);
    let r = (input.expected_return_pct / 100.0).max(0.0);
    let mut bal = input.current_hsa_balance.max(0.0);
    let mut shoebox = input.unreimbursed_receipts_total.max(0.0);
    let mut total_contrib = 0.0;
    let mut schedule = Vec::with_capacity(yrs as usize);

    for y in 1..=yrs {
        bal = (bal + input.annual_contribution.max(0.0)) * (1.0 + r);
        total_contrib += input.annual_contribution.max(0.0);
        shoebox += input.annual_new_unreimbursed_medical.max(0.0);
        schedule.push(HsaYearPoint {
            year: y,
            hsa_balance: bal.round(),
            shoebox_banked_receipts: shoebox.round(),
            tax_free_headroom: (bal - shoebox).max(0.0).round(),
        });
    }

    let growth = (bal - input.current_hsa_balance.max(0.0) - total_contrib).max(0.0);
    let tax_rate = (input.marginal_tax_pct / 100.0).clamp(0.0, 0.55);
    // Triple tax advantage: deduction (+7.65% FICA via payroll) + tax-free growth (15% LTCG equiv) + tax-free withdrawal
    let alpha = total_contrib * (tax_rate + 0.0765) + growth * 0.15;

    HsaVaultProjection {
        current_shoebox_banked: input.unreimbursed_receipts_total.round(),
        projected_hsa_balance: bal.round(),
        projected_shoebox_receipts: shoebox.round(),
        est_triple_tax_alpha_saved: alpha.round(),
        schedule,
    }
}
