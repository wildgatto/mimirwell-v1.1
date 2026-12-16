use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MagiCliffInput {
    pub magi: f64,
    pub filing_status: String, // "single" | "mfj"
    pub household_size: u32,
    pub covered_beneficiaries: u32, // 1 or 2 for Medicare IRMAA
    pub aca_benchmark_monthly_premium: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrmaaTierRow {
    pub tier: u32,
    pub label: String,
    pub magi_min: f64,
    pub magi_max: Option<f64>,
    pub part_b_monthly_surcharge_per_person: f64,
    pub part_d_monthly_surcharge_per_person: f64,
    pub annual_household_surcharge: f64,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MagiCliffResult {
    pub current_irmaa_tier: u32,
    pub current_irmaa_annual_surcharge: f64,
    pub next_irmaa_cliff_magi: Option<f64>,
    pub headroom_to_next_irmaa_cliff: Option<f64>,
    pub irmaa_tiers: Vec<IrmaaTierRow>,
    pub fpl_amount: f64,
    pub aca_400_fpl_cliff: f64,
    pub aca_magi_pct_fpl: f64,
    pub aca_max_annual_contribution: f64,
    pub aca_estimated_annual_subsidy: f64,
    pub aca_cliff_warning: Option<String>,
}

pub fn analyze_magi_cliffs(input: &MagiCliffInput) -> MagiCliffResult {
    let is_mfj = input.filing_status.eq_ignore_ascii_case("mfj");
    let mult = if is_mfj { 2.0 } else { 1.0 };
    let people = input.covered_beneficiaries.max(1) as f64;

    let raw_tiers: &[(u32, &str, f64, Option<f64>, f64, f64)] = &[
        (0, "Standard", 0.0, Some(106_000.0 * mult), 0.0, 0.0),
        (1, "Tier 1", 106_000.0 * mult, Some(133_000.0 * mult), 74.0, 13.70),
        (2, "Tier 2", 133_000.0 * mult, Some(167_000.0 * mult), 185.0, 35.30),
        (3, "Tier 3", 167_000.0 * mult, Some(200_000.0 * mult), 295.90, 57.00),
        (4, "Tier 4", 200_000.0 * mult, Some(500_000.0 * (if is_mfj { 1.5 } else { 1.0 })), 406.90, 78.60),
        (5, "Tier 5", 500_000.0 * (if is_mfj { 1.5 } else { 1.0 }), None, 443.90, 85.80),
    ];

    let mut current_tier = 0;
    let mut current_surcharge = 0.0;
    let mut next_cliff: Option<f64> = None;

    let irmaa_tiers: Vec<IrmaaTierRow> = raw_tiers
        .iter()
        .map(|(tier, label, min, max, part_b, part_d)| {
            let in_tier = input.magi >= *min && max.map_or(true, |m| input.magi < m);
            let annual = (part_b + part_d) * 12.0 * people;
            if in_tier {
                current_tier = *tier;
                current_surcharge = annual;
                next_cliff = *max;
            }
            IrmaaTierRow {
                tier: *tier,
                label: (*label).to_string(),
                magi_min: *min,
                magi_max: *max,
                part_b_monthly_surcharge_per_person: *part_b,
                part_d_monthly_surcharge_per_person: *part_d,
                annual_household_surcharge: annual,
                is_current: in_tier,
            }
        })
        .collect();

    let headroom = next_cliff.map(|c| (c - input.magi).max(0.0));

    // 2026 contiguous US FPL approximation: $15,650 + $5,500 per additional person
    let hh = input.household_size.max(1) as f64;
    let fpl = 15_650.0 + (hh - 1.0) * 5_500.0;
    let aca_400 = fpl * 4.0;
    let pct_fpl = if fpl > 0.0 { (input.magi / fpl) * 100.0 } else { 0.0 };

    // IRA/ARP 8.5% cap model
    let max_pct = if pct_fpl <= 150.0 {
        0.0
    } else if pct_fpl <= 200.0 {
        0.02
    } else if pct_fpl <= 250.0 {
        0.04
    } else if pct_fpl <= 300.0 {
        0.06
    } else if pct_fpl <= 400.0 {
        0.085
    } else {
        0.085
    };
    let max_annual_contrib = input.magi.max(0.0) * max_pct;
    let benchmark_annual = input.aca_benchmark_monthly_premium.max(0.0) * 12.0;
    let subsidy = (benchmark_annual - max_annual_contrib).max(0.0);

    let aca_cliff_warning = if input.magi > aca_400 {
        Some(format!(
            "MAGI exceeds 400% FPL (${aca_400:.0}); if enhanced ACA 8.5% cap expires, subsidy drops to $0."
        ))
    } else if aca_400 - input.magi < 10_000.0 {
        Some(format!(
            "Within ${:.0} of 400% FPL cliff (${aca_400:.0}).",
            aca_400 - input.magi
        ))
    } else {
        None
    };

    MagiCliffResult {
        current_irmaa_tier: current_tier,
        current_irmaa_annual_surcharge: current_surcharge,
        next_irmaa_cliff_magi: next_cliff,
        headroom_to_next_irmaa_cliff: headroom,
        irmaa_tiers,
        fpl_amount: fpl,
        aca_400_fpl_cliff: aca_400,
        aca_magi_pct_fpl: pct_fpl,
        aca_max_annual_contribution: max_annual_contrib,
        aca_estimated_annual_subsidy: subsidy,
        aca_cliff_warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irmaa_mfj_tier_1_detection() {
        let res = analyze_magi_cliffs(&MagiCliffInput {
            magi: 230_000.0,
            filing_status: "mfj".into(),
            household_size: 2,
            covered_beneficiaries: 2,
            aca_benchmark_monthly_premium: 1_400.0,
        });
        assert_eq!(res.current_irmaa_tier, 1);
        assert!(res.current_irmaa_annual_surcharge > 2_000.0);
        assert_eq!(res.next_irmaa_cliff_magi, Some(266_000.0));
    }
}
