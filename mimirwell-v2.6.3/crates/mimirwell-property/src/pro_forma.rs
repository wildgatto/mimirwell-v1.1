use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap_or(Decimal::ZERO)
}

fn default_recovery_years() -> Decimal {
    Decimal::new(275, 1) // 27.5 years residential MACRS
}

fn default_placed_month() -> u32 {
    1
}

/// IRS Pub. 946 Table A-6 (Residential Rental 27.5-yr, Mid-Month Convention) Year-1 percentages.
const MACRS_27_5_YR1_PCT: [(&str, u32); 12] = [
    ("3.485", 1),
    ("3.182", 2),
    ("2.879", 3),
    ("2.576", 4),
    ("2.273", 5),
    ("1.970", 6),
    ("1.667", 7),
    ("1.364", 8),
    ("1.061", 9),
    ("0.758", 10),
    ("0.455", 11),
    ("0.152", 12),
];

/// IRS Pub. 946 Table A-7a (Nonresidential 39-yr, Mid-Month Convention) Year-1 percentages.
const MACRS_39_YR1_PCT: [(&str, u32); 12] = [
    ("2.461", 1),
    ("2.247", 2),
    ("2.033", 3),
    ("1.819", 4),
    ("1.605", 5),
    ("1.391", 6),
    ("1.177", 7),
    ("0.963", 8),
    ("0.749", 9),
    ("0.535", 10),
    ("0.321", 11),
    ("0.107", 12),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealEstateProFormaInput {
    pub purchase_price: Decimal,
    /// Percentage of purchase price attributable to non-depreciable land (e.g., 20.0).
    pub land_value_pct: Decimal,
    #[serde(default)]
    pub capitalized_improvements: Decimal,
    pub down_payment_pct: Decimal,
    pub interest_rate_pct: Decimal,
    pub loan_term_years: u32,
    pub gross_monthly_rent: Decimal,
    pub vacancy_rate_pct: Decimal,
    pub annual_operating_expenses: Decimal,
    pub marginal_tax_rate_pct: Decimal,
    /// Recovery period: 27.5 (residential) or 39.0 (commercial). Defaults to 27.5.
    #[serde(default = "default_recovery_years")]
    pub recovery_period_years: Decimal,
    /// Month placed in service (1..=12) for IRS mid-month convention Year-1 proration.
    #[serde(default = "default_placed_month")]
    pub placed_in_service_month: u32,
    pub accumulated_depreciation_for_1031: Decimal,
    pub projected_sale_price_for_1031: Decimal,
    #[serde(default)]
    pub selling_costs_pct: Decimal,
    #[serde(default)]
    pub ltcg_rate_pct: Decimal,
    #[serde(default)]
    pub include_niit_3_8: bool,
    #[serde(default)]
    pub state_cap_gains_rate_pct: Decimal,
    #[serde(default)]
    pub cash_or_mortgage_boot: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealEstateProFormaResult {
    pub effective_gross_income: Decimal,
    pub noi: Decimal,
    pub cap_rate_pct: Decimal,
    pub annual_debt_service: Decimal,
    /// `None` for all-cash properties (`annual_debt_service == 0`) instead of misleading `0.00x`.
    pub dscr: Option<Decimal>,
    pub annual_cash_flow: Decimal,
    pub cash_on_cash_pct: Decimal,
    pub depreciable_basis: Decimal,
    pub year1_macrs_depreciation: Decimal,
    pub annual_macrs_depreciation: Decimal,
    pub annual_tax_shield: Decimal,
    pub adjusted_basis: Decimal,
    pub net_sale_proceeds: Decimal,
    pub total_realized_gain: Decimal,
    pub sec_1250_recapture_gain: Decimal,
    pub long_term_capital_gain: Decimal,
    pub taxable_boot_recognized: Decimal,
    pub deferred_gain_via_1031: Decimal,
    pub estimated_tax_without_1031: Decimal,
    pub estimated_tax_saved_via_1031: Decimal,
}

/// Pure `rust_decimal::Decimal` integer power (`base^exp`) using exponentiation by squaring.
fn decimal_pow_u32(base: Decimal, mut exp: u32) -> Decimal {
    let mut result = Decimal::ONE;
    let mut factor = base;
    while exp > 0 {
        if exp & 1 == 1 {
            result *= factor;
        }
        exp >>= 1;
        if exp > 0 {
            factor *= factor;
        }
    }
    result
}

pub fn analyze_real_estate_pro_forma(input: &RealEstateProFormaInput) -> RealEstateProFormaResult {
    let hundred = Decimal::from(100);
    let twelve = Decimal::from(12);

    let price = input.purchase_price.max(Decimal::ZERO);
    let land_pct = input.land_value_pct.clamp(Decimal::ZERO, hundred);
    let capex = input.capitalized_improvements.max(Decimal::ZERO);
    let down_pct = input.down_payment_pct.clamp(Decimal::ZERO, hundred);
    let rate_pct = input.interest_rate_pct.max(Decimal::ZERO);
    let rent = input.gross_monthly_rent.max(Decimal::ZERO);
    let vacancy_pct = input.vacancy_rate_pct.clamp(Decimal::ZERO, hundred);
    let opex = input.annual_operating_expenses.max(Decimal::ZERO);
    let marginal_pct = input.marginal_tax_rate_pct.clamp(Decimal::ZERO, hundred);

    let egi = (rent * twelve * (Decimal::ONE - vacancy_pct / hundred)).round_dp(2);
    let noi = (egi - opex).round_dp(2);
    let cap_rate_pct = if price > Decimal::ZERO {
        ((noi / price) * hundred).round_dp(2)
    } else {
        Decimal::ZERO
    };

    let down = (price * (down_pct / hundred)).round_dp(2);
    let loan = (price - down).max(Decimal::ZERO);
    let monthly_rate = (rate_pct / hundred) / twelve;
    let n_months = input.loan_term_years.max(1) * 12;

    let monthly_pmt = if loan.is_zero() {
        Decimal::ZERO
    } else if monthly_rate > Decimal::ZERO {
        let pow_factor = decimal_pow_u32(Decimal::ONE + monthly_rate, n_months);
        let denom = pow_factor - Decimal::ONE;
        if denom > Decimal::ZERO {
            (loan * (monthly_rate * pow_factor) / denom).round_dp(2)
        } else {
            (loan / Decimal::from(n_months)).round_dp(2)
        }
    } else {
        (loan / Decimal::from(n_months)).round_dp(2)
    };
    let annual_debt_service = (monthly_pmt * twelve).round_dp(2);

    let dscr = if annual_debt_service > Decimal::ZERO {
        Some((noi / annual_debt_service).round_dp(2))
    } else {
        None
    };

    let annual_cash_flow = (noi - annual_debt_service).round_dp(2);
    let cash_on_cash_pct = if down > Decimal::ZERO {
        ((annual_cash_flow / down) * hundred).round_dp(2)
    } else {
        Decimal::ZERO
    };

    // Depreciable basis includes structure + capitalized improvements
    let structure_basis = (price * (Decimal::ONE - land_pct / hundred)).round_dp(2);
    let depreciable_basis = (structure_basis + capex).round_dp(2);

    let is_commercial = input.recovery_period_years >= Decimal::from(39);
    let recovery_yrs = if is_commercial {
        Decimal::from(39)
    } else {
        Decimal::new(275, 1)
    };
    let month_idx = input.placed_in_service_month.clamp(1, 12) as usize - 1;
    let yr1_pct = if is_commercial {
        dec(MACRS_39_YR1_PCT[month_idx].0)
    } else {
        dec(MACRS_27_5_YR1_PCT[month_idx].0)
    };
    let year1_macrs_depreciation = (depreciable_basis * (yr1_pct / hundred)).round_dp(2);
    let annual_macrs_depreciation = (depreciable_basis / recovery_yrs).round_dp(2);
    let annual_tax_shield = (annual_macrs_depreciation * (marginal_pct / hundred)).round_dp(2);

    // Form 4797 & Sec. 1031 Exchange Analysis
    let accum_depr = input
        .accumulated_depreciation_for_1031
        .max(Decimal::ZERO)
        .min(depreciable_basis);
    let adjusted_basis = ((price + capex) - accum_depr).max(Decimal::ZERO).round_dp(2);

    let sale_price = input.projected_sale_price_for_1031.max(Decimal::ZERO);
    let sell_pct = input.selling_costs_pct.clamp(Decimal::ZERO, Decimal::from(25));
    let selling_costs = (sale_price * (sell_pct / hundred)).round_dp(2);
    let net_sale_proceeds = (sale_price - selling_costs).max(Decimal::ZERO).round_dp(2);

    let total_realized_gain = (net_sale_proceeds - adjusted_basis).max(Decimal::ZERO).round_dp(2);
    let sec_1250_recapture_gain = accum_depr.min(total_realized_gain).round_dp(2);
    let long_term_capital_gain = (total_realized_gain - sec_1250_recapture_gain)
        .max(Decimal::ZERO)
        .round_dp(2);

    // Effective tax rates
    let recapture_rate = marginal_pct.min(Decimal::from(25)) / hundred;
    let ltcg_base_pct = if input.ltcg_rate_pct > Decimal::ZERO {
        input.ltcg_rate_pct.clamp(Decimal::ZERO, Decimal::from(20))
    } else {
        Decimal::from(15)
    };
    let niit_pct = if input.include_niit_3_8 {
        Decimal::new(38, 1)
    } else {
        Decimal::ZERO
    };
    let state_pct = input.state_cap_gains_rate_pct.clamp(Decimal::ZERO, Decimal::from(15));

    let combined_ltcg_rate = (ltcg_base_pct + niit_pct + state_pct) / hundred;
    let combined_recapture_rate = recapture_rate + (niit_pct + state_pct) / hundred;

    let estimated_tax_without_1031 = (sec_1250_recapture_gain * combined_recapture_rate
        + long_term_capital_gain * combined_ltcg_rate)
        .round_dp(2);

    // Boot recognized in a partial 1031 exchange is taxed first against Sec. 1250 recapture
    let taxable_boot_recognized = input
        .cash_or_mortgage_boot
        .max(Decimal::ZERO)
        .min(total_realized_gain)
        .round_dp(2);
    let boot_recapture = taxable_boot_recognized.min(sec_1250_recapture_gain);
    let boot_ltcg = (taxable_boot_recognized - boot_recapture).max(Decimal::ZERO);
    let tax_on_boot = (boot_recapture * combined_recapture_rate + boot_ltcg * combined_ltcg_rate)
        .round_dp(2);

    let deferred_gain_via_1031 = (total_realized_gain - taxable_boot_recognized)
        .max(Decimal::ZERO)
        .round_dp(2);
    let estimated_tax_saved_via_1031 = (estimated_tax_without_1031 - tax_on_boot)
        .max(Decimal::ZERO)
        .round_dp(2);

    RealEstateProFormaResult {
        effective_gross_income: egi,
        noi,
        cap_rate_pct,
        annual_debt_service,
        dscr,
        annual_cash_flow,
        cash_on_cash_pct,
        depreciable_basis,
        year1_macrs_depreciation,
        annual_macrs_depreciation,
        annual_tax_shield,
        adjusted_basis,
        net_sale_proceeds,
        total_realized_gain,
        sec_1250_recapture_gain,
        long_term_capital_gain,
        taxable_boot_recognized,
        deferred_gain_via_1031,
        estimated_tax_without_1031,
        estimated_tax_saved_via_1031,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_decimal_cap_rate_dscr_macrs_and_1031() {
        let res = analyze_real_estate_pro_forma(&RealEstateProFormaInput {
            purchase_price: Decimal::from(500_000),
            land_value_pct: Decimal::from(20),
            capitalized_improvements: Decimal::from(20_000),
            down_payment_pct: Decimal::from(25),
            interest_rate_pct: Decimal::new(65, 1),
            loan_term_years: 30,
            gross_monthly_rent: Decimal::from(4_000),
            vacancy_rate_pct: Decimal::from(5),
            annual_operating_expenses: Decimal::from(12_000),
            marginal_tax_rate_pct: Decimal::from(24),
            recovery_period_years: Decimal::new(275, 1),
            placed_in_service_month: 7,
            accumulated_depreciation_for_1031: Decimal::from(40_000),
            projected_sale_price_for_1031: Decimal::from(600_000),
            selling_costs_pct: Decimal::from(6),
            ltcg_rate_pct: Decimal::from(15),
            include_niit_3_8: true,
            state_cap_gains_rate_pct: Decimal::ZERO,
            cash_or_mortgage_boot: Decimal::ZERO,
        });
        assert!(res.noi > Decimal::from(30_000));
        assert!(res.cap_rate_pct > Decimal::from(6));
        assert!(res.dscr.is_some());
        // Depreciable basis = 400k + 20k CapEx = 420k
        assert_eq!(res.depreciable_basis, Decimal::from(420_000));
        // Mid-month July (month 7) Year 1 is 1.667% of 420,000 = 7,001.40
        assert_eq!(res.year1_macrs_depreciation, Decimal::new(700140, 2));
        assert!(res.estimated_tax_saved_via_1031 > Decimal::ZERO);
    }

    #[test]
    fn all_cash_property_returns_none_dscr_and_clamps_negative_depr() {
        let res = analyze_real_estate_pro_forma(&RealEstateProFormaInput {
            purchase_price: Decimal::from(300_000),
            land_value_pct: Decimal::from(20),
            capitalized_improvements: Decimal::ZERO,
            down_payment_pct: Decimal::from(100),
            interest_rate_pct: Decimal::ZERO,
            loan_term_years: 30,
            gross_monthly_rent: Decimal::from(2_500),
            vacancy_rate_pct: Decimal::from(5),
            annual_operating_expenses: Decimal::from(6_000),
            marginal_tax_rate_pct: Decimal::from(22),
            recovery_period_years: Decimal::from(39),
            placed_in_service_month: 1,
            accumulated_depreciation_for_1031: Decimal::from(-5_000),
            projected_sale_price_for_1031: Decimal::from(350_000),
            selling_costs_pct: Decimal::ZERO,
            ltcg_rate_pct: Decimal::from(15),
            include_niit_3_8: false,
            state_cap_gains_rate_pct: Decimal::ZERO,
            cash_or_mortgage_boot: Decimal::from(10_000),
        });
        assert_eq!(res.dscr, None);
        assert_eq!(res.sec_1250_recapture_gain, Decimal::ZERO);
        assert_eq!(res.taxable_boot_recognized, Decimal::from(10_000));
        assert_eq!(res.deferred_gain_via_1031, Decimal::from(40_000));
    }
}
