//! MimirWell Phase 2 (`v2.6.0`, `PRAGMA user_version = 29`) SQLite DB Layer.
//! Adds 7 tables: `property_maint_tasks`, `property_systems`, `property_units`,
//! `property_leases`, `property_loans`, `vehicle_fuel_logs`, `home_inventory_items`.

use crate::error::{LedgerError, Result};
use crate::models::{Account, AccountType, SplitInput, TaxBucket};
use crate::Database;
use chrono::Utc;
use mimirwell_property::parse_decimal_or_zero;
use mimirwell_property::phase2_engines::{
    advance_maint_task, analyze_home_inventory_coverage, build_rent_roll_summary,
    compute_capex_reserve_plan, compute_vehicle_efficiency, evaluate_maint_task_alerts,
    summarize_property_liens, CapExReserveSummary, CombinedLienSummary, HomeInventoryCoverageGap,
    HomeInventoryItem, MaintTaskAlert, PropertyLease, PropertyLoan, PropertyMaintTask,
    PropertySystem, PropertyUnit, RentRollSummary, VehicleEfficiencyStats, VehicleFuelLog,
};
use mimirwell_property::PropertyMaintenanceLog;
use crate::db_conn::params;
use rust_decimal::Decimal;
use std::collections::HashMap;
use uuid::Uuid;

impl Database {
    /// Idempotent Phase 2 schema migration (`PRAGMA user_version = 29`).
    /// Call from `Database::init_schema` after the v2.5.5 (`user_version = 28`) block.
    pub fn migrate_property_phase2(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS property_maint_tasks (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Maintenance',
                interval_days INTEGER,
                interval_miles_or_hours INTEGER,
                last_done_date TEXT,
                last_done_metric INTEGER,
                next_due_date TEXT,
                next_due_metric INTEGER,
                estimated_cost TEXT NOT NULL DEFAULT '0',
                priority TEXT NOT NULL DEFAULT 'Normal',
                active INTEGER NOT NULL DEFAULT 1,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_maint_tasks_prop ON property_maint_tasks(property_id, next_due_date);

            CREATE TABLE IF NOT EXISTS property_systems (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                system_name TEXT NOT NULL,
                manufacturer TEXT NOT NULL DEFAULT '',
                model_number TEXT NOT NULL DEFAULT '',
                serial_number TEXT NOT NULL DEFAULT '',
                installed_date TEXT NOT NULL DEFAULT '',
                expected_lifespan_yrs INTEGER NOT NULL DEFAULT 15,
                replacement_cost TEXT NOT NULL DEFAULT '0',
                warranty_expires TEXT,
                warranty_provider TEXT NOT NULL DEFAULT '',
                manual_url_or_path TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_systems_prop ON property_systems(property_id);

            CREATE TABLE IF NOT EXISTS property_units (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                unit_label TEXT NOT NULL,
                beds TEXT NOT NULL DEFAULT '0',
                baths TEXT NOT NULL DEFAULT '0',
                sq_ft INTEGER NOT NULL DEFAULT 0,
                market_rent TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'Vacant'
            );
            CREATE INDEX IF NOT EXISTS idx_prop_units_prop ON property_units(property_id);

            CREATE TABLE IF NOT EXISTS property_leases (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                unit_id TEXT REFERENCES property_units(id) ON DELETE SET NULL,
                tenant_name TEXT NOT NULL,
                tenant_contact TEXT NOT NULL DEFAULT '',
                start_date TEXT NOT NULL,
                end_date TEXT NOT NULL,
                monthly_rent TEXT NOT NULL DEFAULT '0',
                security_deposit TEXT NOT NULL DEFAULT '0',
                deposit_liability_account_id TEXT,
                late_fee_grace_days INTEGER NOT NULL DEFAULT 5,
                late_fee_amount TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'Active',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_leases_prop ON property_leases(property_id, status);

            CREATE TABLE IF NOT EXISTS property_loans (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                loan_account_id TEXT,
                lender TEXT NOT NULL DEFAULT '',
                lien_position INTEGER NOT NULL DEFAULT 1,
                original_principal TEXT NOT NULL DEFAULT '0',
                interest_rate_pct TEXT NOT NULL DEFAULT '0',
                term_months INTEGER NOT NULL DEFAULT 360,
                start_date TEXT NOT NULL DEFAULT '',
                monthly_pi TEXT NOT NULL DEFAULT '0',
                monthly_escrow_tax TEXT NOT NULL DEFAULT '0',
                monthly_escrow_ins TEXT NOT NULL DEFAULT '0',
                monthly_pmi TEXT NOT NULL DEFAULT '0',
                pmi_dropoff_ltv_pct TEXT NOT NULL DEFAULT '78.0',
                escrow_balance TEXT NOT NULL DEFAULT '0'
            );
            CREATE INDEX IF NOT EXISTS idx_prop_loans_prop ON property_loans(property_id, lien_position);

            CREATE TABLE IF NOT EXISTS vehicle_fuel_logs (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                fill_date TEXT NOT NULL,
                odometer INTEGER NOT NULL DEFAULT 0,
                quantity TEXT NOT NULL DEFAULT '0',
                unit TEXT NOT NULL DEFAULT 'gal',
                unit_price TEXT NOT NULL DEFAULT '0',
                total_cost TEXT NOT NULL DEFAULT '0',
                is_full_tank INTEGER NOT NULL DEFAULT 1,
                station TEXT NOT NULL DEFAULT '',
                transaction_id TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_veh_fuel_prop ON vehicle_fuel_logs(property_id, fill_date DESC);

            CREATE TABLE IF NOT EXISTS home_inventory_items (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                room TEXT NOT NULL DEFAULT '',
                item_name TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'General',
                brand_model TEXT NOT NULL DEFAULT '',
                serial_number TEXT NOT NULL DEFAULT '',
                purchase_date TEXT NOT NULL DEFAULT '',
                purchase_price TEXT NOT NULL DEFAULT '0',
                replacement_cost TEXT NOT NULL DEFAULT '0',
                receipt_id TEXT,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_home_inv_prop ON home_inventory_items(property_id, room);

            PRAGMA user_version = 29;",
        )?;
        Ok(())
    }

    // ── Preventive Maintenance Tasks ────────────────────────────────────────

    pub fn list_property_maint_tasks(
        &self,
        property_id: Option<&str>,
    ) -> Result<Vec<PropertyMaintTask>> {
        let sql = if property_id.is_some() {
            "SELECT id, property_id, title, category, interval_days, interval_miles_or_hours,
                    last_done_date, last_done_metric, next_due_date, next_due_metric,
                    estimated_cost, priority, active, notes
             FROM property_maint_tasks WHERE property_id = ?1 ORDER BY next_due_date ASC"
        } else {
            "SELECT id, property_id, title, category, interval_days, interval_miles_or_hours,
                    last_done_date, last_done_metric, next_due_date, next_due_metric,
                    estimated_cost, priority, active, notes
             FROM property_maint_tasks ORDER BY next_due_date ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map_row = |r: &crate::db_conn::DbRow| -> crate::error::Result<PropertyMaintTask> {
            let cost_s: String = r.get(10)?;
            let act: i64 = r.get(12)?;
            Ok(PropertyMaintTask {
                id: r.get(0)?,
                property_id: r.get(1)?,
                title: r.get(2)?,
                category: r.get(3)?,
                interval_days: r.get(4)?,
                interval_miles_or_hours: r.get(5)?,
                last_done_date: r.get(6)?,
                last_done_metric: r.get(7)?,
                next_due_date: r.get(8)?,
                next_due_metric: r.get(9)?,
                estimated_cost: parse_decimal_or_zero(&cost_s),
                priority: r.get(11)?,
                active: act != 0,
                notes: r.get(13)?,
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

    pub fn upsert_property_maint_task(&self, mut task: PropertyMaintTask) -> Result<PropertyMaintTask> {
        if task.id.trim().is_empty() {
            task.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_maint_tasks (
                id, property_id, title, category, interval_days, interval_miles_or_hours,
                last_done_date, last_done_metric, next_due_date, next_due_metric,
                estimated_cost, priority, active, notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title, category = excluded.category,
                interval_days = excluded.interval_days,
                interval_miles_or_hours = excluded.interval_miles_or_hours,
                last_done_date = excluded.last_done_date, last_done_metric = excluded.last_done_metric,
                next_due_date = excluded.next_due_date, next_due_metric = excluded.next_due_metric,
                estimated_cost = excluded.estimated_cost, priority = excluded.priority,
                active = excluded.active, notes = excluded.notes",
            params![
                task.id,
                task.property_id,
                task.title,
                task.category,
                task.interval_days,
                task.interval_miles_or_hours,
                task.last_done_date,
                task.last_done_metric,
                task.next_due_date,
                task.next_due_metric,
                task.estimated_cost.round_dp(2).to_string(),
                task.priority,
                if task.active { 1 } else { 0 },
                task.notes,
            ],
        )?;
        Ok(task)
    }

    pub fn delete_property_maint_task(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM property_maint_tasks WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// 1-click completion: logs a `property_maintenance` entry and advances `next_due_date` / `next_due_metric`.
    pub fn complete_maint_task_and_log(
        &self,
        task_id: &str,
        completed_date: &str,
        actual_cost: Decimal,
        vendor: &str,
        completed_metric: Option<i64>,
    ) -> Result<(PropertyMaintTask, PropertyMaintenanceLog)> {
        let tasks = self.list_property_maint_tasks(None)?;
        let mut task = tasks
            .into_iter()
            .find(|t| t.id == task_id)
            .ok_or_else(|| LedgerError::InvalidInput("Maintenance task not found".into()))?;
        let (next_date, next_metric) = advance_maint_task(&task, completed_date, completed_metric);
        task.last_done_date = Some(completed_date.to_string());
        task.last_done_metric = completed_metric;
        task.next_due_date = next_date;
        task.next_due_metric = next_metric;
        let updated_task = self.upsert_property_maint_task(task)?;

        let log = self.add_property_maintenance(PropertyMaintenanceLog {
            id: String::new(),
            property_id: updated_task.property_id.clone(),
            service_date: completed_date.to_string(),
            category: updated_task.category.clone(),
            description: format!("Completed PM: {}", updated_task.title),
            cost: actual_cost,
            vendor: vendor.to_string(),
            is_capital_improvement: false,
            transaction_id: None,
            receipt_id: None,
            odometer_or_hours: completed_metric,
        })?;
        Ok((updated_task, log))
    }

    pub fn get_maint_task_alerts(&self, lookahead_days: i64) -> Result<Vec<MaintTaskAlert>> {
        let tasks = self.list_property_maint_tasks(None)?;
        let assets = self.list_property_assets()?;
        let metrics: HashMap<String, i64> = assets
            .into_iter()
            .filter_map(|a| a.metric_value.map(|m| (a.id, m)))
            .collect();
        let today = Utc::now().format("%Y-%m-%d").to_string();
        Ok(evaluate_maint_task_alerts(&tasks, &metrics, &today, lookahead_days, 500))
    }

    // ── Home Systems & CapEx Reserve ────────────────────────────────────────

    pub fn list_property_systems(&self, property_id: &str) -> Result<Vec<PropertySystem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, system_name, manufacturer, model_number, serial_number,
                    installed_date, expected_lifespan_yrs, replacement_cost, warranty_expires,
                    warranty_provider, manual_url_or_path, notes
             FROM property_systems WHERE property_id = ?1 ORDER BY system_name ASC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            let cost_s: String = r.get(8)?;
            Ok(PropertySystem {
                id: r.get(0)?,
                property_id: r.get(1)?,
                system_name: r.get(2)?,
                manufacturer: r.get(3)?,
                model_number: r.get(4)?,
                serial_number: r.get(5)?,
                installed_date: r.get(6)?,
                expected_lifespan_yrs: r.get(7)?,
                replacement_cost: parse_decimal_or_zero(&cost_s),
                warranty_expires: r.get(9)?,
                warranty_provider: r.get(10)?,
                manual_url_or_path: r.get(11)?,
                notes: r.get(12)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_property_system(&self, mut sys: PropertySystem) -> Result<PropertySystem> {
        if sys.id.trim().is_empty() {
            sys.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_systems (
                id, property_id, system_name, manufacturer, model_number, serial_number,
                installed_date, expected_lifespan_yrs, replacement_cost, warranty_expires,
                warranty_provider, manual_url_or_path, notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
             ON CONFLICT(id) DO UPDATE SET
                system_name = excluded.system_name, manufacturer = excluded.manufacturer,
                model_number = excluded.model_number, serial_number = excluded.serial_number,
                installed_date = excluded.installed_date, expected_lifespan_yrs = excluded.expected_lifespan_yrs,
                replacement_cost = excluded.replacement_cost, warranty_expires = excluded.warranty_expires,
                warranty_provider = excluded.warranty_provider, manual_url_or_path = excluded.manual_url_or_path,
                notes = excluded.notes",
            params![
                sys.id,
                sys.property_id,
                sys.system_name,
                sys.manufacturer,
                sys.model_number,
                sys.serial_number,
                sys.installed_date,
                sys.expected_lifespan_yrs,
                sys.replacement_cost.round_dp(2).to_string(),
                sys.warranty_expires,
                sys.warranty_provider,
                sys.manual_url_or_path,
                sys.notes,
            ],
        )?;
        Ok(sys)
    }

    pub fn delete_property_system(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM property_systems WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_property_capex_reserve(&self, property_id: &str) -> Result<CapExReserveSummary> {
        let systems = self.list_property_systems(property_id)?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        Ok(compute_capex_reserve_plan(property_id, &systems, &today))
    }

    // ── Units, Leases & Security Deposit Liability Posting ──────────────────

    pub fn list_property_units(&self, property_id: &str) -> Result<Vec<PropertyUnit>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, unit_label, beds, baths, sq_ft, market_rent, status
             FROM property_units WHERE property_id = ?1 ORDER BY unit_label ASC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            let beds_s: String = r.get(3)?;
            let baths_s: String = r.get(4)?;
            let rent_s: String = r.get(6)?;
            Ok(PropertyUnit {
                id: r.get(0)?,
                property_id: r.get(1)?,
                unit_label: r.get(2)?,
                beds: parse_decimal_or_zero(&beds_s),
                baths: parse_decimal_or_zero(&baths_s),
                sq_ft: r.get(5)?,
                market_rent: parse_decimal_or_zero(&rent_s),
                status: r.get(7)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_property_unit(&self, mut unit: PropertyUnit) -> Result<PropertyUnit> {
        if unit.id.trim().is_empty() {
            unit.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_units (id, property_id, unit_label, beds, baths, sq_ft, market_rent, status)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(id) DO UPDATE SET
                unit_label = excluded.unit_label, beds = excluded.beds, baths = excluded.baths,
                sq_ft = excluded.sq_ft, market_rent = excluded.market_rent, status = excluded.status",
            params![
                unit.id,
                unit.property_id,
                unit.unit_label,
                unit.beds.to_string(),
                unit.baths.to_string(),
                unit.sq_ft,
                unit.market_rent.round_dp(2).to_string(),
                unit.status,
            ],
        )?;
        Ok(unit)
    }

    pub fn list_property_leases(&self, property_id: Option<&str>) -> Result<Vec<PropertyLease>> {
        let sql = if property_id.is_some() {
            "SELECT id, property_id, unit_id, tenant_name, tenant_contact, start_date, end_date,
                    monthly_rent, security_deposit, deposit_liability_account_id,
                    late_fee_grace_days, late_fee_amount, status, notes
             FROM property_leases WHERE property_id = ?1 ORDER BY end_date ASC"
        } else {
            "SELECT id, property_id, unit_id, tenant_name, tenant_contact, start_date, end_date,
                    monthly_rent, security_deposit, deposit_liability_account_id,
                    late_fee_grace_days, late_fee_amount, status, notes
             FROM property_leases ORDER BY end_date ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map_row = |r: &crate::db_conn::DbRow| -> crate::error::Result<PropertyLease> {
            let rent_s: String = r.get(7)?;
            let dep_s: String = r.get(8)?;
            let fee_s: String = r.get(11)?;
            Ok(PropertyLease {
                id: r.get(0)?,
                property_id: r.get(1)?,
                unit_id: r.get(2)?,
                tenant_name: r.get(3)?,
                tenant_contact: r.get(4)?,
                start_date: r.get(5)?,
                end_date: r.get(6)?,
                monthly_rent: parse_decimal_or_zero(&rent_s),
                security_deposit: parse_decimal_or_zero(&dep_s),
                deposit_liability_account_id: r.get(9)?,
                late_fee_grace_days: r.get(10)?,
                late_fee_amount: parse_decimal_or_zero(&fee_s),
                status: r.get(12)?,
                notes: r.get(13)?,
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

    pub fn upsert_property_lease(&self, mut lease: PropertyLease) -> Result<PropertyLease> {
        if lease.id.trim().is_empty() {
            lease.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_leases (
                id, property_id, unit_id, tenant_name, tenant_contact, start_date, end_date,
                monthly_rent, security_deposit, deposit_liability_account_id,
                late_fee_grace_days, late_fee_amount, status, notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)
             ON CONFLICT(id) DO UPDATE SET
                unit_id = excluded.unit_id, tenant_name = excluded.tenant_name,
                tenant_contact = excluded.tenant_contact, start_date = excluded.start_date,
                end_date = excluded.end_date, monthly_rent = excluded.monthly_rent,
                security_deposit = excluded.security_deposit,
                deposit_liability_account_id = excluded.deposit_liability_account_id,
                late_fee_grace_days = excluded.late_fee_grace_days,
                late_fee_amount = excluded.late_fee_amount, status = excluded.status, notes = excluded.notes",
            params![
                lease.id,
                lease.property_id,
                lease.unit_id,
                lease.tenant_name,
                lease.tenant_contact,
                lease.start_date,
                lease.end_date,
                lease.monthly_rent.round_dp(2).to_string(),
                lease.security_deposit.round_dp(2).to_string(),
                lease.deposit_liability_account_id,
                lease.late_fee_grace_days,
                lease.late_fee_amount.round_dp(2).to_string(),
                lease.status,
                lease.notes,
            ],
        )?;
        Ok(lease)
    }

    /// Posts a tenant security deposit to the double-entry ledger (`SUM(splits) == 0`):
    /// Debit Bank Escrow Asset (+deposit), Credit `Tenant Security Deposits Held` Liability (-deposit).
    pub fn post_security_deposit_to_ledger(
        &self,
        lease_id: &str,
        bank_escrow_account_id: &str,
    ) -> Result<String> {
        let leases = self.list_property_leases(None)?;
        let lease = leases
            .into_iter()
            .find(|l| l.id == lease_id)
            .ok_or_else(|| LedgerError::InvalidInput("Lease not found".into()))?;
        if lease.security_deposit <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput(
                "Security deposit must be > 0".into(),
            ));
        }
        let liab_id = if let Some(id) = lease
            .deposit_liability_account_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            id.to_string()
        } else {
            match self.conn.query_row(
                "SELECT id FROM accounts WHERE name = 'Tenant Security Deposits Held' AND account_type = 'Liability' LIMIT 1",
                [],
                |r| r.get::<_, String>(0),
            ) {
                Ok(id) => id,
                Err(_) => {
                    let new_id = Uuid::new_v4().to_string();
                    self.upsert_account(&Account {
                        id: new_id.clone(),
                        parent_id: None,
                        name: "Tenant Security Deposits Held".to_string(),
                        account_type: AccountType::Liability,
                        tax_bucket: TaxBucket::Taxable,
                        currency: "USD".to_string(),
                        owner: "Joint".to_string(),
                        is_liquid: false,
                        asset_category: "Liability".to_string(),
                        linked_asset_id: None,
                        hidden: false,
                        closed: false,
                        beneficiary: String::new(),
                    })?;
                    new_id
                }
            }
        };

        let amt = lease.security_deposit.round_dp(2);
        let tx_id = self.create_transaction_from_inputs(
            &lease.start_date,
            &format!("Security Deposit Held — {}", lease.tenant_name),
            &[
                SplitInput {
                    id: None,
                    account_id: bank_escrow_account_id.to_string(),
                    amount: amt.to_string(),
                    memo: format!("Tenant deposit received from {}", lease.tenant_name),
                    reconcile_state: "C".to_string(),
                },
                SplitInput {
                    id: None,
                    account_id: liab_id.clone(),
                    amount: (-amt).to_string(),
                    memo: format!("Refundable security deposit liability — {}", lease.tenant_name),
                    reconcile_state: "C".to_string(),
                },
            ],
        )?;
        self.conn.execute(
            "UPDATE property_leases SET deposit_liability_account_id = ?1 WHERE id = ?2",
            params![liab_id, lease_id],
        )?;
        Ok(tx_id)
    }

    pub fn get_rent_roll_summary(&self, property_id: &str) -> Result<RentRollSummary> {
        let units = self.list_property_units(property_id)?;
        let leases = self.list_property_leases(Some(property_id))?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        Ok(build_rent_roll_summary(&units, &leases, &today))
    }

    // ── Multi-Lien Loans, Escrow & CLTV ─────────────────────────────────────

    pub fn list_property_loans(&self, property_id: &str) -> Result<Vec<PropertyLoan>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, loan_account_id, lender, lien_position, original_principal,
                    interest_rate_pct, term_months, start_date, monthly_pi, monthly_escrow_tax,
                    monthly_escrow_ins, monthly_pmi, pmi_dropoff_ltv_pct, escrow_balance
             FROM property_loans WHERE property_id = ?1 ORDER BY lien_position ASC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            Ok(PropertyLoan {
                id: r.get(0)?,
                property_id: r.get(1)?,
                loan_account_id: r.get(2)?,
                lender: r.get(3)?,
                lien_position: r.get(4)?,
                original_principal: parse_decimal_or_zero(&r.get::<_, String>(5)?),
                interest_rate_pct: parse_decimal_or_zero(&r.get::<_, String>(6)?),
                term_months: r.get(7)?,
                start_date: r.get(8)?,
                monthly_pi: parse_decimal_or_zero(&r.get::<_, String>(9)?),
                monthly_escrow_tax: parse_decimal_or_zero(&r.get::<_, String>(10)?),
                monthly_escrow_ins: parse_decimal_or_zero(&r.get::<_, String>(11)?),
                monthly_pmi: parse_decimal_or_zero(&r.get::<_, String>(12)?),
                pmi_dropoff_ltv_pct: parse_decimal_or_zero(&r.get::<_, String>(13)?),
                escrow_balance: parse_decimal_or_zero(&r.get::<_, String>(14)?),
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_property_loan(&self, mut loan: PropertyLoan) -> Result<PropertyLoan> {
        if loan.id.trim().is_empty() {
            loan.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_loans (
                id, property_id, loan_account_id, lender, lien_position, original_principal,
                interest_rate_pct, term_months, start_date, monthly_pi, monthly_escrow_tax,
                monthly_escrow_ins, monthly_pmi, pmi_dropoff_ltv_pct, escrow_balance
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
             ON CONFLICT(id) DO UPDATE SET
                loan_account_id = excluded.loan_account_id, lender = excluded.lender,
                lien_position = excluded.lien_position, original_principal = excluded.original_principal,
                interest_rate_pct = excluded.interest_rate_pct, term_months = excluded.term_months,
                start_date = excluded.start_date, monthly_pi = excluded.monthly_pi,
                monthly_escrow_tax = excluded.monthly_escrow_tax, monthly_escrow_ins = excluded.monthly_escrow_ins,
                monthly_pmi = excluded.monthly_pmi, pmi_dropoff_ltv_pct = excluded.pmi_dropoff_ltv_pct,
                escrow_balance = excluded.escrow_balance",
            params![
                loan.id,
                loan.property_id,
                loan.loan_account_id,
                loan.lender,
                loan.lien_position,
                loan.original_principal.round_dp(2).to_string(),
                loan.interest_rate_pct.to_string(),
                loan.term_months,
                loan.start_date,
                loan.monthly_pi.round_dp(2).to_string(),
                loan.monthly_escrow_tax.round_dp(2).to_string(),
                loan.monthly_escrow_ins.round_dp(2).to_string(),
                loan.monthly_pmi.round_dp(2).to_string(),
                loan.pmi_dropoff_ltv_pct.to_string(),
                loan.escrow_balance.round_dp(2).to_string(),
            ],
        )?;
        Ok(loan)
    }

    pub fn get_property_combined_liens(&self, property_id: &str) -> Result<CombinedLienSummary> {
        let loans = self.list_property_loans(property_id)?;
        let assets = self.list_property_assets()?;
        let prop_val = assets
            .iter()
            .find(|a| a.id == property_id)
            .map(|a| a.current_value)
            .unwrap_or(Decimal::ZERO);
        let mut balances: HashMap<String, Decimal> = HashMap::new();
        for l in &loans {
            if let Some(acct_id) = &l.loan_account_id {
                let mut stmt = self
                    .conn
                    .prepare("SELECT COALESCE(base_amount, amount) FROM splits WHERE account_id = ?1")?;
                let bal: Decimal = stmt
                    .query_map(params![acct_id], |r| r.get::<_, String>(0))?
                    .filter_map(|res| res.ok())
                    .map(|s| parse_decimal_or_zero(&s))
                    .sum();
                balances.insert(acct_id.clone(), bal);
            }
        }
        Ok(summarize_property_liens(property_id, prop_val, &loans, &balances))
    }

    // ── Vehicle Fuel / EV Logs ──────────────────────────────────────────────

    pub fn list_vehicle_fuel_logs(&self, property_id: &str) -> Result<Vec<VehicleFuelLog>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, fill_date, odometer, quantity, unit, unit_price,
                    total_cost, is_full_tank, station, transaction_id
             FROM vehicle_fuel_logs WHERE property_id = ?1 ORDER BY fill_date DESC, odometer DESC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            let full: i64 = r.get(8)?;
            Ok(VehicleFuelLog {
                id: r.get(0)?,
                property_id: r.get(1)?,
                fill_date: r.get(2)?,
                odometer: r.get(3)?,
                quantity: parse_decimal_or_zero(&r.get::<_, String>(4)?),
                unit: r.get(5)?,
                unit_price: parse_decimal_or_zero(&r.get::<_, String>(6)?),
                total_cost: parse_decimal_or_zero(&r.get::<_, String>(7)?),
                is_full_tank: full != 0,
                station: r.get(9)?,
                transaction_id: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn add_vehicle_fuel_log(&self, mut log: VehicleFuelLog) -> Result<VehicleFuelLog> {
        if log.id.trim().is_empty() {
            log.id = Uuid::new_v4().to_string();
        }
        if log.total_cost.is_zero() && log.quantity > Decimal::ZERO && log.unit_price > Decimal::ZERO
        {
            log.total_cost = (log.quantity * log.unit_price).round_dp(2);
        }
        self.conn.execute(
            "INSERT INTO vehicle_fuel_logs (
                id, property_id, fill_date, odometer, quantity, unit, unit_price,
                total_cost, is_full_tank, station, transaction_id
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                log.id,
                log.property_id,
                log.fill_date,
                log.odometer,
                log.quantity.to_string(),
                log.unit,
                log.unit_price.to_string(),
                log.total_cost.round_dp(2).to_string(),
                if log.is_full_tank { 1 } else { 0 },
                log.station,
                log.transaction_id,
            ],
        )?;
        // Also update the vehicle's latest odometer metric_value if higher
        let _ = self.conn.execute(
            "UPDATE property_assets SET metric_value = MAX(COALESCE(metric_value, 0), ?1) WHERE id = ?2",
            params![log.odometer, log.property_id],
        );
        Ok(log)
    }

    pub fn get_vehicle_efficiency_stats(&self, property_id: &str) -> Result<VehicleEfficiencyStats> {
        let logs = self.list_vehicle_fuel_logs(property_id)?;
        let maint = self.list_property_maintenance(Some(property_id))?;
        let maint_spend: Decimal = maint.iter().map(|m| m.cost).sum();
        Ok(compute_vehicle_efficiency(property_id, &logs, maint_spend))
    }

    // ── Home Inventory & Coverage C Gap ─────────────────────────────────────

    pub fn list_home_inventory_items(&self, property_id: &str) -> Result<Vec<HomeInventoryItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, room, item_name, category, brand_model, serial_number,
                    purchase_date, purchase_price, replacement_cost, receipt_id, notes
             FROM home_inventory_items WHERE property_id = ?1 ORDER BY room ASC, item_name ASC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            Ok(HomeInventoryItem {
                id: r.get(0)?,
                property_id: r.get(1)?,
                room: r.get(2)?,
                item_name: r.get(3)?,
                category: r.get(4)?,
                brand_model: r.get(5)?,
                serial_number: r.get(6)?,
                purchase_date: r.get(7)?,
                purchase_price: parse_decimal_or_zero(&r.get::<_, String>(8)?),
                replacement_cost: parse_decimal_or_zero(&r.get::<_, String>(9)?),
                receipt_id: r.get(10)?,
                notes: r.get(11)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_home_inventory_item(&self, mut item: HomeInventoryItem) -> Result<HomeInventoryItem> {
        if item.id.trim().is_empty() {
            item.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO home_inventory_items (
                id, property_id, room, item_name, category, brand_model, serial_number,
                purchase_date, purchase_price, replacement_cost, receipt_id, notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
             ON CONFLICT(id) DO UPDATE SET
                room = excluded.room, item_name = excluded.item_name, category = excluded.category,
                brand_model = excluded.brand_model, serial_number = excluded.serial_number,
                purchase_date = excluded.purchase_date, purchase_price = excluded.purchase_price,
                replacement_cost = excluded.replacement_cost, receipt_id = excluded.receipt_id,
                notes = excluded.notes",
            params![
                item.id,
                item.property_id,
                item.room,
                item.item_name,
                item.category,
                item.brand_model,
                item.serial_number,
                item.purchase_date,
                item.purchase_price.round_dp(2).to_string(),
                item.replacement_cost.round_dp(2).to_string(),
                item.receipt_id,
                item.notes,
            ],
        )?;
        Ok(item)
    }

    pub fn delete_home_inventory_item(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM home_inventory_items WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_home_inventory_coverage_gap(
        &self,
        property_id: &str,
        coverage_c_limit: Decimal,
    ) -> Result<HomeInventoryCoverageGap> {
        let items = self.list_home_inventory_items(property_id)?;
        Ok(analyze_home_inventory_coverage(property_id, &items, coverage_c_limit))
    }
}
