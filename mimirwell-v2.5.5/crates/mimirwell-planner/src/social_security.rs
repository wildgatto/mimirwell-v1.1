use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialSecurityInput {
    pub spouse_a_age: u32,
    pub spouse_a_fra_pia_monthly: f64,
    pub spouse_b_age: u32,
    pub spouse_b_fra_pia_monthly: f64,
    #[serde(default = "default_fra")]
    pub fra_age: u32,
    #[serde(default = "default_cola")]
    pub cola_pct: f64,
    #[serde(default = "default_discount")]
    pub discount_rate_pct: f64,
    #[serde(default = "default_life_a")]
    pub life_expectancy_a: u32,
    #[serde(default = "default_life_b")]
    pub life_expectancy_b: u32,
    #[serde(default)]
    pub other_retirement_income: f64,
    #[serde(default = "default_true")]
    pub filing_status_mfj: bool,
}

fn default_fra() -> u32 { 67 }
fn default_cola() -> f64 { 2.4 }
fn default_discount() -> f64 { 3.0 }
fn default_life_a() -> u32 { 88 }
fn default_life_b() -> u32 { 90 }
fn default_true() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialSecurityPairOutcome {
    pub age_a: u32,
    pub age_b: u32,
    pub monthly_a_at_claim: f64,
    pub monthly_b_at_claim: f64,
    pub combined_monthly_initial: f64,
    pub survivor_monthly_benefit: f64,
    pub lifetime_nominal: f64,
    pub lifetime_pv: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialSecurityBreakeven {
    pub label: String,
    pub early_age: u32,
    pub delayed_age: u32,
    pub breakeven_age: Option<u32>,
    pub monthly_early: f64,
    pub monthly_delayed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialSecurityAnalysis {
    pub grid: Vec<SocialSecurityPairOutcome>,
    pub optimal_pv: SocialSecurityPairOutcome,
    pub optimal_nominal: SocialSecurityPairOutcome,
    pub breakevens: Vec<SocialSecurityBreakeven>,
    pub roth_window_years: u32,
    pub annual_ss_at_optimal_pv: f64,
    pub provisional_income_at_optimal_pv: f64,
    pub ss_taxable_pct_est: f64,
    pub irmaa_tier1_headroom: f64,
}

/// SSA early reduction / delayed credit multiplier relative to FRA (default 67).
pub fn ssa_benefit_multiplier(claim_age: u32, fra_age: u32) -> f64 {
    let claim_m = (claim_age.clamp(62, 70) as i32) * 12;
    let fra_m = (fra_age.clamp(65, 67) as i32) * 12;
    let diff = claim_m - fra_m;
    if diff < 0 {
        let early_m = (-diff) as f64;
        let first_36 = early_m.min(36.0) * (5.0 / 900.0);
        let beyond_36 = (early_m - 36.0).max(0.0) * (5.0 / 1200.0);
        (1.0 - first_36 - beyond_36).max(0.50)
    } else {
        let delayed_m = diff as f64;
        1.0 + delayed_m * (2.0 / 300.0) // 8% per year
    }
}

/// Spousal top-up multiplier (max 50% of higher earner's PIA at FRA; no delayed credits past FRA).
fn spousal_multiplier(claim_age: u32, fra_age: u32) -> f64 {
    let claim_m = (claim_age.clamp(62, 70) as i32) * 12;
    let fra_m = (fra_age.clamp(65, 67) as i32) * 12;
    if claim_m >= fra_m {
        1.0
    } else {
        let early_m = (fra_m - claim_m) as f64;
        let first_36 = early_m.min(36.0) * (25.0 / 3600.0);
        let beyond_36 = (early_m - 36.0).max(0.0) * (5.0 / 1200.0);
        (1.0 - first_36 - beyond_36).max(0.50)
    }
}

fn simulate_pair(input: &SocialSecurityInput, age_a: u32, age_b: u32) -> SocialSecurityPairOutcome {
    let fra = input.fra_age.clamp(65, 67);
    let mult_a = ssa_benefit_multiplier(age_a, fra);
    let mult_b = ssa_benefit_multiplier(age_b, fra);

    let own_a = input.spouse_a_fra_pia_monthly * mult_a;
    let own_b = input.spouse_b_fra_pia_monthly * mult_b;

    // Spousal boost when both are alive & claiming
    let spousal_b_cap = 0.5 * input.spouse_a_fra_pia_monthly * spousal_multiplier(age_b, fra);
    let spousal_a_cap = 0.5 * input.spouse_b_fra_pia_monthly * spousal_multiplier(age_a, fra);

    let monthly_a_at_claim = own_a.max(if input.spouse_b_fra_pia_monthly > 0.0 { spousal_a_cap } else { 0.0 });
    let monthly_b_at_claim = own_b.max(if input.spouse_a_fra_pia_monthly > 0.0 { spousal_b_cap } else { 0.0 });

    let survivor_monthly_benefit = own_a.max(own_b);

    let cola = input.cola_pct / 100.0;
    let disc = input.discount_rate_pct / 100.0;

    let start_year = input.spouse_a_age.min(input.spouse_b_age);
    let max_years_a = input.life_expectancy_a.saturating_sub(input.spouse_a_age);
    let max_years_b = input.life_expectancy_b.saturating_sub(input.spouse_b_age);
    let horizon = max_years_a.max(max_years_b).max(1);

    let mut lifetime_nominal = 0.0;
    let mut lifetime_pv = 0.0;

    for yr in 0..=horizon {
        let cur_a = input.spouse_a_age + yr;
        let cur_b = input.spouse_b_age + yr;
        let alive_a = cur_a <= input.life_expectancy_a;
        let alive_b = cur_b <= input.life_expectancy_b;
        if !alive_a && !alive_b {
            break;
        }
        let cola_factor = (1.0 + cola).powi(yr as i32);
        let disc_factor = (1.0 + disc).powi(yr as i32);

        let claiming_a = alive_a && cur_a >= age_a;
        let claiming_b = alive_b && cur_b >= age_b;

        let monthly = match (alive_a, alive_b) {
            (true, true) => {
                let a_amt = if claiming_a { own_a } else { 0.0 };
                let b_amt = if claiming_b { own_b } else { 0.0 };
                // Add spousal boost only if the higher earner has claimed
                let a_eff = if claiming_a && claiming_b {
                    a_amt.max(spousal_a_cap)
                } else {
                    a_amt
                };
                let b_eff = if claiming_a && claiming_b {
                    b_amt.max(spousal_b_cap)
                } else {
                    b_amt
                };
                a_eff + b_eff
            }
            (true, false) => {
                if cur_a >= age_a {
                    own_a.max(if cur_b >= age_b { own_b } else { input.spouse_b_fra_pia_monthly })
                } else {
                    0.0
                }
            }
            (false, true) => {
                if cur_b >= age_b {
                    own_b.max(if cur_a >= age_a { own_a } else { input.spouse_a_fra_pia_monthly })
                } else {
                    0.0
                }
            }
            (false, false) => 0.0,
        };

        let annual = monthly * 12.0 * cola_factor;
        lifetime_nominal += annual;
        lifetime_pv += annual / disc_factor;
    }

    let _ = start_year;
    SocialSecurityPairOutcome {
        age_a,
        age_b,
        monthly_a_at_claim: (monthly_a_at_claim * 100.0).round() / 100.0,
        monthly_b_at_claim: (monthly_b_at_claim * 100.0).round() / 100.0,
        combined_monthly_initial: ((monthly_a_at_claim + monthly_b_at_claim) * 100.0).round() / 100.0,
        survivor_monthly_benefit: (survivor_monthly_benefit * 100.0).round() / 100.0,
        lifetime_nominal: lifetime_nominal.round(),
        lifetime_pv: lifetime_pv.round(),
    }
}

fn single_breakeven(
    label: &str,
    pia: f64,
    fra_age: u32,
    early_age: u32,
    delayed_age: u32,
    cola_pct: f64,
) -> SocialSecurityBreakeven {
    let m_early = pia * ssa_benefit_multiplier(early_age, fra_age);
    let m_delayed = pia * ssa_benefit_multiplier(delayed_age, fra_age);
    let cola = cola_pct / 100.0;
    let mut cum_early = 0.0;
    let mut cum_delayed = 0.0;
    let mut be_age = None;
    for age in early_age..=100 {
        let cf = (1.0 + cola).powi((age - early_age) as i32);
        cum_early += m_early * 12.0 * cf;
        if age >= delayed_age {
            cum_delayed += m_delayed * 12.0 * cf;
        }
        if cum_delayed > cum_early {
            be_age = Some(age);
            break;
        }
    }
    SocialSecurityBreakeven {
        label: label.to_string(),
        early_age,
        delayed_age,
        breakeven_age: be_age,
        monthly_early: (m_early * 100.0).round() / 100.0,
        monthly_delayed: (m_delayed * 100.0).round() / 100.0,
    }
}

pub fn analyze_social_security(input: &SocialSecurityInput) -> SocialSecurityAnalysis {
    let mut grid = Vec::with_capacity(81);
    for age_a in 62..=70 {
        for age_b in 62..=70 {
            grid.push(simulate_pair(input, age_a, age_b));
        }
    }

    let optimal_pv = grid
        .iter()
        .max_by(|a, b| a.lifetime_pv.partial_cmp(&b.lifetime_pv).unwrap_or(std::cmp::Ordering::Equal))
        .cloned()
        .unwrap_or_else(|| simulate_pair(input, 67, 67));

    let optimal_nominal = grid
        .iter()
        .max_by(|a, b| a.lifetime_nominal.partial_cmp(&b.lifetime_nominal).unwrap_or(std::cmp::Ordering::Equal))
        .cloned()
        .unwrap_or_else(|| simulate_pair(input, 70, 70));

    let fra = input.fra_age.clamp(65, 67);
    let mut breakevens = vec![
        single_breakeven("Spouse A (62 vs 67)", input.spouse_a_fra_pia_monthly, fra, 62, 67, input.cola_pct),
        single_breakeven("Spouse A (67 vs 70)", input.spouse_a_fra_pia_monthly, fra, 67, 70, input.cola_pct),
    ];
    if input.spouse_b_fra_pia_monthly > 0.0 {
        breakevens.push(single_breakeven(
            "Spouse B (62 vs 67)",
            input.spouse_b_fra_pia_monthly,
            fra,
            62,
            67,
            input.cola_pct,
        ));
        breakevens.push(single_breakeven(
            "Spouse B (67 vs 70)",
            input.spouse_b_fra_pia_monthly,
            fra,
            67,
            70,
            input.cola_pct,
        ));
    }

    let annual_ss = optimal_pv.combined_monthly_initial * 12.0;
    let provisional = input.other_retirement_income + 0.5 * annual_ss;
    let (t1, t2) = if input.filing_status_mfj { (32_000.0, 44_000.0) } else { (25_000.0, 34_000.0) };
    let ss_taxable_pct_est = if provisional <= t1 {
        0.0
    } else if provisional <= t2 {
        50.0
    } else {
        85.0
    };

    let irmaa_tier1 = if input.filing_status_mfj { 218_000.0 } else { 109_000.0 };
    let magi_est = input.other_retirement_income + annual_ss * (ss_taxable_pct_est / 100.0);
    let irmaa_tier1_headroom = (irmaa_tier1 - magi_est).round();

    let roth_window_years = optimal_pv
        .age_a
        .max(optimal_pv.age_b)
        .saturating_sub(input.spouse_a_age.min(input.spouse_b_age).max(60));

    SocialSecurityAnalysis {
        grid,
        optimal_pv,
        optimal_nominal,
        breakevens,
        roth_window_years,
        annual_ss_at_optimal_pv: annual_ss.round(),
        provisional_income_at_optimal_pv: provisional.round(),
        ss_taxable_pct_est,
        irmaa_tier1_headroom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssa_multiplier_matches_standard_67_fra_rules() {
        assert!((ssa_benefit_multiplier(62, 67) - 0.70).abs() < 0.001);
        assert!((ssa_benefit_multiplier(67, 67) - 1.00).abs() < 0.001);
        assert!((ssa_benefit_multiplier(70, 67) - 1.24).abs() < 0.001);
    }

    #[test]
    fn analyze_social_security_builds_full_grid_and_optimal_pair() {
        let res = analyze_social_security(&SocialSecurityInput {
            spouse_a_age: 60,
            spouse_a_fra_pia_monthly: 3200.0,
            spouse_b_age: 58,
            spouse_b_fra_pia_monthly: 1800.0,
            fra_age: 67,
            cola_pct: 2.4,
            discount_rate_pct: 3.0,
            life_expectancy_a: 88,
            life_expectancy_b: 90,
            other_retirement_income: 85_000.0,
            filing_status_mfj: true,
        });
        assert_eq!(res.grid.len(), 81);
        assert!(res.optimal_pv.lifetime_pv > 0.0);
        assert_eq!(res.breakevens.len(), 4);
    }
}
