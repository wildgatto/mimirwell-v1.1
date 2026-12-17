pub mod phase2_engines;
pub mod phase3_engines;
pub mod pro_forma;
pub use pro_forma::{
    analyze_real_estate_pro_forma, RealEstateProFormaInput, RealEstateProFormaResult,
};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PropertyType {
    RealEstate,
    Vehicle,
    Equipment,
    Collectible,
    Other,
}

impl PropertyType {
    pub fn as_str(&self) -> &'static str {
        match self {
            PropertyType::RealEstate => "RealEstate",
            PropertyType::Vehicle => "Vehicle",
            PropertyType::Equipment => "Equipment",
            PropertyType::Collectible => "Collectible",
            PropertyType::Other => "Other",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "realestate" | "real_estate" | "real estate" | "house" | "home" | "property" => {
                PropertyType::RealEstate
            }
            "vehicle" | "car" | "auto" | "truck" => PropertyType::Vehicle,
            "equipment" | "machinery" | "tools" => PropertyType::Equipment,
            "collectible" | "art" | "jewelry" => PropertyType::Collectible,
            _ => PropertyType::Other,
        }
    }

    /// Sensible default annual appreciation/depreciation rate (%) for dynamic pricing models.
    pub fn default_annual_rate_pct(&self) -> Decimal {
        match self {
            PropertyType::RealEstate => Decimal::new(35, 1), // +3.5% / yr
            PropertyType::Vehicle => Decimal::new(-120, 1),   // -12.0% / yr
            PropertyType::Equipment => Decimal::new(-100, 1), // -10.0% / yr
            PropertyType::Collectible => Decimal::new(20, 1), // +2.0% / yr
            PropertyType::Other => Decimal::ZERO,
        }
    }
}

fn default_recovery_period_yrs() -> Decimal {
    Decimal::new(275, 1)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyAsset {
    pub id: String,
    pub name: String,
    pub property_type: String,
    pub identifier: String,
    pub purchase_date: String,
    pub purchase_price: Decimal,
    pub current_value: Decimal,
    pub loan_account_id: Option<String>,
    pub asset_account_id: Option<String>,
    pub annual_appreciation_pct: Decimal,
    pub annual_tax_cost: Decimal,
    pub annual_insurance_cost: Decimal,
    pub annual_maintenance_budget: Decimal,
    pub metric_value: Option<i64>,
    pub year_built_or_model: Option<i32>,
    pub auto_price_enabled: bool,
    pub pricing_provider: String,
    pub last_valued_at: String,
    pub notes: String,
    // --- v2.5.5 Phase 1 additive fields ---
    #[serde(default)]
    pub sub_type: String,
    #[serde(default)]
    pub land_value: Decimal,
    #[serde(default)]
    pub placed_in_service_date: String,
    #[serde(default = "default_recovery_period_yrs")]
    pub recovery_period_yrs: Decimal,
    #[serde(default)]
    pub mileage_or_hours_unit: String,
    #[serde(default)]
    pub condition_grade: String,
    #[serde(default)]
    pub location_room: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyValuation {
    pub id: String,
    pub property_id: String,
    pub valuation_date: String,
    pub value: Decimal,
    pub source: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyMaintenanceLog {
    pub id: String,
    pub property_id: String,
    pub service_date: String,
    pub category: String,
    pub description: String,
    pub cost: Decimal,
    pub vendor: String,
    pub is_capital_improvement: bool,
    // --- v2.5.5 Phase 1 additive fields ---
    #[serde(default)]
    pub transaction_id: Option<String>,
    #[serde(default)]
    pub receipt_id: Option<String>,
    #[serde(default)]
    pub odometer_or_hours: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicValuationResult {
    pub property_id: String,
    pub previous_value: Decimal,
    pub estimated_value: Decimal,
    pub delta: Decimal,
    pub delta_pct: Decimal,
    pub as_of_date: String,
    pub methodology: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyTypeBreakdown {
    pub property_type: String,
    pub count: usize,
    pub total_value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertySummary {
    pub total_count: usize,
    pub total_gross_value: Decimal,
    pub total_linked_debt: Decimal,
    pub total_net_equity: Decimal,
    /// Adjusted cost basis = purchase_price + capitalized improvements (`is_capital_improvement = true`).
    pub total_cost_basis: Decimal,
    pub total_capital_improvements: Decimal,
    pub total_unrealized_gain: Decimal,
    pub total_annual_carrying_cost: Decimal,
    pub total_maintenance_spend: Decimal,
    pub by_type: Vec<PropertyTypeBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyRentalEntry {
    pub id: String,
    pub property_id: String,
    pub property_name: String,
    pub entry_date: String,
    pub kind: String,
    pub schedule_e_line: String,
    pub amount: Decimal,
    pub description: String,
    // --- v2.5.5 Phase 1 additive fields ---
    #[serde(default)]
    pub transaction_id: Option<String>,
    #[serde(default)]
    pub unit_id: Option<String>,
    #[serde(default)]
    pub receipt_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleELineTotal {
    pub line: String,
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyScheduleESummary {
    pub property_id: String,
    pub property_name: String,
    pub total_rents: Decimal,
    pub total_expenses: Decimal,
    pub net_rental_income: Decimal,
    pub capitalized_improvements_ytd: Decimal,
    pub estimated_macrs_depreciation: Decimal,
    pub lines: Vec<ScheduleELineTotal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleEReport {
    pub year: i32,
    pub total_rents: Decimal,
    pub total_expenses: Decimal,
    pub net_rental_income: Decimal,
    pub properties: Vec<PropertyScheduleESummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyLtvPmiStatus {
    pub property_id: String,
    pub property_name: String,
    pub current_value: Decimal,
    pub linked_loan_balance: Decimal,
    pub ltv_pct: Decimal,
    pub equity_pct: Decimal,
    pub pmi_status: String,
    pub principal_needed_for_80_ltv: Decimal,
    pub principal_needed_for_78_ltv: Decimal,
}

/// Pure `rust_decimal::Decimal` compound growth factor `(1 + r)^t` for fractional `years = days / 365`.
/// Splits integer years (exact iterative multiplication) + fractional year (2-term binomial expansion)
/// so multi-year depreciation never goes negative like linear `1 + r * t`.
fn compound_factor_decimal(annual_rate_fraction: Decimal, days: i64) -> Decimal {
    if days <= 0 || annual_rate_fraction.is_zero() {
        return Decimal::ONE;
    }
    let full_years = (days / 365) as u32;
    let rem_days = days % 365;
    let base = (Decimal::ONE + annual_rate_fraction).max(Decimal::new(1, 4));

    let mut factor = Decimal::ONE;
    let mut b = base;
    let mut e = full_years;
    while e > 0 {
        if e & 1 == 1 {
            factor *= b;
        }
        e >>= 1;
        if e > 0 {
            b *= b;
        }
    }

    if rem_days > 0 {
        let f = Decimal::from(rem_days) / Decimal::from(365);
        // 2-term binomial expansion for (1 + r)^f: 1 + r*f + 0.5*f*(f - 1)*r^2
        let term1 = annual_rate_fraction * f;
        let term2 = Decimal::new(5, 1) * f * (f - Decimal::ONE) * annual_rate_fraction * annual_rate_fraction;
        let frac_factor = (Decimal::ONE + term1 + term2).max(Decimal::new(1, 4));
        factor *= frac_factor;
    }
    factor
}

/// Validates and normalizes `kind` vs. `schedule_e_line` so rental income cannot be filed under an expense line.
pub fn normalize_schedule_e_entry(kind: &str, schedule_e_line: &str) -> (String, String) {
    let is_income = kind.eq_ignore_ascii_case("Income")
        || schedule_e_line.eq_ignore_ascii_case("Rents Received");
    if is_income {
        ("Income".to_string(), "Rents Received".to_string())
    } else {
        let line = if schedule_e_line.trim().is_empty()
            || schedule_e_line.eq_ignore_ascii_case("Rents Received")
        {
            "Other".to_string()
        } else {
            schedule_e_line.trim().to_string()
        };
        ("Expense".to_string(), line)
    }
}

/// Builds the legacy Schedule E report from `property_rental_entries` only.
pub fn build_schedule_e_report(
    year: i32,
    properties: &[PropertyAsset],
    entries: &[PropertyRentalEntry],
) -> ScheduleEReport {
    build_unified_schedule_e_report(year, properties, entries, &[], false)
}

/// Builds a unified IRS Schedule E report merging `property_rental_entries`, non-CapEx
/// `property_maintenance` repairs (when `include_maintenance_and_macrs == true`), and
/// calculated annual MACRS depreciation for rental properties (skipped if a manual `Depreciation` line already exists).
pub fn build_unified_schedule_e_report(
    year: i32,
    properties: &[PropertyAsset],
    entries: &[PropertyRentalEntry],
    maintenance: &[PropertyMaintenanceLog],
    include_maintenance_and_macrs: bool,
) -> ScheduleEReport {
    let yr_prefix = format!("{year:04}-");
    let mut total_rents = Decimal::ZERO;
    let mut total_expenses = Decimal::ZERO;
    let mut prop_summaries = Vec::new();

    for p in properties {
        let matching_entries: Vec<&PropertyRentalEntry> = entries
            .iter()
            .filter(|e| e.property_id == p.id && e.entry_date.starts_with(&yr_prefix))
            .collect();
        let matching_maint: Vec<&PropertyMaintenanceLog> = if include_maintenance_and_macrs {
            maintenance
                .iter()
                .filter(|m| m.property_id == p.id && m.service_date.starts_with(&yr_prefix))
                .collect()
        } else {
            Vec::new()
        };

        let is_rental = p.sub_type.to_ascii_lowercase().contains("rental")
            || p.sub_type.to_ascii_lowercase().contains("commercial")
            || !matching_entries.is_empty();

        if !is_rental || (matching_entries.is_empty() && matching_maint.is_empty()) {
            continue;
        }

        let mut p_rents = Decimal::ZERO;
        let mut p_expenses = Decimal::ZERO;
        let mut capex_ytd = Decimal::ZERO;
        let mut line_map: BTreeMap<String, Decimal> = BTreeMap::new();

        for e in matching_entries {
            let amt = e.amount.abs().round_dp(2);
            let (norm_kind, norm_line) = normalize_schedule_e_entry(&e.kind, &e.schedule_e_line);
            if norm_kind == "Income" {
                p_rents += amt;
            } else {
                p_expenses += amt;
                *line_map.entry(norm_line).or_insert(Decimal::ZERO) += amt;
            }
        }

        for m in matching_maint {
            let amt = m.cost.abs().round_dp(2);
            if m.is_capital_improvement {
                capex_ytd += amt;
            } else {
                let line = match m.category.to_ascii_lowercase().as_str() {
                    "tax" => "Taxes",
                    "insurance" => "Insurance",
                    "maintenance" => "Cleaning & Maintenance",
                    _ => "Repairs",
                };
                p_expenses += amt;
                *line_map.entry(line.to_string()).or_insert(Decimal::ZERO) += amt;
            }
        }

        // Compute annual MACRS depreciation if enabled and not manually entered
        let mut est_macrs = Decimal::ZERO;
        if include_maintenance_and_macrs && p.purchase_price > Decimal::ZERO {
            let prior_capex: Decimal = maintenance
                .iter()
                .filter(|m| m.property_id == p.id && m.is_capital_improvement)
                .map(|m| m.cost.abs())
                .sum();
            let land = if p.land_value > Decimal::ZERO {
                p.land_value.min(p.purchase_price)
            } else {
                (p.purchase_price * Decimal::new(20, 2)).round_dp(2)
            };
            let depr_basis = ((p.purchase_price - land) + prior_capex).max(Decimal::ZERO);
            let rec_yrs = if p.recovery_period_yrs >= Decimal::from(39) {
                Decimal::from(39)
            } else {
                Decimal::new(275, 1)
            };
            est_macrs = (depr_basis / rec_yrs).round_dp(2);
            if est_macrs > Decimal::ZERO && !line_map.contains_key("Depreciation") {
                p_expenses += est_macrs;
                line_map.insert("Depreciation".to_string(), est_macrs);
            }
        }

        let lines = line_map
            .into_iter()
            .map(|(line, amount)| ScheduleELineTotal {
                line,
                amount: amount.round_dp(2),
            })
            .collect();
        total_rents += p_rents;
        total_expenses += p_expenses;
        prop_summaries.push(PropertyScheduleESummary {
            property_id: p.id.clone(),
            property_name: p.name.clone(),
            total_rents: p_rents.round_dp(2),
            total_expenses: p_expenses.round_dp(2),
            net_rental_income: (p_rents - p_expenses).round_dp(2),
            capitalized_improvements_ytd: capex_ytd.round_dp(2),
            estimated_macrs_depreciation: est_macrs.round_dp(2),
            lines,
        });
    }

    ScheduleEReport {
        year,
        total_rents: total_rents.round_dp(2),
        total_expenses: total_expenses.round_dp(2),
        net_rental_income: (total_rents - total_expenses).round_dp(2),
        properties: prop_summaries,
    }
}

/// Exports a `ScheduleEReport` as CPA-ready RFC-4180 CSV.
pub fn export_schedule_e_csv(report: &ScheduleEReport) -> String {
    let mut out = String::from("TaxYear,Property,Category,ScheduleELine,Amount\n");
    for p in &report.properties {
        let esc_name = p.property_name.replace('"', "\"\"");
        out.push_str(&format!(
            "{},\"{}\",Income,Rents Received,{}\n",
            report.year, esc_name, p.total_rents
        ));
        for l in &p.lines {
            let esc_line = l.line.replace('"', "\"\"");
            out.push_str(&format!(
                "{},\"{}\",Expense,\"{}\",{}\n",
                report.year, esc_name, esc_line, l.amount
            ));
        }
        if p.capitalized_improvements_ytd > Decimal::ZERO {
            out.push_str(&format!(
                "{},\"{}\",CapExBasis,Capital Improvements (Add to Basis),{}\n",
                report.year, esc_name, p.capitalized_improvements_ytd
            ));
        }
        out.push_str(&format!(
            "{},\"{}\",Summary,Net Rental Income,{}\n",
            report.year, esc_name, p.net_rental_income
        ));
    }
    out
}

/// Computes live Mortgage LTV and HPA 80% / 78% PMI drop-off status for a property.
pub fn compute_mortgage_ltv_pmi_status(
    asset: &PropertyAsset,
    linked_loan_balance: Decimal,
) -> PropertyLtvPmiStatus {
    let loan = linked_loan_balance.abs().round_dp(2);
    let val = asset.current_value.max(Decimal::ZERO).round_dp(2);
    let hundred = Decimal::from(100);

    let ltv_pct = if val > Decimal::ZERO {
        ((loan / val) * hundred).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let equity_pct = (hundred - ltv_pct).max(Decimal::ZERO).round_dp(2);

    let target_80 = (val * Decimal::new(80, 2)).round_dp(2);
    let target_78 = (val * Decimal::new(78, 2)).round_dp(2);
    let principal_needed_for_80_ltv = (loan - target_80).max(Decimal::ZERO).round_dp(2);
    let principal_needed_for_78_ltv = (loan - target_78).max(Decimal::ZERO).round_dp(2);

    let pmi_status = if loan.is_zero() {
        "Paid Off / No Lien".to_string()
    } else if ltv_pct <= Decimal::from(78) {
        "PMI Auto-Terminated (<= 78% LTV)".to_string()
    } else if ltv_pct <= Decimal::from(80) {
        "PMI Removal Eligible (<= 80% LTV)".to_string()
    } else {
        format!("PMI Active ({}% LTV — ${} to 80%)", ltv_pct, principal_needed_for_80_ltv)
    };

    PropertyLtvPmiStatus {
        property_id: asset.id.clone(),
        property_name: asset.name.clone(),
        current_value: val,
        linked_loan_balance: loan,
        ltv_pct,
        equity_pct,
        pmi_status,
        principal_needed_for_80_ltv,
        principal_needed_for_78_ltv,
    }
}

/// Estimates an updated market value for a property asset as of `as_of_date`
/// using true compound annual appreciation/depreciation from the anchor date,
/// optional vehicle mileage adjustment (guarded against 0-day double-penalties),
/// and an optional external market index delta (%).
/// Respects `pricing_provider == "manual"` by leaving value unchanged.
pub fn estimate_dynamic_value(
    asset: &PropertyAsset,
    as_of_date: &str,
    market_index_delta_pct: Option<Decimal>,
) -> DynamicValuationResult {
    let as_of = NaiveDate::parse_from_str(as_of_date, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());

    let base_val = if asset.current_value > Decimal::ZERO {
        asset.current_value
    } else {
        asset.purchase_price
    };

    let provider_label = if asset.pricing_provider.trim().is_empty() {
        "model"
    } else {
        asset.pricing_provider.trim()
    };

    // Respect manual pricing provider: never overwrite value dynamically
    if provider_label.eq_ignore_ascii_case("manual") {
        return DynamicValuationResult {
            property_id: asset.id.clone(),
            previous_value: base_val,
            estimated_value: base_val,
            delta: Decimal::ZERO,
            delta_pct: Decimal::ZERO,
            as_of_date: as_of.format("%Y-%m-%d").to_string(),
            methodology: "provider=manual — skipped dynamic repricing".to_string(),
        };
    }

    let mut anchor_str = if !asset.last_valued_at.trim().is_empty() {
        asset.last_valued_at.trim()
    } else {
        asset.purchase_date.trim()
    };
    let mut anchor_date = NaiveDate::parse_from_str(anchor_str, "%Y-%m-%d").unwrap_or(as_of);
    if anchor_date == as_of && asset.current_value == asset.purchase_price {
        if let Ok(pdate) = NaiveDate::parse_from_str(asset.purchase_date.trim(), "%Y-%m-%d") {
            if pdate < as_of {
                anchor_date = pdate;
                anchor_str = asset.purchase_date.trim();
            }
        }
    }

    let days = (as_of - anchor_date).num_days().max(0);
    let ptype = PropertyType::from_str_lossy(&asset.property_type);
    let annual_rate = if asset.annual_appreciation_pct == Decimal::ZERO
        && (provider_label.eq_ignore_ascii_case("model")
            || provider_label.eq_ignore_ascii_case("default_model"))
    {
        ptype.default_annual_rate_pct()
    } else {
        asset.annual_appreciation_pct
    };

    // True compound growth: base * (1 + r)^years
    let rate_fraction = annual_rate / Decimal::from(100);
    let time_factor = compound_factor_decimal(rate_fraction, days);
    let mut estimated = (base_val * time_factor).round_dp(2);

    if let Some(idx_pct) = market_index_delta_pct {
        let idx_factor = Decimal::ONE + (idx_pct / Decimal::from(100));
        estimated = (estimated * idx_factor).round_dp(2);
    }

    let mut method_parts = vec![
        format!("provider={provider_label}"),
        format!(
            "{}%/yr compound over {}d (anchor {})",
            annual_rate.round_dp(2),
            days,
            anchor_str
        ),
    ];

    // Apply mileage adjustment ONLY when elapsed days > 0 (or first valuation from purchase_price)
    // so repeated clicks on the same day never double-penalize the vehicle.
    if ptype == PropertyType::Vehicle && (days > 0 || asset.current_value == asset.purchase_price) {
        if let Some(miles) = asset.metric_value {
            if miles > 0 {
                if let Some(model_yr) = asset.year_built_or_model {
                    let age_yrs = (as_of
                        .format("%Y")
                        .to_string()
                        .parse::<i32>()
                        .unwrap_or(2026)
                        - model_yr)
                        .max(1) as i64;
                    let expected_miles = age_yrs * 12_000;
                    let excess_miles = miles - expected_miles;
                    let adj_pct = (Decimal::from(-excess_miles) / Decimal::from(5_000))
                        * Decimal::new(5, 1);
                    let clamped = adj_pct.max(Decimal::from(-15)).min(Decimal::from(15));
                    if clamped != Decimal::ZERO {
                        let step_adj = (clamped * Decimal::new(1, 1)).round_dp(2);
                        estimated = (estimated * (Decimal::ONE + step_adj / Decimal::from(100)))
                            .round_dp(2);
                        method_parts.push(format!(
                            "mileage adj {}% ({} mi vs {} baseline)",
                            step_adj, miles, expected_miles
                        ));
                    }
                }
            }
        }
    }

    if let Some(idx_pct) = market_index_delta_pct {
        method_parts.push(format!("index {}%", idx_pct));
    } else if days == 0 && estimated == base_val {
        method_parts
            .push("0d elapsed since anchor & no market index Δ% — value unchanged".to_string());
    }

    let floor = if asset.purchase_price > Decimal::ZERO {
        (asset.purchase_price * Decimal::new(5, 2)).round_dp(2)
    } else {
        Decimal::ZERO
    };
    if estimated < floor {
        estimated = floor;
    }

    let delta = (estimated - base_val).round_dp(2);
    let delta_pct = if base_val > Decimal::ZERO {
        ((delta / base_val) * Decimal::from(100)).round_dp(2)
    } else {
        Decimal::ZERO
    };

    DynamicValuationResult {
        property_id: asset.id.clone(),
        previous_value: base_val,
        estimated_value: estimated,
        delta,
        delta_pct,
        as_of_date: as_of.format("%Y-%m-%d").to_string(),
        methodology: method_parts.join(" + "),
    }
}

/// Computes portfolio-wide property summary including linked loan equity, carrying costs,
/// and CapEx-adjusted cost basis (`purchase_price + capitalized improvements`).
pub fn summarize_properties(
    assets: &[PropertyAsset],
    loan_balances: &HashMap<String, Decimal>,
    maintenance: &[PropertyMaintenanceLog],
) -> PropertySummary {
    let mut total_gross_value = Decimal::ZERO;
    let mut total_linked_debt = Decimal::ZERO;
    let mut total_purchase_basis = Decimal::ZERO;
    let mut total_annual_carrying_cost = Decimal::ZERO;
    let mut by_type_map: HashMap<String, (usize, Decimal)> = HashMap::new();

    for a in assets {
        total_gross_value += a.current_value;
        total_purchase_basis += a.purchase_price;
        total_annual_carrying_cost +=
            a.annual_tax_cost + a.annual_insurance_cost + a.annual_maintenance_budget;

        if let Some(loan_id) = &a.loan_account_id {
            if let Some(bal) = loan_balances.get(loan_id) {
                total_linked_debt += bal.abs();
            }
        }

        let entry = by_type_map
            .entry(a.property_type.clone())
            .or_insert((0, Decimal::ZERO));
        entry.0 += 1;
        entry.1 += a.current_value;
    }

    let total_maintenance_spend: Decimal = maintenance.iter().map(|m| m.cost).sum();
    let total_capital_improvements: Decimal = maintenance
        .iter()
        .filter(|m| m.is_capital_improvement)
        .map(|m| m.cost)
        .sum();
    let total_cost_basis = (total_purchase_basis + total_capital_improvements).round_dp(2);
    let total_net_equity = (total_gross_value - total_linked_debt).round_dp(2);
    let total_unrealized_gain = (total_gross_value - total_cost_basis).round_dp(2);

    let mut by_type: Vec<PropertyTypeBreakdown> = by_type_map
        .into_iter()
        .map(|(property_type, (count, total_value))| PropertyTypeBreakdown {
            property_type,
            count,
            total_value,
        })
        .collect();
    by_type.sort_by(|a, b| b.total_value.cmp(&a.total_value));

    PropertySummary {
        total_count: assets.len(),
        total_gross_value: total_gross_value.round_dp(2),
        total_linked_debt: total_linked_debt.round_dp(2),
        total_net_equity,
        total_cost_basis,
        total_capital_improvements: total_capital_improvements.round_dp(2),
        total_unrealized_gain,
        total_annual_carrying_cost: total_annual_carrying_cost.round_dp(2),
        total_maintenance_spend: total_maintenance_spend.round_dp(2),
        by_type,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyMarketBenchmark {
    pub cache_key: String,
    pub source: String,
    pub region_or_segment: String,
    pub index_value: Decimal,
    pub yoy_change_pct: Decimal,
    pub as_of_date: String,
    pub fetched_at: String,
    pub is_live: bool,
}

/// Returns built-in offline baseline benchmarks when live market feeds are unavailable.
pub fn baseline_market_benchmarks(as_of_date: &str) -> Vec<PropertyMarketBenchmark> {
    vec![
        PropertyMarketBenchmark {
            cache_key: "fhfa_us_national".into(),
            source: "FHFA Baseline".into(),
            region_or_segment: "US National Housing (HPI)".into(),
            index_value: Decimal::new(42540, 2),
            yoy_change_pct: Decimal::new(38, 1), // +3.8%
            as_of_date: as_of_date.to_string(),
            fetched_at: as_of_date.to_string(),
            is_live: false,
        },
        PropertyMarketBenchmark {
            cache_key: "auto_used_index".into(),
            source: "Used Auto Baseline".into(),
            region_or_segment: "US Used Vehicle Index".into(),
            index_value: Decimal::new(19850, 2),
            yoy_change_pct: Decimal::new(-42, 1), // -4.2%
            as_of_date: as_of_date.to_string(),
            fetched_at: as_of_date.to_string(),
            is_live: false,
        },
        PropertyMarketBenchmark {
            cache_key: "equipment_index".into(),
            source: "Equipment Baseline".into(),
            region_or_segment: "Commercial & Home Equipment".into(),
            index_value: Decimal::new(11200, 2),
            yoy_change_pct: Decimal::new(-60, 1), // -6.0%
            as_of_date: as_of_date.to_string(),
            fetched_at: as_of_date.to_string(),
            is_live: false,
        },
    ]
}

/// Parses a two-column `DATE,VALUE` CSV (e.g., FRED `USSTHPI` House Price Index) and computes YoY % change.
pub fn parse_fred_hpi_csv(
    csv_text: &str,
    cache_key: &str,
    source: &str,
    region_or_segment: &str,
    fetched_at: &str,
) -> Option<PropertyMarketBenchmark> {
    let mut rows: Vec<(String, Decimal)> = Vec::new();
    for line in csv_text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, ',');
        let date = parts.next()?.trim();
        let val_str = parts.next()?.trim();
        if val_str == "." || val_str.is_empty() {
            continue;
        }
        if let Ok(val) = Decimal::from_str(val_str) {
            if val > Decimal::ZERO {
                rows.push((date.to_string(), val));
            }
        }
    }
    let (latest_date, latest_val) = rows.last()?.clone();
    let lookback_idx = if rows.len() >= 5 {
        let d_last = NaiveDate::parse_from_str(&latest_date, "%Y-%m-%d").ok();
        let d_prev = NaiveDate::parse_from_str(&rows[rows.len() - 2].0, "%Y-%m-%d").ok();
        let step_days = match (d_last, d_prev) {
            (Some(a), Some(b)) => (a - b).num_days().abs(),
            _ => 90,
        };
        let steps = if step_days >= 60 { 4 } else { 12 };
        rows.len().saturating_sub(1 + steps)
    } else {
        0
    };
    let prev_val = rows[lookback_idx].1;
    let yoy_change_pct = if prev_val > Decimal::ZERO {
        (((latest_val - prev_val) / prev_val) * Decimal::from(100)).round_dp(2)
    } else {
        Decimal::ZERO
    };
    Some(PropertyMarketBenchmark {
        cache_key: cache_key.to_string(),
        source: source.to_string(),
        region_or_segment: region_or_segment.to_string(),
        index_value: latest_val.round_dp(2),
        yoy_change_pct,
        as_of_date: latest_date,
        fetched_at: fetched_at.to_string(),
        is_live: true,
    })
}

pub fn parse_decimal_or_zero(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or(Decimal::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_house() -> PropertyAsset {
        PropertyAsset {
            id: "prop-1".into(),
            name: "Primary Residence".into(),
            property_type: "RealEstate".into(),
            identifier: "100 Main St".into(),
            purchase_date: "2024-01-01".into(),
            purchase_price: Decimal::from(400_000),
            current_value: Decimal::from(400_000),
            loan_account_id: Some("acct-mortgage".into()),
            asset_account_id: None,
            annual_appreciation_pct: Decimal::new(40, 1), // 4.0%
            annual_tax_cost: Decimal::from(4_800),
            annual_insurance_cost: Decimal::from(1_800),
            annual_maintenance_budget: Decimal::from(4_000),
            metric_value: Some(2200),
            year_built_or_model: Some(2005),
            auto_price_enabled: true,
            pricing_provider: "model".into(),
            last_valued_at: "2025-01-01".into(),
            notes: String::new(),
            sub_type: "PrimaryResidence".into(),
            land_value: Decimal::from(80_000),
            placed_in_service_date: String::new(),
            recovery_period_yrs: Decimal::new(275, 1),
            mileage_or_hours_unit: "sqft".into(),
            condition_grade: String::new(),
            location_room: String::new(),
        }
    }

    #[test]
    fn dynamic_valuation_compounds_and_skips_manual() {
        let mut house = sample_house();
        let res = estimate_dynamic_value(&house, "2026-01-01", None);
        assert_eq!(res.estimated_value, Decimal::from(416_000));

        // 10-year vehicle depreciation at -12%/yr should compound (~27.85%), NOT hit 5% salvage floor
        let car = PropertyAsset {
            property_type: "Vehicle".into(),
            annual_appreciation_pct: Decimal::new(-120, 1),
            purchase_price: Decimal::from(40_000),
            current_value: Decimal::from(40_000),
            last_valued_at: "2016-01-01".into(),
            metric_value: None,
            ..sample_house()
        };
        let car_res = estimate_dynamic_value(&car, "2026-01-01", None);
        assert!(car_res.estimated_value > Decimal::from(10_500));
        assert!(car_res.estimated_value < Decimal::from(11_500));

        house.pricing_provider = "manual".into();
        let manual_res = estimate_dynamic_value(&house, "2026-01-01", Some(Decimal::from(5)));
        assert_eq!(manual_res.delta, Decimal::ZERO);
    }

    #[test]
    fn summarize_properties_includes_capex_in_cost_basis() {
        let house = sample_house();
        let mut loans = HashMap::new();
        loans.insert("acct-mortgage".to_string(), Decimal::from(-280_000));
        let logs = vec![
            PropertyMaintenanceLog {
                id: "m-1".into(),
                property_id: "prop-1".into(),
                service_date: "2026-02-10".into(),
                category: "Repair".into(),
                description: "HVAC tune-up".into(),
                cost: Decimal::from(250),
                vendor: "Local HVAC".into(),
                is_capital_improvement: false,
                transaction_id: None,
                receipt_id: None,
                odometer_or_hours: None,
            },
            PropertyMaintenanceLog {
                id: "m-2".into(),
                property_id: "prop-1".into(),
                service_date: "2026-03-10".into(),
                category: "Improvement".into(),
                description: "New Impact Windows".into(),
                cost: Decimal::from(15_000),
                vendor: "Window Co".into(),
                is_capital_improvement: true,
                transaction_id: None,
                receipt_id: None,
                odometer_or_hours: None,
            },
        ];
        let sum = summarize_properties(&[house], &loans, &logs);
        assert_eq!(sum.total_capital_improvements, Decimal::from(15_000));
        assert_eq!(sum.total_cost_basis, Decimal::from(415_000));
        assert_eq!(sum.total_unrealized_gain, Decimal::from(-15_000));
    }

    #[test]
    fn ltv_pmi_and_unified_schedule_e_work_offline() {
        let mut rental = sample_house();
        rental.sub_type = "RentalSingleFamily".into();
        let pmi = compute_mortgage_ltv_pmi_status(&rental, Decimal::from(-330_000));
        assert_eq!(pmi.ltv_pct, Decimal::new(8250, 2)); // 82.50%
        assert_eq!(pmi.principal_needed_for_80_ltv, Decimal::from(10_000));

        let entries = vec![PropertyRentalEntry {
            id: "r-1".into(),
            property_id: "prop-1".into(),
            property_name: "Primary Residence".into(),
            entry_date: "2026-05-01".into(),
            kind: "Income".into(),
            schedule_e_line: "Rents Received".into(),
            amount: Decimal::from(3_000),
            description: "May rent".into(),
            transaction_id: None,
            unit_id: None,
            receipt_id: None,
        }];
        let rep = build_unified_schedule_e_report(2026, &[rental], &entries, &[], true);
        assert_eq!(rep.properties.len(), 1);
        assert!(rep.properties[0].estimated_macrs_depreciation > Decimal::from(11_000));
        let csv = export_schedule_e_csv(&rep);
        assert!(csv.contains("Rents Received"));
        assert!(csv.contains("Depreciation"));
    }
}
