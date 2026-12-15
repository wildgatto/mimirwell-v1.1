use crate::get_irs_limits;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAlphaInput {
    pub filing_status: String,
    pub taxable_ordinary_income: f64,
    pub ytd_realized_st_gain: f64,
    pub ytd_realized_lt_gain: f64,
    pub tlh_harvestable_loss: f64,
    pub k401_contributed: f64,
    pub hsa_contributed: f64,
    pub ira_contributed: f64,
    pub daf_contributed: f64,
    pub tax_year: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAlphaChecklistItem {
    pub id: String,
    pub title: String,
    pub category: String,
    pub status: String,
    pub dollar_impact: f64,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAlphaResult {
    pub ltcg_0_pct_headroom: f64,
    pub ltcg_15_pct_headroom: f64,
    pub roth_conversion_headroom: f64,
    pub total_estimated_tax_alpha: f64,
    pub items: Vec<TaxAlphaChecklistItem>,
}

pub fn analyze_tax_alpha(input: &TaxAlphaInput) -> TaxAlphaResult {
    let limits = get_irs_limits(input.tax_year);
    let is_mfj = input.filing_status.eq_ignore_ascii_case("MFJ");

    // 2026-ish federal thresholds
    let ltcg_0_cap = if is_mfj { 96_700.0 } else { 48_350.0 };
    let ltcg_15_cap = if is_mfj { 600_050.0 } else { 533_400.0 };
    let bracket_24_cap = if is_mfj { 394_600.0 } else { 197_300.0 };

    let total_ltcg_base = input.taxable_ordinary_income + input.ytd_realized_lt_gain.max(0.0);
    let ltcg_0_pct_headroom = round2((ltcg_0_cap - total_ltcg_base).max(0.0));
    let ltcg_15_pct_headroom = round2((ltcg_15_cap - total_ltcg_base).max(0.0));
    let roth_conversion_headroom = round2((bracket_24_cap - input.taxable_ordinary_income).max(0.0));

    let mut items = Vec::new();
    let mut total_alpha = 0.0;

    // 1. Tax-Loss Harvesting
    let tlh_savings = round2(input.tlh_harvestable_loss.max(0.0) * 0.24);
    total_alpha += tlh_savings;
    items.push(TaxAlphaChecklistItem {
        id: "tlh".into(),
        title: "Harvest Unrealized Tax Losses".into(),
        category: "Capital Gains".into(),
        status: if input.tlh_harvestable_loss > 500.0 {
            "Action Needed".into()
        } else {
            "Ready".into()
        },
        dollar_impact: tlh_savings,
        detail: format!(
            "${:.0} harvestable losses (offsets ST/LT gains + $3k ordinary income)",
            input.tlh_harvestable_loss
        ),
    });

    // 2. 401(k) Headroom
    let k401_rem = (limits.k401_base - input.k401_contributed).max(0.0);
    let k401_savings = round2(k401_rem * 0.24);
    total_alpha += k401_savings;
    items.push(TaxAlphaChecklistItem {
        id: "401k".into(),
        title: "401(k) Elective Deferral".into(),
        category: "Retirement".into(),
        status: if k401_rem < 1.0 { "Maxed".into() } else { "Action Needed".into() },
        dollar_impact: k401_savings,
        detail: format!("${:.0} remaining of ${:.0} limit", k401_rem, limits.k401_base),
    });

    // 3. HSA Headroom
    let hsa_cap = if is_mfj { limits.hsa_family } else { limits.hsa_self };
    let hsa_rem = (hsa_cap - input.hsa_contributed).max(0.0);
    let hsa_savings = round2(hsa_rem * 0.3165); // 24% fed + 7.65% FICA
    total_alpha += hsa_savings;
    items.push(TaxAlphaChecklistItem {
        id: "hsa".into(),
        title: "HSA Triple-Tax Contribution".into(),
        category: "Healthcare".into(),
        status: if hsa_rem < 1.0 { "Maxed".into() } else { "Action Needed".into() },
        dollar_impact: hsa_savings,
        detail: format!("${:.0} remaining of ${:.0} limit", hsa_rem, hsa_cap),
    });

    // 4. Backdoor / Traditional IRA
    let ira_rem = (limits.ira_base - input.ira_contributed).max(0.0);
    let ira_savings = round2(ira_rem * 0.15);
    total_alpha += ira_savings;
    items.push(TaxAlphaChecklistItem {
        id: "ira".into(),
        title: "IRA / Backdoor Roth".into(),
        category: "Retirement".into(),
        status: if ira_rem < 1.0 { "Maxed".into() } else { "Action Needed".into() },
        dollar_impact: ira_savings,
        detail: format!("${:.0} remaining of ${:.0} limit", ira_rem, limits.ira_base),
    });

    // 5. Roth Conversion Bracket Fill
    let roth_alpha = round2(roth_conversion_headroom.min(50_000.0) * 0.08);
    total_alpha += roth_alpha;
    items.push(TaxAlphaChecklistItem {
        id: "roth_conv".into(),
        title: "24% Bracket Roth Conversion".into(),
        category: "Bracket Fill".into(),
        status: if roth_conversion_headroom > 5_000.0 {
            "Action Needed".into()
        } else {
            "Ready".into()
        },
        dollar_impact: roth_alpha,
        detail: format!("${:.0} headroom before 32% bracket", roth_conversion_headroom),
    });

    TaxAlphaResult {
        ltcg_0_pct_headroom,
        ltcg_15_pct_headroom,
        roth_conversion_headroom,
        total_estimated_tax_alpha: round2(total_alpha),
        items,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tax_alpha_computes_headroom_and_items() {
        let res = analyze_tax_alpha(&TaxAlphaInput {
            filing_status: "MFJ".into(),
            taxable_ordinary_income: 220_000.0,
            ytd_realized_st_gain: 2_000.0,
            ytd_realized_lt_gain: 10_000.0,
            tlh_harvestable_loss: 8_000.0,
            k401_contributed: 18_000.0,
            hsa_contributed: 5_000.0,
            ira_contributed: 7_500.0,
            daf_contributed: 0.0,
            tax_year: 2026,
        });
        assert!(res.roth_conversion_headroom > 100_000.0);
        assert!(res.total_estimated_tax_alpha > 0.0);
        assert_eq!(res.items.len(), 5);
    }
}
