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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RothLadderYearPlan {
    pub year_offset: u32,
    pub base_magi: f64,
    pub recommended_conversion: f64,
    pub post_conversion_magi: f64,
    pub target_bracket_cap: f64,
    pub irmaa_cliff_headroom: f64,
}

/// Project optimal multi-year Roth conversions up to target bracket cap without breaching IRMAA Tier 1.
pub fn optimize_multi_year_roth_ladder(
    filing_status: &str,
    base_magi: f64,
    target_bracket_cap: f64,
    traditional_ira_balance: f64,
    years: u32,
) -> Vec<RothLadderYearPlan> {
    let irmaa_t1 = if filing_status.eq_ignore_ascii_case("mfj") { 212_000.0 } else { 106_000.0 };
    let ceiling = target_bracket_cap.min(irmaa_t1);
    let mut remaining_ira = traditional_ira_balance.max(0.0);
    let mut out = Vec::new();
    for y in 0..years {
        let headroom = (ceiling - base_magi).max(0.0);
        let conv = headroom.min(remaining_ira);
        remaining_ira -= conv;
        let post_magi = base_magi + conv;
        out.push(RothLadderYearPlan {
            year_offset: y + 1,
            base_magi,
            recommended_conversion: (conv * 100.0).round() / 100.0,
            post_conversion_magi: (post_magi * 100.0).round() / 100.0,
            target_bracket_cap,
            irmaa_cliff_headroom: ((irmaa_t1 - post_magi).max(0.0) * 100.0).round() / 100.0,
        });
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebtVsInvestResult {
    pub debt_name: String,
    pub effective_debt_apr_pct: f64,
    pub after_tax_invest_return_pct: f64,
    pub recommendation: String,
    pub annual_spread_pct: f64,
}

/// Compare extra principal paydown against after-tax expected portfolio return.
pub fn compare_debt_vs_invest(
    debt_name: &str,
    apr_pct: f64,
    is_tax_deductible_mortgage: bool,
    marginal_tax_rate_pct: f64,
    expected_portfolio_return_pct: f64,
    cap_gains_drag_pct: f64,
) -> DebtVsInvestResult {
    let effective_debt = if is_tax_deductible_mortgage {
        apr_pct * (1.0 - (marginal_tax_rate_pct / 100.0).clamp(0.0, 0.5))
    } else {
        apr_pct
    };
    let after_tax_invest = expected_portfolio_return_pct * (1.0 - (cap_gains_drag_pct / 100.0).clamp(0.0, 0.4));
    let spread = ((after_tax_invest - effective_debt) * 100.0).round() / 100.0;
    let recommendation = if effective_debt >= after_tax_invest {
        "Pay Down Debt".to_string()
    } else {
        "Invest Excess Cash".to_string()
    };
    DebtVsInvestResult {
        debt_name: debt_name.to_string(),
        effective_debt_apr_pct: (effective_debt * 100.0).round() / 100.0,
        after_tax_invest_return_pct: (after_tax_invest * 100.0).round() / 100.0,
        recommendation,
        annual_spread_pct: spread,
    }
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
