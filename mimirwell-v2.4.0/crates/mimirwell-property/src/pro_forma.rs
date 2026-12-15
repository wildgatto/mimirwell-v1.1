use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealEstateProFormaInput {
    pub purchase_price: f64,
    pub land_value_pct: f64, // e.g., 20.0 -> 80% depreciable structure
    pub down_payment_pct: f64,
    pub interest_rate_pct: f64,
    pub loan_term_years: u32,
    pub gross_monthly_rent: f64,
    pub vacancy_rate_pct: f64,
    pub annual_operating_expenses: f64,
    pub marginal_tax_rate_pct: f64,
    pub accumulated_depreciation_for_1031: f64,
    pub projected_sale_price_for_1031: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealEstateProFormaResult {
    pub effective_gross_income: f64,
    pub noi: f64,
    pub cap_rate_pct: f64,
    pub annual_debt_service: f64,
    pub dscr: f64,
    pub annual_cash_flow: f64,
    pub cash_on_cash_pct: f64,
    pub annual_macrs_depreciation: f64,
    pub annual_tax_shield: f64,
    pub deferred_gain_via_1031: f64,
    pub estimated_tax_saved_via_1031: f64,
}

pub fn analyze_real_estate_pro_forma(input: &RealEstateProFormaInput) -> RealEstateProFormaResult {
    let egi = input.gross_monthly_rent.max(0.0)
        * 12.0
        * (1.0 - (input.vacancy_rate_pct.clamp(0.0, 100.0) / 100.0));
    let noi = egi - input.annual_operating_expenses.max(0.0);
    let cap_rate_pct = if input.purchase_price > 0.0 {
        (noi / input.purchase_price) * 100.0
    } else {
        0.0
    };

    let down = input.purchase_price * (input.down_payment_pct.clamp(0.0, 100.0) / 100.0);
    let loan = (input.purchase_price - down).max(0.0);
    let monthly_rate = (input.interest_rate_pct.max(0.0) / 100.0) / 12.0;
    let n_months = (input.loan_term_years.max(1) * 12) as f64;

    let monthly_pmt = if monthly_rate > 0.0 {
        loan * (monthly_rate * (1.0 + monthly_rate).powf(n_months))
            / ((1.0 + monthly_rate).powf(n_months) - 1.0)
    } else {
        loan / n_months
    };
    let annual_debt_service = monthly_pmt * 12.0;
    let dscr = if annual_debt_service > 0.0 {
        noi / annual_debt_service
    } else {
        0.0
    };

    let annual_cash_flow = noi - annual_debt_service;
    let cash_on_cash_pct = if down > 0.0 {
        (annual_cash_flow / down) * 100.0
    } else {
        0.0
    };

    let depreciable_basis =
        input.purchase_price * (1.0 - (input.land_value_pct.clamp(0.0, 100.0) / 100.0));
    let annual_macrs_depreciation = depreciable_basis / 27.5;
    let annual_tax_shield =
        annual_macrs_depreciation * (input.marginal_tax_rate_pct.clamp(0.0, 100.0) / 100.0);

    let adjusted_basis =
        (input.purchase_price - input.accumulated_depreciation_for_1031.max(0.0)).max(0.0);
    let deferred_gain = (input.projected_sale_price_for_1031 - adjusted_basis).max(0.0);
    // Approximate 25% depreciation recapture + 15% LTCG blend
    let recapture = input.accumulated_depreciation_for_1031.min(deferred_gain);
    let cap_gain = (deferred_gain - recapture).max(0.0);
    let tax_saved_1031 = recapture * 0.25 + cap_gain * 0.15;

    RealEstateProFormaResult {
        effective_gross_income: egi,
        noi,
        cap_rate_pct,
        annual_debt_service,
        dscr,
        annual_cash_flow,
        cash_on_cash_pct,
        annual_macrs_depreciation,
        annual_tax_shield,
        deferred_gain_via_1031: deferred_gain,
        estimated_tax_saved_via_1031: tax_saved_1031,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_cap_rate_dscr_and_macrs() {
        let res = analyze_real_estate_pro_forma(&RealEstateProFormaInput {
            purchase_price: 500_000.0,
            land_value_pct: 20.0,
            down_payment_pct: 25.0,
            interest_rate_pct: 6.5,
            loan_term_years: 30,
            gross_monthly_rent: 4_000.0,
            vacancy_rate_pct: 5.0,
            annual_operating_expenses: 12_000.0,
            marginal_tax_rate_pct: 24.0,
            accumulated_depreciation_for_1031: 40_000.0,
            projected_sale_price_for_1031: 600_000.0,
        });
        assert!(res.noi > 30_000.0);
        assert!(res.cap_rate_pct > 6.0);
        assert!((res.annual_macrs_depreciation - (400_000.0 / 27.5)).abs() < 1e-4);
    }
}
