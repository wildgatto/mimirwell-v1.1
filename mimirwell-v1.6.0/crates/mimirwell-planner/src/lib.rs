use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributionLimits {
    pub tax_year: u32,
    pub k401_base: f64,
    pub k401_catchup_50: f64,
    pub k401_catchup_60_63: f64,
    pub ira_base: f64,
    pub ira_catchup_50: f64,
    pub hsa_self: f64,
    pub hsa_family: f64,
    pub hsa_catchup_55: f64,
    pub irmaa_mfj_tier1: f64,
}

pub fn get_irs_limits(year: u32) -> ContributionLimits {
    if year >= 2027 {
        ContributionLimits {
            tax_year: 2027,
            k401_base: 25_500.0,
            k401_catchup_50: 8_500.0,
            k401_catchup_60_63: 11_750.0,
            ira_base: 7_500.0,
            ira_catchup_50: 1_100.0,
            hsa_self: 4_500.0,
            hsa_family: 9_000.0,
            hsa_catchup_55: 1_000.0,
            irmaa_mfj_tier1: 224_000.0,
        }
    } else {
        ContributionLimits {
            tax_year: 2026,
            k401_base: 24_500.0,
            k401_catchup_50: 8_000.0,
            k401_catchup_60_63: 11_250.0,
            ira_base: 7_500.0,
            ira_catchup_50: 1_100.0,
            hsa_self: 4_400.0,
            hsa_family: 8_750.0,
            hsa_catchup_55: 1_000.0,
            irmaa_mfj_tier1: 218_000.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebtAccountInput {
    pub name: String,
    pub balance: f64,
    pub apr_pct: f64,
    pub min_payment: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebtPayoffComparison {
    pub snowball_months: u32,
    pub snowball_interest: f64,
    pub avalanche_months: u32,
    pub avalanche_interest: f64,
    pub interest_saved_by_avalanche: f64,
}

fn simulate_debt_strategy(mut debts: Vec<DebtAccountInput>, extra_monthly: f64, avalanche: bool) -> (u32, f64) {
    let mut months = 0u32;
    let mut total_interest = 0.0;
    while months < 480 && debts.iter().any(|d| d.balance > 0.01) {
        months += 1;
        let mut pool = extra_monthly;
        for d in &mut debts {
            if d.balance <= 0.01 {
                pool += d.min_payment;
                continue;
            }
            let interest = d.balance * (d.apr_pct / 100.0 / 12.0);
            total_interest += interest;
            d.balance += interest;
            let pay = d.min_payment.min(d.balance);
            d.balance -= pay;
            if pay < d.min_payment {
                pool += d.min_payment - pay;
            }
        }
        if avalanche {
            debts.sort_by(|a, b| b.apr_pct.partial_cmp(&a.apr_pct).unwrap_or(std::cmp::Ordering::Equal));
        } else {
            debts.sort_by(|a, b| a.balance.partial_cmp(&b.balance).unwrap_or(std::cmp::Ordering::Equal));
        }
        for d in &mut debts {
            if d.balance > 0.01 && pool > 0.0 {
                let extra = pool.min(d.balance);
                d.balance -= extra;
                pool -= extra;
            }
        }
    }
    (months, total_interest.round())
}

pub fn compare_debt_payoff(debts: &[DebtAccountInput], extra_monthly: f64) -> DebtPayoffComparison {
    let (sm, si) = simulate_debt_strategy(debts.to_vec(), extra_monthly, false);
    let (am, ai) = simulate_debt_strategy(debts.to_vec(), extra_monthly, true);
    DebtPayoffComparison {
        snowball_months: sm,
        snowball_interest: si,
        avalanche_months: am,
        avalanche_interest: ai,
        interest_saved_by_avalanche: (si - ai).max(0.0).round(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetirementInput {
    pub spouse_a_age: u32,
    pub spouse_b_age: u32,
    pub spouse_a_ss_age: u32,
    pub spouse_b_ss_age: u32,
    pub spouse_a_ss_annual: f64,
    pub spouse_b_ss_annual: f64,
    pub taxable_balance: f64,
    pub traditional_balance: f64,
    pub roth_balance: f64,
    pub annual_spending: f64,
    pub healthcare_bridge_annual: f64,
    pub part_time_income_annual: f64,
    pub part_time_years: u32,
    pub expected_return_pct: f64,
    pub inflation_pct: f64,
    pub life_event_year_offset: u32, // e.g., 2 years from now
    pub life_event_delta: f64,       // positive = inheritance/windfall, negative = home/RV purchase
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YearlyProjection {
    pub year: u32,
    pub spouse_a_age: u32,
    pub spouse_b_age: u32,
    pub p10_balance: f64,
    pub p50_balance: f64,
    pub p90_balance: f64,
    pub est_magi: f64,
    #[serde(default)]
    pub est_rmd: f64,
    #[serde(default)]
    pub est_tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetirementResult {
    pub success_rate_pct: f64,
    pub irmaa_cliff_mfj_2026: f64,
    pub current_est_magi: f64,
    pub roth_conversion_headroom_22pct: f64,
    pub irmaa_headroom: f64,
    pub limits_2026: ContributionLimits,
    pub limits_2027: ContributionLimits,
    pub projections: Vec<YearlyProjection>,
    #[serde(default)]
    pub rmd_start_age: u32,
    #[serde(default)]
    pub peak_est_rmd: f64,
    #[serde(default)]
    pub recommended_annual_roth_conversion: f64,
    #[serde(default)]
    pub ss_claiming_notes: String,
}

fn rmd_divisor(age: u32) -> f64 {
    match age {
        72 => 27.4, 73 => 26.5, 74 => 25.5, 75 => 24.6, 76 => 23.7,
        77 => 22.9, 78 => 22.0, 79 => 21.1, 80 => 20.2, 81 => 19.4,
        82 => 18.5, 83 => 17.7, 84 => 16.8, 85 => 16.0, 86 => 15.2,
        87 => 14.4, 88 => 13.7, 89 => 12.9, 90 => 12.2, 91 => 11.5,
        92 => 10.8, 93 => 10.1, 94 => 9.5,  95 => 8.9,  _ => (27.4 - (age.saturating_sub(72) as f64) * 0.85).max(5.0),
    }
}

fn estimate_mfj_federal_tax(ordinary_income: f64, ltcg_income: f64) -> f64 {
    let std_ded = 32_200.0;
    let taxable_ord = (ordinary_income - std_ded).max(0.0);
    // Progressive 2026 MFJ ordinary brackets approximation: 10% up to 24.8k, 12% to 100.8k, 22% to 211.4k, 24%+ above
    let mut ord_tax = 0.0;
    let b1 = taxable_ord.min(24_800.0);
    ord_tax += b1 * 0.10;
    if taxable_ord > 24_800.0 {
        let b2 = (taxable_ord - 24_800.0).min(76_000.0);
        ord_tax += b2 * 0.12;
    }
    if taxable_ord > 100_800.0 {
        let b3 = (taxable_ord - 100_800.0).min(110_600.0);
        ord_tax += b3 * 0.22;
    }
    if taxable_ord > 211_400.0 {
        ord_tax += (taxable_ord - 211_400.0) * 0.24;
    }
    // 0% LTCG up to ~98.9k taxable total, 15% above
    let total_taxable = taxable_ord + ltcg_income.max(0.0);
    let ltcg_tax = if total_taxable <= 98_900.0 {
        0.0
    } else {
        (total_taxable - 98_900.0).min(ltcg_income.max(0.0)) * 0.15
    };
    ord_tax + ltcg_tax
}

pub fn run_retirement_simulation(input: &RetirementInput) -> RetirementResult {
    let horizon: usize = 33;
    let real_mean = (input.expected_return_pct - input.inflation_pct) / 100.0;
    let vol = 0.12_f64;
    // SECURE 2.0: birth year <= 1959 (age >= 67 in 2026) uses age 73; younger cohorts use age 75
    let rmd_start_age: u32 = if input.spouse_a_age >= 67 { 73 } else { 75 };

    let paths = 400usize;
    let mut yearly_samples: Vec<Vec<f64>> = vec![Vec::with_capacity(paths); horizon];
    let mut yearly_rmd_sums: Vec<f64> = vec![0.0; horizon];
    let mut yearly_tax_sums: Vec<f64> = vec![0.0; horizon];
    let mut yearly_magi_sums: Vec<f64> = vec![0.0; horizon];
    let mut successes = 0usize;

    let mut seed: u64 = 0x5EED_CAFE_2026_1210;
    let mut next_u01 = || -> f64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 11) as f64) / ((1u64 << 53) as f64)
    };

    for _ in 0..paths {
        let mut tax_b = input.taxable_balance.max(0.0);
        let mut trad_b = input.traditional_balance.max(0.0);
        let mut roth_b = input.roth_balance.max(0.0);
        let mut survived = true;

        for y in 0..horizon {
            let age_a = input.spouse_a_age + y as u32;
            let age_b = input.spouse_b_age + y as u32;

            let u1 = next_u01().max(1e-9);
            let u2 = next_u01();
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            let r = real_mean + vol * z;

            if (y as u32) == input.life_event_year_offset {
                tax_b = (tax_b + input.life_event_delta).max(0.0);
            }

            let mut need = input.annual_spending;
            if age_a < 65 || age_b < 65 {
                need += input.healthcare_bridge_annual;
            }
            let part_time = if (y as u32) < input.part_time_years { input.part_time_income_annual } else { 0.0 };
            let ss_total = (if age_a >= input.spouse_a_ss_age { input.spouse_a_ss_annual } else { 0.0 })
                + (if age_b >= input.spouse_b_ss_age { input.spouse_b_ss_annual } else { 0.0 });

            // Mandatory SECURE 2.0 RMD from Traditional bucket
            let rmd_draw = if age_a >= rmd_start_age && trad_b > 0.0 {
                (trad_b / rmd_divisor(age_a)).min(trad_b)
            } else {
                0.0
            };
            trad_b -= rmd_draw;

            let guaranteed_inflow = part_time + ss_total + rmd_draw;
            let shortfall = (need - guaranteed_inflow).max(0.0);

            // Tax-aware withdrawal order: Taxable -> Traditional -> Roth
            let draw_tax = shortfall.min(tax_b);
            tax_b -= draw_tax;
            let rem1 = (shortfall - draw_tax).max(0.0);

            let draw_trad_extra = rem1.min(trad_b);
            trad_b -= draw_trad_extra;
            let rem2 = (rem1 - draw_trad_extra).max(0.0);

            let draw_roth = rem2.min(roth_b);
            roth_b -= draw_roth;

            // Provisional income SS taxability (up to 85%) + ordinary & LTCG taxes
            let ord_other = part_time + rmd_draw + draw_trad_extra;
            let prov_inc = ord_other + (draw_tax * 0.4) + (ss_total * 0.5);
            let ss_taxable = if prov_inc > 44_000.0 { ss_total * 0.85 } else if prov_inc > 32_000.0 { ss_total * 0.50 } else { 0.0 };
            let est_magi = ord_other + ss_taxable + (draw_tax * 0.35);
            let tax_owed = estimate_mfj_federal_tax(ord_other + ss_taxable, draw_tax * 0.35);

            // Pay estimated tax drag from remaining buckets
            let mut tax_rem = tax_owed;
            let t1 = tax_rem.min(tax_b);
            tax_b -= t1;
            tax_rem -= t1;
            let t2 = tax_rem.min(trad_b);
            trad_b -= t2;
            tax_rem -= t2;
            let t3 = tax_rem.min(roth_b);
            roth_b -= t3;

            // Excess RMD / cashflow goes back to Taxable
            let surplus = (guaranteed_inflow - need - tax_owed).max(0.0);
            tax_b += surplus;

            tax_b = (tax_b * (1.0 + r)).max(0.0);
            trad_b = (trad_b * (1.0 + r)).max(0.0);
            roth_b = (roth_b * (1.0 + r)).max(0.0);

            let total_bal = tax_b + trad_b + roth_b;
            if total_bal <= 0.0 {
                survived = false;
            }
            yearly_samples[y].push(total_bal);
            yearly_rmd_sums[y] += rmd_draw;
            yearly_tax_sums[y] += tax_owed;
            yearly_magi_sums[y] += est_magi;
        }
        if survived {
            successes += 1;
        }
    }

    let mut projections = Vec::with_capacity(horizon);
    let mut peak_est_rmd = 0.0_f64;
    for (y, mut samples) in yearly_samples.into_iter().enumerate() {
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p10 = samples[(paths as f64 * 0.10) as usize];
        let p50 = samples[(paths as f64 * 0.50) as usize];
        let p90 = samples[(paths as f64 * 0.90) as usize];
        let avg_rmd = (yearly_rmd_sums[y] / paths as f64).round();
        let avg_tax = (yearly_tax_sums[y] / paths as f64).round();
        let avg_magi = (yearly_magi_sums[y] / paths as f64).round();
        if avg_rmd > peak_est_rmd {
            peak_est_rmd = avg_rmd;
        }
        projections.push(YearlyProjection {
            year: 2026 + y as u32,
            spouse_a_age: input.spouse_a_age + y as u32,
            spouse_b_age: input.spouse_b_age + y as u32,
            p10_balance: p10.round(),
            p50_balance: p50.round(),
            p90_balance: p90.round(),
            est_magi: avg_magi,
            est_rmd: avg_rmd,
            est_tax: avg_tax,
        });
    }

    let irmaa_cliff = 218_000.0;
    let bracket_22_gross_ceiling_mfj = 243_600.0; // $211,400 22% taxable ceiling + $32,200 std deduction
    let current_est_magi = projections.first().map(|p| p.est_magi).unwrap_or(input.part_time_income_annual + input.annual_spending * 0.60);
    let irmaa_headroom = (irmaa_cliff - current_est_magi).max(0.0);
    let roth_headroom = (bracket_22_gross_ceiling_mfj - current_est_magi).max(0.0);
    let recommended_conv = roth_headroom.min(irmaa_headroom).min(input.traditional_balance.max(0.0)).round();

    let combined_fra_ss = input.spouse_a_ss_annual + input.spouse_b_ss_annual;
    let ss_62 = (combined_fra_ss * 0.70).round();
    let ss_70 = (combined_fra_ss * 1.24).round();
    let ss_claiming_notes = format!(
        "Combined SS: Age 62 ~${:.0}/yr (-30%), FRA 67 ~${:.0}/yr, Age 70 ~${:.0}/yr (+24% delayed credits).",
        ss_62, combined_fra_ss.round(), ss_70
    );

    RetirementResult {
        success_rate_pct: ((successes as f64 / paths as f64) * 1000.0).round() / 10.0,
        irmaa_cliff_mfj_2026: irmaa_cliff,
        current_est_magi: current_est_magi.round(),
        roth_conversion_headroom_22pct: roth_headroom.round(),
        irmaa_headroom: irmaa_headroom.round(),
        limits_2026: get_irs_limits(2026),
        limits_2027: get_irs_limits(2027),
        projections,
        rmd_start_age,
        peak_est_rmd,
        recommended_annual_roth_conversion: recommended_conv,
        ss_claiming_notes,
    }
}

// =============================================================================
// v1.2.0 — Historical Cohort Backtesting, Withdrawal Sequencing & Guardrails
// =============================================================================

/// Annual real (inflation-adjusted) returns for a 60/40 US Equity / Treasury blend (1928–2025).
const HISTORICAL_60_40_REAL: &[f64] = &[
    0.26, -0.05, -0.10, -0.22, 0.04, 0.28, 0.02, 0.27, 0.20, -0.23,
    0.19, 0.01, -0.06, -0.14, 0.03, 0.12, 0.10, 0.20, -0.19, -0.05,
    0.02, 0.13, 0.12, 0.08, 0.10, 0.00, 0.30, 0.18, 0.01, -0.08,
    0.22, 0.05, 0.04, 0.15, -0.04, 0.12, 0.09, 0.06, -0.08, 0.11,
    0.03, -0.11, 0.02, 0.08, 0.09, -0.16, -0.24, 0.17, 0.14, -0.10,
    -0.04, 0.01, 0.09, -0.09, 0.19, 0.10, 0.04, 0.22, 0.16, 0.00,
    0.08, 0.17, -0.06, 0.21, 0.04, 0.08, -0.04, 0.27, 0.11, 0.21,
    0.20, 0.08, -0.04, -0.07, -0.11, 0.16, 0.06, 0.02, 0.08, 0.02,
    -0.21, 0.15, 0.10, 0.02, 0.10, 0.16, 0.10, 0.01, 0.06, 0.12,
    -0.05, 0.20, 0.14, 0.10, -0.21, 0.13, 0.12, 0.09,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestOptions {
    pub withdrawal_order: String,     // "taxable_first" | "pro_rata" | "traditional_first"
    pub enable_guardrails: bool,
    pub guardrail_cut_pct: f64,       // e.g. 10.0 = trim spending 10% after a down year
    pub guardrail_raise_pct: f64,     // e.g. 5.0 = allow +5% spending raise after strong surplus
}

impl Default for BacktestOptions {
    fn default() -> Self {
        Self {
            withdrawal_order: "taxable_first".into(),
            enable_guardrails: true,
            guardrail_cut_pct: 10.0,
            guardrail_raise_pct: 5.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CohortOutcome {
    pub start_year: u32,
    pub survived: bool,
    pub ending_balance: f64,
    pub min_balance: f64,
    pub years_depleted: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub total_cohorts: usize,
    pub survived_cohorts: usize,
    pub historical_success_rate_pct: f64,
    pub median_ending_balance: f64,
    pub worst_cohort_year: u32,
    pub worst_ending_balance: f64,
    pub best_cohort_year: u32,
    pub best_ending_balance: f64,
    pub est_lifetime_tax_saved: f64,
    pub cohorts: Vec<CohortOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioComparison {
    pub plan_a_label: String,
    pub plan_b_label: String,
    pub plan_a_mc_success_pct: f64,
    pub plan_b_mc_success_pct: f64,
    pub plan_a_hist_success_pct: f64,
    pub plan_b_hist_success_pct: f64,
    pub plan_a_p50_end: f64,
    pub plan_b_p50_end: f64,
    pub plan_a_hist_median_end: f64,
    pub plan_b_hist_median_end: f64,
    pub plan_a_backtest: BacktestResult,
    pub plan_b_backtest: BacktestResult,
}

pub fn run_historical_backtest(input: &RetirementInput, opts: &BacktestOptions) -> BacktestResult {
    let horizon = 30usize;
    let n = HISTORICAL_60_40_REAL.len();
    let max_start = n.saturating_sub(horizon);
    let mut cohorts = Vec::with_capacity(max_start + 1);
    let mut survived_cohorts = 0usize;

    // Tax-drag factor based on withdrawal sequencing
    let tax_drag = match opts.withdrawal_order.as_str() {
        "traditional_first" => 0.16,
        "pro_rata" => 0.11,
        _ => 0.08, // taxable_first
    };

    for start_idx in 0..=max_start {
        let mut tax_bal = input.taxable_balance;
        let mut trad_bal = input.traditional_balance;
        let mut roth_bal = input.roth_balance;
        let start_total = (tax_bal + trad_bal + roth_bal).max(1.0);
        let mut min_bal = start_total;
        let mut survived = true;
        let mut depleted_yr = None;
        let mut spend_mult = 1.0_f64;

        for y in 0..horizon {
            let r = HISTORICAL_60_40_REAL[start_idx + y];
            let age_a = input.spouse_a_age + y as u32;
            let age_b = input.spouse_b_age + y as u32;

            let total_before = tax_bal + trad_bal + roth_bal;
            if opts.enable_guardrails {
                if total_before < start_total * 0.75 {
                    spend_mult = (1.0 - opts.guardrail_cut_pct / 100.0).max(0.75);
                } else if total_before > start_total * 1.35 {
                    spend_mult = (1.0 + opts.guardrail_raise_pct / 100.0).min(1.15);
                } else {
                    spend_mult = 1.0;
                }
            }

            let mut need = input.annual_spending * spend_mult;
            if age_a < 65 || age_b < 65 {
                need += input.healthcare_bridge_annual;
            }
            let mut income = 0.0;
            if (y as u32) < input.part_time_years {
                income += input.part_time_income_annual;
            }
            if age_a >= input.spouse_a_ss_age {
                income += input.spouse_a_ss_annual;
            }
            if age_b >= input.spouse_b_ss_age {
                income += input.spouse_b_ss_annual;
            }
            if (y as u32) == input.life_event_year_offset {
                tax_bal = (tax_bal + input.life_event_delta).max(0.0);
            }

            let mut draw = (need - income).max(0.0) * (1.0 + tax_drag * 0.25);
            match opts.withdrawal_order.as_str() {
                "traditional_first" => {
                    let d1 = draw.min(trad_bal); trad_bal -= d1; draw -= d1;
                    let d2 = draw.min(tax_bal); tax_bal -= d2; draw -= d2;
                    let d3 = draw.min(roth_bal); roth_bal -= d3;
                }
                "pro_rata" => {
                    let tot = (tax_bal + trad_bal + roth_bal).max(1.0);
                    let f_tax = tax_bal / tot;
                    let f_trad = trad_bal / tot;
                    let f_roth = roth_bal / tot;
                    tax_bal = (tax_bal - draw * f_tax).max(0.0);
                    trad_bal = (trad_bal - draw * f_trad).max(0.0);
                    roth_bal = (roth_bal - draw * f_roth).max(0.0);
                }
                _ => {
                    let d1 = draw.min(tax_bal); tax_bal -= d1; draw -= d1;
                    let d2 = draw.min(trad_bal); trad_bal -= d2; draw -= d2;
                    let d3 = draw.min(roth_bal); roth_bal -= d3;
                }
            }

            tax_bal = (tax_bal * (1.0 + r)).max(0.0);
            trad_bal = (trad_bal * (1.0 + r)).max(0.0);
            roth_bal = (roth_bal * (1.0 + r)).max(0.0);
            let total_after = tax_bal + trad_bal + roth_bal;
            if total_after < min_bal {
                min_bal = total_after;
            }
            if total_after <= 1.0 && survived {
                survived = false;
                depleted_yr = Some((y + 1) as u32);
            }
        }
        if survived {
            survived_cohorts += 1;
        }
        cohorts.push(CohortOutcome {
            start_year: 1928 + start_idx as u32,
            survived,
            ending_balance: (tax_bal + trad_bal + roth_bal).round(),
            min_balance: min_bal.round(),
            years_depleted: depleted_yr,
        });
    }

    let total_cohorts = cohorts.len();
    let historical_success_rate_pct = if total_cohorts == 0 {
        0.0
    } else {
        ((survived_cohorts as f64 / total_cohorts as f64) * 1000.0).round() / 10.0
    };

    let mut ends: Vec<f64> = cohorts.iter().map(|c| c.ending_balance).collect();
    ends.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_ending_balance = ends.get(ends.len() / 2).copied().unwrap_or(0.0);

    let worst = cohorts
        .iter()
        .min_by(|a, b| a.ending_balance.partial_cmp(&b.ending_balance).unwrap_or(std::cmp::Ordering::Equal))
        .cloned();
    let best = cohorts
        .iter()
        .max_by(|a, b| a.ending_balance.partial_cmp(&b.ending_balance).unwrap_or(std::cmp::Ordering::Equal))
        .cloned();

    let baseline_tax_drag = 0.16;
    let est_lifetime_tax_saved = ((baseline_tax_drag - tax_drag).max(0.0) * input.traditional_balance * 0.5).round();

    BacktestResult {
        total_cohorts,
        survived_cohorts,
        historical_success_rate_pct,
        median_ending_balance,
        worst_cohort_year: worst.as_ref().map(|c| c.start_year).unwrap_or(1928),
        worst_ending_balance: worst.as_ref().map(|c| c.ending_balance).unwrap_or(0.0),
        best_cohort_year: best.as_ref().map(|c| c.start_year).unwrap_or(1928),
        best_ending_balance: best.as_ref().map(|c| c.ending_balance).unwrap_or(0.0),
        est_lifetime_tax_saved,
        cohorts,
    }
}

pub fn compare_retirement_scenarios(
    plan_a_label: String,
    plan_a: &RetirementInput,
    opts_a: &BacktestOptions,
    plan_b_label: String,
    plan_b: &RetirementInput,
    opts_b: &BacktestOptions,
) -> ScenarioComparison {
    let mc_a = run_retirement_simulation(plan_a);
    let mc_b = run_retirement_simulation(plan_b);
    let bt_a = run_historical_backtest(plan_a, opts_a);
    let bt_b = run_historical_backtest(plan_b, opts_b);
    ScenarioComparison {
        plan_a_label,
        plan_b_label,
        plan_a_mc_success_pct: mc_a.success_rate_pct,
        plan_b_mc_success_pct: mc_b.success_rate_pct,
        plan_a_hist_success_pct: bt_a.historical_success_rate_pct,
        plan_b_hist_success_pct: bt_b.historical_success_rate_pct,
        plan_a_p50_end: mc_a.projections.last().map(|p| p.p50_balance).unwrap_or(0.0),
        plan_b_p50_end: mc_b.projections.last().map(|p| p.p50_balance).unwrap_or(0.0),
        plan_a_hist_median_end: bt_a.median_ending_balance,
        plan_b_hist_median_end: bt_b.median_ending_balance,
        plan_a_backtest: bt_a,
        plan_b_backtest: bt_b,
    }
}

#[cfg(test)]
mod v120_planner_tests {
    use super::*;

    #[test]
    fn historical_backtest_and_scenario_compare_run_cleanly() {
        let base = RetirementInput {
            spouse_a_age: 57,
            spouse_b_age: 55,
            spouse_a_ss_age: 67,
            spouse_b_ss_age: 67,
            spouse_a_ss_annual: 36000.0,
            spouse_b_ss_annual: 28000.0,
            taxable_balance: 350000.0,
            traditional_balance: 700000.0,
            roth_balance: 200000.0,
            annual_spending: 80000.0,
            healthcare_bridge_annual: 15000.0,
            part_time_income_annual: 20000.0,
            part_time_years: 3,
            expected_return_pct: 6.5,
            inflation_pct: 2.5,
            life_event_year_offset: 0,
            life_event_delta: 0.0,
        };
        let mut plan_b = base.clone();
        plan_b.annual_spending = 72000.0;

        let cmp = compare_retirement_scenarios(
            "Plan A".into(),
            &base,
            &BacktestOptions::default(),
            "Plan B".into(),
            &plan_b,
            &BacktestOptions { withdrawal_order: "taxable_first".into(), enable_guardrails: true, guardrail_cut_pct: 10.0, guardrail_raise_pct: 5.0 },
        );
        assert!(cmp.plan_a_backtest.total_cohorts >= 60);
        assert!(cmp.plan_b_hist_success_pct >= cmp.plan_a_hist_success_pct);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MortgageRefiInput {
    pub current_balance: f64,
    pub current_rate_pct: f64,
    pub remaining_months: u32,
    pub new_rate_pct: f64,
    pub new_term_months: u32,
    pub closing_costs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MortgageRefiResult {
    pub current_monthly_payment: f64,
    pub new_monthly_payment: f64,
    pub monthly_savings: f64,
    pub break_even_months: Option<f64>,
    pub current_total_interest: f64,
    pub new_total_interest: f64,
    pub net_lifetime_savings: f64,
}

fn monthly_pmt(principal: f64, annual_rate_pct: f64, months: u32) -> f64 {
    if months == 0 || principal <= 0.0 {
        return 0.0;
    }
    let r = (annual_rate_pct / 100.0) / 12.0;
    if r <= 0.0 {
        return principal / (months as f64);
    }
    let f = (1.0 + r).powi(months as i32);
    principal * (r * f) / (f - 1.0)
}

pub fn calculate_mortgage_refi(input: &MortgageRefiInput) -> MortgageRefiResult {
    let cur_pmt = monthly_pmt(input.current_balance, input.current_rate_pct, input.remaining_months);
    let new_pmt = monthly_pmt(input.current_balance, input.new_rate_pct, input.new_term_months);
    let monthly_savings = cur_pmt - new_pmt;
    let break_even_months = if monthly_savings > 0.0 {
        Some((input.closing_costs / monthly_savings * 10.0).round() / 10.0)
    } else {
        None
    };
    let cur_int = (cur_pmt * input.remaining_months as f64 - input.current_balance).max(0.0);
    let new_int = (new_pmt * input.new_term_months as f64 - input.current_balance).max(0.0);
    let net_savings = cur_int - new_int - input.closing_costs;
    MortgageRefiResult {
        current_monthly_payment: (cur_pmt * 100.0).round() / 100.0,
        new_monthly_payment: (new_pmt * 100.0).round() / 100.0,
        monthly_savings: (monthly_savings * 100.0).round() / 100.0,
        break_even_months,
        current_total_interest: cur_int.round(),
        new_total_interest: new_int.round(),
        net_lifetime_savings: net_savings.round(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RentVsBuyInput {
    pub home_price: f64,
    pub down_payment_pct: f64,
    pub mortgage_rate_pct: f64,
    pub term_years: u32,
    pub property_tax_pct: f64,
    pub maintenance_pct: f64,
    pub home_appreciation_pct: f64,
    pub monthly_rent: f64,
    pub rent_growth_pct: f64,
    pub investment_return_pct: f64,
    pub horizon_years: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RentVsBuyResult {
    pub buy_net_wealth: f64,
    pub rent_net_wealth: f64,
    pub buy_advantage: f64,
    pub break_even_year: Option<u32>,
    pub ending_home_value: f64,
    pub ending_mortgage_balance: f64,
}

pub fn calculate_rent_vs_buy(input: &RentVsBuyInput) -> RentVsBuyResult {
    let down = input.home_price * (input.down_payment_pct / 100.0);
    let buy_closing = input.home_price * 0.03;
    let mut loan = (input.home_price - down).max(0.0);
    let pmt = monthly_pmt(loan, input.mortgage_rate_pct, input.term_years * 12);
    let r_m = (input.mortgage_rate_pct / 100.0) / 12.0;

    let mut home_val = input.home_price;
    let mut renter_portfolio = down + buy_closing;
    let mut cur_rent = input.monthly_rent;
    let mut break_even_year = None;

    let mut buy_wealth = 0.0;
    let mut rent_wealth = renter_portfolio;

    for yr in 1..=input.horizon_years.max(1) {
        let mut annual_mortgage_paid = 0.0;
        for _ in 0..12 {
            if loan > 0.0 {
                let interest = loan * r_m;
                let principal = (pmt - interest).min(loan).max(0.0);
                loan = (loan - principal).max(0.0);
                annual_mortgage_paid += interest + principal;
            }
        }
        let annual_owner_cost = annual_mortgage_paid
            + home_val * ((input.property_tax_pct + input.maintenance_pct) / 100.0);
        let annual_rent_cost = cur_rent * 12.0;
        let diff = annual_owner_cost - annual_rent_cost;
        renter_portfolio = (renter_portfolio * (1.0 + input.investment_return_pct / 100.0) + diff).max(0.0);
        home_val *= 1.0 + input.home_appreciation_pct / 100.0;
        cur_rent *= 1.0 + input.rent_growth_pct / 100.0;

        let sell_cost = home_val * 0.06;
        buy_wealth = (home_val - sell_cost - loan).round();
        rent_wealth = renter_portfolio.round();
        if break_even_year.is_none() && buy_wealth >= rent_wealth {
            break_even_year = Some(yr);
        }
    }

    RentVsBuyResult {
        buy_net_wealth: buy_wealth,
        rent_net_wealth: rent_wealth,
        buy_advantage: (buy_wealth - rent_wealth).round(),
        break_even_year,
        ending_home_value: home_val.round(),
        ending_mortgage_balance: loan.round(),
    }
}

#[cfg(test)]
mod v122_planner_tests {
    use super::*;

    #[test]
    fn refi_and_rent_vs_buy_compute_cleanly() {
        let refi = calculate_mortgage_refi(&MortgageRefiInput {
            current_balance: 300_000.0,
            current_rate_pct: 7.0,
            remaining_months: 300,
            new_rate_pct: 5.5,
            new_term_months: 300,
            closing_costs: 4_500.0,
        });
        assert!(refi.monthly_savings > 200.0);
        assert!(refi.break_even_months.unwrap() < 24.0);

        let rvb = calculate_rent_vs_buy(&RentVsBuyInput {
            home_price: 450_000.0,
            down_payment_pct: 20.0,
            mortgage_rate_pct: 6.25,
            term_years: 30,
            property_tax_pct: 1.1,
            maintenance_pct: 1.0,
            home_appreciation_pct: 3.5,
            monthly_rent: 2_500.0,
            rent_growth_pct: 3.0,
            investment_return_pct: 7.0,
            horizon_years: 10,
        });
        assert!(rvb.ending_home_value > 450_000.0);
    }

    #[test]
    fn debt_snowball_and_avalanche_roll_over_freed_minimums() {
        let debts = vec![
            DebtAccountInput {
                name: "Small Card".into(),
                balance: 500.0,
                apr_pct: 12.0,
                min_payment: 250.0,
            },
            DebtAccountInput {
                name: "Large Loan".into(),
                balance: 5_000.0,
                apr_pct: 20.0,
                min_payment: 150.0,
            },
        ];
        let cmp = compare_debt_payoff(&debts, 0.0);
        // After Small Card finishes (~2 months), its $250/mo rolls into Large Loan ($400/mo total),
        // paying off $5,000 at 20% APR in well under 20 months (without rollover it would take ~50+ months).
        assert!(cmp.snowball_months <= 20, "expected rollover <= 20 months, got {}", cmp.snowball_months);
        assert!(cmp.avalanche_months <= 20, "expected rollover <= 20 months, got {}", cmp.avalanche_months);
    }

    #[test]
    fn retirement_models_separate_buckets_rmds_and_22pct_roth_headroom() {
        let res = run_retirement_simulation(&RetirementInput {
            spouse_a_age: 57,
            spouse_b_age: 55,
            spouse_a_ss_age: 67,
            spouse_b_ss_age: 67,
            spouse_a_ss_annual: 34_000.0,
            spouse_b_ss_annual: 26_000.0,
            taxable_balance: 300_000.0,
            traditional_balance: 700_000.0,
            roth_balance: 200_000.0,
            annual_spending: 88_000.0,
            healthcare_bridge_annual: 16_000.0,
            part_time_income_annual: 24_000.0,
            part_time_years: 4,
            expected_return_pct: 6.5,
            inflation_pct: 2.5,
            life_event_year_offset: 2,
            life_event_delta: -25_000.0,
        });
        assert_eq!(res.rmd_start_age, 75);
        assert!(res.peak_est_rmd > 0.0);
        assert!(res.roth_conversion_headroom_22pct > res.irmaa_headroom);
        assert!(res.ss_claiming_notes.contains("Age 70"));
    }
}
