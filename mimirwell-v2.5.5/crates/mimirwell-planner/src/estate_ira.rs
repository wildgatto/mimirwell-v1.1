use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InheritedIraInput {
    pub account_balance: f64,
    pub expected_return_pct: f64,
    pub heir_marginal_rate_pct: f64,
    #[serde(default)]
    pub heir_peak_earning_years_remaining: u32,
    #[serde(default)]
    pub heir_post_peak_rate_pct: f64,
    #[serde(default)]
    pub decedent_had_begun_rmds: bool,
    #[serde(default)]
    pub is_roth_ira: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InheritedIraYearRow {
    pub year: u32,
    pub start_balance: f64,
    pub level_distribution: f64,
    pub level_tax: f64,
    pub lump_sum_distribution: f64,
    pub lump_sum_tax: f64,
    pub smart_distribution: f64,
    pub smart_tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InheritedIraComparison {
    pub level_total_tax: f64,
    pub level_after_tax_wealth: f64,
    pub year10_cliff_total_tax: f64,
    pub year10_cliff_after_tax_wealth: f64,
    pub smart_bracket_total_tax: f64,
    pub smart_bracket_after_tax_wealth: f64,
    pub tax_savings_smart_vs_cliff: f64,
    pub schedule: Vec<InheritedIraYearRow>,
}

/// Models SECURE Act 10-Year Rule distribution strategies:
/// 1) Level 1/N annual distributions
/// 2) Year-10 Cliff (defer all until Year 10, or minimal RMD if decedent had begun RMDs)
/// 3) Smart Bracket-Aware (defer during heir's peak earning years, accelerate in lower-bracket years)
pub fn model_inherited_ira_10yr(input: &InheritedIraInput) -> InheritedIraComparison {
    let r = input.expected_return_pct / 100.0;
    let peak_rate = if input.is_roth_ira { 0.0 } else { input.heir_marginal_rate_pct / 100.0 };
    let post_rate = if input.is_roth_ira {
        0.0
    } else if input.heir_post_peak_rate_pct > 0.0 {
        input.heir_post_peak_rate_pct / 100.0
    } else {
        peak_rate
    };

    let mut bal_level = input.account_balance;
    let mut bal_cliff = input.account_balance;
    let mut bal_smart = input.account_balance;

    let mut level_tax_sum = 0.0;
    let mut cliff_tax_sum = 0.0;
    let mut smart_tax_sum = 0.0;

    let mut level_net_sum = 0.0;
    let mut cliff_net_sum = 0.0;
    let mut smart_net_sum = 0.0;

    let mut schedule = Vec::with_capacity(10);

    for yr in 1..=10u32 {
        let rate_yr = if yr <= input.heir_peak_earning_years_remaining {
            peak_rate
        } else {
            post_rate
        };

        // 1. Level 1/remaining_years
        let rem = (11 - yr) as f64;
        let level_grown = bal_level * (1.0 + r);
        let level_dist = level_grown / rem;
        let level_tax = level_dist * rate_yr;
        bal_level = (level_grown - level_dist).max(0.0);
        level_tax_sum += level_tax;
        level_net_sum += level_dist - level_tax;

        // 2. Year-10 Cliff (if decedent had begun RMDs, take ~3.5% annual RMD in yrs 1-9, rest in yr 10)
        let cliff_grown = bal_cliff * (1.0 + r);
        let cliff_dist = if yr == 10 {
            cliff_grown
        } else if input.decedent_had_begun_rmds {
            cliff_grown * 0.035
        } else {
            0.0
        };
        // Year-10 lump sum often pushes heir up a bracket (+5% surcharge if > $200k traditional)
        let cliff_rate = if !input.is_roth_ira && yr == 10 && cliff_dist > 200_000.0 {
            (rate_yr + 0.05).min(0.37)
        } else {
            rate_yr
        };
        let cliff_tax = cliff_dist * cliff_rate;
        bal_cliff = (cliff_grown - cliff_dist).max(0.0);
        cliff_tax_sum += cliff_tax;
        cliff_net_sum += cliff_dist - cliff_tax;

        // 3. Smart Bracket-Aware: minimal during peak earning years, even split across post-peak years
        let smart_grown = bal_smart * (1.0 + r);
        let smart_dist = if yr == 10 {
            smart_grown
        } else if yr <= input.heir_peak_earning_years_remaining {
            if input.decedent_had_begun_rmds {
                smart_grown * 0.035
            } else {
                0.0
            }
        } else {
            smart_grown / rem
        };
        let smart_tax = smart_dist * rate_yr;
        bal_smart = (smart_grown - smart_dist).max(0.0);
        smart_tax_sum += smart_tax;
        smart_net_sum += smart_dist - smart_tax;

        schedule.push(InheritedIraYearRow {
            year: yr,
            start_balance: level_grown.round(),
            level_distribution: level_dist.round(),
            level_tax: level_tax.round(),
            lump_sum_distribution: cliff_dist.round(),
            lump_sum_tax: cliff_tax.round(),
            smart_distribution: smart_dist.round(),
            smart_tax: smart_tax.round(),
        });
    }

    InheritedIraComparison {
        level_total_tax: level_tax_sum.round(),
        level_after_tax_wealth: level_net_sum.round(),
        year10_cliff_total_tax: cliff_tax_sum.round(),
        year10_cliff_after_tax_wealth: cliff_net_sum.round(),
        smart_bracket_total_tax: smart_tax_sum.round(),
        smart_bracket_after_tax_wealth: smart_net_sum.round(),
        tax_savings_smart_vs_cliff: (cliff_tax_sum - smart_tax_sum).round(),
        schedule,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherited_ira_roth_has_zero_tax() {
        let res = model_inherited_ira_10yr(&InheritedIraInput {
            account_balance: 400_000.0,
            expected_return_pct: 6.0,
            heir_marginal_rate_pct: 32.0,
            heir_peak_earning_years_remaining: 4,
            heir_post_peak_rate_pct: 22.0,
            decedent_had_begun_rmds: false,
            is_roth_ira: true,
        });
        assert_eq!(res.level_total_tax, 0.0);
        assert_eq!(res.year10_cliff_total_tax, 0.0);
        assert!(res.year10_cliff_after_tax_wealth > res.level_after_tax_wealth);
    }

    #[test]
    fn inherited_ira_traditional_smart_beats_cliff() {
        let res = model_inherited_ira_10yr(&InheritedIraInput {
            account_balance: 500_000.0,
            expected_return_pct: 6.0,
            heir_marginal_rate_pct: 32.0,
            heir_peak_earning_years_remaining: 3,
            heir_post_peak_rate_pct: 22.0,
            decedent_had_begun_rmds: false,
            is_roth_ira: false,
        });
        assert!(res.smart_bracket_total_tax < res.year10_cliff_total_tax);
        assert!(res.tax_savings_smart_vs_cliff > 0.0);
    }
}
