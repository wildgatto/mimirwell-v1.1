use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharitablePlanInput {
    pub filing_status: String, // "MFJ" | "SINGLE"
    pub marginal_tax_pct: f64,
    pub ltcg_tax_pct: f64,
    pub annual_giving_target: f64,
    pub other_itemized_deductions: f64, // SALT (capped at $10k/$40k) + mortgage interest
    pub appreciated_stock_fmv: f64,
    pub appreciated_stock_basis: f64,
    pub bunching_years: u32, // e.g., 2 or 3
    pub age: u32,
    pub annual_rmd: f64,
    pub qcd_amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharitablePlanResult {
    pub standard_deduction: f64,
    pub annual_itemized_total: f64,
    pub annual_itemized_benefit: f64,
    pub daf_bunched_gift: f64,
    pub daf_bunched_itemized_total: f64,
    pub daf_bunching_tax_saved_over_cycle: f64,
    pub capital_gains_avoided_via_stock: f64,
    pub qcd_eligible: bool,
    pub qcd_annual_limit: f64,
    pub qcd_rmd_offset: f64,
    pub qcd_agi_tax_saved: f64,
    pub recommendation: String,
}

pub fn analyze_charitable_plan(input: &CharitablePlanInput) -> CharitablePlanResult {
    let is_single = input.filing_status.eq_ignore_ascii_case("SINGLE");
    let std_ded = if is_single { 16_100.0 } else { 32_200.0 };
    let years = input.bunching_years.clamp(2, 5);
    let marg = (input.marginal_tax_pct / 100.0).clamp(0.0, 0.50);
    let ltcg = (input.ltcg_tax_pct / 100.0).clamp(0.0, 0.238);

    let annual_itemized = input.other_itemized_deductions.max(0.0) + input.annual_giving_target.max(0.0);
    let annual_excess = (annual_itemized - std_ded).max(0.0);
    let annual_benefit = annual_excess * marg;

    // DAF Bunching: combine `years` of giving into Year 1, take standard deduction in remaining `years - 1` years
    let daf_gift = input.annual_giving_target.max(0.0) * (years as f64);
    let daf_itemized = input.other_itemized_deductions.max(0.0) + daf_gift;
    let daf_excess_yr1 = (daf_itemized - std_ded).max(0.0);
    let cycle_tax_saved_bunching = (daf_excess_yr1 - annual_excess * (years as f64)).max(0.0) * marg;

    let unrealized_gain = (input.appreciated_stock_fmv - input.appreciated_stock_basis).max(0.0);
    let cap_gains_avoided = unrealized_gain * ltcg;

    let qcd_eligible = input.age >= 70;
    let qcd_limit = 108_000.0;
    let qcd_eff = if qcd_eligible {
        input.qcd_amount.clamp(0.0, qcd_limit)
    } else {
        0.0
    };
    let qcd_rmd_offset = qcd_eff.min(input.annual_rmd.max(0.0));
    let qcd_tax_saved = qcd_eff * marg;

    let recommendation = if qcd_eligible && qcd_eff > 0.0 {
        format!(
            "Age 70½+ QCD eligible: directing ${:.0} via QCD offsets RMD dollar-for-dollar, saving ~${:.0} in ordinary tax without needing to itemize.",
            qcd_eff, qcd_tax_saved
        )
    } else if cycle_tax_saved_bunching > 250.0 {
        format!(
            "DAF {}-year bunching saves ~${:.0} extra in federal tax over taking the standard deduction annually, plus ${:.0} LTCG avoided if funding with appreciated stock.",
            years, cycle_tax_saved_bunching, cap_gains_avoided
        )
    } else {
        format!(
            "Donating appreciated low-basis stock saves ~${:.0} in capital gains tax even if taking the standard deduction.",
            cap_gains_avoided
        )
    };

    CharitablePlanResult {
        standard_deduction: std_ded,
        annual_itemized_total: annual_itemized.round(),
        annual_itemized_benefit: annual_benefit.round(),
        daf_bunched_gift: daf_gift.round(),
        daf_bunched_itemized_total: daf_itemized.round(),
        daf_bunching_tax_saved_over_cycle: cycle_tax_saved_bunching.round(),
        capital_gains_avoided_via_stock: cap_gains_avoided.round(),
        qcd_eligible,
        qcd_annual_limit: qcd_limit,
        qcd_rmd_offset: qcd_rmd_offset.round(),
        qcd_agi_tax_saved: qcd_tax_saved.round(),
        recommendation,
    }
}
