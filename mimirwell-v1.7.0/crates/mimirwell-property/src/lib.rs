use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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
    pub total_cost_basis: Decimal,
    pub total_unrealized_gain: Decimal,
    pub total_annual_carrying_cost: Decimal,
    pub total_maintenance_spend: Decimal,
    pub by_type: Vec<PropertyTypeBreakdown>,
}

/// Estimates an updated market value for a property asset as of `as_of_date`
/// using compound annual appreciation/depreciation from the anchor date (`last_valued_at`
/// if valid, otherwise `purchase_date`), optional vehicle mileage/usage adjustment,
/// and an optional external market index delta (%).
pub fn estimate_dynamic_value(
    asset: &PropertyAsset,
    as_of_date: &str,
    market_index_delta_pct: Option<Decimal>,
) -> DynamicValuationResult {
    let as_of = NaiveDate::parse_from_str(as_of_date, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());

    let mut anchor_str = if !asset.last_valued_at.trim().is_empty() {
        asset.last_valued_at.trim()
    } else {
        asset.purchase_date.trim()
    };
    let mut anchor_date = NaiveDate::parse_from_str(anchor_str, "%Y-%m-%d").unwrap_or(as_of);
    // If last_valued_at is today (e.g. just synced/created) and purchase_date is earlier while
    // current_value still equals purchase_price, anchor from purchase_date so elapsed time applies.
    if anchor_date == as_of && asset.current_value == asset.purchase_price {
        if let Ok(pdate) = NaiveDate::parse_from_str(asset.purchase_date.trim(), "%Y-%m-%d") {
            if pdate < as_of {
                anchor_date = pdate;
                anchor_str = asset.purchase_date.trim();
            }
        }
    }

    let days = (as_of - anchor_date).num_days().max(0);
    let years = Decimal::from(days) / Decimal::from(365);

    let base_val = if asset.current_value > Decimal::ZERO {
        asset.current_value
    } else {
        asset.purchase_price
    };

    let ptype = PropertyType::from_str_lossy(&asset.property_type);
    let annual_rate = if asset.annual_appreciation_pct == Decimal::ZERO
        && asset.pricing_provider == "default_model"
    {
        ptype.default_annual_rate_pct()
    } else {
        asset.annual_appreciation_pct
    };

    // Linear-compounded approximation over elapsed days: base * (1 + r * years)
    // Clamped so value never drops below 5% of purchase price (salvage floor) if positive.
    let rate_fraction = annual_rate / Decimal::from(100);
    let time_factor = Decimal::ONE + (rate_fraction * years);
    let mut estimated = (base_val * time_factor).round_dp(2);

    // Optional market index delta (e.g., FHFA regional index or used-car index shift)
    if let Some(idx_pct) = market_index_delta_pct {
        let idx_factor = Decimal::ONE + (idx_pct / Decimal::from(100));
        estimated = (estimated * idx_factor).round_dp(2);
    }

    let provider_label = if asset.pricing_provider.trim().is_empty() {
        "model"
    } else {
        asset.pricing_provider.trim()
    };
    let mut method_parts = vec![
        format!("provider={provider_label}"),
        format!("{}%/yr over {}d (anchor {})", annual_rate.round_dp(2), days, anchor_str),
    ];
    if ptype == PropertyType::Vehicle {
        if let Some(miles) = asset.metric_value {
            if miles > 0 {
                if let Some(model_yr) = asset.year_built_or_model {
                    let age_yrs = (as_of.format("%Y").to_string().parse::<i32>().unwrap_or(2026)
                        - model_yr)
                        .max(1) as i64;
                    let expected_miles = age_yrs * 12_000;
                    let excess_miles = miles - expected_miles;
                    // -0.5% per 5,000 excess miles (capped at +/- 15%)
                    let adj_pct = (Decimal::from(-excess_miles) / Decimal::from(5_000))
                        * Decimal::new(5, 1);
                    let clamped = adj_pct
                        .max(Decimal::from(-15))
                        .min(Decimal::from(15));
                    if clamped != Decimal::ZERO && (days > 0 || asset.current_value == asset.purchase_price || provider_label == "kbb_est") {
                        // Apply mild mileage weight (10% of full-life adjustment per update)
                        let step_adj = (clamped * Decimal::new(1, 1)).round_dp(2);
                        estimated = (estimated * (Decimal::ONE + step_adj / Decimal::from(100)))
                            .round_dp(2);
                        method_parts.push(format!("mileage adj {}% ({} mi vs {} baseline)", step_adj, miles, expected_miles));
                    }
                }
            }
        }
    }
    if let Some(idx_pct) = market_index_delta_pct {
        method_parts.push(format!("index {}%", idx_pct));
    } else if days == 0 && estimated == base_val {
        method_parts.push("0d elapsed since anchor & no market index Δ% — value unchanged".to_string());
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

/// Computes portfolio-wide property summary including linked loan equity and carrying costs.
pub fn summarize_properties(
    assets: &[PropertyAsset],
    loan_balances: &HashMap<String, Decimal>,
    maintenance: &[PropertyMaintenanceLog],
) -> PropertySummary {
    let mut total_gross_value = Decimal::ZERO;
    let mut total_linked_debt = Decimal::ZERO;
    let mut total_cost_basis = Decimal::ZERO;
    let mut total_annual_carrying_cost = Decimal::ZERO;
    let mut by_type_map: HashMap<String, (usize, Decimal)> = HashMap::new();

    for a in assets {
        total_gross_value += a.current_value;
        total_cost_basis += a.purchase_price;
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
    let total_net_equity = total_gross_value - total_linked_debt;
    let total_unrealized_gain = total_gross_value - total_cost_basis;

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
        total_gross_value,
        total_linked_debt,
        total_net_equity,
        total_cost_basis,
        total_unrealized_gain,
        total_annual_carrying_cost,
        total_maintenance_spend,
        by_type,
    }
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
        }
    }

    #[test]
    fn dynamic_valuation_appreciates_real_estate() {
        let house = sample_house();
        let res = estimate_dynamic_value(&house, "2026-01-01", None);
        assert_eq!(res.previous_value, Decimal::from(400_000));
        assert_eq!(res.estimated_value, Decimal::from(416_000));
        assert_eq!(res.delta, Decimal::from(16_000));
        assert_eq!(res.delta_pct, Decimal::new(400, 2));
    }

    #[test]
    fn dynamic_valuation_depreciates_vehicle_with_salvage_floor() {
        let car = PropertyAsset {
            id: "prop-2".into(),
            name: "Family Sedan".into(),
            property_type: "Vehicle".into(),
            identifier: "VIN-0001".into(),
            purchase_date: "2024-01-01".into(),
            purchase_price: Decimal::from(30_000),
            current_value: Decimal::from(30_000),
            loan_account_id: None,
            asset_account_id: None,
            annual_appreciation_pct: Decimal::new(-150, 1), // -15%
            annual_tax_cost: Decimal::from(300),
            annual_insurance_cost: Decimal::from(1_400),
            annual_maintenance_budget: Decimal::from(800),
            metric_value: Some(36_000),
            year_built_or_model: Some(2024),
            auto_price_enabled: true,
            pricing_provider: "model".into(),
            last_valued_at: "2025-01-01".into(),
            notes: String::new(),
        };
        let res = estimate_dynamic_value(&car, "2026-01-01", None);
        assert!(res.estimated_value < Decimal::from(30_000));
        assert!(res.estimated_value >= Decimal::from(1_500)); // 5% salvage floor
    }

    #[test]
    fn summarize_properties_computes_net_equity() {
        let house = sample_house();
        let mut loans = HashMap::new();
        loans.insert("acct-mortgage".to_string(), Decimal::from(-280_000));
        let logs = vec![PropertyMaintenanceLog {
            id: "m-1".into(),
            property_id: "prop-1".into(),
            service_date: "2026-02-10".into(),
            category: "Repair".into(),
            description: "HVAC tune-up".into(),
            cost: Decimal::from(250),
            vendor: "Local HVAC".into(),
            is_capital_improvement: false,
        }];
        let sum = summarize_properties(&[house], &loans, &logs);
        assert_eq!(sum.total_gross_value, Decimal::from(400_000));
        assert_eq!(sum.total_linked_debt, Decimal::from(280_000));
        assert_eq!(sum.total_net_equity, Decimal::from(120_000));
        assert_eq!(sum.total_annual_carrying_cost, Decimal::from(10_600));
        assert_eq!(sum.total_maintenance_spend, Decimal::from(250));
    }
}
