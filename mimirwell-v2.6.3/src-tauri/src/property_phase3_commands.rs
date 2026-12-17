//! MimirWell Phase 3 (`v2.7.0`) Tauri Command Handlers.
//! Include `mod property_phase3_commands;` in `src-tauri/src/lib.rs` and register
//! these commands in `tauri::generate_handler![...]`.

use crate::{require_unlocked, AppResult, AppState};
use mimirwell_core::property_phase3_db::PropertyActionAlert;
use mimirwell_property::phase3_engines::{
    CollectibleItem, CollectiblesTaxSummary, DepreciationScheduleRow, EquipmentSec179Summary,
    EquipmentUsageLog, Form4797SaleAnalysis, MacrsYearProjection, PropertyTaxAssessment,
    TaxAppealOpportunity,
};
use rust_decimal::Decimal;
use std::str::FromStr;
use tauri::State;

#[tauri::command]
pub fn list_depreciation_schedules(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<Vec<DepreciationScheduleRow>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.list_depreciation_schedules(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn upsert_depreciation_schedule(
    state: State<'_, AppState>,
    row: DepreciationScheduleRow,
) -> AppResult<DepreciationScheduleRow> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.upsert_depreciation_schedule(row).map_err(crate::AppError::from)
}

#[tauri::command]
pub fn get_property_macrs_for_year(
    state: State<'_, AppState>,
    property_id: String,
    tax_year: i32,
) -> AppResult<Vec<MacrsYearProjection>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.get_property_macrs_for_year(&property_id, tax_year)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn analyze_property_form_4797(
    state: State<'_, AppState>,
    property_id: String,
    sale_price: String,
    selling_costs: String,
    ltcg_rate_pct: String,
    apply_niit: bool,
    replacement_property_price_1031: String,
) -> AppResult<Form4797SaleAnalysis> {
    require_unlocked(&state)?;
    let sp = Decimal::from_str(sale_price.trim()).map_err(|e| format!("Invalid sale price: {e}"))?;
    let sc = Decimal::from_str(selling_costs.trim()).map_err(|e| format!("Invalid selling costs: {e}"))?;
    let lr = Decimal::from_str(ltcg_rate_pct.trim()).map_err(|e| format!("Invalid LTCG rate: {e}"))?;
    let rp = Decimal::from_str(replacement_property_price_1031.trim())
        .map_err(|e| format!("Invalid 1031 price: {e}"))?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.analyze_property_form_4797(&property_id, sp, sc, lr, apply_niit, rp)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn list_property_tax_assessments(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<Vec<PropertyTaxAssessment>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.list_property_tax_assessments(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn upsert_property_tax_assessment(
    state: State<'_, AppState>,
    assessment: PropertyTaxAssessment,
) -> AppResult<PropertyTaxAssessment> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.upsert_property_tax_assessment(assessment)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn get_property_tax_appeal_analysis(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<Option<TaxAppealOpportunity>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.get_property_tax_appeal_analysis(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn list_collectible_items(
    state: State<'_, AppState>,
    property_id: Option<String>,
) -> AppResult<Vec<CollectibleItem>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.list_collectible_items(property_id.as_deref())
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn upsert_collectible_item(
    state: State<'_, AppState>,
    item: CollectibleItem,
) -> AppResult<CollectibleItem> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.upsert_collectible_item(item).map_err(crate::AppError::from)
}

#[tauri::command]
pub fn get_collectibles_tax_summary(
    state: State<'_, AppState>,
    property_id: Option<String>,
) -> AppResult<CollectiblesTaxSummary> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.get_collectibles_tax_summary(property_id.as_deref())
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn list_equipment_usage_logs(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<Vec<EquipmentUsageLog>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.list_equipment_usage_logs(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn add_equipment_usage_log(
    state: State<'_, AppState>,
    log: EquipmentUsageLog,
) -> AppResult<EquipmentUsageLog> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.add_equipment_usage_log(log).map_err(crate::AppError::from)
}

#[tauri::command]
pub fn get_equipment_sec179_summary(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<EquipmentSec179Summary> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.get_equipment_sec179_summary(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn export_insurance_claim_binder_html(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.export_insurance_claim_binder_html(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn export_vehicle_provenance_html(
    state: State<'_, AppState>,
    property_id: String,
) -> AppResult<String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.export_vehicle_provenance_html(&property_id)
        .map_err(crate::AppError::from)
}

#[tauri::command]
pub fn generate_property_action_alerts(
    state: State<'_, AppState>,
) -> AppResult<Vec<PropertyActionAlert>> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(crate::AppError::from)?;
    db.generate_property_action_alerts()
        .map_err(crate::AppError::from)
}
