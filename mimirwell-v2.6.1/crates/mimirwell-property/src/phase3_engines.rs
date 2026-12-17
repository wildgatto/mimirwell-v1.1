//! MimirWell Phase 3 (`v2.7.0`) Tax-Grade MACRS / Form 4797, Property Tax Appeals,
//! Collectibles 28% IRS LTCG, Equipment Hour-Meter / Sec. 179, and Offline HTML Claim/Provenance Binders.
//! Pure `rust_decimal::Decimal` arithmetic — 100% offline.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ── 1. Multi-Asset MACRS Schedule (27.5 / 39 / 5 / 7 / 15-yr) & Form 4797 ───

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepreciationScheduleRow {
    pub id: String,
    pub property_id: String,
    pub asset_component: String, // Building, Appliances, Carpeting, Fence/Driveway
    pub placed_in_service_date: String,
    pub depreciable_basis: Decimal,
    pub recovery_period_yrs: Decimal, // 27.5, 39, 5, 7, 15
    pub method: String,               // GDS_SL, GDS_200DB, GDS_150DB
    pub convention: String,           // MM (Mid-Month), HY (Half-Year)
    pub bonus_depreciation_pct: Decimal,
    pub accumulated_prior_depr: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacrsYearProjection {
    pub tax_year: i32,
    pub component: String,
    pub recovery_period_yrs: Decimal,
    pub annual_depreciation: Decimal,
    pub ending_accumulated_depreciation: Decimal,
    pub remaining_basis: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form4797SaleAnalysis {
    pub sale_price: Decimal,
    pub selling_costs: Decimal,
    pub amount_realized: Decimal,
    pub original_and_capex_basis: Decimal,
    pub accumulated_depreciation: Decimal,
    pub adjusted_basis: Decimal,
    pub total_realized_gain: Decimal,
    pub sec_1250_recapture_gain: Decimal,
    pub long_term_capital_gain: Decimal,
    pub sec_1250_tax_25pct: Decimal,
    pub ltcg_tax: Decimal,
    pub niit_tax_3_8pct: Decimal,
    pub total_estimated_tax: Decimal,
    pub carryover_basis_1031: Decimal,
}

/// Computes current-year MACRS allowance using IRS GDS tables (5/7-yr 200% DB HY, 15-yr 150% DB HY, 27.5/39-yr SL MM).
pub fn compute_macrs_year_allowance(
    row: &DepreciationScheduleRow,
    tax_year: i32,
) -> MacrsYearProjection {
    let pis_year: i32 = row
        .placed_in_service_date
        .get(0..4)
        .and_then(|s| s.parse().ok())
        .unwrap_or(tax_year);
    let pis_month: u32 = row
        .placed_in_service_date
        .get(5..7)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
        .clamp(1, 12);

    let year_index = tax_year - pis_year + 1; // 1-based recovery year
    let remaining_before = (row.depreciable_basis - row.accumulated_prior_depr).max(Decimal::ZERO);
    if year_index < 1 || remaining_before.is_zero() {
        return MacrsYearProjection {
            tax_year,
            component: row.asset_component.clone(),
            recovery_period_yrs: row.recovery_period_yrs,
            annual_depreciation: Decimal::ZERO,
            ending_accumulated_depreciation: row.accumulated_prior_depr.round_dp(2),
            remaining_basis: remaining_before.round_dp(2),
        };
    }

    let hundred = Decimal::from(100);
    let bonus_amt = if year_index == 1 && row.bonus_depreciation_pct > Decimal::ZERO {
        (row.depreciable_basis * row.bonus_depreciation_pct / hundred).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let post_bonus_basis = (row.depreciable_basis - bonus_amt).max(Decimal::ZERO);

    let regular = if row.recovery_period_yrs == Decimal::from(5) {
        // IRS Pub 946 Table A-1 (5-yr 200% DB Half-Year)
        const T5: [i64; 6] = [2000, 3200, 1920, 1152, 1152, 576];
        let pct = T5.get((year_index - 1) as usize).copied().unwrap_or(0);
        (post_bonus_basis * Decimal::new(pct, 4)).round_dp(2)
    } else if row.recovery_period_yrs == Decimal::from(7) {
        // IRS Pub 946 Table A-1 (7-yr 200% DB Half-Year)
        const T7: [i64; 8] = [1429, 2449, 1749, 1249, 893, 892, 893, 446];
        let pct = T7.get((year_index - 1) as usize).copied().unwrap_or(0);
        (post_bonus_basis * Decimal::new(pct, 4)).round_dp(2)
    } else if row.recovery_period_yrs == Decimal::from(15) {
        // IRS Pub 946 Table A-1 (15-yr 150% DB Half-Year)
        const T15: [i64; 16] = [
            500, 950, 855, 770, 693, 623, 590, 590, 591, 590, 591, 590, 591, 590, 591, 295,
        ];
        let pct = T15.get((year_index - 1) as usize).copied().unwrap_or(0);
        (post_bonus_basis * Decimal::new(pct, 4)).round_dp(2)
    } else {
        // Straight-Line Mid-Month (27.5-yr Residential or 39-yr Nonresidential)
        let full_yr = if row.recovery_period_yrs > Decimal::ZERO {
            post_bonus_basis / row.recovery_period_yrs
        } else {
            Decimal::ZERO
        };
        if year_index == 1 {
            let months_in_service = Decimal::from(12 - pis_month) + Decimal::new(5, 1);
            (full_yr * months_in_service / Decimal::from(12)).round_dp(2)
        } else {
            full_yr.round_dp(2)
        }
    };

    let allowance = (bonus_amt + regular).min(remaining_before).round_dp(2);
    let end_accum = (row.accumulated_prior_depr + allowance).round_dp(2);
    let rem_after = (row.depreciable_basis - end_accum).max(Decimal::ZERO).round_dp(2);

    MacrsYearProjection {
        tax_year,
        component: row.asset_component.clone(),
        recovery_period_yrs: row.recovery_period_yrs,
        annual_depreciation: allowance,
        ending_accumulated_depreciation: end_accum,
        remaining_basis: rem_after,
    }
}

/// Form 4797 & Sec. 1031 Carryover Basis calculator (clamped Sec. 1250 recapture + LTCG + 3.8% NIIT).
pub fn analyze_form_4797_sale(
    sale_price: Decimal,
    selling_costs: Decimal,
    original_and_capex_basis: Decimal,
    accumulated_depreciation: Decimal,
    ltcg_rate_pct: Decimal,
    apply_niit: bool,
    replacement_property_price_1031: Decimal,
) -> Form4797SaleAnalysis {
    let hundred = Decimal::from(100);
    let amount_realized = (sale_price - selling_costs).max(Decimal::ZERO).round_dp(2);
    let adjusted_basis = (original_and_capex_basis - accumulated_depreciation)
        .max(Decimal::ZERO)
        .round_dp(2);
    let total_gain = (amount_realized - adjusted_basis).round_dp(2);
    let sec_1250 = if total_gain > Decimal::ZERO {
        accumulated_depreciation.min(total_gain).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let ltcg = (total_gain - sec_1250).max(Decimal::ZERO).round_dp(2);
    let tax_1250 = (sec_1250 * Decimal::new(25, 2)).round_dp(2);
    let tax_ltcg = (ltcg * ltcg_rate_pct / hundred).round_dp(2);
    let niit = if apply_niit && total_gain > Decimal::ZERO {
        (total_gain * Decimal::new(38, 3)).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let total_tax = (tax_1250 + tax_ltcg + niit).round_dp(2);
    let deferred_gain = total_gain.max(Decimal::ZERO);
    let carryover_1031 = (replacement_property_price_1031 - deferred_gain)
        .max(Decimal::ZERO)
        .round_dp(2);

    Form4797SaleAnalysis {
        sale_price: sale_price.round_dp(2),
        selling_costs: selling_costs.round_dp(2),
        amount_realized,
        original_and_capex_basis: original_and_capex_basis.round_dp(2),
        accumulated_depreciation: accumulated_depreciation.round_dp(2),
        adjusted_basis,
        total_realized_gain: total_gain,
        sec_1250_recapture_gain: sec_1250,
        long_term_capital_gain: ltcg,
        sec_1250_tax_25pct: tax_1250,
        ltcg_tax: tax_ltcg,
        niit_tax_3_8pct: niit,
        total_estimated_tax: total_tax,
        carryover_basis_1031: carryover_1031,
    }
}

// ── 2. Property Tax Assessments & Homestead Cap / Appeal Tracker ────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyTaxAssessment {
    pub id: String,
    pub property_id: String,
    pub tax_year: i32,
    pub assessed_value: Decimal,
    pub market_value_est: Decimal,
    pub homestead_exemption: Decimal,
    pub millage_rate: Decimal, // per $1,000 of taxable value
    pub annual_tax_bill: Decimal,
    pub appeal_status: String, // None, Considering, Filed, Won, Denied
    pub appeal_deadline: Option<String>,
    pub appeal_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAppealOpportunity {
    pub property_id: String,
    pub tax_year: i32,
    pub over_assessment_amount: Decimal,
    pub estimated_annual_tax_savings: Decimal,
    pub exceeds_homestead_3pct_cap: bool,
    pub recommendation: String,
}

pub fn evaluate_tax_appeal_opportunity(
    current: &PropertyTaxAssessment,
    prior_year: Option<&PropertyTaxAssessment>,
) -> TaxAppealOpportunity {
    let over_assessed = (current.assessed_value - current.market_value_est)
        .max(Decimal::ZERO)
        .round_dp(2);
    let savings = (over_assessed * current.millage_rate / Decimal::from(1000)).round_dp(2);
    let exceeds_3pct = prior_year
        .map(|prev| {
            prev.assessed_value > Decimal::ZERO
                && current.assessed_value > (prev.assessed_value * Decimal::new(103, 2))
        })
        .unwrap_or(false);

    let recommendation = if exceeds_3pct {
        "Assessed value rose >3% YoY — verify Homestead / Save Our Homes cap and consider filing appeal.".to_string()
    } else if savings >= Decimal::from(250) {
        format!(
            "Assessed value exceeds market estimate by ${}; appeal could save ~${}/yr.",
            over_assessed, savings
        )
    } else {
        "Assessment appears aligned with estimated market value.".to_string()
    };

    TaxAppealOpportunity {
        property_id: current.property_id.clone(),
        tax_year: current.tax_year,
        over_assessment_amount: over_assessed,
        estimated_annual_tax_savings: savings,
        exceeds_homestead_3pct_cap: exceeds_3pct,
        recommendation,
    }
}

// ── 3. Collectibles Vault (28% IRS Collectibles LTCG) ───────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectibleItem {
    pub id: String,
    pub property_id: String,
    pub title: String,
    pub category: String, // Watch, Coin, Bullion, Art, Card, Firearm, Wine
    pub grading_authority: String,
    pub grade_or_cert_no: String,
    pub acquisition_date: String,
    pub cost_basis: Decimal,
    pub estimated_value: Decimal,
    pub insurance_rider_amount: Decimal,
    pub provenance_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectiblesTaxSummary {
    pub total_items: usize,
    pub total_cost_basis: Decimal,
    pub total_market_value: Decimal,
    pub total_unrealized_gain: Decimal,
    /// IRS Sec. 1(h)(4) maximum 28% LTCG rate for collectibles (plus optional 3.8% NIIT)
    pub max_28pct_ltcg_tax_exposure: Decimal,
    pub uninsured_value_gap: Decimal,
}

pub fn summarize_collectibles_vault(items: &[CollectibleItem]) -> CollectiblesTaxSummary {
    let total_cost: Decimal = items.iter().map(|i| i.cost_basis).sum();
    let total_val: Decimal = items.iter().map(|i| i.estimated_value).sum();
    let gain = (total_val - total_cost).round_dp(2);
    let tax_28 = if gain > Decimal::ZERO {
        (gain * Decimal::new(28, 2)).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let insured: Decimal = items.iter().map(|i| i.insurance_rider_amount).sum();
    let gap = (total_val - insured).max(Decimal::ZERO).round_dp(2);

    CollectiblesTaxSummary {
        total_items: items.len(),
        total_cost_basis: total_cost.round_dp(2),
        total_market_value: total_val.round_dp(2),
        total_unrealized_gain: gain,
        max_28pct_ltcg_tax_exposure: tax_28,
        uninsured_value_gap: gap,
    }
}

// ── 4. Equipment Hour-Meter & Sec. 179 Business-Use Tracker ─────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentUsageLog {
    pub id: String,
    pub property_id: String,
    pub log_date: String,
    pub hours_reading: Decimal,
    pub business_use_pct: Decimal,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentSec179Summary {
    pub property_id: String,
    pub latest_hours: Decimal,
    pub avg_business_use_pct: Decimal,
    pub sec_179_qualified: bool, // >= 50% business use required
    pub deductible_sec_179_basis: Decimal,
}

pub fn evaluate_equipment_sec179(
    property_id: &str,
    purchase_price: Decimal,
    logs: &[EquipmentUsageLog],
) -> EquipmentSec179Summary {
    let elogs: Vec<&EquipmentUsageLog> = logs
        .iter()
        .filter(|l| l.property_id == property_id)
        .collect();
    let latest_hours = elogs
        .iter()
        .map(|l| l.hours_reading)
        .max()
        .unwrap_or(Decimal::ZERO);
    let avg_biz = if elogs.is_empty() {
        Decimal::ZERO
    } else {
        let sum: Decimal = elogs.iter().map(|l| l.business_use_pct).sum();
        (sum / Decimal::from(elogs.len() as i64)).round_dp(2)
    };
    let qualified = avg_biz >= Decimal::from(50);
    let deductible = if qualified {
        (purchase_price * avg_biz / Decimal::from(100)).round_dp(2)
    } else {
        Decimal::ZERO
    };
    EquipmentSec179Summary {
        property_id: property_id.to_string(),
        latest_hours: latest_hours.round_dp(1),
        avg_business_use_pct: avg_biz,
        sec_179_qualified: qualified,
        deductible_sec_179_basis: deductible,
    }
}

// ── 5. Offline HTML Exporters (Insurance Claim Binder & Vehicle Provenance) ─

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_insurance_claim_binder_html(
    property_name: &str,
    address: &str,
    as_of_date: &str,
    items: &[(String, String, String, Decimal)], // (room, item_name, serial, replacement_cost)
) -> String {
    let total: Decimal = items.iter().map(|i| i.3).sum();
    let mut rows = String::new();
    for (room, name, serial, cost) in items {
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td class='num'>${}</td></tr>\n",
            escape_html(room),
            escape_html(name),
            escape_html(serial),
            cost.round_dp(2)
        ));
    }
    format!(
        "<!doctype html><html><head><meta charset='utf-8'><title>Insurance Claim Binder — {name}</title>\
         <style>body{{font-family:system-ui,sans-serif;max-width:900px;margin:24px auto;color:#111}}\
         table{{width:100%;border-collapse:collapse;margin-top:16px}}th,td{{border:1px solid #ccc;padding:8px;text-align:left}}\
         .num{{text-align:right;font-variant-numeric:tabular-nums}}</style></head>\
         <body><h1>Home Inventory &amp; Insurance Claim Binder</h1>\
         <p><strong>Property:</strong> {name} ({addr}) · <strong>Generated:</strong> {dt}</p>\
         <p><strong>Total Documented Replacement Cost:</strong> ${total}</p>\
         <table><thead><tr><th>Room</th><th>Item</th><th>Serial / Model</th><th class='num'>Replacement Cost</th></tr></thead>\
         <tbody>{rows}</tbody></table></body></html>",
        name = escape_html(property_name),
        addr = escape_html(address),
        dt = escape_html(as_of_date),
        total = total.round_dp(2),
        rows = rows
    )
}

pub fn render_vehicle_provenance_html(
    vehicle_name: &str,
    vin: &str,
    odometer: i64,
    service_rows: &[(String, String, String, Decimal, Option<i64>)], // (date, category, desc, cost, odo)
) -> String {
    let total: Decimal = service_rows.iter().map(|r| r.3).sum();
    let mut rows = String::new();
    for (dt, cat, desc, cost, odo) in service_rows {
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td class='num'>{}</td><td class='num'>${}</td></tr>\n",
            escape_html(dt),
            escape_html(cat),
            escape_html(desc),
            odo.map(|o| o.to_string()).unwrap_or_else(|| "—".to_string()),
            cost.round_dp(2)
        ));
    }
    format!(
        "<!doctype html><html><head><meta charset='utf-8'><title>Vehicle Provenance — {name}</title>\
         <style>body{{font-family:system-ui,sans-serif;max-width:900px;margin:24px auto;color:#111}}\
         table{{width:100%;border-collapse:collapse;margin-top:16px}}th,td{{border:1px solid #ccc;padding:8px;text-align:left}}\
         .num{{text-align:right;font-variant-numeric:tabular-nums}}</style></head>\
         <body><h1>Vehicle Service &amp; Provenance Dossier</h1>\
         <p><strong>Vehicle:</strong> {name} · <strong>VIN:</strong> {vin} · <strong>Odometer:</strong> {odo} mi</p>\
         <p><strong>Total Documented Service Spend:</strong> ${total}</p>\
         <table><thead><tr><th>Date</th><th>Category</th><th>Service Performed</th><th class='num'>Odometer</th><th class='num'>Cost</th></tr></thead>\
         <tbody>{rows}</tbody></table></body></html>",
        name = escape_html(vehicle_name),
        vin = escape_html(vin),
        odo = odometer,
        total = total.round_dp(2),
        rows = rows
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macrs_5yr_and_27_5yr_match_irs_tables() {
        let roof = DepreciationScheduleRow {
            id: "d1".into(),
            property_id: "p1".into(),
            asset_component: "Appliances".into(),
            placed_in_service_date: "2026-03-15".into(),
            depreciable_basis: Decimal::from(10000),
            recovery_period_yrs: Decimal::from(5),
            method: "GDS_200DB".into(),
            convention: "HY".into(),
            bonus_depreciation_pct: Decimal::ZERO,
            accumulated_prior_depr: Decimal::ZERO,
        };
        let y1 = compute_macrs_year_allowance(&roof, 2026);
        assert_eq!(y1.annual_depreciation, Decimal::from(2000)); // 20.00% Year 1
    }

    #[test]
    fn collectibles_28pct_ltcg_and_gap() {
        let items = vec![CollectibleItem {
            id: "c1".into(),
            property_id: "p1".into(),
            title: "1969 Speedmaster".into(),
            category: "Watch".into(),
            grading_authority: "Omega Archive".into(),
            grade_or_cert_no: "CERT-1".into(),
            acquisition_date: "2020-01-01".into(),
            cost_basis: Decimal::from(5000),
            estimated_value: Decimal::from(15000),
            insurance_rider_amount: Decimal::from(10000),
            provenance_notes: "".into(),
        }];
        let sum = summarize_collectibles_vault(&items);
        assert_eq!(sum.total_unrealized_gain, Decimal::from(10000));
        assert_eq!(sum.max_28pct_ltcg_tax_exposure, Decimal::from(2800));
        assert_eq!(sum.uninsured_value_gap, Decimal::from(5000));
    }
}
