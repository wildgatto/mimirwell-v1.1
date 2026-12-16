//! MimirWell Phase 2 (`v2.6.0`) Tauri Command Handlers.
//! Include `mod property_phase2_commands;` in `src-tauri/src/lib.rs`, import the commands,
//! and add them to `tauri::generate_handler![...]`.

use crate::{require_unlocked, AppState};
use mimirwell_property::phase2_engines::{
    CapExReserveSummary, CombinedLienSummary, HomeInventoryCoverageGap, HomeInventoryItem,
    MaintTaskAlert, PropertyLease, PropertyLoan, PropertyMaintTask, PropertySystem, PropertyUnit,
    RentRollSummary, VehicleEfficiencyStats, VehicleFuelLog,
};
use mimirwell_property::PropertyMaintenanceLog;
use rust_decimal::Decimal;
use std::str::FromStr;
use tauri::State;

#[tauri::command]
pub fn list_property_maint_tasks(
    state: State<'_, AppState>,
    property_id: Option<String>,
) -> Result<Vec<PropertyMaintTask>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_maint_tasks(property_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_property_maint_task(
    state: State<'_, AppState>,
    task: PropertyMaintTask,
) -> Result<PropertyMaintTask, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_property_maint_task(task).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_property_maint_task(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_property_maint_task(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn complete_maint_task_and_log(
    state: State<'_, AppState>,
    task_id: String,
    completed_date: String,
    actual_cost: String,
    vendor: String,
    completed_metric: Option<i64>,
) -> Result<(PropertyMaintTask, PropertyMaintenanceLog), String> {
    require_unlocked(&state)?;
    let cost = Decimal::from_str(actual_cost.trim()).map_err(|e| format!("Invalid cost: {e}"))?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.complete_maint_task_and_log(&task_id, &completed_date, cost, &vendor, completed_metric)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_maint_task_alerts(
    state: State<'_, AppState>,
    lookahead_days: i64,
) -> Result<Vec<MaintTaskAlert>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_maint_task_alerts(lookahead_days).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_property_systems(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<Vec<PropertySystem>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_systems(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_property_system(
    state: State<'_, AppState>,
    system: PropertySystem,
) -> Result<PropertySystem, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_property_system(system).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_property_system(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_property_system(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_property_capex_reserve(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<CapExReserveSummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_property_capex_reserve(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_property_units(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<Vec<PropertyUnit>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_units(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_property_unit(
    state: State<'_, AppState>,
    unit: PropertyUnit,
) -> Result<PropertyUnit, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_property_unit(unit).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_property_leases(
    state: State<'_, AppState>,
    property_id: Option<String>,
) -> Result<Vec<PropertyLease>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_leases(property_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_property_lease(
    state: State<'_, AppState>,
    lease: PropertyLease,
) -> Result<PropertyLease, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_property_lease(lease).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn post_security_deposit_to_ledger(
    state: State<'_, AppState>,
    lease_id: String,
    bank_escrow_account_id: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.post_security_deposit_to_ledger(&lease_id, &bank_escrow_account_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_rent_roll_summary(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<RentRollSummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_rent_roll_summary(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_property_loans(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<Vec<PropertyLoan>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_loans(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_property_loan(
    state: State<'_, AppState>,
    loan: PropertyLoan,
) -> Result<PropertyLoan, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_property_loan(loan).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_property_combined_liens(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<CombinedLienSummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_property_combined_liens(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_vehicle_fuel_logs(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<Vec<VehicleFuelLog>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_vehicle_fuel_logs(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_vehicle_fuel_log(
    state: State<'_, AppState>,
    log: VehicleFuelLog,
) -> Result<VehicleFuelLog, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.add_vehicle_fuel_log(log).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_vehicle_efficiency_stats(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<VehicleEfficiencyStats, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_vehicle_efficiency_stats(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_home_inventory_items(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<Vec<HomeInventoryItem>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_home_inventory_items(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_home_inventory_item(
    state: State<'_, AppState>,
    item: HomeInventoryItem,
) -> Result<HomeInventoryItem, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_home_inventory_item(item).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_home_inventory_item(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_home_inventory_item(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_home_inventory_coverage_gap(
    state: State<'_, AppState>,
    property_id: String,
    coverage_c_limit: String,
) -> Result<HomeInventoryCoverageGap, String> {
    require_unlocked(&state)?;
    let limit = Decimal::from_str(coverage_c_limit.trim())
        .map_err(|e| format!("Invalid Coverage C limit: {e}"))?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_home_inventory_coverage_gap(&property_id, limit)
        .map_err(|e| e.to_string())
}
