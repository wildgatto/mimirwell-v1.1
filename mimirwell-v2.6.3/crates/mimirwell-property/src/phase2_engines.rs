//! MimirWell Phase 2 (`v2.6.0`) Property, Landlord, Vehicle & Home Inventory Engines.
//! Pure `rust_decimal::Decimal` arithmetic — 100% offline, zero floating-point monetary drift.

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── 1. Preventive Maintenance Tasks ─────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyMaintTask {
    pub id: String,
    pub property_id: String,
    pub title: String,
    pub category: String,
    pub interval_days: Option<i32>,
    pub interval_miles_or_hours: Option<i64>,
    pub last_done_date: Option<String>,
    pub last_done_metric: Option<i64>,
    pub next_due_date: Option<String>,
    pub next_due_metric: Option<i64>,
    pub estimated_cost: Decimal,
    pub priority: String, // Low, Normal, High, Critical
    pub active: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintTaskAlert {
    pub task_id: String,
    pub property_id: String,
    pub title: String,
    pub status: String, // Overdue, DueSoon, Upcoming
    pub days_remaining: Option<i64>,
    pub metric_remaining: Option<i64>,
    pub estimated_cost: Decimal,
}

pub fn evaluate_maint_task_alerts(
    tasks: &[PropertyMaintTask],
    current_metrics: &HashMap<String, i64>,
    today: &str,
    lookahead_days: i64,
    lookahead_metric: i64,
) -> Vec<MaintTaskAlert> {
    let today_date = NaiveDate::parse_from_str(today, "%Y-%m-%d").ok();
    let mut alerts = Vec::new();
    for t in tasks.iter().filter(|t| t.active) {
        let days_rem = match (
            today_date,
            t.next_due_date
                .as_deref()
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()),
        ) {
            (Some(now), Some(due)) => Some((due - now).num_days()),
            _ => None,
        };
        let metric_rem = match (t.next_due_metric, current_metrics.get(&t.property_id).copied()) {
            (Some(due_m), Some(cur_m)) => Some(due_m - cur_m),
            _ => None,
        };

        let is_overdue = days_rem.map(|d| d < 0).unwrap_or(false)
            || metric_rem.map(|m| m < 0).unwrap_or(false);
        let is_due_soon = !is_overdue
            && (days_rem.map(|d| d <= lookahead_days).unwrap_or(false)
                || metric_rem.map(|m| m <= lookahead_metric).unwrap_or(false));

        if is_overdue || is_due_soon {
            alerts.push(MaintTaskAlert {
                task_id: t.id.clone(),
                property_id: t.property_id.clone(),
                title: t.title.clone(),
                status: if is_overdue {
                    "Overdue".to_string()
                } else {
                    "DueSoon".to_string()
                },
                days_remaining: days_rem,
                metric_remaining: metric_rem,
                estimated_cost: t.estimated_cost.round_dp(2),
            });
        }
    }
    alerts
}

/// Computes next due date & metric after completing a recurring preventive task.
pub fn advance_maint_task(
    task: &PropertyMaintTask,
    completed_date: &str,
    completed_metric: Option<i64>,
) -> (Option<String>, Option<i64>) {
    let next_date = match (
        task.interval_days,
        NaiveDate::parse_from_str(completed_date, "%Y-%m-%d").ok(),
    ) {
        (Some(days), Some(d)) if days > 0 => {
            Some((d + chrono::Duration::days(days as i64)).format("%Y-%m-%d").to_string())
        }
        _ => task.next_due_date.clone(),
    };
    let next_metric = match (task.interval_miles_or_hours, completed_metric) {
        (Some(inc), Some(cur)) if inc > 0 => Some(cur + inc),
        _ => task.next_due_metric,
    };
    (next_date, next_metric)
}

// ── 2. Home Systems, Warranties & CapEx Reserve Forecast ────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertySystem {
    pub id: String,
    pub property_id: String,
    pub system_name: String, // Roof, HVAC, Water Heater, etc.
    pub manufacturer: String,
    pub model_number: String,
    pub serial_number: String,
    pub installed_date: String,
    pub expected_lifespan_yrs: i32,
    pub replacement_cost: Decimal,
    pub warranty_expires: Option<String>,
    pub warranty_provider: String,
    pub manual_url_or_path: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapExSystemForecast {
    pub system_id: String,
    pub system_name: String,
    pub remaining_years: i32,
    pub replacement_year: i32,
    pub replacement_cost: Decimal,
    pub monthly_sinking_fund: Decimal,
    pub warranty_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapExReserveSummary {
    pub property_id: String,
    pub total_replacement_exposure: Decimal,
    pub recommended_monthly_reserve: Decimal,
    pub systems: Vec<CapExSystemForecast>,
}

pub fn compute_capex_reserve_plan(
    property_id: &str,
    systems: &[PropertySystem],
    today: &str,
) -> CapExReserveSummary {
    let now_date = NaiveDate::parse_from_str(today, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let cur_year = now_date.year();
    let mut forecasts = Vec::new();
    let mut total_exposure = Decimal::ZERO;
    let mut total_monthly = Decimal::ZERO;

    for s in systems.iter().filter(|s| s.property_id == property_id) {
        let inst_yr = NaiveDate::parse_from_str(&s.installed_date, "%Y-%m-%d")
            .map(|d| d.year())
            .unwrap_or(cur_year);
        let repl_yr = inst_yr + s.expected_lifespan_yrs.max(1);
        let rem_yrs = (repl_yr - cur_year).max(1);
        let months = Decimal::from(rem_yrs * 12);
        let monthly = if months > Decimal::ZERO {
            (s.replacement_cost / months).round_dp(2)
        } else {
            s.replacement_cost.round_dp(2)
        };
        let warranty_active = s
            .warranty_expires
            .as_deref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .map(|w| w >= now_date)
            .unwrap_or(false);

        total_exposure += s.replacement_cost;
        total_monthly += monthly;
        forecasts.push(CapExSystemForecast {
            system_id: s.id.clone(),
            system_name: s.system_name.clone(),
            remaining_years: rem_yrs,
            replacement_year: repl_yr,
            replacement_cost: s.replacement_cost.round_dp(2),
            monthly_sinking_fund: monthly,
            warranty_active,
        });
    }

    CapExReserveSummary {
        property_id: property_id.to_string(),
        total_replacement_exposure: total_exposure.round_dp(2),
        recommended_monthly_reserve: total_monthly.round_dp(2),
        systems: forecasts,
    }
}

// ── 3. Units, Leases, Rent Roll & Late Fee Engine ───────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyUnit {
    pub id: String,
    pub property_id: String,
    pub unit_label: String,
    pub beds: Decimal,
    pub baths: Decimal,
    pub sq_ft: i32,
    pub market_rent: Decimal,
    pub status: String, // Occupied, Vacant, Maintenance
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyLease {
    pub id: String,
    pub property_id: String,
    pub unit_id: Option<String>,
    pub tenant_name: String,
    pub tenant_contact: String,
    pub start_date: String,
    pub end_date: String,
    pub monthly_rent: Decimal,
    pub security_deposit: Decimal,
    pub deposit_liability_account_id: Option<String>,
    pub late_fee_grace_days: i32,
    pub late_fee_amount: Decimal,
    pub status: String, // Active, MonthToMonth, NoticeGiven, Ended
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RentRollSummary {
    pub total_units: usize,
    pub occupied_units: usize,
    pub occupancy_rate_pct: Decimal,
    pub monthly_contract_rent: Decimal,
    pub monthly_market_rent: Decimal,
    pub total_security_deposits_held: Decimal,
    pub leases_expiring_within_90d: Vec<String>,
}

pub fn build_rent_roll_summary(
    units: &[PropertyUnit],
    leases: &[PropertyLease],
    today: &str,
) -> RentRollSummary {
    let now = NaiveDate::parse_from_str(today, "%Y-%m-%d").ok();
    let total_units = units.len();
    let occupied_units = units
        .iter()
        .filter(|u| u.status.eq_ignore_ascii_case("Occupied"))
        .count();
    let occupancy_rate_pct = if total_units > 0 {
        (Decimal::from(occupied_units as i64) / Decimal::from(total_units as i64)
            * Decimal::from(100))
        .round_dp(2)
    } else {
        Decimal::ZERO
    };
    let monthly_market_rent: Decimal = units.iter().map(|u| u.market_rent).sum();

    let mut monthly_contract_rent = Decimal::ZERO;
    let mut total_deposits = Decimal::ZERO;
    let mut expiring = Vec::new();
    for l in leases {
        if l.status.eq_ignore_ascii_case("Active") || l.status.eq_ignore_ascii_case("MonthToMonth")
        {
            monthly_contract_rent += l.monthly_rent;
            total_deposits += l.security_deposit;
            if let (Some(now_d), Ok(end_d)) = (now, NaiveDate::parse_from_str(&l.end_date, "%Y-%m-%d"))
            {
                let days = (end_d - now_d).num_days();
                if (0..=90).contains(&days) {
                    expiring.push(format!("{} (ends {} — {}d)", l.tenant_name, l.end_date, days));
                }
            }
        }
    }

    RentRollSummary {
        total_units,
        occupied_units,
        occupancy_rate_pct,
        monthly_contract_rent: monthly_contract_rent.round_dp(2),
        monthly_market_rent: monthly_market_rent.round_dp(2),
        total_security_deposits_held: total_deposits.round_dp(2),
        leases_expiring_within_90d: expiring,
    }
}

/// Computes applicable late fee given due date, payment date, grace period, and fee amount.
pub fn compute_lease_late_fee(
    lease: &PropertyLease,
    due_date: &str,
    paid_date: &str,
) -> Decimal {
    let Ok(due) = NaiveDate::parse_from_str(due_date, "%Y-%m-%d") else {
        return Decimal::ZERO;
    };
    let Ok(paid) = NaiveDate::parse_from_str(paid_date, "%Y-%m-%d") else {
        return Decimal::ZERO;
    };
    let days_late = (paid - due).num_days();
    if days_late > lease.late_fee_grace_days as i64 {
        lease.late_fee_amount.round_dp(2)
    } else {
        Decimal::ZERO
    }
}

// ── 4. Multi-Lien Loans, Escrow & PMI Drop-Off ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyLoan {
    pub id: String,
    pub property_id: String,
    pub loan_account_id: Option<String>,
    pub lender: String,
    pub lien_position: i32, // 1 = 1st Mortgage, 2 = HELOC / 2nd
    pub original_principal: Decimal,
    pub interest_rate_pct: Decimal,
    pub term_months: i32,
    pub start_date: String,
    pub monthly_pi: Decimal,
    pub monthly_escrow_tax: Decimal,
    pub monthly_escrow_ins: Decimal,
    pub monthly_pmi: Decimal,
    pub pmi_dropoff_ltv_pct: Decimal, // default 78.0
    pub escrow_balance: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombinedLienSummary {
    pub property_id: String,
    pub combined_debt: Decimal,
    pub combined_ltv_pct: Decimal,
    pub total_monthly_piti_pmi: Decimal,
    pub total_monthly_pmi: Decimal,
    pub pmi_removable_now: bool,
}

pub fn summarize_property_liens(
    property_id: &str,
    property_value: Decimal,
    loans: &[PropertyLoan],
    current_balances: &HashMap<String, Decimal>,
) -> CombinedLienSummary {
    let mut combined_debt = Decimal::ZERO;
    let mut total_piti = Decimal::ZERO;
    let mut total_pmi = Decimal::ZERO;
    let mut min_dropoff_ltv = Decimal::from(78);

    for l in loans.iter().filter(|l| l.property_id == property_id) {
        let bal = l
            .loan_account_id
            .as_ref()
            .and_then(|id| current_balances.get(id))
            .copied()
            .unwrap_or(l.original_principal)
            .abs();
        combined_debt += bal;
        total_piti += l.monthly_pi + l.monthly_escrow_tax + l.monthly_escrow_ins + l.monthly_pmi;
        total_pmi += l.monthly_pmi;
        if l.pmi_dropoff_ltv_pct > Decimal::ZERO && l.pmi_dropoff_ltv_pct < min_dropoff_ltv {
            min_dropoff_ltv = l.pmi_dropoff_ltv_pct;
        }
    }

    let cltv = if property_value > Decimal::ZERO {
        (combined_debt / property_value * Decimal::from(100)).round_dp(2)
    } else {
        Decimal::ZERO
    };

    CombinedLienSummary {
        property_id: property_id.to_string(),
        combined_debt: combined_debt.round_dp(2),
        combined_ltv_pct: cltv,
        total_monthly_piti_pmi: total_piti.round_dp(2),
        total_monthly_pmi: total_pmi.round_dp(2),
        pmi_removable_now: total_pmi > Decimal::ZERO && cltv <= min_dropoff_ltv,
    }
}

// ── 5. Vehicle Fuel / EV Logs & Cost-Per-Mile ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleFuelLog {
    pub id: String,
    pub property_id: String,
    pub fill_date: String,
    pub odometer: i64,
    pub quantity: Decimal, // gallons or kWh
    pub unit: String,      // gal, kWh
    pub unit_price: Decimal,
    pub total_cost: Decimal,
    pub is_full_tank: bool,
    pub station: String,
    pub transaction_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleEfficiencyStats {
    pub property_id: String,
    pub total_miles_tracked: i64,
    pub total_fuel_units: Decimal,
    pub total_fuel_cost: Decimal,
    pub average_mpg_or_mpkwh: Decimal,
    pub fuel_cost_per_mile: Decimal,
    pub total_tco_per_mile: Decimal,
}

pub fn compute_vehicle_efficiency(
    property_id: &str,
    logs: &[VehicleFuelLog],
    maintenance_spend: Decimal,
) -> VehicleEfficiencyStats {
    let mut vlogs: Vec<&VehicleFuelLog> = logs
        .iter()
        .filter(|l| l.property_id == property_id)
        .collect();
    vlogs.sort_by_key(|l| (l.odometer, l.fill_date.clone()));

    let total_fuel_units: Decimal = vlogs.iter().map(|l| l.quantity).sum();
    let total_fuel_cost: Decimal = vlogs.iter().map(|l| l.total_cost).sum();
    let total_miles = match (vlogs.first(), vlogs.last()) {
        (Some(first), Some(last)) if vlogs.len() >= 2 => (last.odometer - first.odometer).max(0),
        _ => 0,
    };

    // Exclude first fill's quantity from MPG denominator when computing interval efficiency
    let interval_units: Decimal = if vlogs.len() >= 2 {
        vlogs[1..].iter().map(|l| l.quantity).sum()
    } else {
        Decimal::ZERO
    };
    let avg_eff = if total_miles > 0 && interval_units > Decimal::ZERO {
        (Decimal::from(total_miles) / interval_units).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let fuel_cpm = if total_miles > 0 {
        (total_fuel_cost / Decimal::from(total_miles)).round_dp(4)
    } else {
        Decimal::ZERO
    };
    let tco_cpm = if total_miles > 0 {
        ((total_fuel_cost + maintenance_spend) / Decimal::from(total_miles)).round_dp(4)
    } else {
        Decimal::ZERO
    };

    VehicleEfficiencyStats {
        property_id: property_id.to_string(),
        total_miles_tracked: total_miles,
        total_fuel_units: total_fuel_units.round_dp(2),
        total_fuel_cost: total_fuel_cost.round_dp(2),
        average_mpg_or_mpkwh: avg_eff,
        fuel_cost_per_mile: fuel_cpm,
        total_tco_per_mile: tco_cpm,
    }
}

// ── 6. Home Inventory & Insurance Coverage C Gap ────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeInventoryItem {
    pub id: String,
    pub property_id: String,
    pub room: String,
    pub item_name: String,
    pub category: String,
    pub brand_model: String,
    pub serial_number: String,
    pub purchase_date: String,
    pub purchase_price: Decimal,
    pub replacement_cost: Decimal,
    pub receipt_id: Option<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeInventoryCoverageGap {
    pub property_id: String,
    pub item_count: usize,
    pub total_replacement_cost: Decimal,
    pub coverage_c_limit: Decimal,
    pub coverage_gap: Decimal, // positive = underinsured
    pub by_room: HashMap<String, Decimal>,
}

pub fn analyze_home_inventory_coverage(
    property_id: &str,
    items: &[HomeInventoryItem],
    coverage_c_limit: Decimal,
) -> HomeInventoryCoverageGap {
    let mut total = Decimal::ZERO;
    let mut by_room: HashMap<String, Decimal> = HashMap::new();
    let mut count = 0usize;
    for item in items.iter().filter(|i| i.property_id == property_id) {
        count += 1;
        total += item.replacement_cost;
        *by_room
            .entry(if item.room.trim().is_empty() {
                "Unassigned".to_string()
            } else {
                item.room.clone()
            })
            .or_insert(Decimal::ZERO) += item.replacement_cost;
    }
    let gap = (total - coverage_c_limit).max(Decimal::ZERO).round_dp(2);
    HomeInventoryCoverageGap {
        property_id: property_id.to_string(),
        item_count: count,
        total_replacement_cost: total.round_dp(2),
        coverage_c_limit: coverage_c_limit.round_dp(2),
        coverage_gap: gap,
        by_room,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capex_reserve_plan_computes_monthly_sinking_fund() {
        let sys = vec![PropertySystem {
            id: "s1".into(),
            property_id: "p1".into(),
            system_name: "HVAC".into(),
            manufacturer: "Carrier".into(),
            model_number: "X100".into(),
            serial_number: "SN1".into(),
            installed_date: "2020-06-01".into(),
            expected_lifespan_yrs: 16,
            replacement_cost: Decimal::from(12000),
            warranty_expires: Some("2030-06-01".into()),
            warranty_provider: "Carrier".into(),
            manual_url_or_path: "".into(),
            notes: "".into(),
        }];
        let plan = compute_capex_reserve_plan("p1", &sys, "2026-06-01");
        assert_eq!(plan.systems[0].remaining_years, 10);
        assert_eq!(plan.recommended_monthly_reserve, Decimal::from(100));
        assert!(plan.systems[0].warranty_active);
    }

    #[test]
    fn vehicle_efficiency_computes_mpg_and_cpm() {
        let logs = vec![
            VehicleFuelLog {
                id: "1".into(),
                property_id: "v1".into(),
                fill_date: "2026-01-01".into(),
                odometer: 50000,
                quantity: Decimal::from(15),
                unit: "gal".into(),
                unit_price: Decimal::new(350, 2),
                total_cost: Decimal::new(5250, 2),
                is_full_tank: true,
                station: "Shell".into(),
                transaction_id: None,
            },
            VehicleFuelLog {
                id: "2".into(),
                property_id: "v1".into(),
                fill_date: "2026-01-15".into(),
                odometer: 50300,
                quantity: Decimal::from(15),
                unit: "gal".into(),
                unit_price: Decimal::new(350, 2),
                total_cost: Decimal::new(5250, 2),
                is_full_tank: true,
                station: "Shell".into(),
                transaction_id: None,
            },
        ];
        let stats = compute_vehicle_efficiency("v1", &logs, Decimal::from(45));
        assert_eq!(stats.total_miles_tracked, 300);
        assert_eq!(stats.average_mpg_or_mpkwh, Decimal::from(20));
        assert_eq!(stats.total_tco_per_mile, Decimal::new(50, 2)); // ($105 + $45)/300 = $0.50/mi
    }
}
