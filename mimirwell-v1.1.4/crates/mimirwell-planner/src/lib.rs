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
}

pub fn run_retirement_simulation(input: &RetirementInput) -> RetirementResult {
    let horizon: usize = 33;
    let start_total = input.taxable_balance + input.traditional_balance + input.roth_balance;
    let real_mean = (input.expected_return_pct - input.inflation_pct) / 100.0;
    let vol = 0.12_f64;

    let paths = 400usize;
    let mut yearly_samples: Vec<Vec<f64>> = vec![Vec::with_capacity(paths); horizon];
    let mut successes = 0usize;

    let mut seed: u64 = 0x5EED_CAFE_2026_1210;
    let mut next_u01 = || -> f64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 11) as f64) / ((1u64 << 53) as f64)
    };

    for _ in 0..paths {
        let mut bal = start_total;
        let mut survived = true;
        for y in 0..horizon {
            let age_a = input.spouse_a_age + y as u32;
            let age_b = input.spouse_b_age + y as u32;

            let u1 = next_u01().max(1e-9);
            let u2 = next_u01();
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            let r = real_mean + vol * z;

            let mut need = input.annual_spending;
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
                bal += input.life_event_delta;
            }

            let net_draw = (need - income).max(0.0);
            bal = (bal - net_draw) * (1.0 + r);
            if bal <= 0.0 {
                bal = 0.0;
                survived = false;
            }
            yearly_samples[y].push(bal);
        }
        if survived {
            successes += 1;
        }
    }

    let mut projections = Vec::with_capacity(horizon);
    for (y, mut samples) in yearly_samples.into_iter().enumerate() {
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p10 = samples[(paths as f64 * 0.10) as usize];
        let p50 = samples[(paths as f64 * 0.50) as usize];
        let p90 = samples[(paths as f64 * 0.90) as usize];
        let age_a = input.spouse_a_age + y as u32;
        let age_b = input.spouse_b_age + y as u32;
        let est_magi = (input.part_time_income_annual * if (y as u32) < input.part_time_years { 1.0 } else { 0.0 })
            + (input.annual_spending * 0.65);
        projections.push(YearlyProjection {
            year: 2026 + y as u32,
            spouse_a_age: age_a,
            spouse_b_age: age_b,
            p10_balance: p10.round(),
            p50_balance: p50.round(),
            p90_balance: p90.round(),
            est_magi: est_magi.round(),
        });
    }

    let irmaa_cliff = 218_000.0;
    let current_est_magi = input.part_time_income_annual + (input.annual_spending * 0.60);
    let irmaa_headroom = (irmaa_cliff - current_est_magi).max(0.0);
    let roth_headroom = irmaa_headroom;

    RetirementResult {
        success_rate_pct: ((successes as f64 / paths as f64) * 1000.0).round() / 10.0,
        irmaa_cliff_mfj_2026: irmaa_cliff,
        current_est_magi: current_est_magi.round(),
        roth_conversion_headroom_22pct: roth_headroom.round(),
        irmaa_headroom: irmaa_headroom.round(),
        limits_2026: get_irs_limits(2026),
        limits_2027: get_irs_limits(2027),
        projections,
    }
}
