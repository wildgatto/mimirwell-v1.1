//! MimirWell Phase 3 (`v2.7.0`, `PRAGMA user_version = 30`) SQLite DB Layer.
//! Adds 4 tables: `property_depreciation_schedules`, `property_tax_assessments`,
//! `collectible_items`, `equipment_usage_logs` + Action Inbox Alert aggregator.

use crate::error::{LedgerError, Result};
use crate::Database;
use chrono::Utc;
use mimirwell_property::parse_decimal_or_zero;
use mimirwell_property::phase3_engines::{
    analyze_form_4797_sale, compute_macrs_year_allowance, evaluate_equipment_sec179,
    evaluate_tax_appeal_opportunity, render_insurance_claim_binder_html,
    render_vehicle_provenance_html, summarize_collectibles_vault, CollectibleItem,
    CollectiblesTaxSummary, DepreciationScheduleRow, EquipmentSec179Summary, EquipmentUsageLog,
    Form4797SaleAnalysis, MacrsYearProjection, PropertyTaxAssessment, TaxAppealOpportunity,
};
use crate::db_conn::params;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyActionAlert {
    pub severity: String, // High, Medium, Info
    pub category: String, // Maintenance, Lease, Warranty, TaxAppeal, Insurance
    pub property_id: String,
    pub message: String,
}

impl Database {
    /// Idempotent Phase 3 schema migration (`PRAGMA user_version = 30`).
    /// Call from `Database::init_schema` after `migrate_property_phase2()`.
    pub fn migrate_property_phase3(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS property_depreciation_schedules (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                asset_component TEXT NOT NULL,
                placed_in_service_date TEXT NOT NULL,
                depreciable_basis TEXT NOT NULL DEFAULT '0',
                recovery_period_yrs TEXT NOT NULL DEFAULT '27.5',
                method TEXT NOT NULL DEFAULT 'GDS_SL',
                convention TEXT NOT NULL DEFAULT 'MM',
                bonus_depreciation_pct TEXT NOT NULL DEFAULT '0',
                accumulated_prior_depr TEXT NOT NULL DEFAULT '0'
            );
            CREATE INDEX IF NOT EXISTS idx_prop_depr_prop ON property_depreciation_schedules(property_id);

            CREATE TABLE IF NOT EXISTS property_tax_assessments (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                tax_year INTEGER NOT NULL,
                assessed_value TEXT NOT NULL DEFAULT '0',
                market_value_est TEXT NOT NULL DEFAULT '0',
                homestead_exemption TEXT NOT NULL DEFAULT '0',
                millage_rate TEXT NOT NULL DEFAULT '0',
                annual_tax_bill TEXT NOT NULL DEFAULT '0',
                appeal_status TEXT NOT NULL DEFAULT 'None',
                appeal_deadline TEXT,
                appeal_notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_tax_assess_prop ON property_tax_assessments(property_id, tax_year DESC);

            CREATE TABLE IF NOT EXISTS collectible_items (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Collectible',
                grading_authority TEXT NOT NULL DEFAULT '',
                grade_or_cert_no TEXT NOT NULL DEFAULT '',
                acquisition_date TEXT NOT NULL DEFAULT '',
                cost_basis TEXT NOT NULL DEFAULT '0',
                estimated_value TEXT NOT NULL DEFAULT '0',
                insurance_rider_amount TEXT NOT NULL DEFAULT '0',
                provenance_notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_collectibles_prop ON collectible_items(property_id);

            CREATE TABLE IF NOT EXISTS equipment_usage_logs (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                log_date TEXT NOT NULL,
                hours_reading TEXT NOT NULL DEFAULT '0',
                business_use_pct TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_equip_usage_prop ON equipment_usage_logs(property_id, log_date DESC);

            PRAGMA user_version = 30;",
        )?;
        Ok(())
    }

    // ── Multi-Asset MACRS & Form 4797 ───────────────────────────────────────

    pub fn list_depreciation_schedules(
        &self,
        property_id: &str,
    ) -> Result<Vec<DepreciationScheduleRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, asset_component, placed_in_service_date, depreciable_basis,
                    recovery_period_yrs, method, convention, bonus_depreciation_pct, accumulated_prior_depr
             FROM property_depreciation_schedules WHERE property_id = ?1 ORDER BY placed_in_service_date ASC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            Ok(DepreciationScheduleRow {
                id: r.get(0)?,
                property_id: r.get(1)?,
                asset_component: r.get(2)?,
                placed_in_service_date: r.get(3)?,
                depreciable_basis: parse_decimal_or_zero(&r.get::<_, String>(4)?),
                recovery_period_yrs: parse_decimal_or_zero(&r.get::<_, String>(5)?),
                method: r.get(6)?,
                convention: r.get(7)?,
                bonus_depreciation_pct: parse_decimal_or_zero(&r.get::<_, String>(8)?),
                accumulated_prior_depr: parse_decimal_or_zero(&r.get::<_, String>(9)?),
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_depreciation_schedule(
        &self,
        mut row: DepreciationScheduleRow,
    ) -> Result<DepreciationScheduleRow> {
        if row.id.trim().is_empty() {
            row.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_depreciation_schedules (
                id, property_id, asset_component, placed_in_service_date, depreciable_basis,
                recovery_period_yrs, method, convention, bonus_depreciation_pct, accumulated_prior_depr
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
             ON CONFLICT(id) DO UPDATE SET
                asset_component = excluded.asset_component,
                placed_in_service_date = excluded.placed_in_service_date,
                depreciable_basis = excluded.depreciable_basis,
                recovery_period_yrs = excluded.recovery_period_yrs,
                method = excluded.method,
                convention = excluded.convention,
                bonus_depreciation_pct = excluded.bonus_depreciation_pct,
                accumulated_prior_depr = excluded.accumulated_prior_depr",
            params![
                row.id,
                row.property_id,
                row.asset_component,
                row.placed_in_service_date,
                row.depreciable_basis.round_dp(2).to_string(),
                row.recovery_period_yrs.to_string(),
                row.method,
                row.convention,
                row.bonus_depreciation_pct.to_string(),
                row.accumulated_prior_depr.round_dp(2).to_string(),
            ],
        )?;
        Ok(row)
    }

    pub fn get_property_macrs_for_year(
        &self,
        property_id: &str,
        tax_year: i32,
    ) -> Result<Vec<MacrsYearProjection>> {
        let rows = self.list_depreciation_schedules(property_id)?;
        Ok(rows
            .iter()
            .map(|r| compute_macrs_year_allowance(r, tax_year))
            .collect())
    }

    pub fn analyze_property_form_4797(
        &self,
        property_id: &str,
        sale_price: Decimal,
        selling_costs: Decimal,
        ltcg_rate_pct: Decimal,
        apply_niit: bool,
        replacement_property_price_1031: Decimal,
    ) -> Result<Form4797SaleAnalysis> {
        let assets = self.list_property_assets()?;
        let asset = assets
            .iter()
            .find(|a| a.id == property_id)
            .ok_or_else(|| LedgerError::InvalidInput("Property asset not found".into()))?;
        let maint = self.list_property_maintenance(Some(property_id))?;
        let capex: Decimal = maint
            .iter()
            .filter(|m| m.is_capital_improvement)
            .map(|m| m.cost)
            .sum();
        let schedules = self.list_depreciation_schedules(property_id)?;
        let accum_depr: Decimal = schedules.iter().map(|s| s.accumulated_prior_depr).sum();

        Ok(analyze_form_4797_sale(
            sale_price,
            selling_costs,
            asset.purchase_price + capex,
            accum_depr,
            ltcg_rate_pct,
            apply_niit,
            replacement_property_price_1031,
        ))
    }

    // ── Property Tax Assessments & Appeals ──────────────────────────────────

    pub fn list_property_tax_assessments(
        &self,
        property_id: &str,
    ) -> Result<Vec<PropertyTaxAssessment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, tax_year, assessed_value, market_value_est,
                    homestead_exemption, millage_rate, annual_tax_bill,
                    appeal_status, appeal_deadline, appeal_notes
             FROM property_tax_assessments WHERE property_id = ?1 ORDER BY tax_year DESC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            Ok(PropertyTaxAssessment {
                id: r.get(0)?,
                property_id: r.get(1)?,
                tax_year: r.get(2)?,
                assessed_value: parse_decimal_or_zero(&r.get::<_, String>(3)?),
                market_value_est: parse_decimal_or_zero(&r.get::<_, String>(4)?),
                homestead_exemption: parse_decimal_or_zero(&r.get::<_, String>(5)?),
                millage_rate: parse_decimal_or_zero(&r.get::<_, String>(6)?),
                annual_tax_bill: parse_decimal_or_zero(&r.get::<_, String>(7)?),
                appeal_status: r.get(8)?,
                appeal_deadline: r.get(9)?,
                appeal_notes: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_property_tax_assessment(
        &self,
        mut a: PropertyTaxAssessment,
    ) -> Result<PropertyTaxAssessment> {
        if a.id.trim().is_empty() {
            a.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_tax_assessments (
                id, property_id, tax_year, assessed_value, market_value_est,
                homestead_exemption, millage_rate, annual_tax_bill,
                appeal_status, appeal_deadline, appeal_notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id) DO UPDATE SET
                tax_year = excluded.tax_year, assessed_value = excluded.assessed_value,
                market_value_est = excluded.market_value_est,
                homestead_exemption = excluded.homestead_exemption,
                millage_rate = excluded.millage_rate, annual_tax_bill = excluded.annual_tax_bill,
                appeal_status = excluded.appeal_status, appeal_deadline = excluded.appeal_deadline,
                appeal_notes = excluded.appeal_notes",
            params![
                a.id,
                a.property_id,
                a.tax_year,
                a.assessed_value.round_dp(2).to_string(),
                a.market_value_est.round_dp(2).to_string(),
                a.homestead_exemption.round_dp(2).to_string(),
                a.millage_rate.to_string(),
                a.annual_tax_bill.round_dp(2).to_string(),
                a.appeal_status,
                a.appeal_deadline,
                a.appeal_notes,
            ],
        )?;
        Ok(a)
    }

    pub fn get_property_tax_appeal_analysis(
        &self,
        property_id: &str,
    ) -> Result<Option<TaxAppealOpportunity>> {
        let list = self.list_property_tax_assessments(property_id)?;
        let Some(current) = list.first() else {
            return Ok(None);
        };
        let prior = list.get(1);
        Ok(Some(evaluate_tax_appeal_opportunity(current, prior)))
    }

    // ── Collectibles Vault (28% LTCG) ───────────────────────────────────────

    pub fn list_collectible_items(&self, property_id: Option<&str>) -> Result<Vec<CollectibleItem>> {
        let sql = if property_id.is_some() {
            "SELECT id, property_id, title, category, grading_authority, grade_or_cert_no,
                    acquisition_date, cost_basis, estimated_value, insurance_rider_amount, provenance_notes
             FROM collectible_items WHERE property_id = ?1 ORDER BY estimated_value DESC"
        } else {
            "SELECT id, property_id, title, category, grading_authority, grade_or_cert_no,
                    acquisition_date, cost_basis, estimated_value, insurance_rider_amount, provenance_notes
             FROM collectible_items ORDER BY estimated_value DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map_row = |r: &crate::db_conn::DbRow| -> crate::error::Result<CollectibleItem> {
            Ok(CollectibleItem {
                id: r.get(0)?,
                property_id: r.get(1)?,
                title: r.get(2)?,
                category: r.get(3)?,
                grading_authority: r.get(4)?,
                grade_or_cert_no: r.get(5)?,
                acquisition_date: r.get(6)?,
                cost_basis: parse_decimal_or_zero(&r.get::<_, String>(7)?),
                estimated_value: parse_decimal_or_zero(&r.get::<_, String>(8)?),
                insurance_rider_amount: parse_decimal_or_zero(&r.get::<_, String>(9)?),
                provenance_notes: r.get(10)?,
            })
        };
        let rows = if let Some(pid) = property_id {
            stmt.query_map(params![pid], map_row)?
                .collect::<std::result::Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], map_row)?
                .collect::<std::result::Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

    pub fn upsert_collectible_item(&self, mut item: CollectibleItem) -> Result<CollectibleItem> {
        if item.id.trim().is_empty() {
            item.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO collectible_items (
                id, property_id, title, category, grading_authority, grade_or_cert_no,
                acquisition_date, cost_basis, estimated_value, insurance_rider_amount, provenance_notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title, category = excluded.category,
                grading_authority = excluded.grading_authority, grade_or_cert_no = excluded.grade_or_cert_no,
                acquisition_date = excluded.acquisition_date, cost_basis = excluded.cost_basis,
                estimated_value = excluded.estimated_value,
                insurance_rider_amount = excluded.insurance_rider_amount,
                provenance_notes = excluded.provenance_notes",
            params![
                item.id,
                item.property_id,
                item.title,
                item.category,
                item.grading_authority,
                item.grade_or_cert_no,
                item.acquisition_date,
                item.cost_basis.round_dp(2).to_string(),
                item.estimated_value.round_dp(2).to_string(),
                item.insurance_rider_amount.round_dp(2).to_string(),
                item.provenance_notes,
            ],
        )?;
        Ok(item)
    }

    pub fn get_collectibles_tax_summary(
        &self,
        property_id: Option<&str>,
    ) -> Result<CollectiblesTaxSummary> {
        let items = self.list_collectible_items(property_id)?;
        Ok(summarize_collectibles_vault(&items))
    }

    // ── Equipment Hour-Meter & Sec. 179 ─────────────────────────────────────

    pub fn list_equipment_usage_logs(&self, property_id: &str) -> Result<Vec<EquipmentUsageLog>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, log_date, hours_reading, business_use_pct, notes
             FROM equipment_usage_logs WHERE property_id = ?1 ORDER BY log_date DESC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            Ok(EquipmentUsageLog {
                id: r.get(0)?,
                property_id: r.get(1)?,
                log_date: r.get(2)?,
                hours_reading: parse_decimal_or_zero(&r.get::<_, String>(3)?),
                business_use_pct: parse_decimal_or_zero(&r.get::<_, String>(4)?),
                notes: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn add_equipment_usage_log(&self, mut log: EquipmentUsageLog) -> Result<EquipmentUsageLog> {
        if log.id.trim().is_empty() {
            log.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO equipment_usage_logs (id, property_id, log_date, hours_reading, business_use_pct, notes)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                log.id,
                log.property_id,
                log.log_date,
                log.hours_reading.to_string(),
                log.business_use_pct.to_string(),
                log.notes,
            ],
        )?;
        Ok(log)
    }

    pub fn get_equipment_sec179_summary(&self, property_id: &str) -> Result<EquipmentSec179Summary> {
        let assets = self.list_property_assets()?;
        let price = assets
            .iter()
            .find(|a| a.id == property_id)
            .map(|a| a.purchase_price)
            .unwrap_or(Decimal::ZERO);
        let logs = self.list_equipment_usage_logs(property_id)?;
        Ok(evaluate_equipment_sec179(property_id, price, &logs))
    }

    // ── Offline HTML Binders & Action Inbox Alerts ──────────────────────────

    pub fn export_insurance_claim_binder_html(&self, property_id: &str) -> Result<String> {
        let assets = self.list_property_assets()?;
        let prop = assets
            .iter()
            .find(|a| a.id == property_id)
            .ok_or_else(|| LedgerError::InvalidInput("Property not found".into()))?;
        let items = self.list_home_inventory_items(property_id)?;
        let rows: Vec<(String, String, String, Decimal)> = items
            .into_iter()
            .map(|i| (i.room, i.item_name, i.serial_number, i.replacement_cost))
            .collect();
        let today = Utc::now().format("%Y-%m-%d").to_string();
        Ok(render_insurance_claim_binder_html(
            &prop.name,
            &prop.identifier,
            &today,
            &rows,
        ))
    }

    pub fn export_vehicle_provenance_html(&self, property_id: &str) -> Result<String> {
        let assets = self.list_property_assets()?;
        let prop = assets
            .iter()
            .find(|a| a.id == property_id)
            .ok_or_else(|| LedgerError::InvalidInput("Vehicle not found".into()))?;
        let logs = self.list_property_maintenance(Some(property_id))?;
        let rows: Vec<(String, String, String, Decimal, Option<i64>)> = logs
            .into_iter()
            .map(|m| (m.service_date, m.category, m.description, m.cost, m.odometer_or_hours))
            .collect();
        Ok(render_vehicle_provenance_html(
            &prop.name,
            &prop.identifier,
            prop.metric_value.unwrap_or(0),
            &rows,
        ))
    }

    /// Aggregates actionable alerts across PM tasks, expiring leases, and tax appeal opportunities.
    pub fn generate_property_action_alerts(&self) -> Result<Vec<PropertyActionAlert>> {
        let mut alerts = Vec::new();
        if let Ok(pm_alerts) = self.get_maint_task_alerts(30) {
            for a in pm_alerts {
                alerts.push(PropertyActionAlert {
                    severity: if a.status == "Overdue" {
                        "High".into()
                    } else {
                        "Medium".into()
                    },
                    category: "Maintenance".into(),
                    property_id: a.property_id,
                    message: format!("{} ({}) — est. ${}", a.title, a.status, a.estimated_cost),
                });
            }
        }
        for prop in self.list_property_assets()? {
            if let Ok(rr) = self.get_rent_roll_summary(&prop.id) {
                for exp in rr.leases_expiring_within_90d {
                    alerts.push(PropertyActionAlert {
                        severity: "Medium".into(),
                        category: "Lease".into(),
                        property_id: prop.id.clone(),
                        message: format!("Lease expiring soon on {}: {}", prop.name, exp),
                    });
                }
            }
            if let Ok(Some(tax)) = self.get_property_tax_appeal_analysis(&prop.id) {
                if tax.exceeds_homestead_3pct_cap || tax.estimated_annual_tax_savings >= Decimal::from(250) {
                    alerts.push(PropertyActionAlert {
                        severity: "Info".into(),
                        category: "TaxAppeal".into(),
                        property_id: prop.id.clone(),
                        message: format!("{}: {}", prop.name, tax.recommendation),
                    });
                }
            }
        }
        Ok(alerts)
    }
}
