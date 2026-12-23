use chrono::Datelike;
use crate::error::{LedgerError, Result};
use crate::models::*;
use chrono::{Duration, NaiveDate, Utc};
use crate::db_conn::params;
use rusqlite::Connection;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use uuid::Uuid;

pub struct Database {
    pub conn: crate::db_conn::DbConn,
    pub backend_config: crate::backend::BackendConfig,
}

impl Database {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
                crate::restrict_dir_perms(parent);
            }
        }
        let conn = Connection::open(path.as_ref())?;
        crate::restrict_file_perms(path.as_ref());
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;")?;
        let db = Self {
            conn: crate::db_conn::DbConn::Sqlite(conn),
            backend_config: crate::backend::BackendConfig::Sqlite {
                path: Some(path.as_ref().to_path_buf()),
            },
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Self {
            conn: crate::db_conn::DbConn::Sqlite(conn),
            backend_config: crate::backend::BackendConfig::Sqlite { path: None },
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_postgres(cfg: &crate::backend::BackendConfig, password: &str) -> Result<Self> {
        let pg = crate::db_conn::PgConnection::connect(cfg.clone(), password.to_string())?;
        let mut pg_db = crate::db_conn::DbConn::Postgres(Box::new(pg));
        crate::pg_schema::bootstrap_postgres_schema(&mut pg_db)?;
        Ok(Self {
            conn: pg_db,
            backend_config: cfg.clone(),
        })
    }

    pub fn open_from_config(
        cfg: &crate::backend::BackendConfig,
        password: Option<&str>,
    ) -> Result<Self> {
        match cfg {
            crate::backend::BackendConfig::Sqlite { path } => {
                let target = path.clone().unwrap_or_else(crate::default_db_path);
                Self::open(target)
            }
            crate::backend::BackendConfig::Postgres { .. } => {
                let pw = password.unwrap_or("");
                Self::open_postgres(cfg, pw)
            }
        }
    }

    pub fn is_postgres(&self) -> bool {
        self.conn.is_postgres()
    }

    pub fn reconnect_count(&self) -> u64 {
        self.conn.reconnect_count()
    }

    /// Consumes this `Database` into a unified `DbConn` (`Postgres` or `Sqlite`).
    pub fn into_db_conn(self) -> crate::db_conn::DbConn {
        self.conn
    }

    fn ensure_column(&self, table: &str, col: &str, col_def: &str) -> Result<()> {
        let existing = self.conn.table_columns(table)?;
        if !existing.iter().any(|c| c.eq_ignore_ascii_case(col)) {
            self.conn
                .execute(&format!("ALTER TABLE {table} ADD COLUMN {col} {col_def}"), &[])?;
        }
        Ok(())
    }

    fn run_migrations(&self, from_version: i64) -> Result<()> {
        if from_version > 0 && from_version < 12 {
            self.ensure_column("accounts", "owner", "TEXT NOT NULL DEFAULT 'Joint'")?;
            self.ensure_column("accounts", "is_liquid", "INTEGER NOT NULL DEFAULT 1")?;
            self.ensure_column("accounts", "asset_category", "TEXT NOT NULL DEFAULT 'Cash'")?;
            self.ensure_column("accounts", "linked_asset_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL")?;
            self.ensure_column("accounts", "hidden", "INTEGER NOT NULL DEFAULT 0")?;
            self.ensure_column("accounts", "closed", "INTEGER NOT NULL DEFAULT 0")?;
            self.ensure_column("accounts", "beneficiary", "TEXT NOT NULL DEFAULT ''")?;
            self.ensure_column("holdings", "expense_ratio_pct", "REAL NOT NULL DEFAULT 0.05")?;
            self.ensure_column("holdings", "dividend_yield_pct", "REAL NOT NULL DEFAULT 1.50")?;
        }
        if from_version > 0 && from_version < 13 {
            self.ensure_column("transactions", "needs_review", "INTEGER NOT NULL DEFAULT 0")?;
            self.ensure_column("smart_rules", "normalized_payee", "TEXT NOT NULL DEFAULT ''")?;
            self.ensure_column("smart_rules", "priority", "INTEGER NOT NULL DEFAULT 100")?;
        }
        if from_version > 0 && from_version < 14 {
            self.ensure_column("goals", "linked_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL")?;
        }
        if from_version > 0 && from_version < 19 {
            self.ensure_column("budgets", "period", "TEXT NOT NULL DEFAULT 'Monthly'")?;
        }
        if from_version > 0 && from_version < 20 {
            self.ensure_column("recurring_bills", "from_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL")?;
            self.ensure_column("recurring_bills", "category_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL")?;
            self.ensure_column("recurring_bills", "auto_post", "INTEGER NOT NULL DEFAULT 0")?;
            self.ensure_column("recurring_bills", "last_posted_date", "TEXT")?;
        }
        if from_version > 0 && from_version < 21 {
            self.ensure_column("splits", "currency", "TEXT NOT NULL DEFAULT 'USD'")?;
            self.ensure_column("splits", "base_amount", "TEXT")?;
        }
        if from_version > 0 && from_version < 22 {
            self.ensure_column("budgets", "period", "TEXT NOT NULL DEFAULT 'Monthly'")?;
            self.ensure_column("lot_disposals", "acquired_date", "TEXT NOT NULL DEFAULT ''")?;
            self.ensure_column("lot_disposals", "lot_id", "TEXT")?;
            self.ensure_column("lot_disposals", "wash_sale_disallowed", "TEXT NOT NULL DEFAULT '0'")?;
            self.ensure_column("lot_disposals", "form_8949_box", "TEXT NOT NULL DEFAULT ''")?;
        }
        if from_version > 0 && from_version < 24 {
            self.ensure_column("smart_rules", "is_regex", "INTEGER NOT NULL DEFAULT 0")?;
            self.ensure_column("smart_rules", "min_amount", "TEXT")?;
            self.ensure_column("smart_rules", "max_amount", "TEXT")?;
            self.ensure_column("smart_rules", "split_template_json", "TEXT")?;
        }
        self.conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(date DESC);
             CREATE INDEX IF NOT EXISTS idx_transactions_needs_review ON transactions(needs_review);
             CREATE INDEX IF NOT EXISTS idx_accounts_parent ON accounts(parent_id);
             CREATE INDEX IF NOT EXISTS idx_holdings_account ON holdings(account_id);
             CREATE INDEX IF NOT EXISTS idx_tax_lots_acct_ticker ON tax_lots(account_id, ticker);
             CREATE INDEX IF NOT EXISTS idx_lot_disposals_acct_date ON lot_disposals(account_id, disposed_date);
             CREATE INDEX IF NOT EXISTS idx_receipts_tx ON receipt_attachments(transaction_id);
             CREATE INDEX IF NOT EXISTS idx_fx_hist ON fx_rate_history(currency, as_of_date DESC);
             CREATE INDEX IF NOT EXISTS idx_prop_val_prop ON property_valuations(property_id, valuation_date DESC);
             CREATE INDEX IF NOT EXISTS idx_prop_maint_prop ON property_maintenance(property_id, service_date DESC);
             CREATE INDEX IF NOT EXISTS idx_biz_quote_items ON biz_quote_items(quote_id);
             CREATE INDEX IF NOT EXISTS idx_biz_invoice_items ON biz_invoice_items(invoice_id);
             CREATE INDEX IF NOT EXISTS idx_biz_rec_inv_next ON biz_recurring_invoices(next_issue_date);
             CREATE INDEX IF NOT EXISTS idx_prop_rental_prop ON property_rental_entries(property_id, entry_date DESC);
             CREATE INDEX IF NOT EXISTS idx_biz_inv_pay_inv ON biz_invoice_payments(invoice_id, payment_date DESC);
             CREATE INDEX IF NOT EXISTS idx_audit_created ON ledger_audit_log(created_at DESC);
             CREATE INDEX IF NOT EXISTS idx_audit_action ON ledger_audit_log(action);
             CREATE INDEX IF NOT EXISTS idx_equity_grants_ticker ON equity_grants(ticker);
             CREATE INDEX IF NOT EXISTS idx_hsa_receipts_date ON hsa_receipts(service_date DESC);
             CREATE INDEX IF NOT EXISTS idx_charitable_gifts_year ON charitable_gifts(tax_year DESC, gift_date DESC);
             PRAGMA user_version = 28;",
        )?;
        // v2.5.5 Phase 1 additive migrations (idempotent via ensure_column)
        self.ensure_column("property_assets", "sub_type", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("property_assets", "land_value", "TEXT NOT NULL DEFAULT '0'")?;
        self.ensure_column("property_assets", "placed_in_service_date", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("property_assets", "recovery_period_yrs", "TEXT NOT NULL DEFAULT '27.5'")?;
        self.ensure_column("property_assets", "mileage_or_hours_unit", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("property_assets", "condition_grade", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("property_assets", "location_room", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("property_maintenance", "transaction_id", "TEXT")?;
        self.ensure_column("property_maintenance", "receipt_id", "TEXT")?;
        self.ensure_column("property_maintenance", "odometer_or_hours", "INTEGER")?;
        self.ensure_column("property_rental_entries", "transaction_id", "TEXT")?;
        self.ensure_column("property_rental_entries", "unit_id", "TEXT")?;
        self.ensure_column("property_rental_entries", "receipt_id", "TEXT")?;
        self.ensure_column("insurance_policies", "property_id", "TEXT")?;
        self.migrate_property_phase2()?;
        self.migrate_property_phase3()?;
        Ok(())
    }

    pub fn ensure_default_dashboard(&self) -> Result<String> {
        let existing: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM dashboards ORDER BY is_default DESC, sort_order ASC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .ok();
        if let Some(id) = existing {
            return Ok(id);
        }
        let dash_id = "dash-default".to_string();
        self.conn.execute(
            "INSERT OR IGNORE INTO dashboards (id, name, is_default, sort_order) VALUES (?1, 'Command Center', 1, 0)",
            params![&dash_id],
        )?;
        self.seed_default_widgets(&dash_id)?;
        Ok(dash_id)
    }

    fn seed_default_widgets(&self, dashboard_id: &str) -> Result<()> {
        let defaults: &[(&str, &str, i64, &str)] = &[
            ("net_worth_trend", "Net Worth Trend (Total vs. Liquid)", 2, "{}"),
            ("account_mix", "Asset & Liability Mix", 1, "{}"),
            ("cashflow_forecast", "Cash Flow Forecast", 1, r#"{"days":90}"#),
            ("monthly_income_expense", "Monthly Income vs. Expense", 1, r#"{"months":6}"#),
            ("top_spending_categories", "Top Spending Categories", 1, r#"{"months":3,"limit":8}"#),
            ("pinned_watchlists", "Pinned Spending Watchlists", 1, "{}"),
            ("upcoming_bills", "Upcoming Recurring Bills", 1, r#"{"days":30}"#),
            ("holdings_rollup", "Portfolio Holdings Rollup", 2, "{}"),
        ];
        for (idx, (wtype, title, col_span, cfg)) in defaults.iter().enumerate() {
            let wid = format!("w-{}-{}", dashboard_id, Uuid::new_v4());
            self.conn.execute(
                "INSERT INTO dashboard_widgets (id, dashboard_id, widget_type, title, col_span, sort_order, config_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![wid, dashboard_id, wtype, title, col_span, idx as i64, cfg],
            )?;
        }
        Ok(())
    }

    pub fn list_dashboards(&self) -> Result<Vec<DashboardRecord>> {
        self.ensure_default_dashboard()?;
        let mut stmt = self.conn.prepare(
            "SELECT id, name, is_default, sort_order FROM dashboards ORDER BY sort_order ASC, created_at ASC",
        )?;
        let mut dashboards: Vec<DashboardRecord> = stmt
            .query_map([], |r| {
                Ok(DashboardRecord {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    is_default: r.get::<_, i64>(2)? != 0,
                    sort_order: r.get(3)?,
                    widgets: Vec::new(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        for dash in &mut dashboards {
            let mut wstmt = self.conn.prepare(
                "SELECT id, dashboard_id, widget_type, title, col_span, sort_order, config_json
                 FROM dashboard_widgets WHERE dashboard_id = ?1 ORDER BY sort_order ASC, id ASC",
            )?;
            dash.widgets = wstmt
                .query_map(params![&dash.id], |r| {
                    Ok(DashboardWidgetRecord {
                        id: r.get(0)?,
                        dashboard_id: r.get(1)?,
                        widget_type: r.get(2)?,
                        title: r.get(3)?,
                        col_span: r.get(4)?,
                        sort_order: r.get(5)?,
                        config_json: r.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
        }
        Ok(dashboards)
    }

    pub fn upsert_dashboard(&self, id: Option<&str>, name: &str, is_default: bool) -> Result<String> {
        let clean = name.trim();
        let dash_id = id
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("dash-{}", Uuid::new_v4()));
        if is_default {
            self.conn.execute("UPDATE dashboards SET is_default = 0", [])?;
        }
        let exists: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM dashboards WHERE id = ?1",
            params![&dash_id],
            |r| r.get(0),
        )?;
        if exists > 0 {
            self.conn.execute(
                "UPDATE dashboards SET name = ?1, is_default = ?2 WHERE id = ?3",
                params![clean, if is_default { 1 } else { 0 }, &dash_id],
            )?;
        } else {
            let next_order: i64 = self
                .conn
                .query_row("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM dashboards", [], |r| r.get(0))
                .unwrap_or(0);
            self.conn.execute(
                "INSERT INTO dashboards (id, name, is_default, sort_order) VALUES (?1, ?2, ?3, ?4)",
                params![&dash_id, clean, if is_default { 1 } else { 0 }, next_order],
            )?;
        }
        Ok(dash_id)
    }

    pub fn delete_dashboard(&self, id: &str) -> Result<()> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM dashboards", [], |r| r.get(0))?;
        if count <= 1 {
            return Err(LedgerError::InvalidInput("Cannot delete the last remaining dashboard.".into()));
        }
        self.conn.execute("DELETE FROM dashboard_widgets WHERE dashboard_id = ?1", params![id])?;
        self.conn.execute("DELETE FROM dashboards WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn upsert_dashboard_widget(&self, w: &DashboardWidgetRecord) -> Result<String> {
        let wid = if w.id.trim().is_empty() {
            format!("w-{}", Uuid::new_v4())
        } else {
            w.id.trim().to_string()
        };
        let span = w.col_span.clamp(1, 2);
        self.conn.execute(
            "INSERT INTO dashboard_widgets (id, dashboard_id, widget_type, title, col_span, sort_order, config_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               widget_type = excluded.widget_type,
               title = excluded.title,
               col_span = excluded.col_span,
               sort_order = excluded.sort_order,
               config_json = excluded.config_json",
            params![&wid, &w.dashboard_id, &w.widget_type, w.title.trim(), span, w.sort_order, &w.config_json],
        )?;
        Ok(wid)
    }

    pub fn delete_dashboard_widget(&self, widget_id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM dashboard_widgets WHERE id = ?1", params![widget_id])?;
        Ok(())
    }

    pub fn reset_dashboard_widgets(&self, dashboard_id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM dashboard_widgets WHERE dashboard_id = ?1", params![dashboard_id])?;
        self.seed_default_widgets(dashboard_id)?;
        Ok(())
    }

    fn ensure_parent_bucket(
        &self,
        existing: &[Account],
        account_type: AccountType,
        bucket_name: &str,
        aliases: &[&str],
        asset_category: &str,
        is_liquid: bool,
    ) -> Result<String> {
        if let Some(found) = existing.iter().find(|a| {
            a.account_type == account_type
                && a.parent_id.is_none()
                && (a.name.eq_ignore_ascii_case(bucket_name)
                    || aliases.iter().any(|al| a.name.eq_ignore_ascii_case(al)))
        }) {
            return Ok(found.id.clone());
        }
        let pid = format!("acct-parent-{}", Uuid::new_v4());
        let parent = Account {
            id: pid.clone(),
            parent_id: None,
            name: bucket_name.to_string(),
            account_type,
            tax_bucket: if matches!(account_type, AccountType::Expense | AccountType::Income) {
                TaxBucket::Exempt
            } else {
                TaxBucket::Taxable
            },
            currency: "USD".to_string(),
            owner: "Joint".to_string(),
            is_liquid,
            asset_category: asset_category.to_string(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        };
        self.upsert_account(&parent)?;
        Ok(pid)
    }

    pub fn find_or_create_category_account(
        &self,
        name: &str,
        account_type_str: &str,
    ) -> Result<(String, bool)> {
        let clean = name.trim();
        if clean.is_empty() {
            return Err(LedgerError::InvalidInput("Category name cannot be empty.".into()));
        }
        let is_investment = account_type_str.eq_ignore_ascii_case("Investment")
            || account_type_str.eq_ignore_ascii_case("Investments");
        let (target_type, asset_cat, is_liquid, tax_bucket) = if account_type_str.eq_ignore_ascii_case("Income") {
            (AccountType::Income, "Other", false, TaxBucket::Exempt)
        } else if is_investment {
            (AccountType::Asset, "Investments", true, TaxBucket::Taxable)
        } else if account_type_str.eq_ignore_ascii_case("Asset") {
            (AccountType::Asset, "Cash", true, TaxBucket::Taxable)
        } else if account_type_str.eq_ignore_ascii_case("Liability") {
            (AccountType::Liability, "Debt", false, TaxBucket::Taxable)
        } else {
            (AccountType::Expense, "Other", false, TaxBucket::Exempt)
        };

        let existing = self.list_accounts()?;
        if let Some(found) = existing
            .iter()
            .find(|a| a.account_type == target_type && a.name.eq_ignore_ascii_case(clean))
        {
            return Ok((found.id.clone(), false));
        }

        let parent_id = match (target_type, is_investment) {
            (AccountType::Expense, _) if !clean.eq_ignore_ascii_case("Expenses") && !clean.eq_ignore_ascii_case("Spending") => {
                Some(self.ensure_parent_bucket(&existing, AccountType::Expense, "Expenses", &["Spending"], "Other", false)?)
            }
            (AccountType::Income, _) if !clean.eq_ignore_ascii_case("Income") => {
                Some(self.ensure_parent_bucket(&existing, AccountType::Income, "Income", &["Earnings"], "Other", false)?)
            }
            (AccountType::Asset, true) if !clean.eq_ignore_ascii_case("Investments") => {
                Some(self.ensure_parent_bucket(&existing, AccountType::Asset, "Investments", &["Brokerage"], "Investments", true)?)
            }
            (AccountType::Asset, false) if !clean.eq_ignore_ascii_case("Assets") && !clean.eq_ignore_ascii_case("Banking") => {
                Some(self.ensure_parent_bucket(&existing, AccountType::Asset, "Assets", &["Banking", "Cash"], "Cash", true)?)
            }
            (AccountType::Liability, _) if !clean.eq_ignore_ascii_case("Liabilities") && !clean.eq_ignore_ascii_case("Debt") => {
                Some(self.ensure_parent_bucket(&existing, AccountType::Liability, "Liabilities", &["Debt", "Credit Cards"], "Debt", false)?)
            }
            _ => None,
        };

        let new_id = format!("acct-{}", Uuid::new_v4());
        let acct = Account {
            id: new_id.clone(),
            parent_id,
            name: clean.to_string(),
            account_type: target_type,
            tax_bucket,
            currency: "USD".to_string(),
            owner: "Joint".to_string(),
            is_liquid,
            asset_category: asset_cat.to_string(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        };
        self.upsert_account(&acct)?;
        Ok((new_id, true))
    }

    pub fn apply_ai_categories(
        &self,
        context_account_id: Option<&str>,
        items: &[AiCategoryApplyItem],
    ) -> Result<AiCategoryApplyResult> {
        let mut updated_transactions = 0usize;
        let mut created_accounts = 0usize;
        let mut created_rules = 0usize;

        for item in items {
            let resolved_acct = if let Some(ref aid) = item.target_account_id {
                if !aid.trim().is_empty() {
                    Some(aid.trim().to_string())
                } else {
                    None
                }
            } else {
                None
            };

            let target_id = match resolved_acct {
                Some(id) => id,
                None => {
                    if let Some(ref cname) = item.create_account_name {
                        let ctype = item.create_account_type.as_deref().unwrap_or("Expense");
                        let (aid, created) = self.find_or_create_category_account(cname, ctype)?;
                        if created {
                            created_accounts += 1;
                        }
                        aid
                    } else {
                        continue;
                    }
                }
            };

            let n = self.bulk_recategorize_transactions(
                std::slice::from_ref(&item.tx_id),
                &target_id,
                context_account_id,
            )?;
            updated_transactions += n;

            if let Some(ref np) = item.normalized_payee {
                let clean_np = np.trim();
                if !clean_np.is_empty() {
                    self.conn.execute(
                        "UPDATE transactions SET description = ?1 WHERE id = ?2",
                        params![clean_np, &item.tx_id],
                    )?;
                }
            }

            if item.save_smart_rule {
                if let Some(ref pat) = item.rule_pattern {
                    let clean_pat = pat.trim();
                    if !clean_pat.is_empty() {
                        let norm = item.normalized_payee.as_deref().unwrap_or("").trim();
                        let _ = self.upsert_smart_rule(None, clean_pat, norm, &target_id, 50)?;
                        created_rules += 1;
                    }
                }
            }
        }

        Ok(AiCategoryApplyResult {
            updated_transactions,
            created_accounts,
            created_rules,
        })
    }

    pub fn mask_secret(s: &str) -> String {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return String::new();
        }
        let tail: String = trimmed.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
        format!("••••{tail}")
    }

    pub fn get_ai_config(&self) -> Result<AiConfig> {
        let mut stmt = self.conn.prepare(
            "SELECT enabled, provider, base_url, model, api_key, timeout_secs, allow_auto_create_accounts
             FROM ai_settings WHERE id = 1",
        )?;
        if let Some(row) = stmt.query_map([], |r| Ok(r.clone()))?.next().transpose()? {
            let stored_key: String = row.get(4)?;
            Ok(AiConfig {
                enabled: row.get::<_, i64>(0)? != 0,
                provider: row.get(1)?,
                base_url: row.get(2)?,
                model: row.get(3)?,
                api_key: Self::unseal_secret_value(&stored_key),
                timeout_secs: row.get::<_, i64>(5)?.max(5) as u64,
                allow_auto_create_accounts: row.get::<_, i64>(6)? != 0,
            })
        } else {
            Ok(AiConfig::default())
        }
    }

    pub fn save_ai_config(&self, cfg: &AiConfig) -> Result<()> {
        let incoming = cfg.api_key.trim();
        let effective_key = if incoming.starts_with("••••") {
            self.get_ai_config().map(|c| c.api_key).unwrap_or_default()
        } else {
            incoming.to_string()
        };
        let sealed_key = Self::seal_secret_value(&effective_key);
        self.conn.execute(
            "INSERT INTO ai_settings (id, enabled, provider, base_url, model, api_key, timeout_secs, allow_auto_create_accounts, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, datetime('now'))
             ON CONFLICT(id) DO UPDATE SET
               enabled = excluded.enabled,
               provider = excluded.provider,
               base_url = excluded.base_url,
               model = excluded.model,
               api_key = excluded.api_key,
               timeout_secs = excluded.timeout_secs,
               allow_auto_create_accounts = excluded.allow_auto_create_accounts,
               updated_at = datetime('now')",
            params![
                if cfg.enabled { 1 } else { 0 },
                cfg.provider.trim(),
                cfg.base_url.trim().trim_end_matches('/'),
                cfg.model.trim(),
                sealed_key,
                cfg.timeout_secs.max(5) as i64,
                if cfg.allow_auto_create_accounts { 1 } else { 0 },
            ],
        )?;
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);");
        Ok(())
    }

    fn init_schema(&self) -> Result<()> {
        let prior_version: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap_or(0);
        self.conn.execute_batch(
            "

            CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS ai_settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                enabled INTEGER NOT NULL DEFAULT 0,
                provider TEXT NOT NULL DEFAULT 'ollama',
                base_url TEXT NOT NULL DEFAULT 'http://localhost:11434',
                model TEXT NOT NULL DEFAULT 'qwen3:8b',
                api_key TEXT NOT NULL DEFAULT '',
                timeout_secs INTEGER NOT NULL DEFAULT 45,
                allow_auto_create_accounts INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS dashboards (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                is_default INTEGER NOT NULL DEFAULT 0,
                sort_order INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS dashboard_widgets (
                id TEXT PRIMARY KEY,
                dashboard_id TEXT NOT NULL REFERENCES dashboards(id) ON DELETE CASCADE,
                widget_type TEXT NOT NULL,
                title TEXT NOT NULL,
                col_span INTEGER NOT NULL DEFAULT 1,
                sort_order INTEGER NOT NULL DEFAULT 0,
                config_json TEXT NOT NULL DEFAULT '{}'
            );
            CREATE INDEX IF NOT EXISTS idx_dashboard_widgets_dash
                ON dashboard_widgets(dashboard_id, sort_order);

            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                parent_id TEXT REFERENCES accounts(id) ON DELETE RESTRICT,
                name TEXT NOT NULL,
                account_type TEXT NOT NULL,
                tax_bucket TEXT NOT NULL DEFAULT 'Taxable',
                currency TEXT NOT NULL DEFAULT 'USD',
                owner TEXT NOT NULL DEFAULT 'Joint',
                is_liquid INTEGER NOT NULL DEFAULT 1,
                asset_category TEXT NOT NULL DEFAULT 'Cash',
                linked_asset_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                hidden INTEGER NOT NULL DEFAULT 0,
                closed INTEGER NOT NULL DEFAULT 0,
                beneficiary TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS fx_rates (
                currency TEXT PRIMARY KEY,
                usd_rate REAL NOT NULL
            );
            CREATE TABLE IF NOT EXISTS fx_rate_history (
                currency TEXT NOT NULL,
                as_of_date TEXT NOT NULL,
                usd_rate REAL NOT NULL,
                PRIMARY KEY (currency, as_of_date)
            );

            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY,
                date TEXT NOT NULL,
                description TEXT NOT NULL,
                fitid TEXT UNIQUE,
                needs_review INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS splits (
                id TEXT PRIMARY KEY,
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
                amount TEXT NOT NULL,
                memo TEXT NOT NULL DEFAULT '',
                reconcile_state TEXT NOT NULL DEFAULT 'N',
                currency TEXT NOT NULL DEFAULT 'USD',
                base_amount TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_splits_account ON splits(account_id);
            CREATE INDEX IF NOT EXISTS idx_splits_tx ON splits(transaction_id);

            CREATE TABLE IF NOT EXISTS holdings (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                ticker TEXT NOT NULL,
                asset_class TEXT NOT NULL DEFAULT 'US Equity',
                sector TEXT NOT NULL DEFAULT 'Broad Market',
                shares TEXT NOT NULL,
                cost_basis TEXT NOT NULL,
                current_price TEXT NOT NULL,
                expense_ratio_pct REAL NOT NULL DEFAULT 0.05,
                dividend_yield_pct REAL NOT NULL DEFAULT 1.50
            );

            CREATE TABLE IF NOT EXISTS tax_lots (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                ticker TEXT NOT NULL,
                acquired_date TEXT NOT NULL,
                shares TEXT NOT NULL,
                remaining_shares TEXT NOT NULL,
                cost_basis_per_share TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS lot_disposals (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                ticker TEXT NOT NULL,
                disposed_date TEXT NOT NULL,
                shares TEXT NOT NULL,
                proceeds TEXT NOT NULL,
                cost_basis TEXT NOT NULL,
                realized_gain TEXT NOT NULL,
                is_long_term INTEGER NOT NULL,
                acquired_date TEXT NOT NULL DEFAULT '',
                lot_id TEXT,
                wash_sale_disallowed TEXT NOT NULL DEFAULT '0',
                form_8949_box TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS allocation_targets (
                asset_class TEXT PRIMARY KEY,
                target_pct REAL NOT NULL
            );

            CREATE TABLE IF NOT EXISTS market_snapshots (
                ticker TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                sector TEXT NOT NULL,
                price TEXT NOT NULL,
                pe_ratio REAL NOT NULL,
                forward_pe REAL NOT NULL,
                fcf_yield_pct REAL NOT NULL,
                dividend_yield_pct REAL NOT NULL,
                payout_ratio_pct REAL NOT NULL,
                rsi_14 REAL NOT NULL,
                momentum_6m_pct REAL NOT NULL,
                sma_200_ratio REAL NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS screener_results (
                id TEXT PRIMARY KEY,
                run_date TEXT NOT NULL,
                ticker TEXT NOT NULL,
                name TEXT NOT NULL,
                sector TEXT NOT NULL,
                price TEXT NOT NULL,
                total_score REAL NOT NULL,
                value_score REAL NOT NULL,
                quality_score REAL NOT NULL,
                momentum_score REAL NOT NULL,
                income_score REAL NOT NULL,
                signal TEXT NOT NULL,
                rationale TEXT NOT NULL,
                ai_thesis_json TEXT
            );

            CREATE TABLE IF NOT EXISTS watchlist (
                id TEXT PRIMARY KEY,
                ticker TEXT NOT NULL UNIQUE,
                target_buy_price TEXT NOT NULL,
                notes TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS goals (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                category TEXT NOT NULL,
                target_amount TEXT NOT NULL,
                current_amount TEXT NOT NULL,
                target_date TEXT NOT NULL,
                priority INTEGER NOT NULL DEFAULT 1,
                linked_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS transaction_tags (
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                tag TEXT NOT NULL,
                PRIMARY KEY (transaction_id, tag)
            );
            CREATE INDEX IF NOT EXISTS idx_tx_tags_tag ON transaction_tags(tag);

            CREATE TABLE IF NOT EXISTS spending_watchlists (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                tag_filter TEXT NOT NULL DEFAULT '',
                account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                payee_pattern TEXT NOT NULL DEFAULT '',
                monthly_cap TEXT NOT NULL DEFAULT '0',
                pinned INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS debt_items (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                balance TEXT NOT NULL,
                apr_pct REAL NOT NULL,
                min_payment TEXT NOT NULL,
                linked_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS budgets (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                monthly_limit TEXT NOT NULL,
                rollover INTEGER NOT NULL DEFAULT 0,
                period TEXT NOT NULL DEFAULT 'Monthly'
            );

            CREATE TABLE IF NOT EXISTS smart_rules (
                id TEXT PRIMARY KEY,
                pattern TEXT NOT NULL,
                normalized_payee TEXT NOT NULL DEFAULT '',
                target_account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                priority INTEGER NOT NULL DEFAULT 100,
                is_regex INTEGER NOT NULL DEFAULT 0,
                min_amount TEXT,
                max_amount TEXT,
                split_template_json TEXT
            );

            CREATE TABLE IF NOT EXISTS recurring_bills (
                id TEXT PRIMARY KEY,
                description TEXT NOT NULL,
                amount TEXT NOT NULL,
                cadence_days INTEGER NOT NULL DEFAULT 30,
                next_due_date TEXT NOT NULL,
                category TEXT NOT NULL,
                is_income INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS net_worth_snapshots (
                date TEXT PRIMARY KEY,
                total_assets TEXT NOT NULL,
                total_liabilities TEXT NOT NULL,
                net_worth TEXT NOT NULL,
                liquid_net_worth TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS estate_documents (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                category TEXT NOT NULL,
                location TEXT NOT NULL,
                notes TEXT NOT NULL,
                verified INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS simplefin_mappings (
                external_id TEXT PRIMARY KEY,
                external_name TEXT NOT NULL,
                external_org TEXT NOT NULL DEFAULT '',
                local_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS custom_categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                kind TEXT NOT NULL DEFAULT 'Asset'
            );

            CREATE TABLE IF NOT EXISTS receipt_attachments (
                id TEXT PRIMARY KEY,
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                file_name TEXT NOT NULL,
                stored_path TEXT NOT NULL,
                mime_type TEXT NOT NULL,
                merchant TEXT NOT NULL DEFAULT '',
                extracted_total TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS insurance_policies (
                id TEXT PRIMARY KEY,
                policy_type TEXT NOT NULL,
                provider TEXT NOT NULL,
                policy_number TEXT NOT NULL DEFAULT '',
                insured_person TEXT NOT NULL DEFAULT 'Joint',
                coverage_amount TEXT NOT NULL,
                deductible TEXT NOT NULL DEFAULT '0',
                annual_premium TEXT NOT NULL DEFAULT '0',
                renewal_date TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS alert_rules (
                id TEXT PRIMARY KEY,
                rule_type TEXT NOT NULL,
                threshold TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                label TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tickers (
                symbol TEXT PRIMARY KEY,
                name TEXT NOT NULL DEFAULT '',
                exchange TEXT NOT NULL DEFAULT '',
                asset_class TEXT NOT NULL DEFAULT 'US Equity',
                sector TEXT NOT NULL DEFAULT 'Broad Market',
                currency TEXT NOT NULL DEFAULT 'USD',
                last_price TEXT NOT NULL DEFAULT '0',
                prev_close TEXT NOT NULL DEFAULT '0',
                price_source TEXT NOT NULL DEFAULT 'manual',
                manual_override INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS ticker_price_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                symbol TEXT NOT NULL,
                as_of_date TEXT NOT NULL,
                price TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'manual',
                UNIQUE(symbol, as_of_date)
            );
            CREATE INDEX IF NOT EXISTS idx_ticker_history_symbol ON ticker_price_history(symbol, as_of_date DESC);

            CREATE TABLE IF NOT EXISTS quote_settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                providers_json TEXT NOT NULL,
                finnhub_api_key TEXT NOT NULL DEFAULT '',
                alpha_vantage_api_key TEXT NOT NULL DEFAULT '',
                twelve_data_api_key TEXT NOT NULL DEFAULT '',
                enable_scraping INTEGER NOT NULL DEFAULT 1,
                timeout_secs INTEGER NOT NULL DEFAULT 12,
                updated_at TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS subscription_trackers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                amount TEXT NOT NULL,
                cadence_days INTEGER NOT NULL DEFAULT 30,
                next_renewal_date TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'Active',
                cancel_url TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                last_price TEXT
            );
            CREATE TABLE IF NOT EXISTS sinking_funds (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                target_amount TEXT NOT NULL,
                current_saved TEXT NOT NULL DEFAULT '0',
                target_date TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'General',
                linked_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL
            );
            CREATE TABLE IF NOT EXISTS reconciliation_sessions (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                statement_date TEXT NOT NULL,
                ending_balance TEXT NOT NULL,
                cleared_count INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS property_assets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                property_type TEXT NOT NULL DEFAULT 'RealEstate',
                identifier TEXT NOT NULL DEFAULT '',
                purchase_date TEXT NOT NULL DEFAULT '',
                purchase_price TEXT NOT NULL DEFAULT '0',
                current_value TEXT NOT NULL DEFAULT '0',
                loan_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                asset_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                annual_appreciation_pct TEXT NOT NULL DEFAULT '0',
                annual_tax_cost TEXT NOT NULL DEFAULT '0',
                annual_insurance_cost TEXT NOT NULL DEFAULT '0',
                annual_maintenance_budget TEXT NOT NULL DEFAULT '0',
                metric_value INTEGER,
                year_built_or_model INTEGER,
                auto_price_enabled INTEGER NOT NULL DEFAULT 1,
                pricing_provider TEXT NOT NULL DEFAULT 'model',
                last_valued_at TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS property_valuations (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                valuation_date TEXT NOT NULL,
                value TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'Manual',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS property_maintenance (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                service_date TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Maintenance',
                description TEXT NOT NULL,
                cost TEXT NOT NULL DEFAULT '0',
                vendor TEXT NOT NULL DEFAULT '',
                is_capital_improvement INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS biz_customers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                company TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                address TEXT NOT NULL DEFAULT '',
                tax_id TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'Active',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_leads (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                company TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                source TEXT NOT NULL DEFAULT 'Referral',
                stage TEXT NOT NULL DEFAULT 'New',
                estimated_value TEXT NOT NULL DEFAULT '0',
                probability_pct INTEGER NOT NULL DEFAULT 25,
                expected_close_date TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                converted_customer_id TEXT REFERENCES biz_customers(id) ON DELETE SET NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_quotes (
                id TEXT PRIMARY KEY,
                quote_number TEXT NOT NULL UNIQUE,
                customer_id TEXT NOT NULL REFERENCES biz_customers(id) ON DELETE CASCADE,
                title TEXT NOT NULL DEFAULT '',
                issue_date TEXT NOT NULL,
                valid_until TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'Draft',
                tax_rate_pct TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_quote_items (
                id TEXT PRIMARY KEY,
                quote_id TEXT NOT NULL REFERENCES biz_quotes(id) ON DELETE CASCADE,
                description TEXT NOT NULL,
                quantity TEXT NOT NULL DEFAULT '1',
                unit_price TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS biz_invoices (
                id TEXT PRIMARY KEY,
                invoice_number TEXT NOT NULL UNIQUE,
                customer_id TEXT NOT NULL REFERENCES biz_customers(id) ON DELETE CASCADE,
                quote_id TEXT REFERENCES biz_quotes(id) ON DELETE SET NULL,
                issue_date TEXT NOT NULL,
                due_date TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'Draft',
                tax_rate_pct TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                amount_paid TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_invoice_items (
                id TEXT PRIMARY KEY,
                invoice_id TEXT NOT NULL REFERENCES biz_invoices(id) ON DELETE CASCADE,
                description TEXT NOT NULL,
                quantity TEXT NOT NULL DEFAULT '1',
                unit_price TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS property_market_cache (
                cache_key TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                region_or_segment TEXT NOT NULL,
                index_value TEXT NOT NULL DEFAULT '0',
                yoy_change_pct TEXT NOT NULL DEFAULT '0',
                as_of_date TEXT NOT NULL,
                fetched_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_recurring_invoices (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL REFERENCES biz_customers(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                cadence_days INTEGER NOT NULL DEFAULT 30,
                next_issue_date TEXT NOT NULL,
                tax_rate_pct TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT '',
                items_json TEXT NOT NULL DEFAULT '[]',
                active INTEGER NOT NULL DEFAULT 1,
                last_generated_date TEXT
            );
            CREATE TABLE IF NOT EXISTS dismissed_alerts (
                alert_key TEXT PRIMARY KEY,
                dismissed_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS property_rental_entries (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                entry_date TEXT NOT NULL,
                kind TEXT NOT NULL,
                schedule_e_line TEXT NOT NULL,
                amount TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_invoice_payments (
                id TEXT PRIMARY KEY,
                invoice_id TEXT NOT NULL REFERENCES biz_invoices(id) ON DELETE CASCADE,
                payment_date TEXT NOT NULL,
                amount TEXT NOT NULL,
                method TEXT NOT NULL DEFAULT 'ACH',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS beneficiary_designations (
                account_id TEXT PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
                primary_beneficiary TEXT NOT NULL DEFAULT '',
                primary_pct REAL NOT NULL DEFAULT 100.0,
                contingent_beneficiary TEXT NOT NULL DEFAULT '',
                contingent_pct REAL NOT NULL DEFAULT 100.0,
                per_stirpes INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT '',
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS paycheck_allocations (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                match_pattern TEXT NOT NULL DEFAULT '',
                target_kind TEXT NOT NULL,
                target_id TEXT NOT NULL,
                target_label TEXT NOT NULL DEFAULT '',
                pct_or_fixed TEXT NOT NULL DEFAULT 'pct',
                amount_or_pct TEXT NOT NULL DEFAULT '0',
                active INTEGER NOT NULL DEFAULT 1
            );
            CREATE TABLE IF NOT EXISTS ledger_audit_log (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                action TEXT NOT NULL,
                entity_type TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                summary TEXT NOT NULL,
                details_json TEXT NOT NULL DEFAULT '{}'
            );
            CREATE TABLE IF NOT EXISTS equity_grants (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL DEFAULT '',
                company TEXT NOT NULL,
                ticker TEXT NOT NULL,
                grant_type TEXT NOT NULL DEFAULT 'RSU',
                grant_date TEXT NOT NULL,
                total_shares TEXT NOT NULL DEFAULT '0',
                vested_shares TEXT NOT NULL DEFAULT '0',
                strike_price TEXT NOT NULL DEFAULT '0',
                current_fmv TEXT NOT NULL DEFAULT '0',
                vest_cadence_months INTEGER NOT NULL DEFAULT 3,
                next_vest_date TEXT NOT NULL DEFAULT '',
                shares_per_vest TEXT NOT NULL DEFAULT '0',
                supplemental_withholding_pct REAL NOT NULL DEFAULT 22.0,
                marginal_tax_pct REAL NOT NULL DEFAULT 35.0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS hsa_receipts (
                id TEXT PRIMARY KEY,
                service_date TEXT NOT NULL,
                provider TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Medical',
                amount TEXT NOT NULL DEFAULT '0',
                reimbursed INTEGER NOT NULL DEFAULT 0,
                reimbursed_date TEXT NOT NULL DEFAULT '',
                receipt_ref TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS charitable_gifts (
                id TEXT PRIMARY KEY,
                gift_date TEXT NOT NULL,
                recipient TEXT NOT NULL,
                vehicle TEXT NOT NULL DEFAULT 'Cash',
                ticker TEXT NOT NULL DEFAULT '',
                shares TEXT NOT NULL DEFAULT '0',
                fair_market_value TEXT NOT NULL DEFAULT '0',
                cost_basis TEXT NOT NULL DEFAULT '0',
                tax_year INTEGER NOT NULL,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS credit_card_profiles (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL DEFAULT '',
                card_name TEXT NOT NULL,
                issuer TEXT NOT NULL DEFAULT '',
                annual_fee TEXT NOT NULL DEFAULT '0',
                statement_credits_used TEXT NOT NULL DEFAULT '0',
                base_rate_pct REAL NOT NULL DEFAULT 1.5,
                dining_rate_pct REAL NOT NULL DEFAULT 3.0,
                travel_rate_pct REAL NOT NULL DEFAULT 3.0,
                grocery_rate_pct REAL NOT NULL DEFAULT 3.0,
                point_value_cents REAL NOT NULL DEFAULT 1.0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS sweep_rules (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                source_account_id TEXT NOT NULL,
                target_account_id TEXT NOT NULL,
                threshold_balance TEXT NOT NULL DEFAULT '5000',
                sweep_pct REAL NOT NULL DEFAULT 100.0,
                min_sweep_amount TEXT NOT NULL DEFAULT '50',
                active INTEGER NOT NULL DEFAULT 1,
                last_run_at TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS entities (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                entity_type TEXT NOT NULL DEFAULT 'personal',
                ein_masked TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS trust_models (
                id TEXT PRIMARY KEY,
                trust_name TEXT NOT NULL,
                trust_type TEXT NOT NULL DEFAULT 'revocable',
                initial_principal TEXT NOT NULL DEFAULT '0',
                annual_distribution_pct REAL NOT NULL DEFAULT 4.0,
                grantor TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS qsbs_lots (
                id TEXT PRIMARY KEY,
                issuer TEXT NOT NULL,
                acquired_date TEXT NOT NULL,
                cost_basis TEXT NOT NULL DEFAULT '0',
                shares TEXT NOT NULL DEFAULT '0',
                is_c_corp INTEGER NOT NULL DEFAULT 1,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_vendors (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                email TEXT NOT NULL DEFAULT '',
                tin_masked TEXT NOT NULL DEFAULT '',
                w9_on_file INTEGER NOT NULL DEFAULT 0,
                is_1099_eligible INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_bills (
                id TEXT PRIMARY KEY,
                vendor_id TEXT NOT NULL,
                bill_number TEXT NOT NULL DEFAULT '',
                issue_date TEXT NOT NULL,
                due_date TEXT NOT NULL,
                amount TEXT NOT NULL DEFAULT '0',
                paid_amount TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'unpaid',
                category TEXT NOT NULL DEFAULT 'Contractor'
            );
            CREATE TABLE IF NOT EXISTS biz_bill_payments (
                id TEXT PRIMARY KEY,
                bill_id TEXT NOT NULL,
                payment_date TEXT NOT NULL,
                amount TEXT NOT NULL DEFAULT '0',
                method TEXT NOT NULL DEFAULT 'ACH'
            );
            CREATE TABLE IF NOT EXISTS biz_projects (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL,
                name TEXT NOT NULL,
                billing_type TEXT NOT NULL DEFAULT 'hourly',
                hourly_rate TEXT NOT NULL DEFAULT '0',
                retainer_budget TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'active'
            );
            CREATE TABLE IF NOT EXISTS biz_time_entries (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                entry_date TEXT NOT NULL,
                hours REAL NOT NULL DEFAULT 0.0,
                billable INTEGER NOT NULL DEFAULT 1,
                invoiced INTEGER NOT NULL DEFAULT 0,
                description TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_mileage_logs (
                id TEXT PRIMARY KEY,
                trip_date TEXT NOT NULL,
                purpose TEXT NOT NULL,
                miles REAL NOT NULL DEFAULT 0.0,
                rate_per_mile TEXT NOT NULL DEFAULT '0.70'
            );
            CREATE TABLE IF NOT EXISTS biz_contacts (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL,
                name TEXT NOT NULL,
                role TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_interactions (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL,
                contact_id TEXT NOT NULL DEFAULT '',
                channel TEXT NOT NULL DEFAULT 'email',
                summary TEXT NOT NULL,
                follow_up_date TEXT NOT NULL DEFAULT '',
                completed INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS biz_catalog_items (
                id TEXT PRIMARY KEY,
                sku TEXT NOT NULL,
                name TEXT NOT NULL,
                unit_price TEXT NOT NULL DEFAULT '0',
                cogs TEXT NOT NULL DEFAULT '0',
                taxable INTEGER NOT NULL DEFAULT 1,
                stock_qty REAL NOT NULL DEFAULT 0.0
            );
            ",
        )?;
        let _ = self.conn.execute("ALTER TABLE accounts ADD COLUMN entity_id TEXT DEFAULT NULL", []);
        let _ = self.conn.execute("ALTER TABLE transactions ADD COLUMN entity_id TEXT DEFAULT NULL", []);
        let _ = self.conn.execute("ALTER TABLE holdings ADD COLUMN entity_id TEXT DEFAULT NULL", []);
        // Default FX rates
        let _ = self.conn.execute("INSERT OR IGNORE INTO fx_rates (currency, usd_rate) VALUES ('USD', 1.0), ('EUR', 1.08), ('GBP', 1.27), ('CAD', 0.72), ('JPY', 0.0066)", []);
        self.run_migrations(prior_version)?;
        Ok(())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        let val = if key == "simplefin_access_url" || key.ends_with("_secret") || key.ends_with("_token") {
            Self::seal_secret_value(value)
        } else {
            value.to_string()
        };
        self.conn.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, val],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let val: Option<String> = self
            .conn
            .query_row("SELECT value FROM app_settings WHERE key = ?1", params![key], |r| r.get(0))
            .ok();
        Ok(val.map(|v| {
            if key == "simplefin_access_url" || key.ends_with("_secret") || key.ends_with("_token") {
                Self::unseal_secret_value(&v)
            } else {
                v
            }
        }))
    }

    /// v2.6.0 (gap #2): returns the USD rate as an exact Decimal; falls back
    /// to 1 when no row exists or the stored value is NaN/inf.
    pub fn get_fx_rate(&self, currency: &str) -> Decimal {
        let code = currency.trim().to_ascii_uppercase();
        if code.is_empty() || code == "USD" {
            return Decimal::ONE;
        }
        self.conn
            .query_row(
                "SELECT usd_rate FROM fx_rates WHERE UPPER(currency) = UPPER(?1)",
                params![&code],
                |r| r.get::<_, f64>(0),
            )
            .ok()
            .and_then(|v| Decimal::try_from(v).ok())
            .unwrap_or(Decimal::ONE)
    }

    /// Loads all current FX rates into an uppercase-keyed map in a single query.
    fn load_fx_rates_map(&self) -> HashMap<String, Decimal> {
        let mut map = HashMap::new();
        if let Ok(mut stmt) = self.conn.prepare("SELECT UPPER(currency), usd_rate FROM fx_rates") {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))) {
                for row in rows.flatten() {
                    if let Ok(dec) = Decimal::try_from(row.1) {
                        map.insert(row.0, dec);
                    }
                }
            }
        }
        map
    }

    /// Loads FX rate history sorted ascending by `as_of_date` per uppercase currency in a single query.
    fn load_fx_history_map(&self) -> HashMap<String, Vec<(String, Decimal)>> {
        let mut map: HashMap<String, Vec<(String, Decimal)>> = HashMap::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT UPPER(currency), as_of_date, usd_rate FROM fx_rate_history ORDER BY as_of_date ASC",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?))
            }) {
                for (cur, dt, rate) in rows.flatten() {
                    if let Ok(dec) = Decimal::try_from(rate) {
                        map.entry(cur).or_default().push((dt, dec));
                    }
                }
            }
        }
        map
    }

    fn convert_with_fx_cache(
        amount: Decimal,
        currency: &str,
        as_of_date: &str,
        fx_rates: &HashMap<String, Decimal>,
        fx_history: &HashMap<String, Vec<(String, Decimal)>>,
    ) -> Decimal {
        let code = currency.trim().to_ascii_uppercase();
        if code.is_empty() || code == "USD" {
            return amount.round_dp(2);
        }
        let rate = fx_history
            .get(&code)
            .and_then(|series| {
                let target = as_of_date.trim();
                series
                    .iter()
                    .rev()
                    .find(|(dt, _)| dt.as_str() <= target)
                    .map(|(_, r)| *r)
            })
            .or_else(|| fx_rates.get(&code).copied())
            .unwrap_or(Decimal::ONE);
        (amount * rate).round_dp(2)
    }

    pub fn is_credit_normal(t: &AccountType) -> bool {
        matches!(t, AccountType::Income | AccountType::Liability | AccountType::Equity)
    }

    pub fn reparent_accounts(&self, account_ids: &[String], new_parent_id: Option<&str>) -> Result<usize> {
        if let Some(pid) = new_parent_id {
            let exists: i64 = self.conn.query_row(
                "SELECT COUNT(*) FROM accounts WHERE id = ?1",
                params![pid],
                |r| r.get(0),
            )?;
            if exists == 0 {
                return Err(LedgerError::AccountDeleteBlocked("Target parent account not found.".into()));
            }
            for aid in account_ids {
                if aid == pid {
                    return Err(LedgerError::AccountDeleteBlocked("An account cannot be moved under itself.".into()));
                }
                let descendants = self.get_descendant_ids(aid)?;
                if descendants.contains(pid) {
                    return Err(LedgerError::AccountDeleteBlocked("Cannot move an account under one of its own sub-accounts.".into()));
                }
            }
        }
        let mut moved = 0usize;
        for aid in account_ids {
            moved += self.conn.execute(
                "UPDATE accounts SET parent_id = ?1 WHERE id = ?2",
                params![new_parent_id, aid],
            )?;
        }
        Ok(moved)
    }

    /// Walk up `parent_id` to find the top-level non-container parent account's tax_bucket.
    fn resolve_top_level_tax_bucket(&self, start_parent_id: &str) -> Result<Option<TaxBucket>> {
        let mut current_id = Some(start_parent_id.to_string());
        let mut top_bucket: Option<TaxBucket> = None;
        let mut guard = 0;
        while let Some(cid) = current_id {
            guard += 1;
            if guard > 32 {
                break;
            }
            let row: std::result::Result<(Option<String>, String, String), _> = self.conn.query_row(
                "SELECT parent_id, name, tax_bucket FROM accounts WHERE id = ?1",
                params![cid],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            );
            match row {
                Ok((pid, name, bucket_str)) => {
                    let lower = name.trim().to_ascii_lowercase();
                    if matches!(lower.as_str(), "assets" | "investments" | "liabilities" | "equity" | "income" | "expenses") {
                        break;
                    }
                    top_bucket = Some(TaxBucket::from_str(&bucket_str));
                    current_id = pid;
                }
                Err(_) => break,
            }
        }
        Ok(top_bucket)
    }

    /// Backfill `tax_bucket` on all existing sub-accounts from their top-level non-container parent.
    pub fn sync_subaccount_tax_buckets(&self) -> Result<usize> {
        let accounts = self.list_accounts()?;
        let mut updated = 0usize;
        for acct in &accounts {
            if let Some(ref pid) = acct.parent_id {
                if let Some(inherited) = self.resolve_top_level_tax_bucket(pid)? {
                    if inherited != acct.tax_bucket {
                        self.conn.execute(
                            "UPDATE accounts SET tax_bucket = ?1 WHERE id = ?2",
                            params![inherited.as_str(), acct.id],
                        )?;
                        updated += 1;
                    }
                }
            }
        }
        Ok(updated)
    }

    /// Scan `recurring_bills` vs recent `transactions` by normalized payee to flag silent price hikes.
    pub fn detect_subscription_price_hikes(&self) -> Result<Vec<(String, Decimal, Decimal)>> {
        let mut alerts: Vec<(String, Decimal, Decimal)> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

        // 1. Check active recurring bills against latest matching Expense transaction
        let mut stmt = self.conn.prepare(
            "SELECT LOWER(TRIM(description)), CAST(amount AS REAL) FROM recurring_bills WHERE is_income = 0",
        )?;
        let bills: Vec<(String, f64)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();

        for (payee, expected_amt) in bills {
            if expected_amt <= 0.0 || payee.is_empty() {
                continue;
            }
            let latest: Option<f64> = self
                .conn
                .query_row(
                    "SELECT ABS(CAST(s.amount AS REAL))
                     FROM splits s
                     JOIN transactions t ON t.id = s.transaction_id
                     JOIN accounts a ON a.id = s.account_id
                     WHERE a.account_type = 'Expense' AND LOWER(TRIM(t.description)) = ?1
                     ORDER BY t.date DESC LIMIT 1",
                    params![payee],
                    |r| r.get(0),
                )
                .ok();
            if let Some(actual) = latest {
                if actual > expected_amt * 1.05 {
                    seen.insert(payee.clone());
                    alerts.push((
                        payee,
                        Decimal::from_f64_retain(expected_amt).unwrap_or(Decimal::ZERO).round_dp(2),
                        Decimal::from_f64_retain(actual).unwrap_or(Decimal::ZERO).round_dp(2),
                    ));
                }
            }
        }

        // 2. Also detect recurring expense payees in the ledger whose latest charge > 5% above prior charge
        if let Ok(subs) = self.detect_subscriptions() {
            for sub in subs {
                let key = sub.description.trim().to_ascii_lowercase();
                if seen.contains(&key) {
                    continue;
                }
                if let (Some(prev), Some(pct)) = (sub.previous_amount, sub.price_change_pct) {
                    if pct > 5.0 && sub.estimated_amount > prev {
                        seen.insert(key);
                        alerts.push((sub.description, prev.round_dp(2), sub.estimated_amount.round_dp(2)));
                    }
                }
            }
        }

        Ok(alerts)
    }

    /// Count transactions whose splits do not sum to zero (SUM(splits) != 0).
    pub fn conn_query_imbalance_count(&self) -> Result<i64> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM (
                SELECT transaction_id, SUM(CAST(amount AS REAL)) AS total
                FROM splits
                GROUP BY transaction_id
                HAVING ABS(total) > 0.005
            )",
            [],
            |r| r.get(0),
        )?;
        Ok(count)
    }

    pub fn upsert_account(&self, acct: &Account) -> Result<()> {
        let mut effective_tax_bucket = acct.tax_bucket;
        if let Some(ref pid) = acct.parent_id {
            if pid == &acct.id {
                return Err(LedgerError::AccountDeleteBlocked("An account cannot be its own parent.".into()));
            }
            let descendants = self.get_descendant_ids(&acct.id)?;
            if descendants.contains(pid) {
                return Err(LedgerError::AccountDeleteBlocked("Cannot move an account under one of its own sub-accounts.".into()));
            }
            if let Some(inherited) = self.resolve_top_level_tax_bucket(pid)? {
                effective_tax_bucket = inherited;
            }
        }
        self.conn.execute(
            "INSERT INTO accounts (id, parent_id, name, account_type, tax_bucket, currency, owner, is_liquid, asset_category, linked_asset_id, hidden, closed, beneficiary)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(id) DO UPDATE SET
               parent_id = excluded.parent_id,
               name = excluded.name,
               account_type = excluded.account_type,
               tax_bucket = excluded.tax_bucket,
               currency = excluded.currency,
               owner = excluded.owner,
               is_liquid = excluded.is_liquid,
               asset_category = excluded.asset_category,
               linked_asset_id = excluded.linked_asset_id,
               hidden = excluded.hidden,
               closed = excluded.closed,
               beneficiary = excluded.beneficiary",
            params![
                acct.id,
                acct.parent_id,
                acct.name,
                acct.account_type.as_str(),
                effective_tax_bucket.as_str(),
                acct.currency,
                acct.owner,
                acct.is_liquid as i32,
                acct.asset_category,
                acct.linked_asset_id,
                acct.hidden as i32,
                acct.closed as i32,
                acct.beneficiary
            ],
        )?;
        self.log_audit(
            "account_updated",
            "account",
            &acct.id,
            &format!("Saved account '{}' ({})", acct.name, acct.account_type.as_str()),
            "{}",
        );
        Ok(())
    }

    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, parent_id, name, account_type, tax_bucket, currency, owner, is_liquid, asset_category, linked_asset_id, hidden, closed, beneficiary
             FROM accounts ORDER BY name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Account {
                id: r.get(0)?,
                parent_id: r.get(1)?,
                name: r.get(2)?,
                account_type: AccountType::from_str(&r.get::<_, String>(3)?),
                tax_bucket: TaxBucket::from_str(&r.get::<_, String>(4)?),
                currency: r.get(5)?,
                owner: r.get(6)?,
                is_liquid: r.get::<_, i32>(7)? != 0,
                asset_category: r.get(8)?,
                linked_asset_id: r.get(9)?,
                hidden: r.get::<_, i32>(10)? != 0,
                closed: r.get::<_, i32>(11)? != 0,
                beneficiary: r.get(12)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_account(&self, account_id: &str) -> Result<()> {
        self.delete_account_cascade(account_id, false).map(|_| ())
    }

    pub fn delete_account_cascade(&self, account_id: &str, delete_transactions: bool) -> Result<usize> {
        let child_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM accounts WHERE parent_id = ?1",
            params![account_id],
            |r| r.get(0),
        )?;
        if child_count > 0 {
            return Err(LedgerError::AccountDeleteBlocked(format!(
                "Account still has {child_count} sub-account(s). Delete or reparent them first."
            )));
        }

        let split_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM splits WHERE account_id = ?1",
            params![account_id],
            |r| r.get(0),
        )?;
        if split_count > 0 && !delete_transactions {
            return Err(LedgerError::AccountDeleteBlocked(format!(
                "{split_count} posted split(s) reference this account. Reassign or delete those transactions first."
            )));
        }

        let tx = self.conn.unchecked_transaction()?;
        let mut deleted_txs: usize = 0;
        let mut receipt_paths: Vec<String> = Vec::new();

        if delete_transactions && split_count > 0 {
            let tx_ids: Vec<String> = {
                let mut stmt = tx.prepare(
                    "SELECT DISTINCT transaction_id FROM splits WHERE account_id = ?1",
                )?;
                let rows = stmt.query_map(params![account_id], |r| r.get::<_, String>(0))?;
                let mut ids = Vec::new();
                for id in rows {
                    ids.push(id?);
                }
                ids
            };
            deleted_txs = tx_ids.len();
            for tx_id in &tx_ids {
                if let Ok(mut rstmt) = tx.prepare("SELECT stored_path FROM receipt_attachments WHERE transaction_id = ?1") {
                    if let Ok(rrows) = rstmt.query_map(params![tx_id], |r| r.get::<_, String>(0)) {
                        for p in rrows.flatten() {
                            receipt_paths.push(p);
                        }
                    }
                }
                tx.execute("DELETE FROM transaction_tags WHERE transaction_id = ?1", params![tx_id])?;
                tx.execute("DELETE FROM receipt_attachments WHERE transaction_id = ?1", params![tx_id])?;
                tx.execute("DELETE FROM splits WHERE transaction_id = ?1", params![tx_id])?;
                tx.execute("DELETE FROM transactions WHERE id = ?1", params![tx_id])?;
            }
        }

        tx.execute("DELETE FROM holdings WHERE account_id = ?1", params![account_id])?;
        tx.execute("DELETE FROM tax_lots WHERE account_id = ?1", params![account_id])?;
        tx.execute("DELETE FROM budgets WHERE account_id = ?1", params![account_id])?;
        tx.execute("DELETE FROM smart_rules WHERE target_account_id = ?1", params![account_id])?;
        tx.execute("DELETE FROM simplefin_mappings WHERE local_account_id = ?1", params![account_id])?;
        tx.execute("UPDATE goals SET linked_account_id = NULL WHERE linked_account_id = ?1", params![account_id])?;
        tx.execute("UPDATE spending_watchlists SET account_id = NULL WHERE account_id = ?1", params![account_id])?;
        tx.execute("UPDATE debt_items SET linked_account_id = NULL WHERE linked_account_id = ?1", params![account_id])?;
        tx.execute("DELETE FROM accounts WHERE id = ?1", params![account_id])?;
        tx.commit()?;
        self.log_audit(
            "account_deleted",
            "account",
            account_id,
            &format!("Deleted account {} ({} tx)", account_id, deleted_txs),
            "{}",
        );
        for p in receipt_paths {
            let _ = std::fs::remove_file(p);
        }
        Ok(deleted_txs)
    }

    pub fn insert_transaction(&self, tx_in: &Transaction) -> Result<()> {
        self.insert_transaction_with_review(tx_in, false)
    }

    /// Unbounded lookup of all transactions touching any account in `account_ids` (parent + child sub-accounts)
    /// for statement matching, returning `(tx_id, date, description, fitid, amount, reconcile_state, account_id)`.
    pub fn list_accounts_transactions_for_matching(
        &self,
        account_ids: &HashSet<String>,
    ) -> Result<Vec<(String, String, String, Option<String>, Decimal, String, String)>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.date, t.description, t.fitid, s.amount, s.reconcile_state, s.account_id
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             WHERE s.account_id = ?1
             ORDER BY t.date DESC, t.id DESC",
        )?;
        for aid in account_ids {
            let rows = stmt.query_map(params![aid], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })?;
            for row in rows {
                let (id, date, desc, fitid, amt_s, rec, acct_id) = row?;
                let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
                out.push((id, date, desc, fitid, amt, rec, acct_id));
            }
        }
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
        Ok(out)
    }

    /// Unbounded lookup of all transactions touching `account_id` (no LIMIT 300) for statement matching.
    pub fn list_account_transactions_for_matching(&self, account_id: &str) -> Result<Vec<(String, String, String, Option<String>, Decimal, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.date, t.description, t.fitid, s.amount, s.reconcile_state
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             WHERE s.account_id = ?1
             ORDER BY t.date DESC, t.id DESC"
        )?;
        let rows = stmt.query_map(params![account_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, date, desc, fitid, amt_s, rec) = row?;
            let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            out.push((id, date, desc, fitid, amt, rec));
        }
        Ok(out)
    }

    /// Returns all existing non-null FITIDs in the ledger (mapped to tx_id, date, description).
    pub fn list_all_fitids(&self) -> Result<HashMap<String, (String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT fitid, id, date, description FROM transactions WHERE fitid IS NOT NULL AND fitid != ''"
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        let mut map = HashMap::new();
        for row in rows {
            let (fid, id, date, desc) = row?;
            map.insert(fid, (id, date, desc));
        }
        Ok(map)
    }

    /// Batched single-transaction commit for statement import decisions (fast for 1,000+ rows).
    pub fn commit_statement_decisions_batch(
        &self,
        target_account_id: &str,
        offset_account_id: &str,
        decisions: &[StatementImportDecision],
    ) -> Result<StatementImportCommitResult> {
        let mut imported = 0usize;
        let mut matched = 0usize;
        let mut skipped = 0usize;
        let mut failed = 0usize;
        let mut first_error: Option<String> = None;

        let rules = self.list_smart_rules().unwrap_or_default();
        let mut existing_fitids: HashSet<String> = self
            .list_all_fitids()?
            .into_keys()
            .collect();

        let mut created_category_map: HashMap<(String, String), String> = HashMap::new();
        for d in decisions {
            if d.action == "import"
                && d.offset_account_id.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true)
            {
                if let Some(ref cname) = d.create_account_name {
                    let clean = cname.trim();
                    if !clean.is_empty() {
                        let ctype = d.create_account_type.as_deref().unwrap_or("Expense").trim();
                        let key = (clean.to_lowercase(), ctype.to_lowercase());
                        if let std::collections::hash_map::Entry::Vacant(e) = created_category_map.entry(key) {
                            if let Ok((aid, _)) = self.find_or_create_category_account(clean, ctype) {
                                e.insert(aid);
                            }
                        }
                    }
                }
            }
        }

        let mut imported_bill_checks: Vec<(String, String, Decimal)> = Vec::new();
        let mut imported_holding_updates: Vec<(String, String, String, String, Decimal, Decimal, Option<Decimal>)> = Vec::new();
        let tx = self.conn.unchecked_transaction()?;
        for d in decisions {
            match d.action.as_str() {
                "skip" => {
                    skipped += 1;
                }
                "match" => {
                    if let Some(ref tx_id) = d.matched_tx_id {
                        let row_target_id = d
                            .target_account_id
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(target_account_id);
                        if let Err(e) = tx.execute(
                            "UPDATE splits SET reconcile_state = 'C'
                             WHERE transaction_id = ?1 AND account_id = ?2 AND reconcile_state = 'N'",
                            params![tx_id, row_target_id],
                        ) {
                            failed += 1;
                            if first_error.is_none() { first_error = Some(e.to_string()); }
                            continue;
                        }
                        if let Some(fid) = d.fitid.as_deref().filter(|f| !f.trim().is_empty()) {
                            if !existing_fitids.contains(fid) {
                                let _ = tx.execute(
                                    "UPDATE transactions SET fitid = COALESCE(fitid, ?1) WHERE id = ?2",
                                    params![fid, tx_id],
                                );
                                existing_fitids.insert(fid.to_string());
                            }
                        }
                        matched += 1;
                    } else {
                        skipped += 1;
                    }
                }
                "import" => {
                    if d.amount.is_zero() {
                        skipped += 1;
                        continue;
                    }
                    let tx_id = Uuid::new_v4().to_string();
                    // If the user explicitly chose "Import as New" on a row whose FITID already exists,
                    // store NULL fitid so SQLite UNIQUE(fitid) doesn't silently reject their explicit choice.
                    let use_fitid = d
                        .fitid
                        .as_deref()
                        .map(|f| f.trim())
                        .filter(|f| !f.is_empty())
                        .and_then(|f| {
                            if existing_fitids.contains(f) {
                                None
                            } else {
                                existing_fitids.insert(f.to_string());
                                Some(f.to_string())
                            }
                        });

                    let matched_rule = rules.iter().find(|r| {
                        Database::smart_rule_matches(r, &d.description, Some(d.amount))
                    });
                    let row_offset_id: String = d
                        .offset_account_id
                        .as_deref()
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .or_else(|| {
                            d.create_account_name
                                .as_deref()
                                .map(|s| s.trim())
                                .filter(|s| !s.is_empty())
                                .and_then(|cname| {
                                    let ctype = d.create_account_type.as_deref().unwrap_or("Expense").trim();
                                    created_category_map
                                        .get(&(cname.to_lowercase(), ctype.to_lowercase()))
                                        .cloned()
                                })
                        })
                        .or_else(|| matched_rule.map(|r| r.target_account_id.clone()))
                        .unwrap_or_else(|| offset_account_id.to_string());

                    let desc = if let Some(np) = d.normalized_payee.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
                        np.to_string()
                    } else if let Some(np) = matched_rule.map(|r| r.normalized_payee.trim()).filter(|s| !s.is_empty()) {
                        np.to_string()
                    } else if d.description.trim().is_empty() {
                        "Statement Transaction".to_string()
                    } else {
                        d.description.clone()
                    };

                    let needs_review = if d.offset_account_id.is_none() && d.create_account_name.is_none() && matched_rule.is_some() { 0 } else { 1 };
                    let res_tx = tx.execute(
                        "INSERT INTO transactions (id, date, description, fitid, needs_review) VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![tx_id, d.date, desc, use_fitid, needs_review],
                    );
                    if let Err(e) = res_tx {
                        failed += 1;
                        if first_error.is_none() { first_error = Some(e.to_string()); }
                        continue;
                    }
                    let row_target_id = d
                        .target_account_id
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(target_account_id);
                    let s_acct = d.amount;
                    let target_cur: String = tx
                        .query_row("SELECT currency FROM accounts WHERE id = ?1", params![row_target_id], |r| r.get(0))
                        .unwrap_or_else(|_| "USD".into());
                    let off_cur: String = tx
                        .query_row("SELECT currency FROM accounts WHERE id = ?1", params![&row_offset_id], |r| r.get(0))
                        .unwrap_or_else(|_| "USD".into());
                    let b1 = self.convert_to_base_currency_on_date(s_acct, &target_cur, &d.date);
                    let off_amt = if target_cur.eq_ignore_ascii_case(&off_cur) {
                        -s_acct
                    } else {
                        let off_rate = self.get_fx_rate(&off_cur).max(Decimal::new(1, 9));
                        let raw_off = -(b1 / off_rate);
                        Decimal::from_str(&format!("{raw_off:.2}")).unwrap_or(-s_acct)
                    };
                    let b2 = self.convert_to_base_currency_on_date(off_amt, &off_cur, &d.date);
                    let s1 = tx.execute(
                        "INSERT INTO splits (id, transaction_id, account_id, amount, memo, reconcile_state, currency, base_amount)
                         VALUES (?1, ?2, ?3, ?4, ?5, 'C', ?6, ?7)",
                        params![Uuid::new_v4().to_string(), tx_id, row_target_id, s_acct.to_string(), d.memo, target_cur, b1.to_string()],
                    );
                    let mut split_err = s1.err();
                    // If user didn't override the offset account and the matched rule has a multi-split template,
                    // allocate each template leg and route the balancing remainder to `row_offset_id` (SUM(splits) == 0).
                    let use_template = d.offset_account_id.is_none()
                        && d.create_account_name.is_none()
                        && matched_rule.map(|r| !r.split_template.is_empty()).unwrap_or(false)
                        && target_cur.eq_ignore_ascii_case(&off_cur);
                    if split_err.is_none() && use_template {
                        if let Some(rule) = matched_rule {
                            let mut allocated = Decimal::ZERO;
                            let mut legs: Vec<(String, Decimal, String)> = Vec::new();
                            for leg in &rule.split_template {
                                if leg.account_id.trim().is_empty() {
                                    continue;
                                }
                                let leg_amt = if let Some(pct) = leg.percentage {
                                    (off_amt * (pct / Decimal::from(100))).round_dp(2)
                                } else if let Some(fixed) = leg.fixed_amount {
                                    if off_amt < Decimal::ZERO {
                                        -fixed.abs()
                                    } else {
                                        fixed.abs()
                                    }
                                } else {
                                    Decimal::ZERO
                                };
                                if !leg_amt.is_zero() {
                                    allocated += leg_amt;
                                    let leg_memo = if leg.memo.trim().is_empty() {
                                        d.memo.clone()
                                    } else {
                                        leg.memo.clone()
                                    };
                                    legs.push((leg.account_id.clone(), leg_amt, leg_memo));
                                }
                            }
                            let remainder = (off_amt - allocated).round_dp(2);
                            if !remainder.is_zero() || legs.is_empty() {
                                legs.push((row_offset_id.clone(), remainder, d.memo.clone()));
                            }
                            for (aid, lamt, lmemo) in legs {
                                let lb = self.convert_to_base_currency_on_date(lamt, &off_cur, &d.date);
                                if let Err(e) = tx.execute(
                                    "INSERT INTO splits (id, transaction_id, account_id, amount, memo, reconcile_state, currency, base_amount)
                                     VALUES (?1, ?2, ?3, ?4, ?5, 'N', ?6, ?7)",
                                    params![Uuid::new_v4().to_string(), tx_id, aid, lamt.to_string(), lmemo, off_cur, lb.to_string()],
                                ) {
                                    split_err = Some(e);
                                    break;
                                }
                            }
                        }
                    } else if split_err.is_none() {
                        if let Err(e) = tx.execute(
                            "INSERT INTO splits (id, transaction_id, account_id, amount, memo, reconcile_state, currency, base_amount)
                             VALUES (?1, ?2, ?3, ?4, ?5, 'N', ?6, ?7)",
                            params![Uuid::new_v4().to_string(), tx_id, row_offset_id, off_amt.to_string(), d.memo, off_cur, b2.to_string()],
                        ) {
                            split_err = Some(e);
                        }
                    }
                    if let Some(e) = split_err {
                        failed += 1;
                        if first_error.is_none() { first_error = Some(e.to_string()); }
                        let _ = tx.execute("DELETE FROM transactions WHERE id = ?1", params![tx_id]);
                        continue;
                    }
                    // v2.6.0 (gap #1): DB-level double-entry guard for statement-import commits.
                    // Reject any imported transaction whose splits do not balance: same-currency
                    // rows must sum to exactly zero; cross-currency rows use the 0.05 base-amount
                    // tolerance matching validate_split_currencies.
                    {
                        let tol = if target_cur.eq_ignore_ascii_case(&off_cur) { Decimal::new(1, 9) } else { Decimal::new(5, 2) };
                        // v2.6.0 (gap #2): accumulate exact Decimals in Rust instead of
                        // summing SQLite REALs, so float noise cannot mask an imbalance.
                        let mut imbalance: Option<Decimal> = None;
                        if let Ok(mut stmt) = tx.prepare("SELECT base_amount FROM splits WHERE transaction_id = ?1") {
                            let rows = stmt.query_map(params![tx_id], |r| r.get::<_, String>(0));
                            if let Ok(rows) = rows {
                                let mut acc = Decimal::ZERO;
                                for v in rows.flatten() {
                                    if let Ok(d) = Decimal::from_str(&v) { acc += d; }
                                }
                                imbalance = Some(acc);
                            }
                        }
                        let flagged = match &imbalance { Some(s) => !(s.abs() <= tol), None => true };
                        if flagged {
                            failed += 1;
                            if first_error.is_none() {
                                first_error = Some(format!("Unbalanced double-entry transaction {}: split imbalance {} exceeds tolerance {}", tx_id, imbalance.map(|d| d.to_string()).unwrap_or_else(|| "n/a".to_string()), tol));
                            }
                            let _ = tx.execute("DELETE FROM transactions WHERE id = ?1", params![tx_id]);
                            continue;
                        }
                    }
                    imported += 1;
                    imported_bill_checks.push((d.date.clone(), desc, d.amount));
                    if let (Some(ref tkr), Some(qty)) = (&d.ticker, d.shares) {
                        let clean_tkr = tkr.trim();
                        if !clean_tkr.is_empty() && !qty.is_zero() {
                            imported_holding_updates.push((
                                tx_id.clone(),
                                row_target_id.to_string(),
                                clean_tkr.to_string(),
                                d.date.clone(),
                                qty,
                                d.amount,
                                d.unit_price,
                            ));
                        }
                    }
                }
                _ => {
                    skipped += 1;
                }
            }
        }
        tx.commit()?;
        for (dt, desc, amt) in imported_bill_checks {
            let _ = self.match_and_advance_recurring_bill(&dt, &desc, amt);
        }
        for (tx_id, acct_id, tkr, dt, qty, amt, px) in imported_holding_updates {
            let _ = self.mark_holding_tx_synced(&tx_id);
            let _ = self.apply_imported_holding_delta(&acct_id, &tkr, &dt, qty, amt, px);
        }
        Ok(StatementImportCommitResult {
            imported,
            matched,
            skipped,
            failed,
            first_error,
        })
    }

    /// Applies a share/cost-basis delta from an imported investment statement row (QFX/OFX/CSV)
    /// to the matching holding and tax lots in `target_account_id` (or its matching child sub-account).
    fn ensure_holding_tx_sync_table(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS holding_tx_sync (
                transaction_id TEXT PRIMARY KEY,
                synced_at TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    pub fn mark_holding_tx_synced(&self, tx_id: &str) -> Result<()> {
        if tx_id.trim().is_empty() {
            return Ok(());
        }
        self.ensure_holding_tx_sync_table()?;
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO holding_tx_sync (transaction_id, synced_at) VALUES (?1, ?2)",
            params![tx_id, now],
        )?;
        Ok(())
    }

    pub fn apply_imported_holding_delta(
        &self,
        target_account_id: &str,
        ticker: &str,
        date: &str,
        shares_delta: Decimal,
        total_amount: Decimal,
        unit_price: Option<Decimal>,
    ) -> Result<()> {
        let sym = ticker.trim().to_ascii_uppercase();
        if sym.is_empty() || shares_delta.is_zero() {
            return Ok(());
        }
        let holdings = self.list_holdings_raw().unwrap_or_default();
        let desc = self.get_descendant_ids(target_account_id).unwrap_or_default();
        let holding_acct_id = holdings
            .iter()
            .find(|h| h.account_id == target_account_id && h.ticker.eq_ignore_ascii_case(&sym))
            .or_else(|| {
                holdings
                    .iter()
                    .find(|h| desc.contains(&h.account_id) && h.ticker.eq_ignore_ascii_case(&sym))
            })
            .map(|h| h.account_id.clone())
            .unwrap_or_else(|| target_account_id.to_string());

        // Prefer exact ticker match in holding_acct_id; if absent (e.g. CUSIP on a 401k CIT fund)
        // and holding_acct_id has exactly 1 existing holding, update that holding rather than duplicating.
        let existing_match = holdings
            .iter()
            .find(|h| h.account_id == holding_acct_id && h.ticker.eq_ignore_ascii_case(&sym))
            .cloned()
            .or_else(|| {
                let in_acct: Vec<_> = holdings
                    .iter()
                    .filter(|h| {
                        h.account_id == holding_acct_id
                            && !h.ticker.eq_ignore_ascii_case("CASH")
                    })
                    .collect();
                if in_acct.len() == 1 {
                    Some(in_acct[0].clone())
                } else {
                    None
                }
            });

        let derived_price = unit_price.filter(|p| *p > Decimal::ZERO).unwrap_or_else(|| {
            if !total_amount.is_zero() {
                (total_amount.abs() / shares_delta.abs()).round_dp(4)
            } else {
                Decimal::ZERO
            }
        });

        if let Some(h) = existing_match {
            let eff_sym = h.ticker.clone();
            let new_shares = (h.shares + shares_delta).max(Decimal::ZERO);
            let new_cb = if shares_delta > Decimal::ZERO {
                h.cost_basis + total_amount.abs()
            } else if !h.shares.is_zero() {
                let ratio = (new_shares / h.shares).max(Decimal::ZERO);
                (h.cost_basis * ratio).round_dp(2)
            } else {
                h.cost_basis
            };
            let eff_price = if derived_price > Decimal::ZERO {
                derived_price
            } else {
                h.current_price
            };
            let _ = self.ensure_ticker_in_db(
                &eff_sym,
                None,
                if eff_price > Decimal::ZERO { Some(eff_price) } else { None },
                Some(&h.asset_class),
                Some(&h.sector),
            );
            let _ = self.upsert_holding(
                &holding_acct_id,
                &eff_sym,
                &h.asset_class,
                &h.sector,
                new_shares,
                new_cb,
                eff_price,
                h.expense_ratio_pct,
                h.dividend_yield_pct,
            );
            if eff_price > Decimal::ZERO {
                let _ = self.update_symbol_price_with_source(&eff_sym, eff_price, "qfx_import", true);
            }
            if shares_delta > Decimal::ZERO {
                let bps = if derived_price > Decimal::ZERO {
                    derived_price
                } else {
                    (total_amount.abs() / shares_delta).round_dp(4)
                };
                let _ = self.add_tax_lot(&holding_acct_id, &eff_sym, date, shares_delta, bps);
            } else {
                let _ = self.dispose_tax_lots(
                    &holding_acct_id,
                    &eff_sym,
                    date,
                    shares_delta.abs(),
                    eff_price,
                    "fifo",
                    None,
                );
            }
        } else if shares_delta > Decimal::ZERO {
            let eff_price = derived_price;
            let _ = self.ensure_ticker_in_db(
                &sym,
                None,
                if eff_price > Decimal::ZERO { Some(eff_price) } else { None },
                Some("Equity"),
                Some("Unknown"),
            );
            let _ = self.upsert_holding(
                &holding_acct_id,
                &sym,
                "Equity",
                "Unknown",
                shares_delta,
                total_amount.abs(),
                eff_price,
                0.0,
                0.0,
            );
            if eff_price > Decimal::ZERO {
                let _ = self.update_symbol_price_with_source(&sym, eff_price, "qfx_import", true);
            }
            let _ = self.add_tax_lot(&holding_acct_id, &sym, date, shares_delta, eff_price);
        }
        Ok(())
    }

    pub fn mark_statement_match(&self, tx_id: &str, account_id: &str, fitid: Option<&str>) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE splits SET reconcile_state = 'C'
             WHERE transaction_id = ?1 AND account_id = ?2 AND reconcile_state = 'N'",
            params![tx_id, account_id],
        )?;
        if let Some(fid) = fitid.filter(|f| !f.trim().is_empty()) {
            let exists: i64 = tx.query_row(
                "SELECT COUNT(*) FROM transactions WHERE fitid = ?1 AND id != ?2",
                params![fid, tx_id],
                |r| r.get(0),
            )?;
            if exists == 0 {
                tx.execute(
                    "UPDATE transactions SET fitid = COALESCE(fitid, ?1) WHERE id = ?2",
                    params![fid, tx_id],
                )?;
            }
        }
        tx.commit()?;
        self.log_audit(
            "tx_updated",
            "transaction",
            tx_id,
            &format!("Updated transaction {}", tx_id),
            "{}",
        );
        Ok(())
    }

    fn validate_split_currencies(&self, tx_date: &str, splits: &[Split]) -> Result<(Vec<String>, Vec<String>)> {
        if splits.len() < 2 {
            return Err(LedgerError::InvalidInput(
                "A double-entry transaction requires at least 2 splits.".into(),
            ));
        }
        let mut currencies = Vec::with_capacity(splits.len());
        for s in splits {
            let cur: String = self
                .conn
                .query_row("SELECT currency FROM accounts WHERE id = ?1", params![&s.account_id], |r| r.get(0))
                .unwrap_or_else(|_| "USD".into());
            currencies.push(cur);
        }
        let first_cur = currencies.first().map(|s| s.as_str()).unwrap_or("USD");
        let is_multi_currency = currencies.iter().any(|c| !c.eq_ignore_ascii_case(first_cur));

        let mut base_amounts = Vec::with_capacity(splits.len());
        if !is_multi_currency {
            let sum: Decimal = splits.iter().map(|s| s.amount).sum();
            if !sum.is_zero() {
                return Err(LedgerError::UnbalancedTransaction(sum.to_string()));
            }
            for (i, s) in splits.iter().enumerate() {
                let b = self.convert_to_base_currency_on_date(s.amount, &currencies[i], tx_date);
                base_amounts.push(b.to_string());
            }
        } else {
            let mut base_sum = Decimal::ZERO;
            for (i, s) in splits.iter().enumerate() {
                let b = self.convert_to_base_currency_on_date(s.amount, &currencies[i], tx_date);
                base_sum += b;
                base_amounts.push(b.to_string());
            }
            if base_sum.abs() > Decimal::new(5, 2) {
                return Err(LedgerError::UnbalancedTransaction(format!(
                    "{base_sum} USD (cross-currency mismatch)"
                )));
            }
        }
        Ok((currencies, base_amounts))
    }

    fn with_savepoint<T>(&self, name: &str, f: impl FnOnce() -> Result<T>) -> Result<T> {
        self.conn.with_savepoint(name, |_| f())
    }

    pub fn insert_transaction_with_review(&self, tx_in: &Transaction, needs_review: bool) -> Result<()> {
        let (currencies, base_amounts) = self.validate_split_currencies(&tx_in.date, &tx_in.splits)?;

        self.with_savepoint("sp_ins_tx", || {
            self.conn.execute(
                "INSERT INTO transactions (id, date, description, fitid, needs_review) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![tx_in.id, tx_in.date, tx_in.description, tx_in.fitid, needs_review as i32],
            )?;
            for (i, s) in tx_in.splits.iter().enumerate() {
                self.conn.execute(
                    "INSERT INTO splits (id, transaction_id, account_id, amount, memo, reconcile_state, currency, base_amount)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![s.id, tx_in.id, s.account_id, s.amount.to_string(), s.memo, s.reconcile_state, currencies[i], base_amounts[i]],
                )?;
            }
            Ok(())
        })?;
        self.log_audit(
            "tx_created",
            "transaction",
            &tx_in.id,
            &format!("Recorded {} '{}'", tx_in.date, tx_in.description),
            "{}",
        );
        Ok(())
    }

    fn parse_split_inputs(&self, tx_id: &str, tx_date: &str, inputs: &[SplitInput]) -> Result<(Vec<Split>, Vec<String>, Vec<String>)> {
        if inputs.len() < 2 {
            return Err(LedgerError::InvalidInput(
                "A double-entry transaction requires at least 2 splits.".into(),
            ));
        }
        let mut splits = Vec::with_capacity(inputs.len());
        for s in inputs {
            let acct_id = s.account_id.trim();
            if acct_id.is_empty() {
                return Err(LedgerError::InvalidInput("Every split must select an account.".into()));
            }
            let amt = Decimal::from_str(s.amount.trim()).map_err(|_| {
                LedgerError::InvalidInput(format!("Invalid split amount: '{}'", s.amount))
            })?;
            let rec = match s.reconcile_state.trim().to_uppercase().as_str() {
                "C" => "C".to_string(),
                "R" => "R".to_string(),
                _ => "N".to_string(),
            };
            let sid = s
                .id
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            splits.push(Split {
                id: sid,
                transaction_id: tx_id.to_string(),
                account_id: acct_id.to_string(),
                account_name: String::new(),
                amount: amt,
                memo: s.memo.trim().to_string(),
                reconcile_state: rec,
            });
        }
        let (currencies, base_amounts) = self.validate_split_currencies(tx_date, &splits)?;
        Ok((splits, currencies, base_amounts))
    }

    pub fn create_transaction_from_inputs(
        &self,
        date: &str,
        description: &str,
        inputs: &[SplitInput],
    ) -> Result<String> {
        let d = date.trim();
        let desc = description.trim();
        if d.is_empty() || desc.is_empty() {
            return Err(LedgerError::InvalidInput("Date and description are required.".into()));
        }
        let tx_id = uuid::Uuid::new_v4().to_string();
        let (splits, _, _) = self.parse_split_inputs(&tx_id, d, inputs)?;
        let tx = Transaction {
            id: tx_id.clone(),
            date: d.to_string(),
            description: desc.to_string(),
            fitid: None,
            splits,
        };
        self.insert_transaction(&tx)?;
        Ok(tx_id)
    }

    pub fn update_transaction_from_inputs(
        &self,
        tx_id: &str,
        date: &str,
        description: &str,
        fitid: Option<String>,
        inputs: &[SplitInput],
    ) -> Result<()> {
        let d = date.trim();
        let desc = description.trim();
        if d.is_empty() || desc.is_empty() {
            return Err(LedgerError::InvalidInput("Date and description are required.".into()));
        }
        let reconciled_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM splits WHERE transaction_id = ?1 AND UPPER(reconcile_state) = 'R'",
            params![tx_id],
            |r| r.get(0),
        )?;
        if reconciled_count > 0 {
            return Err(LedgerError::InvalidInput(
                "Transaction contains reconciled ('R') splits. Un-reconcile it before editing.".into(),
            ));
        }
        let (splits, currencies, base_amounts) = self.parse_split_inputs(tx_id, d, inputs)?;
        let tx = self.conn.unchecked_transaction()?;
        let updated = tx.execute(
            "UPDATE transactions SET date = ?1, description = ?2, fitid = COALESCE(?3, fitid) WHERE id = ?4",
            params![d, desc, fitid, tx_id],
        )?;
        if updated == 0 {
            return Err(LedgerError::InvalidInput(format!("Transaction '{tx_id}' not found.")));
        }
        tx.execute("DELETE FROM splits WHERE transaction_id = ?1", params![tx_id])?;
        for (i, s) in splits.iter().enumerate() {
            tx.execute(
                "INSERT INTO splits (id, transaction_id, account_id, amount, memo, reconcile_state, currency, base_amount)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![s.id, tx_id, s.account_id, s.amount.to_string(), s.memo, s.reconcile_state, currencies[i], base_amounts[i]],
            )?;
        }
        tx.commit()?;
        self.log_audit(
            "tx_updated",
            "transaction",
            tx_id,
            &format!("Updated {} '{}'", d, desc),
            "{}",
        );
        Ok(())
    }


    pub fn reconcile_splits(&self, account_id: &str, split_ids: &[String]) -> Result<usize> {
        if split_ids.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.unchecked_transaction()?;
        let mut count = 0usize;
        for sid in split_ids {
            count += tx.execute(
                "UPDATE splits SET reconcile_state = 'R' WHERE id = ?1 AND account_id = ?2",
                params![sid, account_id],
            )?;
        }
        if count > 0 {
            let mut rec_stmt = tx.prepare(
                "SELECT amount FROM splits WHERE account_id = ?1 AND UPPER(reconcile_state) = 'R'",
            )?;
            let mut rec_bal: Decimal = rec_stmt
                .query_map(params![account_id], |r| r.get::<_, String>(0))?
                .flatten()
                .filter_map(|s| Decimal::from_str(&s).ok())
                .sum();
            drop(rec_stmt);
            let is_credit_norm = self
                .conn
                .query_row("SELECT account_type FROM accounts WHERE id = ?1", params![account_id], |r| r.get::<_, String>(0))
                .map(|t| matches!(t.as_str(), "Liability" | "Income" | "Equity"))
                .unwrap_or(false);
            if is_credit_norm {
                rec_bal = -rec_bal;
            }
            let now = Utc::now();
            let _ = tx.execute(
                "INSERT INTO reconciliation_sessions (id, account_id, statement_date, ending_balance, cleared_count, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    Uuid::new_v4().to_string(),
                    account_id,
                    now.format("%Y-%m-%d").to_string(),
                    rec_bal.round_dp(2).to_string(),
                    count as i64,
                    now.to_rfc3339()
                ],
            );
        }
        tx.commit()?;
        if count > 0 {
            self.log_audit(
                "reconciled",
                "account",
                account_id,
                &format!("Reconciled {} split(s) on account {}", count, account_id),
                "{}",
            );
        }
        Ok(count)
    }

    pub fn unreconcile_splits(&self, account_id: &str, split_ids: &[String]) -> Result<usize> {
        if split_ids.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.unchecked_transaction()?;
        let mut count = 0usize;
        for sid in split_ids {
            count += tx.execute(
                "UPDATE splits SET reconcile_state = 'C' WHERE id = ?1 AND account_id = ?2 AND UPPER(reconcile_state) = 'R'",
                params![sid, account_id],
            )?;
        }
        tx.commit()?;
        if count > 0 {
            self.log_audit(
                "reconciled",
                "account",
                account_id,
                &format!("Reconciled {} split(s) on account {}", count, account_id),
                "{}",
            );
        }
        Ok(count)
    }

    pub fn unreconcile_transaction(&self, tx_id: &str) -> Result<usize> {
        let count = self.conn.execute(
            "UPDATE splits SET reconcile_state = 'C' WHERE transaction_id = ?1 AND UPPER(reconcile_state) = 'R'",
            params![tx_id],
        )?;
        Ok(count)
    }

    pub fn list_reconciliation_sessions(&self, account_id: Option<&str>) -> Result<Vec<ReconciliationSession>> {
        let mut out = Vec::new();
        if let Some(aid) = account_id.map(str::trim).filter(|s| !s.is_empty()) {
            let mut stmt = self.conn.prepare(
                "SELECT id, account_id, statement_date, ending_balance, cleared_count, created_at
                 FROM reconciliation_sessions WHERE account_id = ?1 ORDER BY created_at DESC LIMIT 30",
            )?;
            let rows = stmt.query_map(params![aid], |r| {
                Ok(ReconciliationSession {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    statement_date: r.get(2)?,
                    ending_balance: Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                    cleared_count: r.get::<_, i64>(4)? as usize,
                    created_at: r.get(5)?,
                })
            })?;
            for r in rows { out.push(r?); }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, account_id, statement_date, ending_balance, cleared_count, created_at
                 FROM reconciliation_sessions ORDER BY created_at DESC LIMIT 30",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ReconciliationSession {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    statement_date: r.get(2)?,
                    ending_balance: Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                    cleared_count: r.get::<_, i64>(4)? as usize,
                    created_at: r.get(5)?,
                })
            })?;
            for r in rows { out.push(r?); }
        }
        Ok(out)
    }

    pub fn record_reconciliation_session(
        &self,
        account_id: &str,
        statement_date: &str,
        ending_balance: Decimal,
        cleared_count: usize,
        audit_summary: &str,
    ) -> Result<()> {
        let now = Utc::now();
        self.conn.execute(
            "INSERT INTO reconciliation_sessions (id, account_id, statement_date, ending_balance, cleared_count, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                account_id,
                statement_date,
                ending_balance.round_dp(2).to_string(),
                cleared_count as i64,
                now.to_rfc3339(),
            ],
        )?;
        self.log_audit("reconciled", "account", account_id, audit_summary, "{}");
        Ok(())
    }

    pub fn reconcile_transactions_for_account(
        &self,
        account_id: &str,
        tx_ids: &[String],
        statement_date: Option<&str>,
        ending_balance: Option<Decimal>,
    ) -> Result<usize> {
        let tx = self.conn.unchecked_transaction()?;
        let mut count = 0usize;
        for tid in tx_ids {
            count += tx.execute(
                "UPDATE splits SET reconcile_state = 'R' WHERE transaction_id = ?1 AND account_id = ?2",
                params![tid, account_id],
            )?;
        }
        let now = Utc::now();
        let stmt_date = statement_date
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .unwrap_or_else(|| now.format("%Y-%m-%d").to_string());
        let bal = if let Some(b) = ending_balance {
            b
        } else {
            let mut rec_stmt = tx.prepare(
                "SELECT amount FROM splits WHERE account_id = ?1 AND UPPER(reconcile_state) = 'R'",
            )?;
            let mut rec_bal: Decimal = rec_stmt
                .query_map(params![account_id], |r| r.get::<_, String>(0))?
                .flatten()
                .filter_map(|s| Decimal::from_str(&s).ok())
                .sum();
            drop(rec_stmt);
            let is_credit_norm = tx
                .query_row("SELECT account_type FROM accounts WHERE id = ?1", params![account_id], |r| r.get::<_, String>(0))
                .map(|t| matches!(t.as_str(), "Liability" | "Income" | "Equity"))
                .unwrap_or(false);
            if is_credit_norm {
                rec_bal = -rec_bal;
            }
            rec_bal
        };
        tx.execute(
            "INSERT INTO reconciliation_sessions (id, account_id, statement_date, ending_balance, cleared_count, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                account_id,
                stmt_date,
                bal.round_dp(2).to_string(),
                count as i64,
                now.to_rfc3339(),
            ],
        )?;
        tx.commit()?;
        self.log_audit(
            "reconciled",
            "account",
            account_id,
            &format!("Statement reconciled {} tx(s) on account {} (ending ${})", count, account_id, bal.round_dp(2)),
            "{}",
        );
        Ok(count)
    }

    pub fn delete_transaction(&self, tx_id: &str) -> Result<()> {
        let reconciled_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM splits WHERE transaction_id = ?1 AND UPPER(reconcile_state) = 'R'",
            params![tx_id],
            |r| r.get(0),
        )?;
        if reconciled_count > 0 {
            return Err(LedgerError::InvalidInput(
                "Transaction contains reconciled ('R') splits. Un-reconcile it before deleting.".into(),
            ));
        }
        let mut receipt_paths: Vec<String> = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare("SELECT stored_path FROM receipt_attachments WHERE transaction_id = ?1") {
            if let Ok(rows) = stmt.query_map(params![tx_id], |r| r.get::<_, String>(0)) {
                for p in rows.flatten() {
                    receipt_paths.push(p);
                }
            }
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM transaction_tags WHERE transaction_id = ?1", params![tx_id])?;
        tx.execute("DELETE FROM receipt_attachments WHERE transaction_id = ?1", params![tx_id])?;
        tx.execute("DELETE FROM splits WHERE transaction_id = ?1", params![tx_id])?;
        let deleted = tx.execute("DELETE FROM transactions WHERE id = ?1", params![tx_id])?;
        if deleted == 0 {
            return Err(LedgerError::InvalidInput(format!("Transaction '{tx_id}' not found.")));
        }
        tx.commit()?;
        self.log_audit(
            "tx_deleted",
            "transaction",
            tx_id,
            &format!("Deleted transaction {}", tx_id),
            "{}",
        );
        for p in receipt_paths {
            let _ = std::fs::remove_file(p);
        }
        Ok(())
    }

    pub fn get_account_register(
        &self,
        account_filter: Option<&str>,
        include_subaccounts: bool,
        search: Option<&str>,
    ) -> Result<Vec<RegisterRow>> {
        self.get_account_register_filtered(account_filter, include_subaccounts, search, None, None)
    }

    pub fn get_account_register_filtered(
        &self,
        account_filter: Option<&str>,
        include_subaccounts: bool,
        search: Option<&str>,
        date_from: Option<&str>,
        date_to: Option<&str>,
    ) -> Result<Vec<RegisterRow>> {
        let df = date_from.map(|d| d.trim()).filter(|d| !d.is_empty());
        let dt = date_to.map(|d| d.trim()).filter(|d| !d.is_empty());
        let filter_set: Option<HashSet<String>> = match account_filter {
            Some(aid) if !aid.is_empty() => {
                if include_subaccounts {
                    Some(self.get_descendant_ids(aid)?)
                } else {
                    let mut s = HashSet::new();
                    s.insert(aid.to_string());
                    Some(s)
                }
            }
            _ => None,
        };

        let mut acct_names: HashMap<String, String> = HashMap::new();
        let mut acct_types: HashMap<String, AccountType> = HashMap::new();
        for a in self.list_accounts()? {
            acct_types.insert(a.id.clone(), a.account_type);
            acct_names.insert(a.id, a.name);
        }
        let register_sign = if account_filter
            .and_then(|aid| acct_types.get(aid))
            .map(Self::is_credit_normal)
            .unwrap_or(false)
        {
            Decimal::NEGATIVE_ONE
        } else {
            Decimal::ONE
        };

        let q = search.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());

        let tx_rows: Vec<(String, String, String, Option<String>, bool)> = if let Some(ref fset) = filter_set {
            let ids: Vec<String> = fset.iter().cloned().collect();
            if ids.is_empty() {
                Vec::new()
            } else {
                let placeholders = vec!["?"; ids.len()].join(", ");
                let sql = format!(
                    "SELECT DISTINCT t.id, t.date, t.description, t.fitid, t.needs_review
                     FROM transactions t
                     INNER JOIN splits s ON s.transaction_id = t.id
                     WHERE s.account_id IN ({placeholders})
                     ORDER BY t.date ASC, t.id ASC"
                );
                let mut stmt = self.conn.prepare(&sql)?;
                let db_p: Vec<crate::db_conn::DbParam> = ids.iter().cloned().map(crate::db_conn::DbParam::Text).collect();
                let rows = stmt
                    .query_map(db_p, |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i32>(4).unwrap_or(0) != 0))
                    })?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                rows
            }
        } else {
            let sql = if q.is_some() || df.is_some() || dt.is_some() {
                "SELECT id, date, description, fitid, needs_review FROM transactions ORDER BY date DESC, id DESC"
            } else {
                "SELECT id, date, description, fitid, needs_review FROM transactions ORDER BY date DESC, id DESC LIMIT 2000"
            };
            let mut stmt = self.conn.prepare(sql)?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i32>(4).unwrap_or(0) != 0)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };

        let mut splits_by_tx: HashMap<String, Vec<Split>> = HashMap::with_capacity(tx_rows.len());
        let mut tags_by_tx: HashMap<String, Vec<String>> = HashMap::with_capacity(tx_rows.len());
        if !tx_rows.is_empty() {
            if tx_rows.len() > 500 {
                let mut split_stmt = self.conn.prepare(
                    "SELECT id, transaction_id, account_id, amount, memo, reconcile_state FROM splits",
                )?;
                let all_splits = split_stmt.query_map([], |r| {
                    let acct_id: String = r.get(2)?;
                    let amt_s: String = r.get(3)?;
                    Ok(Split {
                        id: r.get(0)?,
                        transaction_id: r.get(1)?,
                        account_name: acct_names.get(&acct_id).cloned().unwrap_or_else(|| acct_id.clone()),
                        account_id: acct_id,
                        amount: Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO),
                        memo: r.get(4)?,
                        reconcile_state: r.get(5)?,
                    })
                })?;
                for split in all_splits {
                    let s = split?;
                    splits_by_tx.entry(s.transaction_id.clone()).or_default().push(s);
                }

                let mut tag_stmt = self.conn.prepare(
                    "SELECT transaction_id, tag FROM transaction_tags ORDER BY tag ASC",
                )?;
                let all_tags = tag_stmt.query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })?;
                for t in all_tags.flatten() {
                    tags_by_tx.entry(t.0).or_default().push(t.1);
                }
            } else {
                let placeholders = tx_rows
                    .iter()
                    .enumerate()
                    .map(|(i, _)| format!("?{}", i + 1))
                    .collect::<Vec<_>>()
                    .join(", ");
                let batch_params: Vec<crate::db_conn::DbParam> = tx_rows
                    .iter()
                    .map(|(id, _, _, _, _)| crate::db_conn::DbParam::Text(id.clone()))
                    .collect();

                let batch_split_sql = format!(
                    "SELECT id, transaction_id, account_id, amount, memo, reconcile_state FROM splits WHERE transaction_id IN ({placeholders})"
                );
                let batch_splits = self.conn.query_map(&batch_split_sql, batch_params.as_slice(), |r| {
                    let acct_id: String = r.get(2)?;
                    let amt_s: String = r.get(3)?;
                    Ok(Split {
                        id: r.get(0)?,
                        transaction_id: r.get(1)?,
                        account_name: acct_names.get(&acct_id).cloned().unwrap_or_else(|| acct_id.clone()),
                        account_id: acct_id,
                        amount: Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO),
                        memo: r.get(4)?,
                        reconcile_state: r.get(5)?,
                    })
                })?;
                for s in batch_splits {
                    splits_by_tx.entry(s.transaction_id.clone()).or_default().push(s);
                }

                let batch_tag_sql = format!(
                    "SELECT transaction_id, tag FROM transaction_tags WHERE transaction_id IN ({placeholders}) ORDER BY tag ASC"
                );
                let batch_tags = self.conn.query_map(&batch_tag_sql, batch_params.as_slice(), |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })?;
                for t in batch_tags {
                    tags_by_tx.entry(t.0).or_default().push(t.1);
                }
            }
        }

        let mut running = Decimal::ZERO;
        let mut out = Vec::new();

        for (id, date, description, fitid, needs_review) in tx_rows {
            let splits: Vec<Split> = splits_by_tx.remove(&id).unwrap_or_default();

            let (account_amount, running_balance, reconcile_state, transfer_summary) =
                if let Some(ref fset) = filter_set {
                    let raw_amt: Decimal = splits
                        .iter()
                        .filter(|s| fset.contains(&s.account_id))
                        .map(|s| s.amount)
                        .sum();
                    let amt = raw_amt * register_sign;
                    running += amt;
                    let rec = splits
                        .iter()
                        .find(|s| fset.contains(&s.account_id))
                        .map(|s| s.reconcile_state.clone())
                        .unwrap_or_else(|| "N".to_string());
                    let others: Vec<&Split> = splits.iter().filter(|s| !fset.contains(&s.account_id)).collect();
                    let transfer = match others.len() {
                        0 => splits.first().map(|s| s.account_name.clone()).unwrap_or_default(),
                        1 => others[0].account_name.clone(),
                        n => format!("-- Split ({n} accounts) --"),
                    };
                    (amt, Some(running), rec, transfer)
                } else {
                    let amt = splits.first().map(|s| s.amount).unwrap_or(Decimal::ZERO);
                    let rec = splits
                        .first()
                        .map(|s| s.reconcile_state.clone())
                        .unwrap_or_else(|| "N".to_string());
                    let transfer = if splits.len() == 2 {
                        format!("{} ↔ {}", splits[0].account_name, splits[1].account_name)
                    } else {
                        format!("-- Split ({} legs) --", splits.len())
                    };
                    (amt, None, rec, transfer)
                };

            let tags: Vec<String> = tags_by_tx.remove(&id).unwrap_or_default();

            if let Some(ref q_str) = q {
                let q_tag = q_str.trim_start_matches('#');
                let matches = description.to_lowercase().contains(q_str)
                    || date.to_lowercase().contains(q_str)
                    || tags.iter().any(|t| t.contains(q_tag))
                    || splits.iter().any(|s| {
                        s.account_name.to_lowercase().contains(q_str)
                            || s.memo.to_lowercase().contains(q_str)
                    });
                if !matches {
                    continue;
                }
            }

            if let Some(d_from) = df {
                if date.as_str() < d_from {
                    continue;
                }
            }
            if let Some(d_to) = dt {
                if date.as_str() > d_to {
                    continue;
                }
            }
            out.push(RegisterRow {
                id,
                date,
                description,
                fitid,
                splits,
                account_amount,
                running_balance,
                reconcile_state,
                transfer_summary,
                needs_review,
                tags,
            });
        }

        if filter_set.is_some() {
            out.reverse();
        }
        Ok(out)
    }

    pub fn get_account_tree(&self, include_hidden: bool, owner_filter: Option<&str>) -> Result<Vec<AccountTreeNode>> {
        let accounts = self.list_accounts()?;
        let mut direct_balances: HashMap<String, Decimal> = HashMap::new();
        let mut split_counts: HashMap<String, i64> = HashMap::new();

        {
            let mut stmt = self.conn.prepare("SELECT account_id, amount FROM splits")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            for row in rows {
                let (acct_id, amt_str) = row?;
                let amt = Decimal::from_str(&amt_str).unwrap_or(Decimal::ZERO);
                *direct_balances.entry(acct_id.clone()).or_insert(Decimal::ZERO) += amt;
                *split_counts.entry(acct_id).or_insert(0) += 1;
            }
        }

        // Roll up live holdings market value into investment accounts dynamically from ticker DB (without double-counting splits)
        let mut holdings_mv: HashMap<String, Decimal> = HashMap::new();
        {
            let mut hstmt = self.conn.prepare(
                "SELECT h.account_id, h.shares, h.current_price, COALESCE(t.last_price, '')
                 FROM holdings h
                 LEFT JOIN tickers t ON UPPER(t.symbol) = UPPER(h.ticker)",
            )?;
            let hrows = hstmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for hrow in hrows {
                let (acct_id, sh_s, h_px_s, t_px_s) = hrow?;
                let sh = Decimal::from_str(&sh_s).unwrap_or(Decimal::ZERO);
                let t_px = Decimal::from_str(&t_px_s).unwrap_or(Decimal::ZERO);
                let px = if t_px > Decimal::ZERO {
                    t_px
                } else {
                    Decimal::from_str(&h_px_s).unwrap_or(Decimal::ZERO)
                };
                *holdings_mv.entry(acct_id).or_insert(Decimal::ZERO) += (sh * px).round_dp(2);
            }
        }
        for (acct_id, mv) in holdings_mv {
            if mv > Decimal::ZERO {
                direct_balances.insert(acct_id, mv);
            }
        }

        // Map linked liabilities per asset for equity calculation
        let mut linked_debt: HashMap<String, Decimal> = HashMap::new();
        for a in &accounts {
            if let Some(ref asset_id) = a.linked_asset_id {
                let d = direct_balances.get(&a.id).copied().unwrap_or(Decimal::ZERO).abs();
                *linked_debt.entry(asset_id.clone()).or_insert(Decimal::ZERO) += d;
            }
        }

        let mut children_map: HashMap<Option<String>, Vec<Account>> = HashMap::new();
        for a in accounts {
            if !include_hidden && (a.hidden || a.closed) {
                continue;
            }
            if let Some(of) = owner_filter {
                if !of.is_empty() && of != "All" && a.owner != of && a.owner != "Joint" {
                    continue;
                }
            }
            children_map.entry(a.parent_id.clone()).or_default().push(a);
        }

        fn calc_rollup(
            id: &str,
            children_map: &HashMap<Option<String>, Vec<Account>>,
            direct_balances: &HashMap<String, Decimal>,
        ) -> Decimal {
            let mut total = *direct_balances.get(id).unwrap_or(&Decimal::ZERO);
            if let Some(kids) = children_map.get(&Some(id.to_string())) {
                for k in kids {
                    total += calc_rollup(&k.id, children_map, direct_balances);
                }
            }
            total
        }

        fn dfs(
            fx_rates: &HashMap<String, Decimal>,
            parent_key: Option<String>,
            prefix: &str,
            depth: usize,
            children_map: &HashMap<Option<String>, Vec<Account>>,
            direct_balances: &HashMap<String, Decimal>,
            split_counts: &HashMap<String, i64>,
            linked_debt: &HashMap<String, Decimal>,
            out: &mut Vec<AccountTreeNode>,
        ) {
            if let Some(list) = children_map.get(&parent_key) {
                for acct in list {
                    let full_path = if prefix.is_empty() {
                        acct.name.clone()
                    } else {
                        format!("{prefix} › {}", acct.name)
                    };
                    let has_children = children_map
                        .get(&Some(acct.id.clone()))
                        .map(|v| !v.is_empty())
                        .unwrap_or(false);
                    let sign = if Database::is_credit_normal(&acct.account_type) {
                        Decimal::NEGATIVE_ONE
                    } else {
                        Decimal::ONE
                    };
                    let direct_balance = *direct_balances.get(&acct.id).unwrap_or(&Decimal::ZERO) * sign;
                    let rolled_up_balance = calc_rollup(&acct.id, children_map, direct_balances) * sign;
                    let code = acct.currency.trim().to_ascii_uppercase();
                    let fx = if code.is_empty() || code == "USD" {
                        Decimal::ONE
                    } else {
                        fx_rates.get(&code).copied().unwrap_or(Decimal::ONE)
                    };
                    // v2.6.0 (gap #2): native Decimal multiply + round; no f64/string roundtrip.
                    let usd_rolled = (rolled_up_balance * fx).round_dp(2);
                    let net_equity = linked_debt.get(&acct.id).map(|debt| (usd_rolled - *debt).round_dp(2));
                    let split_count = *split_counts.get(&acct.id).unwrap_or(&0);
                    out.push(AccountTreeNode {
                        account: acct.clone(),
                        full_path: full_path.clone(),
                        depth,
                        direct_balance,
                        rolled_up_balance,
                        usd_rolled_up_balance: usd_rolled,
                        net_equity,
                        has_children,
                        split_count,
                    });
                    dfs(
                        fx_rates,
                        Some(acct.id.clone()),
                        &full_path,
                        depth + 1,
                        children_map,
                        direct_balances,
                        split_counts,
                        linked_debt,
                        out,
                    );
                }
            }
        }

        let fx_rates = self.load_fx_rates_map();
        let mut out = Vec::new();
        dfs(&fx_rates, None, "", 0, &children_map, &direct_balances, &split_counts, &linked_debt, &mut out);
        Ok(out)
    }

    pub fn get_descendant_ids(&self, root_id: &str) -> Result<HashSet<String>> {
        let accounts = self.list_accounts()?;
        let mut kids_map: HashMap<String, Vec<String>> = HashMap::new();
        for a in accounts {
            if let Some(pid) = a.parent_id {
                kids_map.entry(pid).or_default().push(a.id);
            }
        }
        let mut result = HashSet::new();
        let mut stack = vec![root_id.to_string()];
        while let Some(curr) = stack.pop() {
            if result.insert(curr.clone()) {
                if let Some(kids) = kids_map.get(&curr) {
                    stack.extend(kids.iter().cloned());
                }
            }
        }
        Ok(result)
    }

    pub fn list_transactions(
        &self,
        account_filter: Option<&str>,
        include_subaccounts: bool,
        search: Option<&str>,
    ) -> Result<Vec<Transaction>> {
        self.list_transactions_with_limit(account_filter, include_subaccounts, search, Some(300))
    }

    pub fn list_all_transactions(
        &self,
        account_filter: Option<&str>,
        include_subaccounts: bool,
        search: Option<&str>,
    ) -> Result<Vec<Transaction>> {
        self.list_transactions_with_limit(account_filter, include_subaccounts, search, None)
    }

    fn list_transactions_with_limit(
        &self,
        account_filter: Option<&str>,
        include_subaccounts: bool,
        search: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<Transaction>> {
        let filter_set: Option<HashSet<String>> = match account_filter {
            Some(aid) if !aid.is_empty() => {
                if include_subaccounts {
                    Some(self.get_descendant_ids(aid)?)
                } else {
                    let mut s = HashSet::new();
                    s.insert(aid.to_string());
                    Some(s)
                }
            }
            _ => None,
        };

        let mut acct_names: HashMap<String, String> = HashMap::new();
        for a in self.list_accounts()? {
            acct_names.insert(a.id, a.name);
        }

        let tx_rows: Vec<(String, String, String, Option<String>)> = match limit {
            Some(lim) => {
                let mut stmt = self.conn.prepare(
                    "SELECT id, date, description, fitid FROM transactions ORDER BY date DESC, id DESC LIMIT ?1",
                )?;
                let rows = stmt
                    .query_map(params![lim as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                rows
            }
            None => {
                let mut stmt = self.conn.prepare(
                    "SELECT id, date, description, fitid FROM transactions ORDER BY date DESC, id DESC",
                )?;
                let rows = stmt
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                rows
            }
        };

        let mut splits_by_tx: HashMap<String, Vec<Split>> = HashMap::with_capacity(tx_rows.len());
        if !tx_rows.is_empty() {
            if limit.is_none() {
                let mut split_stmt = self.conn.prepare(
                    "SELECT id, transaction_id, account_id, amount, memo, reconcile_state FROM splits",
                )?;
                let all_splits = split_stmt.query_map([], |r| {
                    let acct_id: String = r.get(2)?;
                    let amt_s: String = r.get(3)?;
                    Ok(Split {
                        id: r.get(0)?,
                        transaction_id: r.get(1)?,
                        account_name: acct_names.get(&acct_id).cloned().unwrap_or_else(|| acct_id.clone()),
                        account_id: acct_id,
                        amount: Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO),
                        memo: r.get(4)?,
                        reconcile_state: r.get(5)?,
                    })
                })?;
                for split in all_splits {
                    let s = split?;
                    splits_by_tx.entry(s.transaction_id.clone()).or_default().push(s);
                }
            } else {
                for chunk in tx_rows.chunks(500) {
                    let placeholders = chunk
                        .iter()
                        .enumerate()
                        .map(|(i, _)| format!("?{}", i + 1))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let batch_sql = format!(
                        "SELECT id, transaction_id, account_id, amount, memo, reconcile_state FROM splits WHERE transaction_id IN ({placeholders})"
                    );
                    let batch_params: Vec<crate::db_conn::DbParam> = chunk
                        .iter()
                        .map(|(id, _, _, _)| crate::db_conn::DbParam::Text(id.clone()))
                        .collect();
                    let batch_splits = self.conn.query_map(&batch_sql, batch_params.as_slice(), |r| {
                        let acct_id: String = r.get(2)?;
                        let amt_s: String = r.get(3)?;
                        Ok(Split {
                            id: r.get(0)?,
                            transaction_id: r.get(1)?,
                            account_name: acct_names.get(&acct_id).cloned().unwrap_or_else(|| acct_id.clone()),
                            account_id: acct_id,
                            amount: Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO),
                            memo: r.get(4)?,
                            reconcile_state: r.get(5)?,
                        })
                    })?;
                    for s in batch_splits {
                        splits_by_tx.entry(s.transaction_id.clone()).or_default().push(s);
                    }
                }
            }
        }

        let q = search.map(|s| s.to_lowercase());
        let mut out = Vec::new();
        for (id, date, description, fitid) in tx_rows {
            let splits: Vec<Split> = splits_by_tx.remove(&id).unwrap_or_default();

            if let Some(ref fset) = filter_set {
                if !splits.iter().any(|s| fset.contains(&s.account_id)) {
                    continue;
                }
            }
            if let Some(ref q_str) = q {
                if !q_str.is_empty() {
                    let matches = description.to_lowercase().contains(q_str)
                        || splits.iter().any(|s| {
                            s.account_name.to_lowercase().contains(q_str)
                                || s.memo.to_lowercase().contains(q_str)
                        });
                    if !matches {
                        continue;
                    }
                }
            }
            out.push(Transaction { id, date, description, fitid, splits });
        }
        Ok(out)
    }

    pub fn list_holdings(&self) -> Result<Vec<Holding>> {
        self.list_holdings_raw()
    }

    fn list_holdings_raw(&self) -> Result<Vec<Holding>> {
        let mut stmt = self.conn.prepare(
            "SELECT h.id, h.account_id, a.name, a.tax_bucket, h.ticker, h.asset_class, h.sector, h.shares, h.cost_basis, h.current_price, h.expense_ratio_pct, h.dividend_yield_pct, COALESCE(t.last_price, '')
             FROM holdings h
             JOIN accounts a ON a.id = h.account_id
             LEFT JOIN tickers t ON UPPER(t.symbol) = UPPER(h.ticker)
             ORDER BY h.ticker ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let shares = Decimal::from_str(&r.get::<_, String>(7)?).unwrap_or(Decimal::ZERO);
            let cost_basis = Decimal::from_str(&r.get::<_, String>(8)?).unwrap_or(Decimal::ZERO);
            let h_price = Decimal::from_str(&r.get::<_, String>(9)?).unwrap_or(Decimal::ZERO);
            let t_price = Decimal::from_str(&r.get::<_, String>(12)?).unwrap_or(Decimal::ZERO);
            let current_price = if t_price > Decimal::ZERO { t_price } else { h_price };
            let er: f64 = r.get(10)?;
            let dy: f64 = r.get(11)?;
            let mv = (shares * current_price).round_dp(2);
            let mv_f = mv.to_f64().unwrap_or(0.0);
            let est_div = Decimal::from_str(&format!("{:.2}", mv_f * (dy / 100.0))).unwrap_or(Decimal::ZERO);
            let est_fee = Decimal::from_str(&format!("{:.2}", mv_f * (er / 100.0))).unwrap_or(Decimal::ZERO);
            Ok(Holding {
                id: r.get(0)?,
                account_id: r.get(1)?,
                account_name: r.get(2)?,
                tax_bucket: TaxBucket::from_str(&r.get::<_, String>(3)?),
                ticker: r.get(4)?,
                asset_class: r.get(5)?,
                sector: r.get(6)?,
                shares,
                cost_basis,
                current_price,
                expense_ratio_pct: er,
                dividend_yield_pct: dy,
                market_value: mv,
                unrealized_gain: (mv - cost_basis).round_dp(2),
                est_annual_dividend: est_div,
                est_annual_fee: est_fee,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Ensure a security symbol exists in `tickers` (Ticker DB), inserting or filling
    /// missing price without overwriting manual overrides.
    pub fn ensure_ticker_in_db(
        &self,
        symbol: &str,
        name_opt: Option<&str>,
        price_opt: Option<Decimal>,
        asset_class_opt: Option<&str>,
        sector_opt: Option<&str>,
    ) -> Result<()> {
        let sym = symbol.trim().to_uppercase();
        if sym.is_empty() || sym == "CASH" || sym == "USD" {
            return Ok(());
        }
        let existing: Option<(String, bool)> = self
            .conn
            .query_row(
                "SELECT last_price, manual_override FROM tickers WHERE UPPER(symbol) = UPPER(?1)",
                params![&sym],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1).unwrap_or(0) != 0)),
            )
            .ok();
        let px = price_opt.unwrap_or(Decimal::ZERO).max(Decimal::ZERO);
        if let Some((cur_px_s, manual)) = existing {
            let cur_px = Decimal::from_str(&cur_px_s).unwrap_or(Decimal::ZERO);
            if !manual && cur_px <= Decimal::ZERO && px > Decimal::ZERO {
                self.conn.execute(
                    "UPDATE tickers SET last_price = ?1, updated_at = ?2 WHERE UPPER(symbol) = UPPER(?3)",
                    params![px.to_string(), Utc::now().to_rfc3339(), &sym],
                )?;
            }
            return Ok(());
        }
        self.upsert_ticker(&TickerRecord {
            symbol: sym.clone(),
            name: name_opt
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&sym)
                .to_string(),
            exchange: String::new(),
            asset_class: asset_class_opt.unwrap_or("Equity").to_string(),
            sector: sector_opt.unwrap_or("Unknown").to_string(),
            currency: "USD".to_string(),
            last_price: px,
            prev_close: px,
            price_source: "auto_sync".to_string(),
            manual_override: false,
            updated_at: Utc::now().to_rfc3339(),
        })?;
        Ok(())
    }

    /// Resolve which account ID should hold `ticker` under `parent_or_target_account_id`:
    /// if a child sub-account already holds `ticker`, return that child ID so positions stay unified.
    pub fn resolve_holding_account(&self, target_account_id: &str, ticker: &str) -> Result<String> {
        let sym = ticker.trim().to_uppercase();
        let desc = self.get_descendant_ids(target_account_id)?;
        let holdings = self.list_holdings()?;
        if let Some(h) = holdings
            .iter()
            .find(|h| h.account_id == target_account_id && h.ticker.eq_ignore_ascii_case(&sym))
        {
            return Ok(h.account_id.clone());
        }
        if let Some(h) = holdings
            .iter()
            .find(|h| desc.contains(&h.account_id) && h.ticker.eq_ignore_ascii_case(&sym))
        {
            return Ok(h.account_id.clone());
        }
        Ok(target_account_id.to_string())
    }

    pub fn upsert_holding(
        &self,
        account_id: &str,
        ticker: &str,
        asset_class: &str,
        sector: &str,
        shares: Decimal,
        cost_basis: Decimal,
        current_price: Decimal,
        expense_ratio_pct: f64,
        dividend_yield_pct: f64,
    ) -> Result<()> {
        let existing: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM holdings WHERE account_id = ?1 AND UPPER(ticker) = UPPER(?2)",
                params![account_id, ticker],
                |r| r.get(0),
            )
            .ok();
        let id = existing.unwrap_or_else(|| Uuid::new_v4().to_string());
        // Keep Ticker DB in sync whenever a holding is created or updated
        let _ = self.ensure_ticker_in_db(
            ticker,
            None,
            if current_price > Decimal::ZERO { Some(current_price) } else { None },
            Some(asset_class),
            Some(sector),
        );
        // If current_price is 0, inherit from Ticker DB if available
        let effective_price = if current_price <= Decimal::ZERO {
            self.conn
                .query_row(
                    "SELECT last_price FROM tickers WHERE UPPER(symbol) = UPPER(?1)",
                    params![ticker],
                    |r| r.get::<_, String>(0),
                )
                .ok()
                .and_then(|s| Decimal::from_str(&s).ok())
                .filter(|p| *p > Decimal::ZERO)
                .unwrap_or(current_price)
        } else {
            current_price
        };
        self.conn.execute(
            "INSERT INTO holdings (id, account_id, ticker, asset_class, sector, shares, cost_basis, current_price, expense_ratio_pct, dividend_yield_pct)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
               asset_class = excluded.asset_class,
               sector = excluded.sector,
               shares = excluded.shares,
               cost_basis = excluded.cost_basis,
               current_price = excluded.current_price,
               expense_ratio_pct = excluded.expense_ratio_pct,
               dividend_yield_pct = excluded.dividend_yield_pct",
            params![
                id,
                account_id,
                ticker.to_uppercase(),
                asset_class,
                sector,
                shares.to_string(),
                cost_basis.to_string(),
                effective_price.to_string(),
                expense_ratio_pct,
                dividend_yield_pct
            ],
        )?;
        Ok(())
    }

    pub fn update_symbol_price(&self, ticker: &str, price: Decimal) -> Result<usize> {
        self.update_symbol_price_with_source(ticker, price, "quote", false)
    }

    pub fn update_symbol_price_with_source(
        &self,
        ticker: &str,
        price: Decimal,
        source: &str,
        respect_manual_override: bool,
    ) -> Result<usize> {
        let sym = ticker.trim().to_uppercase();
        if sym.is_empty() || price <= Decimal::ZERO {
            return Ok(0);
        }
        if sym == "CASH" && source != "manual" {
            return Ok(0);
        }
        let existing: Option<(String, i32)> = self
            .conn
            .query_row(
                "SELECT last_price, manual_override FROM tickers WHERE UPPER(symbol) = UPPER(?1)",
                params![&sym],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        if let Some((_, manual)) = &existing {
            if respect_manual_override && *manual != 0 {
                return Ok(0);
            }
        }
        let now = Utc::now();
        let now_iso = now.to_rfc3339();
        let today = now.format("%Y-%m-%d").to_string();
        let prev_close = existing
            .map(|(p, _)| p)
            .filter(|p| !p.is_empty() && p != "0")
            .unwrap_or_else(|| price.to_string());
        let is_manual = if source == "manual" { 1 } else { 0 };
        self.conn.execute(
            "INSERT INTO tickers (symbol, name, exchange, asset_class, sector, currency, last_price, prev_close, price_source, manual_override, updated_at)
             VALUES (?1, ?1, '', 'US Equity', 'Broad Market', 'USD', ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(symbol) DO UPDATE SET
               prev_close = CASE WHEN tickers.last_price != '0' AND tickers.last_price != '' THEN tickers.last_price ELSE excluded.prev_close END,
               last_price = excluded.last_price,
               price_source = excluded.price_source,
               manual_override = CASE WHEN excluded.price_source = 'manual' THEN 1 ELSE tickers.manual_override END,
               updated_at = excluded.updated_at",
            params![&sym, price.to_string(), prev_close, source, is_manual, &now_iso],
        )?;
        let _ = self.conn.execute(
            "INSERT INTO ticker_price_history (symbol, as_of_date, price, source)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(symbol, as_of_date) DO UPDATE SET price = excluded.price, source = excluded.source",
            params![&sym, &today, price.to_string(), source],
        );
        let updated = self.conn.execute(
            "UPDATE holdings SET current_price = ?1 WHERE UPPER(ticker) = UPPER(?2)",
            params![price.to_string(), &sym],
        )?;
        let _ = self.conn.execute(
            "UPDATE market_snapshots SET price = ?1, updated_at = ?2 WHERE UPPER(ticker) = UPPER(?3)",
            params![price.to_string(), &now_iso, &sym],
        );
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);");
        Ok(updated.max(1))
    }

    pub fn sync_tickers_from_holdings(&self) -> Result<usize> {
        let now_iso = Utc::now().to_rfc3339();
        let mut inserted = 0usize;
        let mut hstmt = self.conn.prepare(
            "SELECT DISTINCT UPPER(ticker), asset_class, sector, current_price FROM holdings WHERE TRIM(ticker) != ''",
        )?;
        let hrows: Vec<(String, String, String, String)> = hstmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for (sym, asset_class, sector, px) in hrows {
            let n = self.conn.execute(
                "INSERT OR IGNORE INTO tickers (symbol, name, exchange, asset_class, sector, currency, last_price, prev_close, price_source, manual_override, updated_at)
                 VALUES (?1, ?1, '', ?2, ?3, 'USD', ?4, ?4, 'holding', 0, ?5)",
                params![sym, asset_class, sector, px, &now_iso],
            )?;
            inserted += n;
        }
        let mut mstmt = self.conn.prepare(
            "SELECT DISTINCT UPPER(ticker), name, sector, price FROM market_snapshots WHERE TRIM(ticker) != ''",
        )?;
        let mrows: Vec<(String, String, String, String)> = mstmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for (sym, name, sector, px) in mrows {
            let n = self.conn.execute(
                "INSERT OR IGNORE INTO tickers (symbol, name, exchange, asset_class, sector, currency, last_price, prev_close, price_source, manual_override, updated_at)
                 VALUES (?1, ?2, '', 'US Equity', ?3, 'USD', ?4, ?4, 'snapshot', 0, ?5)",
                params![sym, name, sector, px, &now_iso],
            )?;
            inserted += n;
        }
        Ok(inserted)
    }

    pub fn list_tickers(&self) -> Result<Vec<TickerRecord>> {
        let _ = self.sync_investment_portfolios();
        let _ = self.sync_tickers_from_holdings();
        let mut stmt = self.conn.prepare(
            "SELECT symbol, name, exchange, asset_class, sector, currency, last_price, prev_close, price_source, manual_override, updated_at
             FROM tickers ORDER BY symbol ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(TickerRecord {
                    symbol: r.get(0)?,
                    name: r.get(1)?,
                    exchange: r.get(2)?,
                    asset_class: r.get(3)?,
                    sector: r.get(4)?,
                    currency: r.get(5)?,
                    last_price: Decimal::from_str(&r.get::<_, String>(6)?).unwrap_or(Decimal::ZERO),
                    prev_close: Decimal::from_str(&r.get::<_, String>(7)?).unwrap_or(Decimal::ZERO),
                    price_source: r.get(8)?,
                    manual_override: r.get::<_, i32>(9).unwrap_or(0) != 0,
                    updated_at: r.get(10)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_ticker(&self, rec: &TickerRecord) -> Result<TickerRecord> {
        let sym = rec.symbol.trim().to_uppercase();
        if sym.is_empty() {
            return Err(LedgerError::InvalidInput("Ticker symbol is required.".into()));
        }
        let now = Utc::now();
        let now_iso = now.to_rfc3339();
        let today = now.format("%Y-%m-%d").to_string();
        let name = if rec.name.trim().is_empty() { sym.clone() } else { rec.name.trim().to_string() };
        let exchange = rec.exchange.trim().to_uppercase();
        let asset_class = if rec.asset_class.trim().is_empty() { "US Equity".to_string() } else { rec.asset_class.trim().to_string() };
        let sector = if rec.sector.trim().is_empty() { "Broad Market".to_string() } else { rec.sector.trim().to_string() };
        let currency = if rec.currency.trim().is_empty() { "USD".to_string() } else { rec.currency.trim().to_uppercase() };
        let source = if rec.price_source.trim().is_empty() { "manual".to_string() } else { rec.price_source.trim().to_string() };
        let prev = if rec.prev_close > Decimal::ZERO { rec.prev_close } else { rec.last_price };

        self.conn.execute(
            "INSERT INTO tickers (symbol, name, exchange, asset_class, sector, currency, last_price, prev_close, price_source, manual_override, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(symbol) DO UPDATE SET
               name = excluded.name,
               exchange = excluded.exchange,
               asset_class = excluded.asset_class,
               sector = excluded.sector,
               currency = excluded.currency,
               prev_close = CASE WHEN excluded.last_price != tickers.last_price AND tickers.last_price != '0' THEN tickers.last_price ELSE excluded.prev_close END,
               last_price = excluded.last_price,
               price_source = excluded.price_source,
               manual_override = excluded.manual_override,
               updated_at = excluded.updated_at",
            params![
                &sym,
                &name,
                &exchange,
                &asset_class,
                &sector,
                &currency,
                rec.last_price.to_string(),
                prev.to_string(),
                &source,
                if rec.manual_override { 1 } else { 0 },
                &now_iso,
            ],
        )?;
        if rec.last_price > Decimal::ZERO {
            let _ = self.conn.execute(
                "INSERT INTO ticker_price_history (symbol, as_of_date, price, source)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(symbol, as_of_date) DO UPDATE SET price = excluded.price, source = excluded.source",
                params![&sym, &today, rec.last_price.to_string(), &source],
            );
            let _ = self.conn.execute(
                "UPDATE holdings SET current_price = ?1 WHERE UPPER(ticker) = UPPER(?2)",
                params![rec.last_price.to_string(), &sym],
            );
            let _ = self.conn.execute(
                "UPDATE market_snapshots SET price = ?1, updated_at = ?2 WHERE UPPER(ticker) = UPPER(?3)",
                params![rec.last_price.to_string(), &now_iso, &sym],
            );
        }
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);");
        Ok(TickerRecord {
            symbol: sym,
            name,
            exchange,
            asset_class,
            sector,
            currency,
            last_price: rec.last_price,
            prev_close: prev,
            price_source: source,
            manual_override: rec.manual_override,
            updated_at: now_iso,
        })
    }

    pub fn set_ticker_manual_price(&self, symbol: &str, price: Decimal, manual_override: bool) -> Result<TickerRecord> {
        let sym = symbol.trim().to_uppercase();
        if sym.is_empty() || price <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput("Valid ticker symbol and positive price are required.".into()));
        }
        let existing = self.list_tickers()?.into_iter().find(|t| t.symbol.eq_ignore_ascii_case(&sym));
        let mut rec = existing.unwrap_or(TickerRecord {
            symbol: sym.clone(),
            name: sym,
            exchange: String::new(),
            asset_class: "US Equity".into(),
            sector: "Broad Market".into(),
            currency: "USD".into(),
            last_price: price,
            prev_close: price,
            price_source: "manual".into(),
            manual_override,
            updated_at: String::new(),
        });
        rec.prev_close = if rec.last_price > Decimal::ZERO { rec.last_price } else { price };
        rec.last_price = price;
        rec.price_source = "manual".into();
        rec.manual_override = manual_override;
        self.upsert_ticker(&rec)
    }

    pub fn delete_ticker(&self, symbol: &str) -> Result<()> {
        let sym = symbol.trim().to_uppercase();
        self.conn.execute("DELETE FROM ticker_price_history WHERE UPPER(symbol) = UPPER(?1)", params![&sym])?;
        self.conn.execute("DELETE FROM tickers WHERE UPPER(symbol) = UPPER(?1)", params![&sym])?;
        Ok(())
    }

    pub fn list_ticker_price_history(&self, symbol: &str, limit: usize) -> Result<Vec<TickerPricePoint>> {
        let lim = limit.clamp(1, 365) as i64;
        let mut stmt = self.conn.prepare(
            "SELECT symbol, as_of_date, price, source FROM ticker_price_history
             WHERE UPPER(symbol) = UPPER(?1)
             ORDER BY as_of_date DESC LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![symbol.trim(), lim], |r| {
                Ok(TickerPricePoint {
                    symbol: r.get(0)?,
                    as_of_date: r.get(1)?,
                    price: Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                    source: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_quote_settings(&self) -> Result<QuoteSettings> {
        let row = self.conn.query_row(
            "SELECT providers_json, finnhub_api_key, alpha_vantage_api_key, twelve_data_api_key, enable_scraping, timeout_secs, updated_at
             FROM quote_settings WHERE id = 1",
            [],
            |r| {
                let pjson: String = r.get(0)?;
                let providers: Vec<String> = serde_json::from_str(&pjson).unwrap_or_else(|_| QuoteSettings::default().providers);
                let fk: String = r.get(1)?;
                let ak: String = r.get(2)?;
                let tk: String = r.get(3)?;
                Ok(QuoteSettings {
                    providers,
                    finnhub_api_key: Self::unseal_secret_value(&fk),
                    alpha_vantage_api_key: Self::unseal_secret_value(&ak),
                    twelve_data_api_key: Self::unseal_secret_value(&tk),
                    enable_scraping: r.get::<_, i32>(4).unwrap_or(1) != 0,
                    timeout_secs: r.get::<_, i64>(5).unwrap_or(12).clamp(3, 60) as u64,
                    updated_at: r.get(6)?,
                })
            },
        );
        match row {
            Ok(cfg) => Ok(cfg),
            Err(LedgerError::Database(rusqlite::Error::QueryReturnedNoRows)) => Ok(QuoteSettings::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save_quote_settings(&self, cfg: &QuoteSettings) -> Result<QuoteSettings> {
        let existing = self.get_quote_settings().unwrap_or_default();
        let resolve_key = |incoming: &str, prev: &str| -> String {
            let tr = incoming.trim();
            let plain = if tr.starts_with("••••") { prev } else { tr };
            Self::seal_secret_value(plain)
        };
        let providers = if cfg.providers.is_empty() {
            QuoteSettings::default().providers
        } else {
            cfg.providers.iter().map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect()
        };
        let pjson = serde_json::to_string(&providers).unwrap_or_else(|_| r#"["yahoo","stooq","google_finance"]"#.into());
        let timeout = cfg.timeout_secs.clamp(3, 60);
        let now_iso = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO quote_settings (id, providers_json, finnhub_api_key, alpha_vantage_api_key, twelve_data_api_key, enable_scraping, timeout_secs, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               providers_json = excluded.providers_json,
               finnhub_api_key = excluded.finnhub_api_key,
               alpha_vantage_api_key = excluded.alpha_vantage_api_key,
               twelve_data_api_key = excluded.twelve_data_api_key,
               enable_scraping = excluded.enable_scraping,
               timeout_secs = excluded.timeout_secs,
               updated_at = excluded.updated_at",
            params![
                pjson,
                resolve_key(&cfg.finnhub_api_key, &existing.finnhub_api_key),
                resolve_key(&cfg.alpha_vantage_api_key, &existing.alpha_vantage_api_key),
                resolve_key(&cfg.twelve_data_api_key, &existing.twelve_data_api_key),
                if cfg.enable_scraping { 1 } else { 0 },
                timeout as i64,
                &now_iso,
            ],
        )?;
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);");
        self.get_quote_settings()
    }

    pub fn upsert_market_snapshot(&self, snap: &MarketSnapshot) -> Result<()> {
        self.conn.execute(
            "INSERT INTO market_snapshots
             (ticker, name, sector, price, pe_ratio, forward_pe, fcf_yield_pct, dividend_yield_pct, payout_ratio_pct, rsi_14, momentum_6m_pct, sma_200_ratio, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(ticker) DO UPDATE SET
               name = excluded.name, sector = excluded.sector, price = excluded.price,
               pe_ratio = excluded.pe_ratio, forward_pe = excluded.forward_pe, fcf_yield_pct = excluded.fcf_yield_pct,
               dividend_yield_pct = excluded.dividend_yield_pct, payout_ratio_pct = excluded.payout_ratio_pct,
               rsi_14 = excluded.rsi_14, momentum_6m_pct = excluded.momentum_6m_pct, sma_200_ratio = excluded.sma_200_ratio,
               updated_at = excluded.updated_at",
            params![
                snap.ticker.to_uppercase(), snap.name, snap.sector, snap.price.to_string(),
                snap.pe_ratio, snap.forward_pe, snap.fcf_yield_pct, snap.dividend_yield_pct,
                snap.payout_ratio_pct, snap.rsi_14, snap.momentum_6m_pct, snap.sma_200_ratio, snap.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn list_market_snapshots(&self) -> Result<Vec<MarketSnapshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT ticker, name, sector, price, pe_ratio, forward_pe, fcf_yield_pct, dividend_yield_pct, payout_ratio_pct, rsi_14, momentum_6m_pct, sma_200_ratio, updated_at
             FROM market_snapshots ORDER BY ticker ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(MarketSnapshot {
                ticker: r.get(0)?, name: r.get(1)?, sector: r.get(2)?,
                price: Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                pe_ratio: r.get(4)?, forward_pe: r.get(5)?, fcf_yield_pct: r.get(6)?,
                dividend_yield_pct: r.get(7)?, payout_ratio_pct: r.get(8)?, rsi_14: r.get(9)?,
                momentum_6m_pct: r.get(10)?, sma_200_ratio: r.get(11)?, updated_at: r.get(12)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn save_screener_results(&self, results: &[ScreenerResult]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM screener_results", [])?;
        for r in results {
            tx.execute(
                "INSERT INTO screener_results
                 (id, run_date, ticker, name, sector, price, total_score, value_score, quality_score, momentum_score, income_score, signal, rationale, ai_thesis_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    r.id, r.run_date, r.ticker, r.name, r.sector, r.price.to_string(),
                    r.total_score, r.value_score, r.quality_score, r.momentum_score, r.income_score,
                    r.signal, r.rationale, r.ai_thesis_json
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn update_holding(
        &self,
        id: &str,
        account_id: &str,
        ticker: &str,
        asset_class: &str,
        sector: &str,
        shares: Decimal,
        cost_basis: Decimal,
        current_price: Decimal,
        expense_ratio_pct: f64,
        dividend_yield_pct: f64,
    ) -> Result<()> {
        let sym = ticker.trim().to_uppercase();
        if sym.is_empty() {
            return Err(LedgerError::InvalidInput("Ticker symbol cannot be empty".into()));
        }
        let rows = self.conn.execute(
            "UPDATE holdings
             SET account_id = ?1, ticker = ?2, asset_class = ?3, sector = ?4,
                 shares = ?5, cost_basis = ?6, current_price = ?7,
                 expense_ratio_pct = ?8, dividend_yield_pct = ?9
             WHERE id = ?10",
            params![
                account_id,
                sym,
                asset_class,
                sector,
                shares.to_string(),
                cost_basis.to_string(),
                current_price.to_string(),
                expense_ratio_pct,
                dividend_yield_pct,
                id
            ],
        )?;
        if rows == 0 {
            return Err(LedgerError::InvalidInput(format!("Holding {id} not found")));
        }
        // Ensure ticker exists in tickers DB without wiping existing manual_override locks
        let _ = self.ensure_ticker_in_db(
            &sym,
            None,
            if current_price > Decimal::ZERO { Some(current_price) } else { None },
            Some(asset_class),
            Some(sector),
        );
        if current_price > Decimal::ZERO {
            let _ = self.update_symbol_price_with_source(&sym, current_price, "holding", true);
        }
        Ok(())
    }

    pub fn delete_holding(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM holdings WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_market_snapshot(&self, ticker: &str) -> Result<()> {
        let sym = ticker.trim().to_uppercase();
        self.conn.execute("DELETE FROM market_snapshots WHERE UPPER(ticker) = UPPER(?1)", params![sym])?;
        self.conn.execute("DELETE FROM screener_results WHERE UPPER(ticker) = UPPER(?1)", params![sym])?;
        Ok(())
    }

    pub fn sync_screener_from_tickers(&self) -> Result<usize> {
        let tickers = self.list_tickers()?;
        let existing: HashSet<String> = self
            .list_market_snapshots()?
            .into_iter()
            .map(|s| s.ticker.to_uppercase())
            .collect();
        let mut added = 0usize;
        for t in tickers {
            let sym = t.symbol.trim().to_uppercase();
            if sym.is_empty() || sym == "CASH" || existing.contains(&sym) {
                continue;
            }
            let snap = MarketSnapshot {
                ticker: sym.clone(),
                name: if t.name.trim().is_empty() { sym.clone() } else { t.name.clone() },
                sector: if t.sector.trim().is_empty() { "General".into() } else { t.sector.clone() },
                price: if t.last_price > Decimal::ZERO { t.last_price } else { Decimal::from(100) },
                pe_ratio: 20.0,
                forward_pe: 18.0,
                fcf_yield_pct: 4.0,
                dividend_yield_pct: 1.5,
                payout_ratio_pct: 40.0,
                rsi_14: 50.0,
                momentum_6m_pct: 6.0,
                sma_200_ratio: 1.04,
                updated_at: Utc::now().to_rfc3339(),
            };
            self.upsert_market_snapshot(&snap)?;
            added += 1;
        }
        Ok(added)
    }

    pub fn scan_account_issues(&self) -> Result<Vec<AccountIssue>> {
        let tree = self.get_account_tree(true, None)?;
        let mut all_ids: HashSet<String> = HashSet::new();
        for n in &tree {
            all_ids.insert(n.account.id.clone());
        }

        let mut holding_counts: HashMap<String, i64> = HashMap::new();
        {
            let mut stmt = self.conn.prepare("SELECT account_id, COUNT(*) FROM holdings GROUP BY account_id")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
            for r in rows {
                let (aid, cnt) = r?;
                holding_counts.insert(aid, cnt);
            }
        }

        // Normalize account names for duplicate detection (strip trailing " (2)", " - copy", extra whitespace)
        let norm_name = |name: &str| -> String {
            let mut s = name.trim().to_lowercase();
            for suffix in [" (2)", " (3)", " (1)", " - copy", " copy", " dup"] {
                if let Some(stripped) = s.strip_suffix(suffix) {
                    s = stripped.trim().to_string();
                }
            }
            s.split_whitespace().collect::<Vec<_>>().join(" ")
        };

        let mut by_key: HashMap<(String, String), Vec<&AccountTreeNode>> = HashMap::new();
        for n in &tree {
            let key = (n.account.account_type.as_str().to_string(), norm_name(&n.account.name));
            by_key.entry(key).or_default().push(n);
        }

        let mut issues = Vec::new();
        let mut flagged_dup_ids: HashSet<String> = HashSet::new();

        // 1. Duplicate accounts
        for ((_atype, _nname), mut group) in by_key {
            if group.len() < 2 {
                continue;
            }
            // Keep the account with the most splits (tie-break: has_children, then shortest full_path)
            group.sort_by(|a, b| {
                b.split_count
                    .cmp(&a.split_count)
                    .then_with(|| b.has_children.cmp(&a.has_children))
                    .then_with(|| a.full_path.len().cmp(&b.full_path.len()))
            });
            let canonical = group[0];
            for dup in &group[1..] {
                flagged_dup_ids.insert(dup.account.id.clone());
                issues.push(AccountIssue {
                    issue_type: "duplicate".into(),
                    severity: "high".into(),
                    account_id: dup.account.id.clone(),
                    account_name: dup.account.name.clone(),
                    full_path: dup.full_path.clone(),
                    split_count: dup.split_count,
                    suggested_target_id: Some(canonical.account.id.clone()),
                    suggested_target_name: Some(canonical.full_path.clone()),
                    reason: format!(
                        "Duplicate of '{}' ({} splits vs {} splits)",
                        canonical.full_path, dup.split_count, canonical.split_count
                    ),
                });
            }
        }

        // 2. Broken parents, GnuCash Orphan/Imbalance, and empty unused leaf accounts
        for n in &tree {
            let low = n.account.name.to_lowercase();
            if let Some(ref pid) = n.account.parent_id {
                if !pid.is_empty() && !all_ids.contains(pid) {
                    issues.push(AccountIssue {
                        issue_type: "broken_parent".into(),
                        severity: "high".into(),
                        account_id: n.account.id.clone(),
                        account_name: n.account.name.clone(),
                        full_path: n.full_path.clone(),
                        split_count: n.split_count,
                        suggested_target_id: None,
                        suggested_target_name: None,
                        reason: "References a missing parent account ID".into(),
                    });
                }
            }
            if low.starts_with("imbalance-") || low.starts_with("orphan-") || low == "root account" || low == "template root" {
                issues.push(AccountIssue {
                    issue_type: "imbalance_orphan".into(),
                    severity: "medium".into(),
                    account_id: n.account.id.clone(),
                    account_name: n.account.name.clone(),
                    full_path: n.full_path.clone(),
                    split_count: n.split_count,
                    suggested_target_id: None,
                    suggested_target_name: None,
                    reason: "GnuCash system/imbalance/orphan placeholder account".into(),
                });
            } else if !flagged_dup_ids.contains(&n.account.id)
                && !n.has_children
                && n.split_count == 0
                && holding_counts.get(&n.account.id).copied().unwrap_or(0) == 0
            {
                issues.push(AccountIssue {
                    issue_type: "empty".into(),
                    severity: "low".into(),
                    account_id: n.account.id.clone(),
                    account_name: n.account.name.clone(),
                    full_path: n.full_path.clone(),
                    split_count: 0,
                    suggested_target_id: None,
                    suggested_target_name: None,
                    reason: "Unused leaf account with 0 transactions and 0 holdings".into(),
                });
            }
        }

        Ok(issues)
    }

    pub fn merge_accounts(&self, source_id: &str, target_id: &str) -> Result<usize> {
        if source_id == target_id {
            return Err(LedgerError::InvalidInput("Source and target accounts must be different".into()));
        }
        // Verify both accounts exist
        let _src: String = self
            .conn
            .query_row("SELECT id FROM accounts WHERE id = ?1", params![source_id], |r| r.get(0))
            .map_err(|_| LedgerError::InvalidInput(format!("Source account {source_id} not found")))?;
        let _tgt: String = self
            .conn
            .query_row("SELECT id FROM accounts WHERE id = ?1", params![target_id], |r| r.get(0))
            .map_err(|_| LedgerError::InvalidInput(format!("Target account {target_id} not found")))?;

        let tx = self.conn.unchecked_transaction()?;
        let moved_splits = tx.execute(
            "UPDATE splits SET account_id = ?1 WHERE account_id = ?2",
            params![target_id, source_id],
        )?;
        tx.execute(
            "UPDATE accounts SET parent_id = ?1 WHERE parent_id = ?2 AND id != ?1",
            params![target_id, source_id],
        )?;
        tx.execute("UPDATE holdings SET account_id = ?1 WHERE account_id = ?2", params![target_id, source_id])?;
        tx.execute("UPDATE tax_lots SET account_id = ?1 WHERE account_id = ?2", params![target_id, source_id])?;
        tx.execute("UPDATE budgets SET account_id = ?1 WHERE account_id = ?2", params![target_id, source_id])?;
        tx.execute("UPDATE smart_rules SET target_account_id = ?1 WHERE target_account_id = ?2", params![target_id, source_id])?;
        tx.execute("UPDATE goals SET linked_account_id = ?1 WHERE linked_account_id = ?2", params![target_id, source_id])?;
        tx.execute("UPDATE simplefin_mappings SET local_account_id = ?1 WHERE local_account_id = ?2", params![target_id, source_id])?;
        tx.execute("DELETE FROM accounts WHERE id = ?1", params![source_id])?;
        tx.commit()?;
        Ok(moved_splits)
    }

    pub fn list_screener_results(&self) -> Result<Vec<ScreenerResult>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, run_date, ticker, name, sector, price, total_score, value_score, quality_score, momentum_score, income_score, signal, rationale, ai_thesis_json
             FROM screener_results ORDER BY total_score DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ScreenerResult {
                id: r.get(0)?, run_date: r.get(1)?, ticker: r.get(2)?, name: r.get(3)?, sector: r.get(4)?,
                price: Decimal::from_str(&r.get::<_, String>(5)?).unwrap_or(Decimal::ZERO),
                total_score: r.get(6)?, value_score: r.get(7)?, quality_score: r.get(8)?,
                momentum_score: r.get(9)?, income_score: r.get(10)?, signal: r.get(11)?,
                rationale: r.get(12)?, ai_thesis_json: r.get(13)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn attach_ai_thesis(&self, ticker: &str, thesis_json: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE screener_results SET ai_thesis_json = ?1 WHERE UPPER(ticker) = UPPER(?2)",
            params![thesis_json, ticker],
        )?;
        Ok(())
    }

    // Watchlist & Price Alerts
    pub fn upsert_watchlist(&self, ticker: &str, target_buy_price: Decimal, notes: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO watchlist (id, ticker, target_buy_price, notes) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(ticker) DO UPDATE SET target_buy_price = excluded.target_buy_price, notes = excluded.notes",
            params![Uuid::new_v4().to_string(), ticker.to_uppercase(), target_buy_price.to_string(), notes],
        )?;
        Ok(())
    }

    pub fn delete_watchlist_item(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM watchlist WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn list_watchlist(&self) -> Result<Vec<WatchlistItem>> {
        let snaps = self.list_market_snapshots()?;
        let mut stmt = self.conn.prepare("SELECT id, ticker, target_buy_price, notes FROM watchlist ORDER BY ticker ASC")?;
        let rows = stmt.query_map([], |r| {
            let ticker: String = r.get(1)?;
            let target = Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO);
            let cur = snaps.iter().find(|s| s.ticker.eq_ignore_ascii_case(&ticker)).map(|s| s.price).unwrap_or(Decimal::ZERO);
            let triggered = !cur.is_zero() && cur <= target;
            Ok(WatchlistItem {
                id: r.get(0)?, ticker, target_buy_price: target, notes: r.get(3)?,
                current_price: cur, alert_triggered: triggered,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    // Goals
    pub fn upsert_goal(&self, name: &str, category: &str, target: Decimal, current: Decimal, target_date: &str, priority: i32) -> Result<()> {
        let _ = self.upsert_goal_full(None, name, category, target, current, target_date, priority, None)?;
        Ok(())
    }

    pub fn upsert_goal_full(
        &self,
        id: Option<&str>,
        name: &str,
        category: &str,
        target: Decimal,
        current: Decimal,
        target_date: &str,
        priority: i32,
        linked_account_id: Option<&str>,
    ) -> Result<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LedgerError::InvalidInput("Goal name cannot be empty.".into()));
        }
        let goal_id = id.map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| Uuid::new_v4().to_string());
        let linked = linked_account_id.map(|s| s.trim()).filter(|s| !s.is_empty());
        self.conn.execute(
            "INSERT INTO goals (id, name, category, target_amount, current_amount, target_date, priority, linked_account_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               category = excluded.category,
               target_amount = excluded.target_amount,
               current_amount = excluded.current_amount,
               target_date = excluded.target_date,
               priority = excluded.priority,
               linked_account_id = excluded.linked_account_id",
            params![goal_id, name, category.trim(), target.round_dp(2).to_string(), current.round_dp(2).to_string(), target_date.trim(), priority.max(1), linked],
        )?;
        Ok(goal_id)
    }

    pub fn delete_goal(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM goals WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn list_goals(&self) -> Result<Vec<SavingsGoal>> {
        let today = Utc::now().date_naive();
        let tree = self.get_account_tree(true, None).unwrap_or_default();
        let acct_bal_map: HashMap<String, (String, Decimal)> = tree
            .into_iter()
            .map(|n| (n.account.id, (n.account.name, n.usd_rolled_up_balance.abs())))
            .collect();

        let mut stmt = self.conn.prepare(
            "SELECT id, name, category, target_amount, current_amount, target_date, priority, linked_account_id
             FROM goals ORDER BY priority ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let target = Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ONE);
            let stored_current = Decimal::from_str(&r.get::<_, String>(4)?).unwrap_or(Decimal::ZERO);
            let td_s: String = r.get(5)?;
            let linked_id: Option<String> = r.get(7)?;
            let (linked_name, current) = match linked_id.as_ref().and_then(|aid| acct_bal_map.get(aid)) {
                Some((aname, bal)) => (Some(aname.clone()), bal.round_dp(2)),
                None => (None, stored_current.round_dp(2)),
            };
            let pct = if target.is_zero() {
                0.0
            } else {
                ((current.to_f64().unwrap_or(0.0) / target.to_f64().unwrap_or(1.0)) * 1000.0).round() / 10.0
            };
            // v2.6.0 (gap #2): exact Decimal months math; display-only pct untouched.
            let months = NaiveDate::parse_from_str(&td_s, "%Y-%m-%d")
                .map(|d| Decimal::from((d - today).num_days().max(30)) / Decimal::new(304, 1))
                .unwrap_or_else(|_| Decimal::from(12));
            let rem = (target - current).max(Decimal::ZERO);
            let monthly = (rem / months.max(Decimal::ONE)).round_dp(2);
            Ok(SavingsGoal {
                id: r.get(0)?,
                name: r.get(1)?,
                category: r.get(2)?,
                target_amount: target,
                current_amount: current,
                target_date: td_s,
                priority: r.get(6)?,
                progress_pct: pct.min(100.0),
                monthly_needed: monthly,
                linked_account_id: linked_id,
                linked_account_name: linked_name,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    // Debt Items (syncing live balance from linked_account_id when present)
    pub fn list_debt_items(&self) -> Result<Vec<DebtItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, balance, apr_pct, min_payment, linked_account_id FROM debt_items ORDER BY apr_pct DESC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(DebtItem {
                id: r.get(0)?,
                name: r.get(1)?,
                balance: Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                apr_pct: r.get(3)?,
                min_payment: Decimal::from_str(&r.get::<_, String>(4)?).unwrap_or(Decimal::ZERO),
                linked_account_id: r.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            let mut item = r?;
            if let Some(ref lid) = item.linked_account_id {
                if !lid.trim().is_empty() {
                    let live = self.account_direct_balance(lid).abs().round_dp(2);
                    item.balance = live;
                }
            }
            out.push(item);
        }
        Ok(out)
    }

    pub fn upsert_debt_item(
        &self,
        id: Option<&str>,
        name: &str,
        balance: Decimal,
        apr_pct: f64,
        min_payment: Decimal,
        linked_account_id: Option<&str>,
    ) -> Result<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LedgerError::InvalidInput("Debt name cannot be empty.".into()));
        }
        let debt_id = id.map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| Uuid::new_v4().to_string());
        let linked = linked_account_id.map(|s| s.trim()).filter(|s| !s.is_empty());
        self.conn.execute(
            "INSERT INTO debt_items (id, name, balance, apr_pct, min_payment, linked_account_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               balance = excluded.balance,
               apr_pct = excluded.apr_pct,
               min_payment = excluded.min_payment,
               linked_account_id = excluded.linked_account_id",
            params![debt_id, name, balance.abs().round_dp(2).to_string(), apr_pct.max(0.0), min_payment.abs().round_dp(2).to_string(), linked],
        )?;
        Ok(debt_id)
    }

    pub fn delete_debt_item(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM debt_items WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    // Budgets
    pub fn list_budgets(&self) -> Result<Vec<BudgetStatus>> {
        let ym_prefix = format!("{}%", Utc::now().format("%Y-%m"));
        let mut stmt = self.conn.prepare(
            "SELECT b.id, b.account_id, a.name, b.monthly_limit, b.rollover, COALESCE(b.period, 'Monthly')
             FROM budgets b JOIN accounts a ON a.id = b.account_id ORDER BY a.name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                r.get::<_, i32>(4)? != 0,
                r.get::<_, String>(5)?,
            ))
        })?;
        let mut sstmt = self.conn.prepare(
            "SELECT a.currency, s.amount, t.date FROM splits s JOIN transactions t ON t.id = s.transaction_id JOIN accounts a ON a.id = s.account_id WHERE s.account_id = ?1 AND t.date LIKE ?2",
        )?;
        let mut out = Vec::new();
        for row in rows {
            let (id, acct_id, name, base_limit, rollover, period) = row?;
            let monthly_equiv = match period.trim().to_ascii_lowercase().as_str() {
                "weekly" => (base_limit * Decimal::from_str("4.3333").unwrap_or(Decimal::from(4))).round_dp(2),
                "biweekly" => (base_limit * Decimal::from_str("2.1667").unwrap_or(Decimal::from(2))).round_dp(2),
                "semimonthly" => (base_limit * Decimal::from(2)).round_dp(2),
                "quarterly" => (base_limit / Decimal::from(3)).round_dp(2),
                "annual" | "yearly" => (base_limit / Decimal::from(12)).round_dp(2),
                _ => base_limit.round_dp(2),
            };
            let acct_ids = self.get_descendant_ids(&acct_id)?;
            let mut actual = Decimal::ZERO;
            for aid in acct_ids {
                let items = sstmt
                    .query_map(params![&aid, &ym_prefix], |r| {
                        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                    })?
                    .flatten();
                for (cur, amt_s, dt) in items {
                    let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
                    actual += self.convert_to_base_currency_on_date(amt, &cur, &dt);
                }
            }
            let actual = actual.max(Decimal::ZERO).round_dp(2);
            let rem = (monthly_equiv - actual).round_dp(2);
            let pct = if monthly_equiv.is_zero() {
                0.0
            } else {
                ((actual.to_f64().unwrap_or(0.0) / monthly_equiv.to_f64().unwrap_or(1.0)) * 1000.0).round() / 10.0
            };
            out.push(BudgetStatus {
                id, account_id: acct_id, account_name: name, monthly_limit: monthly_equiv,
                rollover, period, actual_spent: actual, remaining: rem, pct_used: pct,
            });
        }
        Ok(out)
    }

    pub fn smart_rule_matches(rule: &SmartRule, description: &str, amount: Option<Decimal>) -> bool {
        let pat = rule.pattern.trim();
        if pat.is_empty() {
            return false;
        }
        let text_ok = if rule.is_regex {
            regex::RegexBuilder::new(pat)
                .case_insensitive(true)
                .build()
                .map(|re| re.is_match(description))
                .unwrap_or(false)
        } else {
            description.to_lowercase().contains(&pat.to_lowercase())
        };
        if !text_ok {
            return false;
        }
        if let Some(amt) = amount {
            let abs_amt = amt.abs();
            if let Some(ref min_s) = rule.min_amount {
                if let Ok(min_v) = Decimal::from_str(min_s.trim()) {
                    if abs_amt < min_v {
                        return false;
                    }
                }
            }
            if let Some(ref max_s) = rule.max_amount {
                if let Ok(max_v) = Decimal::from_str(max_s.trim()) {
                    if abs_amt > max_v {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn list_smart_rules(&self) -> Result<Vec<SmartRule>> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.pattern, COALESCE(r.normalized_payee, ''), r.target_account_id, a.name,
                    COALESCE(r.priority, 100), COALESCE(r.is_regex, 0), r.min_amount, r.max_amount,
                    COALESCE(r.split_template_json, '[]')
             FROM smart_rules r
             JOIN accounts a ON a.id = r.target_account_id
             ORDER BY COALESCE(r.priority, 100) ASC, r.pattern ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let is_re: i64 = r.get(6)?;
            let tpl_json: String = r.get(9)?;
            let split_template: Vec<SplitTemplateLine> =
                serde_json::from_str(&tpl_json).unwrap_or_default();
            Ok(SmartRule {
                id: r.get(0)?,
                pattern: r.get(1)?,
                normalized_payee: r.get(2)?,
                target_account_id: r.get(3)?,
                target_account_name: r.get(4)?,
                priority: r.get(5)?,
                is_regex: is_re != 0,
                min_amount: r.get(7)?,
                max_amount: r.get(8)?,
                split_template,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_smart_rule(
        &self,
        id: Option<&str>,
        pattern: &str,
        normalized_payee: &str,
        target_account_id: &str,
        priority: i32,
    ) -> Result<String> {
        self.upsert_smart_rule_full(
            id,
            pattern,
            normalized_payee,
            target_account_id,
            priority,
            false,
            None,
            None,
            &[],
        )
    }

    pub fn upsert_smart_rule_full(
        &self,
        id: Option<&str>,
        pattern: &str,
        normalized_payee: &str,
        target_account_id: &str,
        priority: i32,
        is_regex: bool,
        min_amount: Option<&str>,
        max_amount: Option<&str>,
        split_template: &[SplitTemplateLine],
    ) -> Result<String> {
        let pat = pattern.trim();
        if pat.is_empty() {
            return Err(LedgerError::InvalidInput("Match pattern is required.".into()));
        }
        if is_regex {
            regex::RegexBuilder::new(pat)
                .case_insensitive(true)
                .build()
                .map_err(|e| LedgerError::InvalidInput(format!("Invalid regex pattern: {e}")))?;
        }
        let rule_id = match id.map(str::trim).filter(|s| !s.is_empty()) {
            Some(existing) => existing.to_string(),
            None => uuid::Uuid::new_v4().to_string(),
        };
        let min_clean = min_amount.map(str::trim).filter(|s| !s.is_empty()).map(String::from);
        let max_clean = max_amount.map(str::trim).filter(|s| !s.is_empty()).map(String::from);
        let tpl_json = serde_json::to_string(split_template).unwrap_or_else(|_| "[]".to_string());
        self.conn.execute(
            "INSERT INTO smart_rules (
                id, pattern, normalized_payee, target_account_id, priority,
                is_regex, min_amount, max_amount, split_template_json
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
               pattern = excluded.pattern,
               normalized_payee = excluded.normalized_payee,
               target_account_id = excluded.target_account_id,
               priority = excluded.priority,
               is_regex = excluded.is_regex,
               min_amount = excluded.min_amount,
               max_amount = excluded.max_amount,
               split_template_json = excluded.split_template_json",
            params![
                rule_id,
                pat,
                normalized_payee.trim(),
                target_account_id.trim(),
                priority,
                if is_regex { 1 } else { 0 },
                min_clean,
                max_clean,
                tpl_json,
            ],
        )?;
        Ok(rule_id)
    }

    pub fn delete_smart_rule(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM smart_rules WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn preview_smart_rule(
        &self,
        pattern: &str,
        normalized_payee: &str,
        target_account_id: &str,
    ) -> Result<Vec<SmartRuleMatchPreview>> {
        let pat = pattern.trim().to_lowercase();
        if pat.is_empty() {
            return Ok(Vec::new());
        }
        let target_name: String = self
            .conn
            .query_row("SELECT name FROM accounts WHERE id = ?1", params![target_account_id], |r| r.get(0))
            .unwrap_or_else(|_| target_account_id.to_string());
        let mut stmt = self.conn.prepare(
            "SELECT id, date, description FROM transactions ORDER BY date DESC, id DESC LIMIT 1000",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, date, desc) = row?;
            if desc.to_lowercase().contains(&pat) {
                let proposed_payee = if normalized_payee.trim().is_empty() {
                    desc.clone()
                } else {
                    normalized_payee.trim().to_string()
                };
                out.push(SmartRuleMatchPreview {
                    id,
                    date,
                    description: desc,
                    proposed_payee,
                    target_account_name: target_name.clone(),
                });
                if out.len() >= 50 {
                    break;
                }
            }
        }
        Ok(out)
    }

    pub fn bulk_set_needs_review(&self, tx_ids: &[String], needs_review: bool) -> Result<usize> {
        let mut updated = 0usize;
        for tid in tx_ids {
            updated += self.conn.execute(
                "UPDATE transactions SET needs_review = ?1 WHERE id = ?2",
                params![needs_review as i32, tid],
            )?;
        }
        Ok(updated)
    }


    pub fn bulk_normalize_payees(&self, tx_ids: &[String], new_payee: &str) -> Result<usize> {
        let clean = new_payee.trim();
        if clean.is_empty() {
            return Err(LedgerError::InvalidInput("Normalized payee name is required.".into()));
        }
        let mut updated = 0usize;
        for tid in tx_ids {
            updated += self.conn.execute(
                "UPDATE transactions SET description = ?1 WHERE id = ?2",
                params![clean, tid],
            )?;
        }
        Ok(updated)
    }


    pub fn bulk_recategorize_transactions(
        &self,
        tx_ids: &[String],
        target_account_id: &str,
        context_account_id: Option<&str>,
    ) -> Result<usize> {
        let mut acct_types: HashMap<String, AccountType> = HashMap::new();
        for a in self.list_accounts()? {
            acct_types.insert(a.id, a.account_type);
        }
        let context_set = match context_account_id {
            Some(aid) => Some(self.get_descendant_ids(aid)?),
            None => None,
        };
        let mut updated = 0usize;
        for tid in tx_ids {
            let mut stmt = self.conn.prepare("SELECT id, account_id FROM splits WHERE transaction_id = ?1")?;
            let legs: Vec<(String, String)> = stmt
                .query_map(params![tid], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if legs.len() != 2 {
                continue;
            }
            let split_to_update = if let Some(ref cset) = context_set {
                legs.iter().find(|(_, aid)| !cset.contains(aid)).map(|(sid, _)| sid.clone())
            } else {
                legs.iter()
                    .find(|(_, aid)| {
                        matches!(
                            acct_types.get(aid),
                            Some(AccountType::Expense | AccountType::Income | AccountType::Equity)
                        )
                    })
                    .or_else(|| legs.get(1))
                    .map(|(sid, _)| sid.clone())
            };
            if let Some(sid) = split_to_update {
                let n = self.conn.execute(
                    "UPDATE splits SET account_id = ?1 WHERE id = ?2",
                    params![target_account_id, sid],
                )?;
                if n > 0 {
                    updated += 1;
                }
            }
        }
        Ok(updated)
    }


    pub fn apply_smart_rules(&self, only_needs_review: bool) -> Result<(usize, usize)> {
        let rules = self.list_smart_rules()?;
        if rules.is_empty() {
            return Ok((0, 0));
        }
        let sql = if only_needs_review {
            "SELECT id, description FROM transactions WHERE needs_review = 1"
        } else {
            "SELECT id, description FROM transactions"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let txs: Vec<(String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let mut matched_txs = 0usize;
        let mut updated_splits = 0usize;
        for (tid, desc) in txs {
            if let Some(rule) = rules.iter().find(|r| Database::smart_rule_matches(r, &desc, None)) {
                matched_txs += 1;
                if !rule.normalized_payee.trim().is_empty() && desc != rule.normalized_payee.trim() {
                    let _ = self.conn.execute(
                        "UPDATE transactions SET description = ?1 WHERE id = ?2",
                        params![rule.normalized_payee.trim(), &tid],
                    );
                }
                updated_splits += self.bulk_recategorize_transactions(&[tid], &rule.target_account_id, None)?;
            }
        }
        Ok((matched_txs, updated_splits))
    }

    pub fn suggest_smart_rules_heuristic(&self) -> Result<Vec<ProposedRule>> {
        let existing_rules = self.list_smart_rules()?;
        let accounts = self.list_accounts()?;
        let default_exp = accounts
            .iter()
            .find(|a| a.account_type == AccountType::Expense)
            .or_else(|| accounts.first());
        let Some(fallback_acct) = default_exp else {
            return Ok(Vec::new());
        };

        let mut stmt = self.conn.prepare(
            "SELECT description FROM transactions ORDER BY needs_review DESC, date DESC LIMIT 800",
        )?;
        let descs: Vec<String> = stmt
            .query_map([], |r| r.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let noise_prefixes = [
            "POS DEBIT ", "DEBIT CARD PURCHASE ", "CHECKCARD ", "ACH DEBIT ", "PURCHASE ", "SQ *", "TST* ", "PAYPAL *",
        ];
        let mut groups: HashMap<String, usize> = HashMap::new();
        let mut cat_votes: HashMap<String, HashMap<String, usize>> = HashMap::new();
        let acct_map: HashMap<String, &Account> = accounts.iter().map(|a| (a.id.clone(), a)).collect();

        // Collect (description, candidate_category_account_id) from ledger
        let mut hstmt = self.conn.prepare(
            "SELECT t.description, s.account_id
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             ORDER BY t.date DESC LIMIT 2000",
        )?;
        let hrows = hstmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut tx_cats: Vec<(String, String)> = Vec::new();
        for r in hrows.flatten() {
            tx_cats.push(r);
        }

        for raw in descs {
            let mut s = raw.trim().to_uppercase();
            for p in &noise_prefixes {
                if let Some(rest) = s.strip_prefix(p) {
                    s = rest.trim().to_string();
                }
            }
            let tokens: Vec<&str> = s
                .split_whitespace()
                .filter(|t| !t.starts_with('#') && !t.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '/'))
                .take(2)
                .collect();
            if tokens.is_empty() {
                continue;
            }
            let key = tokens.join(" ");
            if key.len() < 3 {
                continue;
            }
            if existing_rules.iter().any(|r| key.to_lowercase().contains(&r.pattern.to_lowercase())) {
                continue;
            }
            *groups.entry(key.clone()).or_insert(0) += 1;
        }

        for (desc, aid) in &tx_cats {
            let Some(acct) = acct_map.get(aid) else { continue; };
            if !matches!(acct.account_type, AccountType::Expense | AccountType::Income) {
                continue;
            }
            if acct.name.to_lowercase().contains("uncategorized") {
                continue;
            }
            let up = desc.trim().to_uppercase();
            for key in groups.keys() {
                if up.contains(key) {
                    *cat_votes.entry(key.clone()).or_default().entry(aid.clone()).or_insert(0) += 1;
                }
            }
        }

        let mut ranked: Vec<(String, usize)> = groups.into_iter().filter(|(_, c)| *c >= 2).collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let mut out = Vec::new();
        for (pattern, count) in ranked.into_iter().take(12) {
            let clean: String = pattern
                .split_whitespace()
                .map(|w| {
                    let mut chars = w.chars();
                    match chars.next() {
                        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase()),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            let best_acct = cat_votes
                .get(&pattern)
                .and_then(|votes| votes.iter().max_by_key(|(_, c)| *c).map(|(id, _)| id.clone()))
                .and_then(|id| acct_map.get(&id).copied())
                .unwrap_or(fallback_acct);
            out.push(ProposedRule {
                pattern,
                normalized_payee: clean,
                target_account_id: best_acct.id.clone(),
                target_account_name: best_acct.name.clone(),
                sample_count: count,
                reason: format!("Matched {count} recurring register entries (inferred -> {})", best_acct.name),
            });
        }
        Ok(out)
    }

    pub fn list_recurring_bills(&self) -> Result<Vec<RecurringBill>> {
        let _ = self.ensure_column("recurring_bills", "from_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL");
        let _ = self.ensure_column("recurring_bills", "category_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL");
        let _ = self.ensure_column("recurring_bills", "auto_post", "INTEGER NOT NULL DEFAULT 0");
        let _ = self.ensure_column("recurring_bills", "last_posted_date", "TEXT");
        let mut stmt = self.conn.prepare(
            "SELECT id, description, amount, cadence_days, next_due_date, category, is_income,
                    from_account_id, category_account_id, COALESCE(auto_post, 0), last_posted_date
             FROM recurring_bills ORDER BY next_due_date ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(RecurringBill {
                id: r.get(0)?, description: r.get(1)?,
                amount: Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                cadence_days: r.get(3)?, next_due_date: r.get(4)?, category: r.get(5)?,
                is_income: r.get::<_, i32>(6)? != 0,
                from_account_id: r.get(7)?,
                category_account_id: r.get(8)?,
                auto_post: r.get::<_, i32>(9)? != 0,
                last_posted_date: r.get(10)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_recurring_bill(
        &self,
        id: Option<&str>,
        description: &str,
        amount: Decimal,
        cadence_days: i32,
        next_due_date: &str,
        category: &str,
        is_income: bool,
    ) -> Result<String> {
        self.upsert_recurring_bill_full(id, description, amount, cadence_days, next_due_date, category, is_income, None, None, false)
    }

    pub fn upsert_recurring_bill_full(
        &self,
        id: Option<&str>,
        description: &str,
        amount: Decimal,
        cadence_days: i32,
        next_due_date: &str,
        category: &str,
        is_income: bool,
        from_account_id: Option<&str>,
        category_account_id: Option<&str>,
        auto_post: bool,
    ) -> Result<String> {
        let _ = self.ensure_column("recurring_bills", "from_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL");
        let _ = self.ensure_column("recurring_bills", "category_account_id", "TEXT REFERENCES accounts(id) ON DELETE SET NULL");
        let _ = self.ensure_column("recurring_bills", "auto_post", "INTEGER NOT NULL DEFAULT 0");
        let _ = self.ensure_column("recurring_bills", "last_posted_date", "TEXT");
        let desc = description.trim();
        if desc.is_empty() {
            return Err(LedgerError::InvalidInput("Recurring bill description cannot be empty.".into()));
        }
        let bill_id = id.map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| Uuid::new_v4().to_string());
        let from_id = from_account_id.map(str::trim).filter(|s| !s.is_empty());
        let cat_id = category_account_id.map(str::trim).filter(|s| !s.is_empty());
        self.conn.execute(
            "INSERT INTO recurring_bills (id, description, amount, cadence_days, next_due_date, category, is_income, from_account_id, category_account_id, auto_post)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
               description = excluded.description,
               amount = excluded.amount,
               cadence_days = excluded.cadence_days,
               next_due_date = excluded.next_due_date,
               category = excluded.category,
               is_income = excluded.is_income,
               from_account_id = COALESCE(excluded.from_account_id, recurring_bills.from_account_id),
               category_account_id = COALESCE(excluded.category_account_id, recurring_bills.category_account_id),
               auto_post = excluded.auto_post",
            params![
                bill_id,
                desc,
                amount.abs().round_dp(2).to_string(),
                cadence_days.clamp(7, 366),
                next_due_date.trim(),
                category.trim(),
                if is_income { 1 } else { 0 },
                from_id,
                cat_id,
                if auto_post { 1 } else { 0 }
            ],
        )?;
        Ok(bill_id)
    }

    fn advance_bill_date(cur: NaiveDate, cadence_days: i32) -> NaiveDate {
        if (28..=31).contains(&cadence_days) {
            let (ny, nm) = if cur.month() == 12 { (cur.year() + 1, 1) } else { (cur.year(), cur.month() + 1) };
            let mut d = cur.day().min(28);
            for try_day in (28..=cur.day().min(31)).rev() {
                if NaiveDate::from_ymd_opt(ny, nm, try_day).is_some() {
                    d = try_day;
                    break;
                }
            }
            NaiveDate::from_ymd_opt(ny, nm, d).unwrap_or_else(|| cur + Duration::days(cadence_days as i64))
        } else {
            cur + Duration::days(cadence_days.max(1) as i64)
        }
    }

    pub fn match_and_advance_recurring_bill(&self, tx_date: &str, description: &str, amount: Decimal) -> Result<bool> {
        let Ok(dt) = NaiveDate::parse_from_str(tx_date.trim(), "%Y-%m-%d") else {
            return Ok(false);
        };
        let desc_lc = description.trim().to_lowercase();
        let abs_amt = amount.abs();
        for b in self.list_recurring_bills()? {
            let Ok(due) = NaiveDate::parse_from_str(&b.next_due_date, "%Y-%m-%d") else { continue; };
            if (dt - due).num_days().abs() > 5 {
                continue;
            }
            let diff_amt = (b.amount.abs() - abs_amt).abs();
            let b_lc = b.description.to_lowercase();
            let desc_ok = !desc_lc.is_empty() && (desc_lc.contains(&b_lc) || b_lc.contains(&desc_lc));
            if desc_ok && diff_amt <= Decimal::from(2) {
                let next = Self::advance_bill_date(due, b.cadence_days).format("%Y-%m-%d").to_string();
                self.conn.execute(
                    "UPDATE recurring_bills SET next_due_date = ?1, last_posted_date = ?2 WHERE id = ?3",
                    params![next, tx_date, b.id],
                )?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn process_due_recurring_bills(&self) -> Result<usize> {
        let today = Utc::now().date_naive();
        let mut posted = 0usize;
        for b in self.list_recurring_bills()? {
            if !b.auto_post {
                continue;
            }
            let (Some(from_id), Some(cat_id)) = (b.from_account_id.as_deref(), b.category_account_id.as_deref()) else {
                continue;
            };
            let Ok(mut due) = NaiveDate::parse_from_str(&b.next_due_date, "%Y-%m-%d") else {
                continue;
            };
            let mut guard = 0;
            while due <= today && guard < 12 {
                guard += 1;
                let due_str = due.format("%Y-%m-%d").to_string();
                let fitid = format!("bill:{}:{}", b.id, due_str);
                let amt = b.amount.abs().round_dp(2);
                let (from_amt, cat_amt) = if b.is_income { (amt, -amt) } else { (-amt, amt) };
                let tx_id = Uuid::new_v4().to_string();
                let tx = Transaction {
                    id: tx_id.clone(),
                    date: due_str.clone(),
                    description: b.description.clone(),
                    fitid: Some(fitid),
                    splits: vec![
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id.clone(),
                            account_id: from_id.to_string(),
                            account_name: String::new(),
                            amount: from_amt,
                            memo: "Auto-posted Recurring Bill".into(),
                            reconcile_state: "N".into(),
                        },
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id,
                            account_id: cat_id.to_string(),
                            account_name: String::new(),
                            amount: cat_amt,
                            memo: b.category.clone(),
                            reconcile_state: "N".into(),
                        },
                    ],
                };
                if self.insert_transaction(&tx).is_ok() {
                    posted += 1;
                }
                due = Self::advance_bill_date(due, b.cadence_days);
                self.conn.execute(
                    "UPDATE recurring_bills SET next_due_date = ?1, last_posted_date = ?2 WHERE id = ?3",
                    params![due.format("%Y-%m-%d").to_string(), due_str, b.id],
                )?;
            }
        }
        Ok(posted)
    }

    pub fn delete_recurring_bill(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM recurring_bills WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn upsert_budget(&self, id: Option<&str>, account_id: &str, monthly_limit: Decimal, rollover: bool) -> Result<String> {
        let acct = account_id.trim();
        if acct.is_empty() {
            return Err(LedgerError::InvalidInput("Budget account_id cannot be empty.".into()));
        }
        let existing_id: Option<String> = id
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                self.conn
                    .query_row("SELECT id FROM budgets WHERE account_id = ?1 LIMIT 1", params![acct], |r| r.get(0))
                    .ok()
            });
        let budget_id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());
        self.conn.execute(
            "INSERT INTO budgets (id, account_id, monthly_limit, rollover)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
               account_id = excluded.account_id,
               monthly_limit = excluded.monthly_limit,
               rollover = excluded.rollover",
            params![budget_id, acct, monthly_limit.abs().round_dp(2).to_string(), if rollover { 1 } else { 0 }],
        )?;
        Ok(budget_id)
    }

    pub fn delete_budget(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM budgets WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    /// Offline scanner that detects likely recurring monthly/biweekly/annual subscriptions from register history.
    pub fn detect_subscriptions(&self) -> Result<Vec<DetectedSubscription>> {
        let existing_descs: HashSet<String> = self
            .list_recurring_bills()?
            .into_iter()
            .map(|b| b.description.trim().to_lowercase())
            .collect();

        let mut stmt = self.conn.prepare(
            "SELECT t.date, t.description, s.amount, a.name
             FROM transactions t
             INNER JOIN splits s ON s.transaction_id = t.id
             INNER JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Expense'
             ORDER BY t.date ASC",
        )?;

        let mut grouped: HashMap<String, Vec<(NaiveDate, String, Decimal, String)>> = HashMap::new();
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;

        for row in rows.flatten() {
            let (date_s, desc, amt_s, cat_name) = row;
            let Ok(dt) = NaiveDate::parse_from_str(&date_s, "%Y-%m-%d") else { continue };
            let Ok(amt) = Decimal::from_str(&amt_s) else { continue };
            if amt <= Decimal::ZERO {
                continue;
            }
            let key: String = desc
                .trim()
                .to_lowercase()
                .chars()
                .take_while(|c| !c.is_ascii_digit())
                .collect::<String>()
                .trim()
                .to_string();
            let norm_key = if key.len() >= 3 { key } else { desc.trim().to_lowercase() };
            if norm_key.is_empty() {
                continue;
            }
            grouped.entry(norm_key).or_default().push((dt, desc.trim().to_string(), amt.round_dp(2), cat_name));
        }

        let mut out = Vec::new();
        for (norm_key, mut entries) in grouped {
            if entries.len() < 2 || existing_descs.iter().any(|e| e.contains(&norm_key) || norm_key.contains(e)) {
                continue;
            }
            entries.sort_by_key(|e| e.0);
            let mut intervals: Vec<i64> = Vec::new();
            for w in entries.windows(2) {
                let diff = (w[1].0 - w[0].0).num_days();
                if diff >= 7 {
                    intervals.push(diff);
                }
            }
            if intervals.is_empty() {
                continue;
            }
            intervals.sort();
            let median_days = intervals[intervals.len() / 2];
            let cadence_days = if (25..=35).contains(&median_days) {
                30
            } else if (12..=16).contains(&median_days) {
                14
            } else if (350..=380).contains(&median_days) {
                365
            } else {
                continue;
            };

            let count = Decimal::from(entries.len() as i64);
            let sum_amt: Decimal = entries.iter().map(|e| e.2).sum();
            let avg_amt = (sum_amt / count).round_dp(2);
            if avg_amt <= Decimal::ZERO {
                continue;
            }
            let max_dev_ok = entries.iter().all(|e| {
                let diff = (e.2 - avg_amt).abs();
                diff <= (avg_amt * Decimal::new(45, 2)).max(Decimal::from(5))
            });
            if !max_dev_ok {
                continue;
            }

            let Some(last) = entries.last() else {
                continue;
            };
            let prev_amt = if entries.len() >= 2 { Some(entries[entries.len() - 2].2) } else { None };
            let (price_change_pct, price_hike_detected) = if let Some(prev) = prev_amt {
                if prev > Decimal::ZERO {
                    let pct = (((last.2 - prev) / prev) * Decimal::from(100))
                        .round_dp(1)
                        .to_f64()
                        .unwrap_or(0.0);
                    (Some(pct), last.2 > prev && pct >= 2.0)
                } else {
                    (None, false)
                }
            } else {
                (None, false)
            };
            let next_due = last.0 + Duration::days(cadence_days as i64);
            out.push(DetectedSubscription {
                description: last.1.clone(),
                estimated_amount: last.2,
                cadence_days,
                occurrences: entries.len(),
                last_date: last.0.format("%Y-%m-%d").to_string(),
                next_due_date: next_due.format("%Y-%m-%d").to_string(),
                category: last.3.clone(),
                previous_amount: prev_amt,
                price_change_pct,
                price_hike_detected,
            });
        }
        out.sort_by(|a, b| b.occurrences.cmp(&a.occurrences).then_with(|| b.estimated_amount.cmp(&a.estimated_amount)));
        Ok(out)
    }

    // Cross-Cutting #Tags
    fn normalize_tag(raw: &str) -> Option<String> {
        let cleaned: String = raw
            .trim()
            .trim_start_matches('#')
            .to_lowercase()
            .chars()
            .filter_map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { Some(c) } else if c.is_whitespace() { Some('-') } else { None })
            .collect();
        let trimmed = cleaned.trim_matches('-').to_string();
        if trimmed.is_empty() { None } else { Some(trimmed) }
    }

    pub fn set_transaction_tags(&self, tx_id: &str, tags: &[String]) -> Result<Vec<String>> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM transaction_tags WHERE transaction_id = ?1", params![tx_id.trim()])?;
        let mut normalized: Vec<String> = Vec::new();
        for raw in tags {
            if let Some(t) = Self::normalize_tag(raw) {
                if !normalized.contains(&t) {
                    tx.execute(
                        "INSERT OR IGNORE INTO transaction_tags (transaction_id, tag) VALUES (?1, ?2)",
                        params![tx_id.trim(), &t],
                    )?;
                    normalized.push(t);
                }
            }
        }
        tx.commit()?;
        normalized.sort();
        Ok(normalized)
    }

    pub fn bulk_add_tag(&self, tx_ids: &[String], tag: &str) -> Result<usize> {
        let Some(norm) = Self::normalize_tag(tag) else {
            return Err(LedgerError::InvalidInput("Tag cannot be empty.".into()));
        };
        let tx = self.conn.unchecked_transaction()?;
        let mut added = 0usize;
        for id in tx_ids {
            let n = tx.execute(
                "INSERT OR IGNORE INTO transaction_tags (transaction_id, tag) VALUES (?1, ?2)",
                params![id.trim(), &norm],
            )?;
            added += n;
        }
        tx.commit()?;
        Ok(added)
    }

    pub fn list_tags(&self) -> Result<Vec<TagSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT tag, COUNT(*) as cnt FROM transaction_tags GROUP BY tag ORDER BY cnt DESC, tag ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(TagSummary {
                tag: r.get(0)?,
                count: r.get::<_, i64>(1)?.max(0) as usize,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    // Custom Spending Watchlists
    pub fn upsert_spending_watchlist(
        &self,
        id: Option<&str>,
        name: &str,
        tag_filter: &str,
        account_id: Option<&str>,
        payee_pattern: &str,
        monthly_cap: Decimal,
        pinned: bool,
    ) -> Result<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LedgerError::InvalidInput("Watchlist name cannot be empty.".into()));
        }
        let wid = id.map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| Uuid::new_v4().to_string());
        let tag = Self::normalize_tag(tag_filter).unwrap_or_default();
        let acct = account_id.map(|s| s.trim()).filter(|s| !s.is_empty());
        let pat = payee_pattern.trim();
        if tag.is_empty() && acct.is_none() && pat.is_empty() {
            return Err(LedgerError::InvalidInput("Specify at least one filter (#tag, category/account, or payee pattern).".into()));
        }
        self.conn.execute(
            "INSERT INTO spending_watchlists (id, name, tag_filter, account_id, payee_pattern, monthly_cap, pinned)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               tag_filter = excluded.tag_filter,
               account_id = excluded.account_id,
               payee_pattern = excluded.payee_pattern,
               monthly_cap = excluded.monthly_cap,
               pinned = excluded.pinned",
            params![wid, name, tag, acct, pat, monthly_cap.abs().round_dp(2).to_string(), if pinned { 1 } else { 0 }],
        )?;
        Ok(wid)
    }

    pub fn delete_spending_watchlist(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM spending_watchlists WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn list_spending_watchlists(&self) -> Result<Vec<SpendingWatchlistStatus>> {
        let month_prefix = Utc::now().format("%Y-%m").to_string();
        let acct_names: HashMap<String, String> = self
            .list_accounts()?
            .into_iter()
            .map(|a| (a.id, a.name))
            .collect();

        // Preload transactions, tags, and split magnitudes once
        let mut tx_stmt = self.conn.prepare("SELECT id, date, description FROM transactions")?;
        let txs: Vec<(String, String, String)> = tx_stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .flatten()
            .collect();

        let mut tag_map: HashMap<String, HashSet<String>> = HashMap::new();
        {
            let mut ts = self.conn.prepare("SELECT transaction_id, tag FROM transaction_tags")?;
            for r in ts.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.flatten() {
                tag_map.entry(r.0).or_default().insert(r.1);
            }
        }

        let mut split_map: HashMap<String, Vec<(String, Decimal)>> = HashMap::new();
        {
            let mut ss = self.conn.prepare("SELECT transaction_id, account_id, amount FROM splits")?;
            for r in ss.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?.flatten() {
                if let Ok(amt) = Decimal::from_str(&r.2) {
                    split_map.entry(r.0).or_default().push((r.1, amt));
                }
            }
        }

        let mut wstmt = self.conn.prepare(
            "SELECT id, name, tag_filter, account_id, payee_pattern, monthly_cap, pinned FROM spending_watchlists ORDER BY pinned DESC, name ASC",
        )?;
        let rows = wstmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
                Decimal::from_str(&r.get::<_, String>(5)?).unwrap_or(Decimal::ZERO),
                r.get::<_, i32>(6)? != 0,
            ))
        })?;

        let mut out = Vec::new();
        for row in rows {
            let (id, name, tag_filter, account_id, payee_pattern, monthly_cap, pinned) = row?;
            let acct_set: Option<HashSet<String>> = account_id
                .as_deref()
                .and_then(|aid| self.get_descendant_ids(aid).ok());
            let pat_lc = payee_pattern.to_lowercase();

            let mut spent_month = Decimal::ZERO;
            let mut spent_all = Decimal::ZERO;
            let mut tx_count = 0usize;

            for (tx_id, date, desc) in &txs {
                if !tag_filter.is_empty() {
                    let has_tag = tag_map.get(tx_id).map(|s| s.contains(&tag_filter)).unwrap_or(false);
                    if !has_tag {
                        continue;
                    }
                }
                if !pat_lc.is_empty() && !desc.to_lowercase().contains(&pat_lc) {
                    continue;
                }
                let splits = split_map.get(tx_id);
                if let Some(ref aset) = acct_set {
                    let has_acct = splits.map(|sp| sp.iter().any(|(aid, _)| aset.contains(aid))).unwrap_or(false);
                    if !has_acct {
                        continue;
                    }
                }
                // Transaction magnitude: sum of positive splits (balanced double-entry SUM(splits)==0)
                let mag: Decimal = splits
                    .map(|sp| sp.iter().filter(|(_, a)| *a > Decimal::ZERO).map(|(_, a)| *a).sum())
                    .unwrap_or(Decimal::ZERO);
                tx_count += 1;
                spent_all += mag;
                if date.starts_with(&month_prefix) {
                    spent_month += mag;
                }
            }

            let pct = if monthly_cap.is_zero() {
                0.0
            } else {
                ((spent_month.to_f64().unwrap_or(0.0) / monthly_cap.to_f64().unwrap_or(1.0)) * 1000.0).round() / 10.0
            };

            out.push(SpendingWatchlistStatus {
                id,
                name,
                tag_filter,
                account_name: account_id.as_ref().and_then(|aid| acct_names.get(aid).cloned()),
                account_id,
                payee_pattern,
                monthly_cap: monthly_cap.round_dp(2),
                pinned,
                spent_this_month: spent_month.round_dp(2),
                spent_all_time: spent_all.round_dp(2),
                tx_count,
                pct_used: pct,
            });
        }
        Ok(out)
    }

    pub fn forecast_cashflow(&self, days_ahead: i64) -> Result<Vec<CashflowForecastPoint>> {
        // Compute starting liquid cash directly from the account tree instead of
        // calling get_command_center_summary (which runs alerts/anomalies/screener/TLH).
        let tree = self.get_account_tree(false, None)?;
        let mut bal = Decimal::ZERO;
        for n in &tree {
            if !n.has_children
                && n.account.account_type == AccountType::Asset
                && n.account.asset_category == "Cash"
            {
                bal += n.usd_rolled_up_balance;
            }
        }
        bal = bal.round_dp(2);
        let bills = self.list_recurring_bills()?;
        let start = Utc::now().date_naive();
        let end = start + Duration::days(days_ahead.clamp(30, 365));

        let mut events: Vec<(NaiveDate, Decimal, String)> = Vec::new();
        for b in bills {
            let mut dt = NaiveDate::parse_from_str(&b.next_due_date, "%Y-%m-%d").unwrap_or(start);
            let step = Duration::days(b.cadence_days.max(7) as i64);
            while dt <= end {
                if dt >= start {
                    let signed = if b.is_income { b.amount } else { -b.amount };
                    events.push((dt, signed, b.description.clone()));
                }
                dt += step;
            }
        }
        events.sort_by_key(|e| e.0);

        let mut out = vec![CashflowForecastPoint {
            date: start.format("%Y-%m-%d").to_string(),
            projected_balance: bal,
            delta: Decimal::ZERO,
            note: "Starting Liquid Cash".into(),
        }];
        for (dt, delta, note) in events {
            bal = (bal + delta).round_dp(2);
            out.push(CashflowForecastPoint {
                date: dt.format("%Y-%m-%d").to_string(),
                projected_balance: bal,
                delta,
                note,
            });
        }
        Ok(out)
    }

    pub fn list_estate_documents(&self) -> Result<Vec<EstateDocument>> {
        let mut stmt = self.conn.prepare("SELECT id, title, category, location, notes, verified FROM estate_documents ORDER BY category ASC, title ASC")?;
        let rows = stmt.query_map([], |r| {
            Ok(EstateDocument {
                id: r.get(0)?, title: r.get(1)?, category: r.get(2)?,
                location: r.get(3)?, notes: r.get(4)?, verified: r.get::<_, i32>(5)? != 0,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_estate_document(
        &self,
        id: Option<&str>,
        title: &str,
        category: &str,
        location: &str,
        notes: &str,
        verified: bool,
    ) -> Result<String> {
        let t = title.trim();
        if t.is_empty() {
            return Err(LedgerError::InvalidInput("Document title is required.".into()));
        }
        let doc_id = id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        self.conn.execute(
            "INSERT INTO estate_documents (id, title, category, location, notes, verified)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               category = excluded.category,
               location = excluded.location,
               notes = excluded.notes,
               verified = excluded.verified",
            params![doc_id, t, category.trim(), location.trim(), notes.trim(), if verified { 1 } else { 0 }],
        )?;
        Ok(doc_id)
    }

    pub fn delete_estate_document(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM estate_documents WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn list_allocation_targets(&self) -> Result<HashMap<String, f64>> {
        let mut stmt = self.conn.prepare("SELECT asset_class, target_pct FROM allocation_targets")?;
        let mut map = HashMap::new();
        for r in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?)))? {
            let (k, v) = r?;
            map.insert(k, v);
        }
        Ok(map)
    }

    pub fn upsert_allocation_target(&self, asset_class: &str, target_pct: f64) -> Result<()> {
        let ac = asset_class.trim();
        if ac.is_empty() {
            return Err(LedgerError::InvalidInput("Asset class cannot be empty.".into()));
        }
        let pct = target_pct.clamp(0.0, 100.0);
        self.conn.execute(
            "INSERT INTO allocation_targets (asset_class, target_pct) VALUES (?1, ?2)
             ON CONFLICT(asset_class) DO UPDATE SET target_pct = excluded.target_pct",
            params![ac, pct],
        )?;
        Ok(())
    }

    pub fn delete_allocation_target(&self, asset_class: &str) -> Result<()> {
        self.conn.execute("DELETE FROM allocation_targets WHERE asset_class = ?1", params![asset_class.trim()])?;
        Ok(())
    }

    pub fn get_ytd_realized_gains(&self) -> Result<(Decimal, Decimal)> {
        let year_prefix = format!("{}-%", Utc::now().format("%Y"));
        let mut stmt = self.conn.prepare(
            "SELECT l.realized_gain, l.is_long_term
             FROM lot_disposals l
             LEFT JOIN accounts a ON a.id = l.account_id
             WHERE l.disposed_date LIKE ?1
               AND COALESCE(a.tax_bucket, 'Taxable') = 'Taxable'",
        )?;
        let mut st = Decimal::ZERO;
        let mut lt = Decimal::ZERO;
        for row in stmt.query_map(params![&year_prefix], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1)?)))? {
            let (g_s, is_lt) = row?;
            let g = Decimal::from_str(&g_s).unwrap_or(Decimal::ZERO);
            if is_lt != 0 { lt += g; } else { st += g; }
        }
        Ok((st, lt))
    }

    pub fn list_net_worth_history(&self) -> Result<Vec<NetWorthSnapshot>> {
        let mut stmt = self.conn.prepare("SELECT date, total_assets, total_liabilities, net_worth, liquid_net_worth FROM net_worth_snapshots ORDER BY date ASC")?;
        let rows = stmt.query_map([], |r| {
            Ok(NetWorthSnapshot {
                date: r.get(0)?,
                total_assets: Decimal::from_str(&r.get::<_, String>(1)?).unwrap_or(Decimal::ZERO),
                total_liabilities: Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                net_worth: Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                liquid_net_worth: Decimal::from_str(&r.get::<_, String>(4)?).unwrap_or(Decimal::ZERO),
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn get_command_center_summary(&self, owner_filter: Option<&str>) -> Result<CommandCenterSummary> {
        let tree = self.get_account_tree(false, owner_filter)?;
        let balance_sheet_tree: Vec<AccountTreeNode> = tree
            .iter()
            .filter(|n| matches!(n.account.account_type, AccountType::Asset | AccountType::Liability))
            .cloned()
            .collect();

        let mut total_assets = Decimal::ZERO;
        let mut total_liabilities = Decimal::ZERO;
        let mut liquid_assets = Decimal::ZERO;
        let mut illiquid_assets = Decimal::ZERO;
        let mut liquid_cash = Decimal::ZERO;
        let mut invested_assets = Decimal::ZERO;

        for n in &balance_sheet_tree {
            if !n.has_children {
                if n.account.account_type == AccountType::Asset {
                    let val = n.usd_rolled_up_balance;
                    total_assets += val;
                    if n.account.is_liquid {
                        liquid_assets += val;
                    } else {
                        illiquid_assets += val;
                    }
                    if n.account.asset_category == "Cash" {
                        liquid_cash += val;
                    } else if n.account.asset_category == "Investments" {
                        invested_assets += val;
                    }
                } else if n.account.account_type == AccountType::Liability {
                    total_liabilities += n.usd_rolled_up_balance.abs();
                }
            }
        }

        let net_worth = (total_assets - total_liabilities).round_dp(2);
        let liquid_net_worth = (liquid_assets - total_liabilities).round_dp(2);
        let illiquid_net_worth = illiquid_assets.round_dp(2);

        let total_a_f = total_assets.to_f64().unwrap_or(1.0).max(1.0);
        let debt_to_asset_pct = ((total_liabilities.to_f64().unwrap_or(0.0) / total_a_f) * 1000.0).round() / 10.0;

        // Spending breakdown: only include Expense accounts for the current period (current month, falling back to 90d)
        let fx_rates = self.load_fx_rates_map();
        let fx_history = self.load_fx_history_map();
        let month_start = Utc::now().date_naive().format("%Y-%m-01").to_string();
        let cutoff_90_spend = (Utc::now().date_naive() - Duration::days(90)).format("%Y-%m-%d").to_string();
        let collect_expense_splits = |since_date: &str| -> Result<HashMap<String, Decimal>> {
            let mut totals: HashMap<String, Decimal> = HashMap::new();
            let mut stmt = self.conn.prepare(
                "SELECT a.name, a.currency, s.amount, t.date FROM splits s JOIN transactions t ON t.id = s.transaction_id JOIN accounts a ON a.id = s.account_id WHERE a.account_type = 'Expense' AND t.date >= ?1",
            )?;
            let rows = stmt.query_map(params![since_date], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for (name, cur, amt_s, dt) in rows.flatten() {
                let raw = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
                if raw > Decimal::ZERO {
                    let usd = Self::convert_with_fx_cache(raw, &cur, &dt, &fx_rates, &fx_history);
                    *totals.entry(name).or_insert(Decimal::ZERO) += usd;
                }
            }
            Ok(totals)
        };
        let mut spend_totals = collect_expense_splits(&month_start)?;
        if spend_totals.is_empty() {
            spend_totals = collect_expense_splits(&cutoff_90_spend)?;
        }
        let total_spend: Decimal = spend_totals.values().copied().sum();
        let total_spend_f = total_spend.to_f64().unwrap_or(1.0).max(1.0);
        let mut category_breakdown: Vec<CategoryBreakdown> = spend_totals
            .into_iter()
            .filter(|(_, amt)| *amt > Decimal::ZERO)
            .map(|(category, amount)| {
                let pct = ((amount.to_f64().unwrap_or(0.0) / total_spend_f) * 1000.0).round() / 10.0;
                CategoryBreakdown { category, amount: amount.round_dp(2), pct }
            })
            .collect();
        category_breakdown.sort_by(|a, b| b.amount.cmp(&a.amount));

        // Savings rate & emergency runway from recurring bills, falling back to 90-day actual ledger burn
        let bills = self.list_recurring_bills()?;
        // v2.6.0 (gap #2): income/spend math in exact Decimal; convert once at display fields.
        let monthly_income_d: Decimal = bills.iter().filter(|b| b.is_income).map(|b| b.amount * (Decimal::from(30) / Decimal::from(b.cadence_days.max(1)))).sum();
        let mut monthly_spend_d: Decimal = bills.iter().filter(|b| !b.is_income).map(|b| b.amount * (Decimal::from(30) / Decimal::from(b.cadence_days.max(1)))).sum();
        if monthly_spend_d <= Decimal::new(1, 2) {
            let cutoff_90 = (Utc::now().date_naive() - Duration::days(90)).format("%Y-%m-%d").to_string();
            let mut exp_stmt = self.conn.prepare(
                "SELECT a.currency, s.amount, t.date FROM splits s JOIN transactions t ON t.id = s.transaction_id JOIN accounts a ON a.id = s.account_id WHERE a.account_type = 'Expense' AND t.date >= ?1",
            )?;
            let exp_90: Decimal = exp_stmt
                .query_map(params![cutoff_90], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?
                .flatten()
                .map(|(cur, amt_s, dt)| {
                    let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO).abs();
                    Self::convert_with_fx_cache(amt, &cur, &dt, &fx_rates, &fx_history)
                })
                .sum();
            monthly_spend_d = exp_90 / Decimal::from(3);
        }
        // Display fields stay f64 (UI/API); compute exactly, round once at the boundary.
        let savings_rate_pct = if monthly_income_d > Decimal::ZERO {
            (((monthly_income_d - monthly_spend_d) / monthly_income_d) * Decimal::from(1000)).round().to_f64().unwrap_or(0.0) / 10.0
        } else {
            0.0
        };
        let emergency_runway_months = if monthly_spend_d > Decimal::new(1, 2) {
            ((liquid_cash / monthly_spend_d) * Decimal::from(10)).round().to_f64().unwrap_or(0.0) / 10.0
        } else {
            0.0
        };

        let (ytd_st, ytd_lt) = self.get_ytd_realized_gains()?;
        let net_worth_history = self.list_net_worth_history()?;

        // Action Inbox (Screener + Watchlist Price Alerts + TLH Radar + Anomalies)
        let mut action_inbox = self.evaluate_alerts().unwrap_or_default();
        for anom in self.detect_anomalies_and_duplicates().unwrap_or_default() {
            action_inbox.push(anom);
        }
        for w in self.list_watchlist()?.into_iter().filter(|w| w.alert_triggered) {
            action_inbox.push(ActionItem {
                severity: "alpha".into(),
                category: "Price Alert".into(),
                title: format!("{} hit buy target (${} ≤ ${})", w.ticker, w.current_price, w.target_buy_price),
                detail: w.notes,
                target_hub: "portfolio".into(),
                target_id: Some(w.ticker),
            });
        }
        for cand in self.list_screener_results()?.into_iter().filter(|c| c.signal == "Strong Buy").take(2) {
            action_inbox.push(ActionItem {
                severity: "alpha".into(),
                category: "Screener".into(),
                title: format!("{} rated Strong Buy (Score {:.1})", cand.ticker, cand.total_score),
                detail: cand.rationale,
                target_hub: "portfolio".into(),
                target_id: Some(cand.ticker),
            });
        }
        for h in self.list_holdings()?.into_iter().filter(|h| h.tax_bucket == TaxBucket::Taxable && h.unrealized_gain < Decimal::from(-1000)) {
            action_inbox.push(ActionItem {
                severity: "warning".into(),
                category: "TLH Radar".into(),
                title: format!("Tax-Loss Harvest opportunity in {}", h.ticker),
                detail: format!("Unrealized loss of ${} in {}. Swap to non-identical ETF to preserve exposure.", h.unrealized_gain.abs(), h.account_name),
                target_hub: "portfolio".into(),
                target_id: Some(h.ticker),
            });
        }
        let dismissed: HashSet<String> = self
            .list_dismissed_action_alerts()
            .unwrap_or_default()
            .into_iter()
            .collect();
        if !dismissed.is_empty() {
            action_inbox.retain(|item| !dismissed.contains(&Self::action_alert_key(item)));
        }

        Ok(CommandCenterSummary {
            total_assets: total_assets.round_dp(2),
            total_liabilities: total_liabilities.round_dp(2),
            net_worth,
            liquid_net_worth,
            illiquid_net_worth,
            liquid_cash: liquid_cash.round_dp(2),
            invested_assets: invested_assets.round_dp(2),
            savings_rate_pct,
            debt_to_asset_pct,
            emergency_runway_months,
            ytd_realized_st: ytd_st.round_dp(2),
            ytd_realized_lt: ytd_lt.round_dp(2),
            balance_sheet_tree,
            category_breakdown,
            net_worth_history,
            action_inbox,
        })
    }

    fn pack_receipts_tar_gz(receipts_dir: &Path, dest_tgz: &Path) -> Result<usize> {
        if !receipts_dir.exists() {
            return Ok(0);
        }
        let mut files = Vec::new();
        for entry in std::fs::read_dir(receipts_dir)? {
            let Ok(e) = entry else { continue };
            let p = e.path();
            if p.is_file() {
                files.push(p);
            }
        }
        if files.is_empty() {
            return Ok(0);
        }
        let f = std::fs::File::create(dest_tgz)?;
        crate::restrict_file_perms(dest_tgz);
        let mut gz = flate2::write::GzEncoder::new(f, flate2::Compression::default());
        use std::io::Write;
        for p in &files {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("receipt");
            let data = std::fs::read(p)?;
            let mut hdr = [0u8; 512];
            let name_bytes = name.as_bytes();
            let copy_len = name_bytes.len().min(99);
            hdr[..copy_len].copy_from_slice(&name_bytes[..copy_len]);
            hdr[100..108].copy_from_slice(b"0000644\0");
            hdr[108..116].copy_from_slice(b"0000000\0");
            hdr[116..124].copy_from_slice(b"0000000\0");
            let size_str = format!("{:011o}\0", data.len());
            hdr[124..136].copy_from_slice(size_str.as_bytes());
            hdr[136..148].copy_from_slice(b"00000000000\0");
            hdr[148..156].copy_from_slice(b"        ");
            hdr[156] = b'0';
            hdr[257..263].copy_from_slice(b"ustar\0");
            hdr[263..265].copy_from_slice(b"00");
            let csum: u32 = hdr.iter().map(|&b| b as u32).sum();
            let csum_str = format!("{:06o}\0 ", csum);
            hdr[148..156].copy_from_slice(csum_str.as_bytes());
            gz.write_all(&hdr)?;
            gz.write_all(&data)?;
            let pad = (512 - (data.len() % 512)) % 512;
            if pad > 0 {
                gz.write_all(&vec![0u8; pad])?;
            }
        }
        gz.write_all(&[0u8; 1024])?;
        gz.finish()?;
        Ok(files.len())
    }

    fn unpack_receipts_tar_gz(src_tgz: &Path, receipts_dir: &Path) -> Result<usize> {
        if !src_tgz.exists() {
            return Ok(0);
        }
        std::fs::create_dir_all(receipts_dir)?;
        let f = std::fs::File::open(src_tgz)?;
        const MAX_UNCOMPRESSED_BYTES: u64 = 256 * 1024 * 1024;
        use std::io::Read;
        let mut gz = flate2::read::GzDecoder::new(f).take(MAX_UNCOMPRESSED_BYTES + 1);
        let mut buf = Vec::new();
        gz.read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_UNCOMPRESSED_BYTES {
            return Err(LedgerError::InvalidInput("Receipts archive exceeds 256 MiB safety limit.".into()));
        }
        let mut pos = 0usize;
        let mut count = 0usize;
        while pos + 512 <= buf.len() {
            let hdr = &buf[pos..pos + 512];
            pos += 512;
            if hdr.iter().all(|&b| b == 0) {
                break;
            }
            let name_end = hdr[..100].iter().position(|&b| b == 0).unwrap_or(100);
            let raw_name = String::from_utf8_lossy(&hdr[..name_end]).to_string();
            let safe_name = raw_name
                .rsplit(['/', '\\'])
                .next()
                .filter(|n| !n.is_empty() && *n != "." && *n != "..")
                .unwrap_or("receipt")
                .replace(':', "_");
            let size_s = String::from_utf8_lossy(&hdr[124..136]).trim_matches(|c| c == '\0' || c == ' ').to_string();
            let sz = usize::from_str_radix(&size_s, 8).unwrap_or(0);
            if pos + sz > buf.len() {
                break;
            }
            let out_path = receipts_dir.join(safe_name);
            crate::restrict_dir_perms(receipts_dir);
            std::fs::write(&out_path, &buf[pos..pos + sz])?;
            crate::restrict_file_perms(&out_path);
            count += 1;
            let rem = sz % 512;
            pos += sz + if rem == 0 { 0 } else { 512 - rem };
        }
        Ok(count)
    }

    /// Removes a temporary SQLite snapshot file (and any WAL/SHM sidecars) on drop.
    fn export_postgres_snapshot_to_sqlite(&mut self, tmp_path: &Path) -> Result<()> {
        if let Some(parent) = tmp_path.parent() {
            std::fs::create_dir_all(parent)?;
            crate::restrict_dir_perms(parent);
        }
        let mut dst_db = Database::open(tmp_path)?;
        crate::restrict_file_perms(tmp_path);
        let opts = crate::migrate_db::MigrationOptions {
            force_overwrite: true,
            backup_dir: None,
        };
        crate::migrate_db::migrate_database(&mut self.conn, &mut dst_db.conn, &opts)?;
        let _ = dst_db.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        drop(dst_db);
        crate::restrict_file_perms(tmp_path);
        Ok(())
    }

    pub fn backup_to_directory<P: AsRef<Path>>(&mut self, dir: P, keep_latest: usize) -> Result<PathBuf> {
        struct TempFileGuard(PathBuf);
        impl Drop for TempFileGuard {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
                let _ = std::fs::remove_file(format!("{}-wal", self.0.display()));
                let _ = std::fs::remove_file(format!("{}-shm", self.0.display()));
            }
        }

        std::fs::create_dir_all(&dir)?;
        crate::restrict_dir_perms(dir.as_ref());
        let stamp = Utc::now().format("%Y%m%d_%H%M%S");
        let dest = dir.as_ref().join(format!("mimirwell_backup_{stamp}.db"));
        if self.is_postgres() {
            let stage = Self::private_staging_dir()?;
            let tmp_db = stage.join(format!("mw_pg_bak_{}.db", Uuid::new_v4()));
            let _guard = TempFileGuard(tmp_db.clone());
            self.export_postgres_snapshot_to_sqlite(&tmp_db)?;
            if std::fs::rename(&tmp_db, &dest).is_err() {
                std::fs::copy(&tmp_db, &dest)?;
            }
        } else {
            let sql = format!("VACUUM INTO '{}'", dest.to_string_lossy().replace('\'', "''"));
            self.conn.execute(&sql, [])?;
        }
        crate::restrict_file_perms(&dest);

        // Bundle receipt attachments alongside DB snapshot
        let receipts_dir = crate::default_receipts_dir();
        let receipts_tgz = dir.as_ref().join(format!("mimirwell_receipts_{stamp}.tar.gz"));
        let _ = Self::pack_receipts_tar_gz(&receipts_dir, &receipts_tgz);

        let mut backups: Vec<PathBuf> = std::fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("mimirwell_backup_") && n.ends_with(".db"))
                    .unwrap_or(false)
            })
            .collect();
        backups.sort();
        if backups.len() > keep_latest {
            let remove_count = backups.len() - keep_latest;
            for old in backups.into_iter().take(remove_count) {
                if let Some(fname) = old.file_name().and_then(|n| n.to_str()) {
                    let tgz_name = fname.replace("mimirwell_backup_", "mimirwell_receipts_").replace(".db", ".tar.gz");
                    let _ = std::fs::remove_file(dir.as_ref().join(tgz_name));
                }
                let _ = std::fs::remove_file(old);
            }
        }
        Ok(dest)
    }

    pub fn restore_from_backup<P: AsRef<Path>>(&mut self, backup_path: P) -> Result<String> {
        let p = backup_path.as_ref();
        if !p.exists() {
            return Err(LedgerError::InvalidInput(format!("Backup file not found: {}", p.display())));
        }
        let src = Connection::open(p)?;
        let acct_check: i64 = src
            .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='accounts'", [], |r| r.get(0))
            .unwrap_or(0);
        if acct_check == 0 {
            return Err(LedgerError::InvalidInput("Selected file is not a valid MimirWell SQLite backup.".into()));
        }
        let restore_summary = if self.is_postgres() {
            let mut src_conn = crate::db_conn::DbConn::Sqlite(src);
            let opts = crate::migrate_db::MigrationOptions {
                force_overwrite: true,
                backup_dir: None,
            };
            let report = crate::migrate_db::migrate_database(&mut src_conn, &mut self.conn, &opts)?;
            format!(
                " ({} rows verified across {} tables)",
                report.total_rows_copied,
                report.tables_copied.len()
            )
        } else {
            {
                let dst = self.conn.as_sqlite_mut()?;
                let backup = rusqlite::backup::Backup::new(&src, dst)?;
                backup.run_to_completion(100, std::time::Duration::from_millis(5), None)?;
            }
            let _ = self.conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA wal_checkpoint(TRUNCATE);");
            self.init_schema()?;
            String::new()
        };

        let mut receipts_note = String::new();
        if let (Some(parent), Some(fname)) = (p.parent(), p.file_name().and_then(|n| n.to_str())) {
            let tgz_name = fname.replace("mimirwell_backup_", "mimirwell_receipts_").replace(".db", ".tar.gz");
            let tgz_path = parent.join(tgz_name);
            if tgz_path.exists() {
                let receipts_dir = crate::default_receipts_dir();
                if let Ok(n) = Self::unpack_receipts_tar_gz(&tgz_path, &receipts_dir) {
                    if n > 0 {
                        receipts_note = format!(" (+ {n} receipt file(s))");
                    }
                }
            }
        }
        Ok(format!(
            "Database restored cleanly from {}{}{}",
            p.display(),
            receipts_note,
            restore_summary
        ))
    }

    fn hmac_sha256(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
        let mut ipad = [0x36u8; 64];
        let mut opad = [0x5cu8; 64];
        for i in 0..32 {
            ipad[i] ^= key[i];
            opad[i] ^= key[i];
        }
        let mut inner = Vec::with_capacity(64 + data.len());
        inner.extend_from_slice(&ipad);
        inner.extend_from_slice(data);
        let h_in = Self::sha256_bytes(&inner);
        let mut outer = Vec::with_capacity(96);
        outer.extend_from_slice(&opad);
        outer.extend_from_slice(&h_in);
        Self::sha256_bytes(&outer)
    }

    fn xor_ctr_stream(enc_key: &[u8; 32], data: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(data.len());
        for (block_idx, chunk) in data.chunks(32).enumerate() {
            let mut blk_in = [0u8; 40];
            blk_in[..32].copy_from_slice(enc_key);
            blk_in[32..].copy_from_slice(&(block_idx as u64).to_le_bytes());
            let ks = Self::sha256_bytes(&blk_in);
            for (b, k) in chunk.iter().zip(ks.iter()) {
                out.push(b ^ k);
            }
        }
        out
    }

    fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        let mut diff = 0u8;
        for (x, y) in a.iter().zip(b.iter()) {
            diff |= x ^ y;
        }
        diff == 0
    }

    fn pbkdf2_hmac_sha256(pass: &[u8], salt: &[u8], rounds: usize) -> [u8; 32] {
        // PBKDF2-HMAC-SHA256 (32-byte key output = single block)
        let mut key_block = [0u8; 32];
        if pass.len() <= 32 {
            key_block[..pass.len()].copy_from_slice(pass);
        } else {
            key_block = Self::sha256_bytes(pass);
        }
        let mut s_blk = Vec::with_capacity(salt.len() + 4);
        s_blk.extend_from_slice(salt);
        s_blk.extend_from_slice(&1u32.to_be_bytes());
        let mut u = Self::hmac_sha256(&key_block, &s_blk);
        let mut acc = u;
        for _ in 1..rounds {
            u = Self::hmac_sha256(&key_block, &u);
            for (dst, src) in acc.iter_mut().zip(u.iter()) {
                *dst ^= *src;
            }
        }
        acc
    }

    fn local_vault_key() -> [u8; 32] {
        let app_dir = crate::default_data_dir();
        let key_path = app_dir.join(".vault.key");
        if let Ok(bytes) = std::fs::read(&key_path) {
            if bytes.len() >= 32 {
                let mut out = [0u8; 32];
                out.copy_from_slice(&bytes[..32]);
                crate::restrict_file_perms(&key_path);
                return out;
            }
        }
        let _ = std::fs::create_dir_all(&app_dir);
        crate::restrict_dir_perms(&app_dir);
        let key = crate::crypto_v2::generate_random_key_32().unwrap_or_else(|_| {
            let mut raw = [0u8; 32];
            let u1 = Uuid::new_v4();
            let u2 = Uuid::new_v4();
            raw[..16].copy_from_slice(u1.as_bytes());
            raw[16..].copy_from_slice(u2.as_bytes());
            Self::sha256_bytes(&raw)
        });
        let _ = std::fs::write(&key_path, key);
        crate::restrict_file_perms(&key_path);
        key
    }

    fn hex_encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn hex_decode(hex: &str) -> Option<Vec<u8>> {
        if !hex.len().is_multiple_of(2) {
            return None;
        }
        let mut out = Vec::with_capacity(hex.len() / 2);
        for i in (0..hex.len()).step_by(2) {
            let b = u8::from_str_radix(&hex[i..i + 2], 16).ok()?;
            out.push(b);
        }
        Some(out)
    }

    fn seal_secret_value(plain: &str) -> String {
        let trimmed = plain.trim();
        if trimmed.is_empty()
            || trimmed.starts_with(crate::crypto_v2::SEAL_PREFIX_V2)
            || trimmed.starts_with("enc1:")
        {
            return trimmed.to_string();
        }
        let master = Self::local_vault_key();
        if let Ok(sealed) = crate::crypto_v2::seal_secret_v2(&master, trimmed) {
            return sealed;
        }
        let salt = *Uuid::new_v4().as_bytes();
        let mut enc_in = Vec::with_capacity(32 + 16 + 4);
        enc_in.extend_from_slice(&master);
        enc_in.extend_from_slice(&salt);
        enc_in.extend_from_slice(b"SEC1");
        let enc_key = Self::sha256_bytes(&enc_in);
        let ct = Self::xor_ctr_stream(&enc_key, trimmed.as_bytes());
        let mut mac_payload = Vec::with_capacity(16 + ct.len());
        mac_payload.extend_from_slice(&salt);
        mac_payload.extend_from_slice(&ct);
        let mac = Self::hmac_sha256(&master, &mac_payload);
        format!("enc1:{}:{}:{}", Self::hex_encode(&salt), Self::hex_encode(&ct), Self::hex_encode(&mac))
    }

    fn unseal_secret_value(stored: &str) -> String {
        if stored.starts_with(crate::crypto_v2::SEAL_PREFIX_V2) {
            let master = Self::local_vault_key();
            return crate::crypto_v2::unseal_secret_v2(&master, stored).unwrap_or_default();
        }
        let Some(rest) = stored.strip_prefix("enc1:") else {
            return stored.to_string();
        };
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() != 3 {
            return String::new();
        }
        let (Some(salt), Some(ct), Some(mac)) = (
            Self::hex_decode(parts[0]),
            Self::hex_decode(parts[1]),
            Self::hex_decode(parts[2]),
        ) else {
            return String::new();
        };
        let master = Self::local_vault_key();
        let mut mac_payload = Vec::with_capacity(salt.len() + ct.len());
        mac_payload.extend_from_slice(&salt);
        mac_payload.extend_from_slice(&ct);
        let expected_mac = Self::hmac_sha256(&master, &mac_payload);
        if !Self::constant_time_eq(&expected_mac, &mac) {
            return String::new();
        }
        let mut enc_in = Vec::with_capacity(32 + salt.len() + 4);
        enc_in.extend_from_slice(&master);
        enc_in.extend_from_slice(&salt);
        enc_in.extend_from_slice(b"SEC1");
        let enc_key = Self::sha256_bytes(&enc_in);
        let pt = Self::xor_ctr_stream(&enc_key, &ct);
        String::from_utf8(pt).unwrap_or_default()
    }

    fn private_staging_dir() -> Result<PathBuf> {
        let app_dir = crate::default_data_dir();
        let base = if app_dir == Path::new(".").join("mimirwell") {
            std::env::temp_dir().join("mimirwell_private_stage")
        } else {
            app_dir.join(".tmp_stage")
        };
        std::fs::create_dir_all(&base)?;
        crate::restrict_dir_perms(&base);
        Ok(base)
    }

    fn derive_enc_mac_keys(salt: &[u8; 16], passphrase: &str) -> ([u8; 32], [u8; 32]) {
        let k = Self::pbkdf2_hmac_sha256(passphrase.as_bytes(), salt, 100_000);
        let mut enc_in = [0u8; 36];
        enc_in[..32].copy_from_slice(&k);
        enc_in[32..].copy_from_slice(b"ENC1");
        let enc_key = Self::sha256_bytes(&enc_in);

        let mut mac_in = [0u8; 36];
        mac_in[..32].copy_from_slice(&k);
        mac_in[32..].copy_from_slice(b"MAC1");
        let mac_key = Self::sha256_bytes(&mac_in);
        (enc_key, mac_key)
    }

    fn derive_enc_mac_keys_legacy_v1(salt: &[u8; 16], passphrase: &str) -> ([u8; 32], [u8; 32]) {
        let mut seed = Vec::with_capacity(16 + 1 + passphrase.len());
        seed.extend_from_slice(salt);
        seed.push(b':');
        seed.extend_from_slice(passphrase.as_bytes());
        let mut k = Self::sha256_bytes(&seed);
        for _ in 0..100_000 {
            k = Self::sha256_bytes(&k);
        }
        let mut enc_in = [0u8; 36];
        enc_in[..32].copy_from_slice(&k);
        enc_in[32..].copy_from_slice(b"ENC1");
        let enc_key = Self::sha256_bytes(&enc_in);

        let mut mac_in = [0u8; 36];
        mac_in[..32].copy_from_slice(&k);
        mac_in[32..].copy_from_slice(b"MAC1");
        let mac_key = Self::sha256_bytes(&mac_in);
        (enc_key, mac_key)
    }

    /// Exports an authenticated, gzip-compressed, passphrase-encrypted `.mwbak` archive (SQLite + receipts).
    pub fn export_encrypted_backup<P: AsRef<Path>>(&mut self, dest_path: P, passphrase: &str) -> Result<String> {
        struct TempFileGuard(PathBuf);
        impl Drop for TempFileGuard {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
                let _ = std::fs::remove_file(format!("{}-wal", self.0.display()));
                let _ = std::fs::remove_file(format!("{}-shm", self.0.display()));
            }
        }

        let trimmed = passphrase.trim();
        if trimmed.len() < 4 {
            return Err(LedgerError::InvalidInput("Passphrase must be at least 4 characters.".into()));
        }
        let stage = Self::private_staging_dir()?;
        let tmp_db = stage.join(format!("mw_enc_{}.db", Uuid::new_v4()));
        let tmp_tgz = stage.join(format!("mw_rec_{}.tar.gz", Uuid::new_v4()));
        let _tmp_db_guard = TempFileGuard(tmp_db.clone());
        let _tmp_tgz_guard = TempFileGuard(tmp_tgz.clone());

        let raw_db = if self.is_postgres() {
            self.export_postgres_snapshot_to_sqlite(&tmp_db)?;
            std::fs::read(&tmp_db)?
        } else {
            let sql = format!("VACUUM INTO '{}'", tmp_db.to_string_lossy().replace('\'', "''"));
            self.conn.execute(&sql, [])?;
            crate::restrict_file_perms(&tmp_db);
            std::fs::read(&tmp_db)?
        };

        let receipts_dir = crate::default_receipts_dir();
        let _ = Self::pack_receipts_tar_gz(&receipts_dir, &tmp_tgz);
        let receipts_tgz = std::fs::read(&tmp_tgz).unwrap_or_default();
        let _ = std::fs::remove_file(&tmp_tgz);

        use std::io::Write;
        let mut inner_bundle = Vec::with_capacity(8 + raw_db.len() + receipts_tgz.len());
        inner_bundle.extend_from_slice(&(raw_db.len() as u64).to_le_bytes());
        inner_bundle.extend_from_slice(&raw_db);
        inner_bundle.extend_from_slice(&receipts_tgz);

        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&inner_bundle)?;
        let compressed = gz.finish()?;

        let salt = *Uuid::new_v4().as_bytes();
        let (enc_key, mac_key) = Self::derive_enc_mac_keys(&salt, trimmed);
        let ct = Self::xor_ctr_stream(&enc_key, &compressed);

        let mut mac_payload = Vec::with_capacity(6 + 16 + ct.len());
        mac_payload.extend_from_slice(b"MWBAK2");
        mac_payload.extend_from_slice(&salt);
        mac_payload.extend_from_slice(&ct);
        let tag = Self::hmac_sha256(&mac_key, &mac_payload);

        let mut file_bytes = Vec::with_capacity(mac_payload.len() + 32);
        file_bytes.extend_from_slice(&mac_payload);
        file_bytes.extend_from_slice(&tag);
        std::fs::write(dest_path.as_ref(), file_bytes)?;
        crate::restrict_file_perms(dest_path.as_ref());
        Ok(format!("Encrypted backup (DB + receipts) written to {}", dest_path.as_ref().display()))
    }

    /// Verifies HMAC, decrypts, decompresses, and atomically restores an `.mwbak` encrypted backup (`MWBAK2` or legacy `MWBAK1`).
    pub fn restore_encrypted_backup<P: AsRef<Path>>(&mut self, src_path: P, passphrase: &str) -> Result<String> {
        let bytes = std::fs::read(src_path.as_ref())?;
        if bytes.len() < 6 + 16 + 32 || (&bytes[..6] != b"MWBAK2" && &bytes[..6] != b"MWBAK1") {
            return Err(LedgerError::InvalidInput("Invalid encrypted backup header (expected .mwbak MWBAK2/MWBAK1).".into()));
        }
        let is_v2 = &bytes[..6] == b"MWBAK2";
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[6..22]);
        let ct = &bytes[22..bytes.len() - 32];
        let tag = &bytes[bytes.len() - 32..];
        let trimmed = passphrase.trim();
        let (enc_key, mac_key) = if is_v2 {
            Self::derive_enc_mac_keys(&salt, trimmed)
        } else {
            Self::derive_enc_mac_keys_legacy_v1(&salt, trimmed)
        };
        let calc_tag = Self::hmac_sha256(&mac_key, &bytes[..bytes.len() - 32]);
        if !Self::constant_time_eq(&calc_tag, tag) {
            return Err(LedgerError::InvalidInput("Wrong passphrase or corrupted encrypted backup.".into()));
        }
        let compressed = Self::xor_ctr_stream(&enc_key, ct);
        const MAX_BACKUP_UNCOMPRESSED_BYTES: u64 = 512 * 1024 * 1024;
        use std::io::Read;
        let mut gz = flate2::read::GzDecoder::new(&compressed[..]).take(MAX_BACKUP_UNCOMPRESSED_BYTES + 1);
        let mut payload = Vec::new();
        gz.read_to_end(&mut payload)?;
        if payload.len() as u64 > MAX_BACKUP_UNCOMPRESSED_BYTES {
            return Err(LedgerError::InvalidInput("Encrypted backup payload exceeds 512 MiB safety limit.".into()));
        }

        let (raw_db, receipts_tgz): (&[u8], &[u8]) = if is_v2 {
            if payload.len() < 8 {
                return Err(LedgerError::InvalidInput("Truncated MWBAK2 payload.".into()));
            }
            let db_len = u64::from_le_bytes(payload[..8].try_into().unwrap_or([0; 8])) as usize;
            if 8 + db_len > payload.len() {
                return Err(LedgerError::InvalidInput("Corrupted MWBAK2 length prefix.".into()));
            }
            (&payload[8..8 + db_len], &payload[8 + db_len..])
        } else {
            (&payload[..], &[])
        };

        struct TempFileGuard(PathBuf);
        impl Drop for TempFileGuard {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
                let _ = std::fs::remove_file(format!("{}-wal", self.0.display()));
                let _ = std::fs::remove_file(format!("{}-shm", self.0.display()));
            }
        }

        let stage = Self::private_staging_dir()?;
        let tmp_db = stage.join(format!("mw_dec_{}.db", Uuid::new_v4()));
        let _tmp_db_guard = TempFileGuard(tmp_db.clone());
        std::fs::write(&tmp_db, raw_db)?;
        crate::restrict_file_perms(&tmp_db);
        let res = self.restore_from_backup(&tmp_db);

        if res.is_ok() && !receipts_tgz.is_empty() {
            let tmp_tgz = stage.join(format!("mw_dec_rec_{}.tar.gz", Uuid::new_v4()));
            if std::fs::write(&tmp_tgz, receipts_tgz).is_ok() {
                crate::restrict_file_perms(&tmp_tgz);
                let receipts_dir = crate::default_receipts_dir();
                let _ = Self::unpack_receipts_tar_gz(&tmp_tgz, &receipts_dir);
                let _ = std::fs::remove_file(&tmp_tgz);
            }
        }
        res
    }

    /// Exports an encrypted household sync snapshot (`mimirwell_sync.mwbak`) and `sync_manifest.json`
    /// into a user-chosen sync folder (e.g. Google Drive / Syncthing).
    pub fn push_sync_snapshot<P: AsRef<Path>>(
        &mut self,
        sync_dir: P,
        passphrase: &str,
        device_name: &str,
    ) -> Result<SyncSnapshotManifest> {
        let dir = sync_dir.as_ref();
        std::fs::create_dir_all(dir)?;
        let snap_name = "mimirwell_sync.mwbak".to_string();
        let snap_path = dir.join(&snap_name);
        self.export_encrypted_backup(&snap_path, passphrase)?;

        let tx_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))
            .unwrap_or(0);
        let account_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))
            .unwrap_or(0);
        let schema_version: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap_or(24);
        let summary = self.get_command_center_summary(None)?;
        let dev = if device_name.trim().is_empty() {
            std::env::var("HOSTNAME")
                .or_else(|_| std::env::var("COMPUTERNAME"))
                .unwrap_or_else(|_| "MimirWell Desktop".to_string())
        } else {
            device_name.trim().to_string()
        };
        let manifest = SyncSnapshotManifest {
            device_name: dev,
            exported_at: Utc::now().to_rfc3339(),
            schema_version,
            tx_count,
            account_count,
            net_worth: summary.net_worth,
            snapshot_file: snap_name,
        };
        let manifest_path = dir.join("sync_manifest.json");
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| LedgerError::InvalidInput(e.to_string()))?;
        std::fs::write(&manifest_path, manifest_json)?;
        crate::restrict_file_perms(&manifest_path);
        Ok(manifest)
    }

    pub fn inspect_sync_snapshot<P: AsRef<Path>>(
        &mut self,
        sync_dir: P,
    ) -> Result<Option<SyncSnapshotManifest>> {
        let manifest_path = sync_dir.as_ref().join("sync_manifest.json");
        if !manifest_path.exists() {
            return Ok(None);
        }
        let raw = std::fs::read_to_string(&manifest_path)?;
        let manifest: SyncSnapshotManifest = serde_json::from_str(&raw)
            .map_err(|e| LedgerError::InvalidInput(e.to_string()))?;
        Ok(Some(manifest))
    }

    /// Creates a local `VACUUM INTO` safety backup before pulling and restoring the encrypted sync snapshot.
    pub fn pull_sync_snapshot<P: AsRef<Path>>(
        &mut self,
        sync_dir: P,
        passphrase: &str,
    ) -> Result<String> {
        let dir = sync_dir.as_ref();
        let snap_path = dir.join("mimirwell_sync.mwbak");
        if !snap_path.exists() {
            return Err(LedgerError::InvalidInput(format!(
                "No sync snapshot found at {}",
                snap_path.display()
            )));
        }
        let backup_dir = crate::default_data_dir().join("backups");
        let _ = std::fs::create_dir_all(&backup_dir);
        let safety_path = backup_dir.join(format!(
            "pre_sync_{}.db",
            Utc::now().format("%Y%m%d_%H%M%S")
        ));
        let vac_sql = format!(
            "VACUUM INTO '{}'",
            safety_path.to_string_lossy().replace('\'', "''")
        );
        let _ = self.conn.execute(&vac_sql, []);
        self.restore_encrypted_backup(&snap_path, passphrase)?;
        Ok(format!(
            "Synced from {} (safety backup saved to {})",
            snap_path.display(),
            safety_path.display()
        ))
    }

    /// Exports a self-contained, mobile-responsive, read-only HTML companion snapshot for offline phone/tablet viewing.
    pub fn export_mobile_companion_html<P: AsRef<Path>>(&self, dest_path: P) -> Result<String> {
        let esc = |s: &str| -> String {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
        };
        let summary = self.get_command_center_summary(None)?;
        let tree = self.get_account_tree(false, None)?;
        let txs = self.list_all_transactions(None, false, None)?;
        let props = self.list_property_assets().unwrap_or_default();
        let biz = self.get_business_summary().ok();

        let mut acct_rows = String::new();
        for node in tree.iter().filter(|n| !n.has_children) {
            acct_rows.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td class='num'>${:.2}</td></tr>",
                esc(&node.full_path),
                esc(node.account.account_type.as_str()),
                node.direct_balance
            ));
        }
        let mut tx_rows = String::new();
        for t in txs.iter().take(30) {
            let amt = t.splits.first().map(|s| s.amount).unwrap_or(Decimal::ZERO);
            tx_rows.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td class='num'>${:.2}</td></tr>",
                esc(&t.date),
                esc(&t.description),
                amt
            ));
        }
        let mut prop_rows = String::new();
        for p in &props {
            prop_rows.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td class='num'>${:.2}</td></tr>",
                esc(&p.name),
                esc(&p.property_type),
                p.current_value
            ));
        }
        let biz_section = if let Some(b) = biz {
            format!(
                "<section class='card'><h2>Business CRM &amp; AR</h2><p>Customers: <strong>{}</strong> | Active Leads: <strong>{}</strong> | Open AR: <strong>${:.2}</strong></p></section>",
                b.total_customers, b.active_leads, b.accounts_receivable
            )
        } else {
            String::new()
        };

        let html = format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>MimirWell Companion Snapshot</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; margin: 0; padding: 16px; background: #0f172a; color: #e2e8f0; }}
  .wrap {{ max-width: 720px; margin: 0 auto; }}
  h1 {{ font-size: 20px; margin: 0 0 4px 0; }}
  .sub {{ font-size: 12px; color: #94a3b8; margin-bottom: 16px; }}
  .kpis {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 10px; margin-bottom: 16px; }}
  .kpi {{ background: #1e293b; border: 1px solid #334155; border-radius: 10px; padding: 12px; }}
  .kpi .lbl {{ font-size: 11px; color: #94a3b8; text-transform: uppercase; }}
  .kpi .val {{ font-size: 18px; font-weight: 700; margin-top: 4px; }}
  .card {{ background: #1e293b; border: 1px solid #334155; border-radius: 10px; padding: 14px; margin-bottom: 14px; overflow-x: auto; }}
  .card h2 {{ font-size: 15px; margin: 0 0 10px 0; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 13px; }}
  th, td {{ padding: 6px 4px; border-bottom: 1px solid #334155; text-align: left; }}
  th.num, td.num {{ text-align: right; font-variant-numeric: tabular-nums; }}
</style>
</head>
<body>
<div class="wrap">
  <h1>MimirWell Read-Only Companion</h1>
  <div class="sub">Snapshot generated {now} UTC</div>
  <div class="kpis">
    <div class="kpi"><div class="lbl">Net Worth</div><div class="val">${nw:.2}</div></div>
    <div class="kpi"><div class="lbl">Liquid</div><div class="val">${liq:.2}</div></div>
    <div class="kpi"><div class="lbl">Illiquid</div><div class="val">${illiq:.2}</div></div>
    <div class="kpi"><div class="lbl">Monthly Savings Rate</div><div class="val">{sr:.1}%</div></div>
  </div>
  <section class="card">
    <h2>Active Accounts</h2>
    <table><thead><tr><th>Account</th><th>Type</th><th class="num">Balance</th></tr></thead><tbody>{acct_rows}</tbody></table>
  </section>
  {prop_section}
  {biz_section}
  <section class="card">
    <h2>Recent Transactions (Top 30)</h2>
    <table><thead><tr><th>Date</th><th>Description</th><th class="num">Amount</th></tr></thead><tbody>{tx_rows}</tbody></table>
  </section>
</div>
</body>
</html>"#,
            now = Utc::now().format("%Y-%m-%d %H:%M"),
            nw = summary.net_worth,
            liq = summary.liquid_net_worth,
            illiq = summary.illiquid_net_worth,
            sr = summary.savings_rate_pct,
            acct_rows = acct_rows,
            prop_section = if prop_rows.is_empty() {
                String::new()
            } else {
                format!("<section class='card'><h2>Property &amp; Assets</h2><table><thead><tr><th>Asset</th><th>Type</th><th class='num'>Value</th></tr></thead><tbody>{prop_rows}</tbody></table></section>")
            },
            biz_section = biz_section,
            tx_rows = tx_rows,
        );
        std::fs::write(dest_path.as_ref(), html)?;
        crate::restrict_file_perms(dest_path.as_ref());
        Ok(format!(
            "Mobile read-only HTML snapshot exported to {}",
            dest_path.as_ref().display()
        ))
    }

    pub fn seed_demo_data(&self) -> Result<()> {
        if !self.list_accounts()?.is_empty() {
            return Ok(());
        }
        let accts = vec![
            ("assets", None, "Assets", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Other", None, ""),
            ("cash", Some("assets"), "Cash & Banking", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Cash", None, ""),
            ("main_chk", Some("cash"), "Main Checking", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Cash", None, "Spouse (POD)"),
            ("hy_sav", Some("cash"), "High-Yield Savings", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Cash", None, "Spouse (POD)"),
            ("invest", Some("assets"), "Investments", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Investments", None, ""),
            ("taxable_brok", Some("invest"), "Taxable Brokerage", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Investments", None, "Spouse (TOD)"),
            ("primary_401k", Some("invest"), "Primary Traditional 401(k)", AccountType::Asset, TaxBucket::Traditional, "USD", "Primary", true, "Investments", None, "Spouse (100%)"),
            ("roth_ira", Some("invest"), "Roth IRA", AccountType::Asset, TaxBucket::Roth, "USD", "Spouse", true, "Investments", None, "Primary Doe (100%)"),
            ("real_est", Some("assets"), "Real Estate & Vehicles", AccountType::Asset, TaxBucket::Exempt, "USD", "Joint", false, "Real Estate", None, ""),
            ("primary_home", Some("real_est"), "Primary Residence", AccountType::Asset, TaxBucket::Exempt, "USD", "Joint", false, "Real Estate", None, "Joint Tenants w/ ROS"),
            ("veh_truck", Some("real_est"), "Midsize Truck", AccountType::Asset, TaxBucket::Exempt, "USD", "Primary", false, "Vehicles", None, ""),
            ("empty_temp", Some("cash"), "Old Unused Clearing Acct", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", true, "Cash", None, ""),
            ("liab", None, "Liabilities", AccountType::Liability, TaxBucket::Exempt, "USD", "Joint", true, "Debt", None, ""),
            ("cc_chase", Some("liab"), "Rewards Credit Card", AccountType::Liability, TaxBucket::Exempt, "USD", "Joint", true, "Debt", None, ""),
            ("home_mtg", Some("liab"), "Primary Mortgage", AccountType::Liability, TaxBucket::Exempt, "USD", "Joint", false, "Debt", Some("primary_home"), ""),
            ("inc", None, "Income", AccountType::Income, TaxBucket::Taxable, "USD", "Joint", true, "Other", None, ""),
            ("inc_div", Some("inc"), "Dividends & Interest", AccountType::Income, TaxBucket::Taxable, "USD", "Joint", true, "Other", None, ""),
            ("inc_parttime", Some("inc"), "Part-Time / Consulting Income", AccountType::Income, TaxBucket::Taxable, "USD", "Spouse", true, "Other", None, ""),
            ("exp", None, "Expenses", AccountType::Expense, TaxBucket::Exempt, "USD", "Joint", true, "Other", None, ""),
            ("exp_groc", Some("exp"), "Groceries & Dining", AccountType::Expense, TaxBucket::Exempt, "USD", "Joint", true, "Other", None, ""),
            ("exp_util", Some("exp"), "Utilities & Fiber", AccountType::Expense, TaxBucket::Exempt, "USD", "Joint", true, "Other", None, ""),
            ("eq_open", None, "Opening Balances", AccountType::Equity, TaxBucket::Exempt, "USD", "Joint", true, "Other", None, ""),
        ];

        for (id, pid, name, atype, bucket, cur, owner, liq, cat, linked, ben) in accts {
            self.upsert_account(&Account {
                id: id.into(), parent_id: pid.map(String::from), name: name.into(),
                account_type: atype, tax_bucket: bucket, currency: cur.into(), owner: owner.into(),
                is_liquid: liq, asset_category: cat.into(), linked_asset_id: linked.map(String::from),
                hidden: false, closed: false, beneficiary: ben.into(),
            })?;
        }

        let seed_txs = vec![
            ("2026-09-01", "Opening Wealth & Property Balances", vec![
                ("main_chk", "24500.00"), ("hy_sav", "62000.00"),
                ("taxable_brok", "248500.00"), ("primary_401k", "685000.00"), ("roth_ira", "195000.00"),
                ("primary_home", "540000.00"), ("veh_truck", "52000.00"),
                ("cc_chase", "-2850.00"), ("home_mtg", "-185000.00"),
                ("eq_open", "-1619150.00"),
            ]),
            ("2026-10-15", "Quarterly ETF Dividends (SCHD / VTI)", vec![("taxable_brok", "2140.00"), ("inc_div", "-2140.00")]),
            ("2026-10-20", "Local Grocery & Local Dining", vec![("exp_groc", "845.50"), ("cc_chase", "-845.50")]),
            ("2026-11-01", "Fiber Internet & Electric", vec![("exp_util", "312.40"), ("main_chk", "-312.40")]),
            ("2026-11-18", "Spouse Consulting Deposit", vec![("main_chk", "3200.00"), ("inc_parttime", "-3200.00")]),
            ("2026-12-02", "Costco & Household", vec![("exp_groc", "618.25"), ("cc_chase", "-618.25")]),
        ];

        for (date, desc, entries) in seed_txs {
            let tx_id = Uuid::new_v4().to_string();
            let splits = entries.into_iter().map(|(aid, amt)| Split {
                id: Uuid::new_v4().to_string(), transaction_id: tx_id.clone(), account_id: aid.into(),
                account_name: String::new(), amount: Decimal::from_str(amt).unwrap(),
                memo: String::new(), reconcile_state: "C".into(),
            }).collect();
            self.insert_transaction(&Transaction { id: tx_id, date: date.into(), description: desc.into(), fitid: None, splits })?;
        }

        // Holdings with Expense Ratios & Dividend Yields
        self.upsert_holding("taxable_brok", "VTI", "US Equity", "Broad Market", Decimal::from(450), Decimal::from(118000), Decimal::from(296), 0.03, 1.35)?;
        self.upsert_holding("taxable_brok", "SCHD", "Dividend Equity", "Value / Dividend", Decimal::from(900), Decimal::from(69500), Decimal::from(84), 0.06, 3.55)?;
        self.upsert_holding("taxable_brok", "INTC", "US Equity", "Semiconductors", Decimal::from(400), Decimal::from(16400), Decimal::from(24), 0.00, 0.00)?;
        self.upsert_holding("primary_401k", "FXAIX", "US Equity", "S&P 500", Decimal::from(2400), Decimal::from(410000), Decimal::from(208), 0.015, 1.30)?;
        self.upsert_holding("primary_401k", "BND", "Fixed Income", "Bonds", Decimal::from(2500), Decimal::from(188000), Decimal::from(74), 0.03, 4.10)?;
        self.upsert_holding("roth_ira", "QQQM", "US Growth", "Technology", Decimal::from(650), Decimal::from(115000), Decimal::from(218), 0.15, 0.60)?;
        self.upsert_holding("roth_ira", "VXUS", "Intl Equity", "International", Decimal::from(820), Decimal::from(48000), Decimal::from(65), 0.07, 3.10)?;

        // Target Allocation
        for (ac, pct) in [("US Equity", 45.0), ("Dividend Equity", 15.0), ("US Growth", 15.0), ("Fixed Income", 15.0), ("Intl Equity", 10.0)] {
            self.conn.execute("INSERT OR IGNORE INTO allocation_targets (asset_class, target_pct) VALUES (?1, ?2)", params![ac, pct])?;
        }

        // Market Universe
        let now = Utc::now().to_rfc3339();
        let snaps = vec![
            ("MSFT", "Microsoft Corp.", "Technology", "448.50", 32.1, 28.4, 3.4, 0.75, 25.0, 52.0, 14.2, 1.07),
            ("SCHD", "Schwab US Dividend Equity ETF", "Dividend ETF", "84.20", 15.8, 14.9, 5.8, 3.55, 48.0, 46.0, 9.5, 1.04),
            ("JNJ", "Johnson & Johnson", "Healthcare", "158.40", 15.4, 14.2, 5.1, 3.15, 47.0, 41.0, 6.2, 1.02),
            ("AVGO", "Broadcom Inc.", "Semiconductors", "184.00", 29.5, 24.8, 4.1, 1.25, 42.0, 58.0, 22.8, 1.14),
            ("XOM", "Exxon Mobil Corp.", "Energy", "118.60", 13.6, 12.9, 6.8, 3.30, 44.0, 49.0, 8.4, 1.03),
            ("O", "Realty Income Corp.", "Real Estate", "58.90", 14.5, 13.8, 6.2, 5.45, 74.0, 44.0, 5.1, 1.01),
            ("COST", "Costco Wholesale", "Consumer Staples", "925.00", 52.0, 48.0, 1.9, 0.50, 28.0, 68.0, 19.5, 1.12),
            ("V", "Visa Inc.", "Financials", "312.40", 27.2, 23.9, 4.3, 0.78, 22.0, 54.0, 15.6, 1.08),
            ("ABBV", "AbbVie Inc.", "Healthcare", "186.50", 16.2, 14.6, 5.9, 3.45, 52.0, 47.0, 11.8, 1.05),
        ];
        for (t, n, sec, p, pe, fpe, fcf, dy, pr, rsi, m6, sma) in snaps {
            self.upsert_market_snapshot(&MarketSnapshot {
                ticker: t.into(), name: n.into(), sector: sec.into(), price: Decimal::from_str(p).unwrap(),
                pe_ratio: pe, forward_pe: fpe, fcf_yield_pct: fcf, dividend_yield_pct: dy,
                payout_ratio_pct: pr, rsi_14: rsi, momentum_6m_pct: m6, sma_200_ratio: sma, updated_at: now.clone(),
            })?;
        }

        // Watchlist, Goals, Budgets, Smart Rules, Recurring Bills, Net Worth History, Estate Docs
        self.upsert_watchlist("SCHD", Decimal::from_str("85.00").unwrap(), "Add 100 shares in Taxable on dips below $85")?;
        self.upsert_watchlist("MSFT", Decimal::from_str("420.00").unwrap(), "Core growth add in Roth IRA")?;

        self.upsert_goal("12-Month Cash Reserve", "Emergency Fund", Decimal::from(90000), Decimal::from(86500), "2027-06-01", 1)?;
        self.upsert_goal("Home Renovation Fund", "Home", Decimal::from(25000), Decimal::from(14500), "2027-04-01", 2)?;
        self.upsert_goal("Travel & Vacation Fund", "Travel", Decimal::from(30000), Decimal::from(11000), "2027-10-01", 3)?;

        self.conn.execute("INSERT INTO budgets (id, account_id, monthly_limit, rollover) VALUES (?1, 'exp_groc', '1600.00', 1)", params![Uuid::new_v4().to_string()])?;
        self.conn.execute("INSERT INTO budgets (id, account_id, monthly_limit, rollover) VALUES (?1, 'exp_util', '450.00', 0)", params![Uuid::new_v4().to_string()])?;

        self.conn.execute("INSERT INTO smart_rules (id, pattern, target_account_id) VALUES (?1, 'GROCERY MARKET', 'exp_groc')", params![Uuid::new_v4().to_string()])?;
        self.conn.execute("INSERT INTO smart_rules (id, pattern, target_account_id) VALUES (?1, 'FIBER INTERNET', 'exp_util')", params![Uuid::new_v4().to_string()])?;

        let bills = vec![
            ("Part-Time Consulting Income", "3200.00", 30, "2026-12-18", "Income", 1),
            ("Quarterly Portfolio Dividends", "6500.00", 90, "2026-12-28", "Income", 1),
            ("Mortgage Payment", "1450.00", 30, "2027-01-01", "Housing", 0),
            ("Fiber Internet & Electric", "320.00", 30, "2027-01-03", "Utilities", 0),
            ("Groceries & Dining", "1450.00", 30, "2027-01-05", "Living", 0),
            ("HOA & Property Insurance", "480.00", 30, "2027-01-10", "Housing", 0),
        ];
        for (d, a, c, nd, cat, inc) in bills {
            self.conn.execute(
                "INSERT INTO recurring_bills (id, description, amount, cadence_days, next_due_date, category, is_income) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![Uuid::new_v4().to_string(), d, a, c, nd, cat, inc],
            )?;
        }

        let hist = vec![
            ("2026-07", "1740000", "192000", "1548000", "1052000"),
            ("2026-08", "1758000", "190500", "1567500", "1071000"),
            ("2026-09", "1772000", "189200", "1582800", "1086000"),
            ("2026-10", "1788000", "188500", "1599500", "1101500"),
            ("2026-11", "1798000", "188000", "1610000", "1112000"),
            ("2026-12", "1812000", "187850", "1624150", "1125000"),
        ];
        for (dt, a, l, nw, lnw) in hist {
            self.conn.execute(
                "INSERT INTO net_worth_snapshots (date, total_assets, total_liabilities, net_worth, liquid_net_worth) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![dt, a, l, nw, lnw],
            )?;
        }

        let docs = vec![
            ("Joint Revocable Living Trust & Wills", "Will/Trust", "Fireproof Safe + Attorney Copy", "Updated 2026", 1),
            ("Homeowners & Umbrella Liability Policy", "Insurance", "Online Bank Portal / PDF Vault", "Check $2M umbrella renewal in March", 1),
            ("Brokerage & 401(k) TOD / Beneficiary Audit", "Beneficiary", "Brokerage Online", "Primary: Spouse (100%)", 1),
            ("Long-Term Care / Pre-Medicare ACA Plan", "Insurance", "Pending 2027 Review", "Review Jan 2027 post-retirement", 0),
        ];
        for (t, c, loc, notes, v) in docs {
            self.conn.execute(
                "INSERT INTO estate_documents (id, title, category, location, notes, verified) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![Uuid::new_v4().to_string(), t, c, loc, notes, v],
            )?;
        }

        Ok(())
    }

    pub fn clear_all_data(&self) -> Result<()> {
        self.conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
        let tables: Vec<String> = {
            let mut stmt = self.conn.prepare(
                "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"
            )?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.filter_map(|r| r.ok()).collect()
        };
        for table in tables {
            let safe = table.replace('"', "");
            let sql = format!(r#"DELETE FROM "{}""#, safe);
            self.conn.execute(&sql, [])?;
        }
        self.conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let _ = self.conn.execute("INSERT OR IGNORE INTO fx_rates (currency, usd_rate) VALUES ('USD', 1.0), ('EUR', 1.08), ('GBP', 1.27), ('CAD', 0.72), ('JPY', 0.0066)", []);
        self.set_auto_seed_disabled(true)?;
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;");
        Ok(())
    }

    pub fn create_starter_accounts(&self) -> Result<usize> {
        let starters: [(&str, Option<&str>, &str, AccountType, TaxBucket, &str, &str, i32, &str, Option<&str>, &str); 4] = [
            ("starter_chk", None, "Checking", AccountType::Asset, TaxBucket::Taxable, "USD", "Joint", 1i32, "Cash", None, ""),
            ("starter_cc", None, "Credit Card", AccountType::Liability, TaxBucket::Exempt, "USD", "Joint", 1i32, "Debt", None, ""),
            ("starter_exp_uncat", None, "Uncategorized Expenses", AccountType::Expense, TaxBucket::Exempt, "USD", "Joint", 0i32, "Other", None, ""),
            ("starter_inc_dep", None, "Deposits & Income", AccountType::Income, TaxBucket::Taxable, "USD", "Joint", 0i32, "Other", None, ""),
        ];
        let mut inserted = 0usize;
        for (id, parent, name, atype, bucket, curr, owner, liq, cat, linked, bene) in starters {
            let n = self.conn.execute(
                "INSERT OR IGNORE INTO accounts (id, parent_id, name, account_type, tax_bucket, currency, owner, is_liquid, asset_category, linked_asset_id, beneficiary)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![id, parent, name, atype.as_str(), bucket.as_str(), curr, owner, liq, cat, linked, bene],
            )?;
            inserted += n;
        }
        Ok(inserted)
    }

    pub fn is_auto_seed_disabled(&self) -> bool {
        self.conn
            .query_row("SELECT value FROM meta WHERE key = 'auto_seed_disabled'", [], |r| r.get::<_, String>(0))
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    pub fn set_auto_seed_disabled(&self, disabled: bool) -> Result<()> {
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES ('auto_seed_disabled', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![if disabled { "1" } else { "0" }],
        )?;
        Ok(())
    }

    // =========================================================================
    // v1.2.0 — Daily Net Worth Snapshots, Tax Lots, Sankey, Period Compare, Envelopes
    // =========================================================================

    pub fn record_daily_net_worth_snapshot(&self) -> Result<bool> {
        let acct_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
        if acct_count == 0 {
            return Ok(false);
        }
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let summary = self.get_command_center_summary(None)?;
        self.conn.execute(
            "INSERT INTO net_worth_snapshots (date, total_assets, total_liabilities, net_worth, liquid_net_worth)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(date) DO UPDATE SET
               total_assets = excluded.total_assets,
               total_liabilities = excluded.total_liabilities,
               net_worth = excluded.net_worth,
               liquid_net_worth = excluded.liquid_net_worth",
            params![
                today,
                summary.total_assets.round_dp(2).to_string(),
                summary.total_liabilities.round_dp(2).to_string(),
                summary.net_worth.round_dp(2).to_string(),
                summary.liquid_net_worth.round_dp(2).to_string(),
            ],
        )?;
        Ok(true)
    }

    pub fn add_tax_lot(
        &self,
        account_id: &str,
        ticker: &str,
        acquired_date: &str,
        shares: Decimal,
        cost_basis_per_share: Decimal,
    ) -> Result<String> {
        if shares <= Decimal::ZERO || cost_basis_per_share < Decimal::ZERO {
            return Err(LedgerError::InvalidInput("Shares must be positive and cost basis non-negative.".into()));
        }
        let id = Uuid::new_v4().to_string();
        let sym = ticker.trim().to_ascii_uppercase();
        self.conn.execute(
            "INSERT INTO tax_lots (id, account_id, ticker, acquired_date, shares, remaining_shares, cost_basis_per_share)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                account_id.trim(),
                sym,
                acquired_date.trim(),
                shares.to_string(),
                shares.to_string(),
                cost_basis_per_share.to_string(),
            ],
        )?;
        Ok(id)
    }

    pub fn delete_tax_lot(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM tax_lots WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn list_tax_lots(&self) -> Result<Vec<TaxLot>> {
        let today = chrono::Utc::now().date_naive();
        let mut price_map = std::collections::HashMap::<String, Decimal>::new();
        for h in self.list_holdings()? {
            price_map.insert(h.ticker.to_ascii_uppercase(), h.current_price);
        }
        let mut stmt = self.conn.prepare(
            "SELECT l.id, l.account_id, COALESCE(a.name, l.account_id), l.ticker,
                    l.acquired_date, l.shares, l.remaining_shares, l.cost_basis_per_share
             FROM tax_lots l
             LEFT JOIN accounts a ON a.id = l.account_id
             WHERE CAST(l.remaining_shares AS REAL) > 0.0000001
             ORDER BY l.ticker ASC, l.acquired_date ASC"
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, account_id, account_name, ticker, acquired_date, shares_s, rem_s, cb_s) = row?;
            let shares = Decimal::from_str(&shares_s).unwrap_or(Decimal::ZERO);
            let remaining_shares = Decimal::from_str(&rem_s).unwrap_or(Decimal::ZERO);
            let cost_basis_per_share = Decimal::from_str(&cb_s).unwrap_or(Decimal::ZERO);
            let total_cost_basis = (remaining_shares * cost_basis_per_share).round_dp(2);
            let current_price = price_map
                .get(&ticker.to_ascii_uppercase())
                .copied()
                .unwrap_or(cost_basis_per_share);
            let market_value = (remaining_shares * current_price).round_dp(2);
            let unrealized_gain = (market_value - total_cost_basis).round_dp(2);
            let holding_days = chrono::NaiveDate::parse_from_str(&acquired_date, "%Y-%m-%d")
                .map(|d| (today - d).num_days().max(0))
                .unwrap_or(0);
            out.push(TaxLot {
                id,
                account_id,
                account_name,
                ticker,
                acquired_date,
                shares,
                remaining_shares,
                cost_basis_per_share,
                total_cost_basis,
                current_price,
                market_value,
                unrealized_gain,
                holding_days,
                is_long_term: holding_days > 365,
            });
        }
        Ok(out)
    }

    pub fn dispose_tax_lots(
        &self,
        account_id: &str,
        ticker: &str,
        disposed_date: &str,
        shares_to_sell: Decimal,
        sale_price: Decimal,
        method: &str,
        specific_lot_id: Option<&str>,
    ) -> Result<Vec<LotDisposalRecord>> {
        if shares_to_sell <= Decimal::ZERO || sale_price < Decimal::ZERO {
            return Err(LedgerError::InvalidInput("Shares to sell must be > 0 and sale price >= 0.".into()));
        }
        let sym = ticker.trim().to_ascii_uppercase();
        let disp_date = chrono::NaiveDate::parse_from_str(disposed_date.trim(), "%Y-%m-%d")
            .unwrap_or_else(|_| chrono::Utc::now().date_naive());

        let mut lots: Vec<(String, String, Decimal, Decimal)> = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, acquired_date, remaining_shares, cost_basis_per_share
                 FROM tax_lots
                 WHERE account_id = ?1 AND UPPER(ticker) = ?2 AND CAST(remaining_shares AS REAL) > 0.0000001
                 ORDER BY acquired_date ASC"
            )?;
            let rows = stmt.query_map(params![account_id.trim(), sym], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for row in rows {
                let (id, acq, rem_s, cb_s) = row?;
                let rem = Decimal::from_str(&rem_s).unwrap_or(Decimal::ZERO);
                let cb = Decimal::from_str(&cb_s).unwrap_or(Decimal::ZERO);
                if rem > Decimal::ZERO {
                    lots.push((id, acq, rem, cb));
                }
            }
        }

        let is_avg_cost = method.eq_ignore_ascii_case("avgcost");
        let pooled_avg_cb = if is_avg_cost {
            let total_sh: Decimal = lots.iter().map(|(_, _, r, _)| *r).sum();
            let total_cb: Decimal = lots.iter().map(|(_, _, r, cb)| *r * *cb).sum();
            if total_sh > Decimal::ZERO {
                Some((total_cb / total_sh).round_dp(4))
            } else {
                None
            }
        } else {
            None
        };

        if method.eq_ignore_ascii_case("specific_id") {
            if let Some(target_id) = specific_lot_id {
                lots.retain(|(id, _, _, _)| id == target_id);
            }
        } else if method.eq_ignore_ascii_case("lifo") {
            lots.reverse();
        } else if method.eq_ignore_ascii_case("hifo") {
            lots.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.1.cmp(&b.1)));
        } else if method.eq_ignore_ascii_case("mintax") {
            lots.sort_by(|a, b| {
                let acq_a = chrono::NaiveDate::parse_from_str(&a.1, "%Y-%m-%d").unwrap_or(disp_date);
                let acq_b = chrono::NaiveDate::parse_from_str(&b.1, "%Y-%m-%d").unwrap_or(disp_date);
                let lt_a = (disp_date - acq_a).num_days() > 365;
                let lt_b = (disp_date - acq_b).num_days() > 365;
                let loss_a = sale_price < a.3;
                let loss_b = sale_price < b.3;
                // Tax-min order: 1) unrealized losses (highest basis first), 2) long-term gains (highest basis first), 3) short-term gains (highest basis first)
                let rank = |is_loss: bool, is_lt: bool| -> u8 {
                    if is_loss { 0 } else if is_lt { 1 } else { 2 }
                };
                rank(loss_a, lt_a)
                    .cmp(&rank(loss_b, lt_b))
                    .then_with(|| b.3.cmp(&a.3))
            });
        }

        let total_avail: Decimal = lots.iter().map(|(_, _, r, _)| *r).sum();
        if total_avail < shares_to_sell {
            return Err(LedgerError::InvalidInput(format!(
                "Insufficient tax-lot shares for {sym}: requested {shares_to_sell}, available {total_avail}."
            )));
        }

        let acct_name: String = self
            .conn
            .query_row("SELECT name FROM accounts WHERE id = ?1", params![account_id.trim()], |r| r.get(0))
            .unwrap_or_else(|_| account_id.to_string());

        self.with_savepoint("sp_disp_lots", || {
            let mut remaining_to_sell = shares_to_sell;
            let mut created = Vec::new();

            for (lot_id, acq_date, lot_rem, cb_per_share) in lots {
                if remaining_to_sell <= Decimal::ZERO {
                    break;
                }
                let take = remaining_to_sell.min(lot_rem);
                let new_rem = (lot_rem - take).round_dp(6);
                self.conn.execute(
                    "UPDATE tax_lots SET remaining_shares = ?1 WHERE id = ?2",
                    params![new_rem.to_string(), lot_id],
                )?;

            let eff_cb_per_share = pooled_avg_cb.unwrap_or(cb_per_share);
            let proceeds = (take * sale_price).round_dp(2);
            let cost_basis = (take * eff_cb_per_share).round_dp(2);
            let realized_gain = (proceeds - cost_basis).round_dp(2);
            let is_long_term = chrono::NaiveDate::parse_from_str(&acq_date, "%Y-%m-%d")
                .map(|d| (disp_date - d).num_days() > 365)
                .unwrap_or(false);
            let f8949_box = if is_long_term { "D".to_string() } else { "A".to_string() };

            let disp_id = Uuid::new_v4().to_string();
            self.conn.execute(
                "INSERT INTO lot_disposals (id, account_id, ticker, disposed_date, shares, proceeds, cost_basis, realized_gain, is_long_term, acquired_date, lot_id, wash_sale_disallowed, form_8949_box)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, '0', ?12)",
                params![
                    disp_id,
                    account_id.trim(),
                    sym,
                    disposed_date.trim(),
                    take.to_string(),
                    proceeds.to_string(),
                    cost_basis.to_string(),
                    realized_gain.to_string(),
                    is_long_term as i32,
                    acq_date,
                    lot_id,
                    f8949_box,
                ],
            )?;
            created.push(LotDisposalRecord {
                id: disp_id,
                account_id: account_id.trim().to_string(),
                account_name: acct_name.clone(),
                ticker: sym.clone(),
                disposed_date: disposed_date.trim().to_string(),
                shares: take,
                proceeds,
                cost_basis,
                realized_gain,
                is_long_term,
                acquired_date: acq_date,
                lot_id: Some(lot_id),
                wash_sale_disallowed: Decimal::ZERO,
                form_8949_box: f8949_box,
            });
            remaining_to_sell -= take;
        }
        Ok(created)
        })
    }

    pub fn list_lot_disposals(&self, year: Option<i32>) -> Result<Vec<LotDisposalRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT d.id, d.account_id, COALESCE(a.name, d.account_id), d.ticker,
                    d.disposed_date, d.shares, d.proceeds, d.cost_basis, d.realized_gain, d.is_long_term,
                    COALESCE(d.acquired_date, ''), d.lot_id, COALESCE(d.wash_sale_disallowed, '0'), COALESCE(d.form_8949_box, '')
             FROM lot_disposals d
             LEFT JOIN accounts a ON a.id = d.account_id
             ORDER BY d.disposed_date DESC"
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, i32>(9)? != 0,
                r.get::<_, String>(10)?,
                r.get::<_, Option<String>>(11)?,
                r.get::<_, String>(12)?,
                r.get::<_, String>(13)?,
            ))
        })?;
        let prefix = year.map(|y| format!("{y:04}-"));
        let mut out = Vec::new();
        for row in rows {
            let (id, account_id, account_name, ticker, disposed_date, sh_s, pr_s, cb_s, rg_s, is_lt, acquired_date, lot_id, wash_s, box_s) = row?;
            if let Some(ref p) = prefix {
                if !disposed_date.starts_with(p) {
                    continue;
                }
            }
            let form_8949_box = if box_s.trim().is_empty() {
                if is_lt { "D".into() } else { "A".into() }
            } else {
                box_s
            };
            out.push(LotDisposalRecord {
                id,
                account_id,
                account_name,
                ticker,
                disposed_date,
                shares: Decimal::from_str(&sh_s).unwrap_or(Decimal::ZERO),
                proceeds: Decimal::from_str(&pr_s).unwrap_or(Decimal::ZERO),
                cost_basis: Decimal::from_str(&cb_s).unwrap_or(Decimal::ZERO),
                realized_gain: Decimal::from_str(&rg_s).unwrap_or(Decimal::ZERO),
                is_long_term: is_lt,
                acquired_date,
                lot_id,
                wash_sale_disallowed: Decimal::from_str(&wash_s).unwrap_or(Decimal::ZERO),
                form_8949_box,
            });
        }
        Ok(out)
    }

    pub fn get_annual_tax_summary(&self, year: i32) -> Result<AnnualTaxSummary> {
        let year_prefix = format!("{year:04}-");
        let mut dividend_income = Decimal::ZERO;
        let mut interest_income = Decimal::ZERO;
        let mut ordinary_income_yr = Decimal::ZERO;

        let mut stmt = self.conn.prepare(
            "SELECT a.name, t.description, s.amount
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Income' AND t.date LIKE ?1"
        )?;
        let rows = stmt.query_map(params![format!("{year_prefix}%")], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })?;
        for row in rows {
            let (acct_name, desc, amt_s) = row?;
            let amt = -Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            if amt <= Decimal::ZERO {
                continue;
            }
            let lc = format!("{} {}", acct_name, desc).to_ascii_lowercase();
            if lc.contains("dividend") || lc.contains("div ") {
                dividend_income += amt;
            } else if lc.contains("interest") || lc.contains("int ") || lc.contains("apy") {
                interest_income += amt;
            } else {
                ordinary_income_yr += amt;
            }
        }

        // Compute multi-year capital loss carryforward up to `year` ($3,000/yr ordinary deduction limit)
        let all_disposals = self.list_lot_disposals(None)?;
        let mut by_prior_yr: std::collections::BTreeMap<i32, Decimal> = std::collections::BTreeMap::new();
        for d in &all_disposals {
            if let Ok(dy) = d.disposed_date.chars().take(4).collect::<String>().parse::<i32>() {
                if dy < year {
                    *by_prior_yr.entry(dy).or_insert(Decimal::ZERO) += d.realized_gain;
                }
            }
        }
        let mut carry_loss = Decimal::ZERO;
        let cap_ord_limit = Decimal::from(3000);
        for (_py, net_yr) in by_prior_yr {
            let combined = net_yr - carry_loss;
            if combined < Decimal::ZERO {
                let loss_mag = -combined;
                let used_ord = loss_mag.min(cap_ord_limit);
                carry_loss = (loss_mag - used_ord).max(Decimal::ZERO);
            } else {
                carry_loss = Decimal::ZERO;
            }
        }

        let disposals: Vec<LotDisposalRecord> = all_disposals
            .into_iter()
            .filter(|d| d.disposed_date.starts_with(&year_prefix))
            .collect();
        let mut st = Decimal::ZERO;
        let mut lt = Decimal::ZERO;
        for d in &disposals {
            if d.is_long_term {
                lt += d.realized_gain;
            } else {
                st += d.realized_gain;
            }
        }
        let gross_total = (st + lt).round_dp(2);
        let after_carry = gross_total - carry_loss;
        let (ordinary_income_offset, next_year_loss_carryforward, net_taxable_gain_loss) = if after_carry < Decimal::ZERO {
            let mag = -after_carry;
            let ord = mag.min(cap_ord_limit).round_dp(2);
            let next_cf = (mag - ord).max(Decimal::ZERO).round_dp(2);
            (ord, next_cf, (-ord).round_dp(2))
        } else {
            (Decimal::ZERO, Decimal::ZERO, after_carry.round_dp(2))
        };

        // 3.8% NIIT estimate (Form 8960): 3.8% of min(NII, max(0, est_MAGI - $250,000 MFJ threshold))
        let nii = (dividend_income + interest_income + net_taxable_gain_loss.max(Decimal::ZERO)).max(Decimal::ZERO);
        let est_magi = ordinary_income_yr + nii - ordinary_income_offset;
        let niit_threshold = Decimal::from(250_000);
        let magi_excess = (est_magi - niit_threshold).max(Decimal::ZERO);
        let niit_base = nii.min(magi_excess);
        let niit_38_est = (niit_base * Decimal::from_str("0.038").unwrap_or(Decimal::ZERO)).round_dp(2);

        Ok(AnnualTaxSummary {
            year,
            dividend_income: dividend_income.round_dp(2),
            interest_income: interest_income.round_dp(2),
            short_term_realized_gain: st.round_dp(2),
            long_term_realized_gain: lt.round_dp(2),
            total_realized_gain: gross_total,
            loss_carryforward_applied: carry_loss.round_dp(2),
            ordinary_income_offset,
            next_year_loss_carryforward,
            net_taxable_gain_loss,
            niit_38_est,
            disposals,
        })
    }

    pub fn get_cash_flow_sankey(&self, months: i64) -> Result<CashFlowSankey> {
        let months = months.clamp(1, 36);
        let cutoff = (chrono::Utc::now().date_naive() - chrono::Duration::days(months * 30))
            .format("%Y-%m-%d")
            .to_string();

        let mut inc_map: std::collections::HashMap<String, (String, Decimal)> = std::collections::HashMap::new();
        let mut exp_map: std::collections::HashMap<String, (String, Decimal)> = std::collections::HashMap::new();

        let mut stmt = self.conn.prepare(
            "SELECT a.id, a.name, a.account_type, a.currency, t.date, s.amount
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE t.date >= ?1 AND a.account_type IN ('Income', 'Expense')"
        )?;
        let rows = stmt.query_map(params![cutoff], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;
        for row in rows {
            let (aid, name, atype, cur, dt, amt_s) = row?;
            let raw = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            let usd = self.convert_to_base_currency_on_date(raw, &cur, &dt);
            if atype == "Income" {
                let val = -usd;
                if !val.is_zero() {
                    let e = inc_map.entry(aid).or_insert_with(|| (name, Decimal::ZERO));
                    e.1 += val;
                }
            } else if !usd.is_zero() {
                let e = exp_map.entry(aid).or_insert_with(|| (name, Decimal::ZERO));
                e.1 += usd;
            }
        }
        inc_map.retain(|_, (_, v)| *v > Decimal::ZERO);
        exp_map.retain(|_, (_, v)| *v > Decimal::ZERO);

        let mut inc_vec: Vec<(String, String, Decimal)> = inc_map.into_iter().map(|(id, (n, v))| (id, n, v.round_dp(2))).collect();
        inc_vec.sort_by(|a, b| b.2.cmp(&a.2));
        let mut exp_vec: Vec<(String, String, Decimal)> = exp_map.into_iter().map(|(id, (n, v))| (id, n, v.round_dp(2))).collect();
        exp_vec.sort_by(|a, b| b.2.cmp(&a.2));

        let total_income: Decimal = inc_vec.iter().map(|x| x.2).sum();
        let total_expenses: Decimal = exp_vec.iter().map(|x| x.2).sum();
        let net_savings = (total_income - total_expenses).round_dp(2);

        let mut nodes = Vec::new();
        let mut links = Vec::new();

        let mut other_inc = Decimal::ZERO;
        for (i, (aid, name, amt)) in inc_vec.into_iter().enumerate() {
            if i < 6 {
                let nid = format!("inc:{aid}");
                nodes.push(SankeyNode {
                    id: nid.clone(),
                    label: name,
                    group: "income".into(),
                    amount: amt,
                    account_id: Some(aid),
                });
                links.push(SankeyLink {
                    source: nid,
                    target: "hub:cashflow".into(),
                    amount: amt,
                });
            } else {
                other_inc += amt;
            }
        }
        if other_inc > Decimal::ZERO {
            nodes.push(SankeyNode {
                id: "inc:other".into(),
                label: "Other Income".into(),
                group: "income".into(),
                amount: other_inc.round_dp(2),
                account_id: None,
            });
            links.push(SankeyLink {
                source: "inc:other".into(),
                target: "hub:cashflow".into(),
                amount: other_inc.round_dp(2),
            });
        }

        nodes.push(SankeyNode {
            id: "hub:cashflow".into(),
            label: "Total Cash Flow".into(),
            group: "hub".into(),
            amount: total_income.max(total_expenses),
            account_id: None,
        });

        let mut other_exp = Decimal::ZERO;
        for (i, (aid, name, amt)) in exp_vec.into_iter().enumerate() {
            if i < 8 {
                let nid = format!("exp:{aid}");
                nodes.push(SankeyNode {
                    id: nid.clone(),
                    label: name,
                    group: "expense".into(),
                    amount: amt,
                    account_id: Some(aid),
                });
                links.push(SankeyLink {
                    source: "hub:cashflow".into(),
                    target: nid,
                    amount: amt,
                });
            } else {
                other_exp += amt;
            }
        }
        if other_exp > Decimal::ZERO {
            nodes.push(SankeyNode {
                id: "exp:other".into(),
                label: "Other Expenses".into(),
                group: "expense".into(),
                amount: other_exp.round_dp(2),
                account_id: None,
            });
            links.push(SankeyLink {
                source: "hub:cashflow".into(),
                target: "exp:other".into(),
                amount: other_exp.round_dp(2),
            });
        }
        if net_savings > Decimal::ZERO {
            nodes.push(SankeyNode {
                id: "sav:net".into(),
                label: "Net Savings".into(),
                group: "savings".into(),
                amount: net_savings,
                account_id: None,
            });
            links.push(SankeyLink {
                source: "hub:cashflow".into(),
                target: "sav:net".into(),
                amount: net_savings,
            });
        }

        Ok(CashFlowSankey {
            months,
            total_income: total_income.round_dp(2),
            total_expenses: total_expenses.round_dp(2),
            net_savings,
            nodes,
            links,
        })
    }

    pub fn get_period_comparison(&self, mode: &str) -> Result<PeriodComparisonReport> {
        let today = chrono::Utc::now().date_naive();
        let cur_year = chrono::Datelike::year(&today);
        let cur_month = chrono::Datelike::month(&today);

        let (cur_prefix, prior_prefix, cur_label, prior_label, norm_mode) = if mode.eq_ignore_ascii_case("yoy") {
            let py = cur_year - 1;
            (
                format!("{cur_year:04}-"),
                format!("{py:04}-"),
                format!("{cur_year} YTD"),
                format!("{py} Full/Prior"),
                "yoy".to_string(),
            )
        } else {
            let (py, pm) = if cur_month == 1 { (cur_year - 1, 12) } else { (cur_year, cur_month - 1) };
            (
                format!("{cur_year:04}-{cur_month:02}-"),
                format!("{py:04}-{pm:02}-"),
                format!("{cur_year:04}-{cur_month:02}"),
                format!("{py:04}-{pm:02}"),
                "mom".to_string(),
            )
        };

        let mut map: std::collections::HashMap<String, (String, Decimal, Decimal)> = std::collections::HashMap::new();
        let mut stmt = self.conn.prepare(
            "SELECT a.id, a.name, a.currency, t.date, s.amount
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Expense' AND (t.date LIKE ?1 OR t.date LIKE ?2)"
        )?;
        let rows = stmt.query_map(
            params![format!("{cur_prefix}%"), format!("{prior_prefix}%")],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?)),
        )?;
        for row in rows {
            let (aid, name, cur, dt, amt_s) = row?;
            let raw = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            let amt = self.convert_to_base_currency_on_date(raw, &cur, &dt);
            let entry = map.entry(aid).or_insert_with(|| (name, Decimal::ZERO, Decimal::ZERO));
            if dt.starts_with(&cur_prefix) {
                entry.1 += amt;
            } else if dt.starts_with(&prior_prefix) {
                entry.2 += amt;
            }
        }

        let mut out_rows = Vec::new();
        let mut total_cur = Decimal::ZERO;
        let mut total_pri = Decimal::ZERO;
        for (aid, (cat, cur, pri)) in map {
            let cur = cur.round_dp(2);
            let pri = pri.round_dp(2);
            let delta = (cur - pri).round_dp(2);
            let delta_pct = if pri.is_zero() {
                if cur.is_zero() { 0.0 } else { 100.0 }
            } else {
                let c_f = cur.to_f64().unwrap_or(0.0);
                let p_f = pri.to_f64().unwrap_or(1.0);
                (((c_f - p_f) / p_f) * 1000.0).round() / 10.0
            };
            total_cur += cur;
            total_pri += pri;
            out_rows.push(PeriodCompareRow {
                account_id: aid,
                category: cat,
                current_amount: cur,
                prior_amount: pri,
                delta_amount: delta,
                delta_pct,
            });
        }
        out_rows.sort_by(|a, b| b.delta_amount.abs().cmp(&a.delta_amount.abs()));

        Ok(PeriodComparisonReport {
            mode: norm_mode,
            current_label: cur_label,
            prior_label,
            total_current: total_cur.round_dp(2),
            total_prior: total_pri.round_dp(2),
            total_delta: (total_cur - total_pri).round_dp(2),
            rows: out_rows,
        })
    }

    pub fn set_budget_mode(&self, mode: &str) -> Result<String> {
        let norm = if mode.eq_ignore_ascii_case("envelope") { "envelope" } else { "flexible" };
        self.set_setting("budget_mode", norm)?;
        Ok(norm.to_string())
    }

    pub fn get_envelope_budget_summary(&self, month: Option<&str>) -> Result<EnvelopeBudgetSummary> {
        let today = chrono::Utc::now().date_naive();
        let ym = month
            .map(|m| m.trim().to_string())
            .filter(|m| m.len() == 7)
            .unwrap_or_else(|| today.format("%Y-%m").to_string());
        let mode = self
            .get_setting("budget_mode")?
            .unwrap_or_else(|| "flexible".to_string());

        let ym_prefix = format!("{ym}-");
        let mut monthly_income = Decimal::ZERO;
        {
            let mut stmt = self.conn.prepare(
                "SELECT s.amount
                 FROM splits s
                 JOIN transactions t ON t.id = s.transaction_id
                 JOIN accounts a ON a.id = s.account_id
                 WHERE a.account_type = 'Income' AND t.date LIKE ?1"
            )?;
            let rows = stmt.query_map(params![format!("{ym_prefix}%")], |r| r.get::<_, String>(0))?;
            for row in rows {
                let raw = Decimal::from_str(&row?).unwrap_or(Decimal::ZERO);
                if raw < Decimal::ZERO {
                    monthly_income += -raw;
                }
            }
        }

        // Prior month prefix for optional rollover carry-forward
        let parts: Vec<&str> = ym.split('-').collect();
        let (py, pm) = if parts.len() == 2 {
            let y: i32 = parts[0].parse().unwrap_or(2026);
            let m: u32 = parts[1].parse().unwrap_or(1);
            if m == 1 { (y - 1, 12) } else { (y, m - 1) }
        } else {
            (2026, 1)
        };
        let prior_prefix = format!("{py:04}-{pm:02}-");

        let mut stmt = self.conn.prepare(
            "SELECT b.id, b.account_id, COALESCE(a.name, b.account_id), b.monthly_limit, b.rollover
             FROM budgets b
             LEFT JOIN accounts a ON a.id = b.account_id
             ORDER BY a.name ASC"
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i32>(4)? != 0,
            ))
        })?;

        let mut envelopes = Vec::new();
        let mut total_assigned = Decimal::ZERO;
        let mut total_spent = Decimal::ZERO;
        let mut total_available = Decimal::ZERO;

        for row in rows {
            let (bid, aid, aname, lim_s, rollover) = row?;
            let assigned = Decimal::from_str(&lim_s).unwrap_or(Decimal::ZERO).round_dp(2);
            let acct_ids = self.get_descendant_ids(&aid).unwrap_or_else(|_| HashSet::from([aid.clone()]));
            let sum_cur = |ym: &str| -> Decimal {
                let mut total = Decimal::ZERO;
                if let Ok(mut st) = self.conn.prepare(
                    "SELECT a.currency, s.amount, t.date FROM splits s JOIN transactions t ON t.id = s.transaction_id JOIN accounts a ON a.id = s.account_id WHERE s.account_id = ?1 AND t.date LIKE ?2",
                ) {
                    let like_p = format!("{ym}%");
                    for sub_id in &acct_ids {
                        if let Ok(iter) = st.query_map(params![sub_id, &like_p], |r| {
                            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                        }) {
                            for (cur, amt_s, dt) in iter.flatten() {
                                let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
                                total += self.convert_to_base_currency_on_date(amt, &cur, &dt);
                            }
                        }
                    }
                }
                total.max(Decimal::ZERO).round_dp(2)
            };
            let spent = sum_cur(&ym_prefix);

            let rollover_in = if rollover {
                let prior_spent = sum_cur(&prior_prefix);
                (assigned - prior_spent).max(Decimal::ZERO).round_dp(2)
            } else {
                Decimal::ZERO
            };

            let available = (assigned + rollover_in - spent).round_dp(2);
            total_assigned += assigned;
            total_spent += spent;
            total_available += available;

            envelopes.push(EnvelopeRow {
                budget_id: bid,
                account_id: aid,
                account_name: aname,
                assigned,
                spent,
                rollover_in,
                available,
                rollover,
            });
        }

        let ready_to_assign = (monthly_income - total_assigned).round_dp(2);
        Ok(EnvelopeBudgetSummary {
            mode,
            month: ym,
            monthly_income: monthly_income.round_dp(2),
            total_assigned: total_assigned.round_dp(2),
            ready_to_assign,
            total_spent: total_spent.round_dp(2),
            total_available: total_available.round_dp(2),
            envelopes,
        })
    }


    pub fn set_account_ending_balance(
        &self,
        account_id: &str,
        target_balance: Decimal,
        as_of_date: Option<&str>,
        is_raw_ofx_sign: bool,
    ) -> Result<Option<String>> {
        let acct = self
            .list_accounts()?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Account not found: {account_id}")))?;

        let mut current_raw = Decimal::ZERO;
        {
            let mut stmt = self.conn.prepare("SELECT amount FROM splits WHERE account_id = ?1")?;
            let rows = stmt.query_map(params![account_id], |r| r.get::<_, String>(0))?;
            for row in rows {
                current_raw += Decimal::from_str(&row?).unwrap_or(Decimal::ZERO);
            }
        }

        let target_raw = if Self::is_credit_normal(&acct.account_type) {
            if is_raw_ofx_sign && target_balance <= Decimal::ZERO {
                target_balance
            } else {
                -target_balance.abs()
            }
        } else {
            target_balance
        };

        let delta = (target_raw - current_raw).round_dp(2);
        if delta.is_zero() {
            return Ok(None);
        }

        let equity_id = "opening_balances";
        let eq_exists: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM accounts WHERE id = ?1", params![equity_id], |r| r.get(0))
            .unwrap_or(0);
        if eq_exists == 0 {
            self.upsert_account(&Account {
                id: equity_id.to_string(),
                parent_id: None,
                name: "Opening Balances".into(),
                account_type: AccountType::Equity,
                tax_bucket: TaxBucket::Exempt,
                currency: acct.currency.clone(),
                owner: "Joint".into(),
                is_liquid: false,
                asset_category: "Other".into(),
                linked_asset_id: None,
                hidden: false,
                closed: false,
                beneficiary: String::new(),
            })?;
        }

        let date = as_of_date
            .filter(|d| !d.trim().is_empty())
            .map(|d| d.trim().to_string())
            .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());

        let tx_id = Uuid::new_v4().to_string();
        let tx = Transaction {
            id: tx_id.clone(),
            date,
            description: format!("Opening / Statement Balance Adjustment ({})", acct.name),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: account_id.to_string(),
                    account_name: acct.name.clone(),
                    amount: delta,
                    memo: "Balance alignment".into(),
                    reconcile_state: "C".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: equity_id.to_string(),
                    account_name: "Opening Balances".into(),
                    amount: -delta,
                    memo: "Opening equity offset".into(),
                    reconcile_state: "C".into(),
                },
            ],
        };
        self.insert_transaction(&tx)?;
        Ok(Some(tx_id))
    }

    pub fn sync_investment_portfolios(&self) -> Result<usize> {
        let accounts = self.list_accounts()?;
        let mut parent_ids_with_children: HashSet<String> = HashSet::new();
        let mut acct_by_id: HashMap<String, Account> = HashMap::new();
        for a in &accounts {
            if let Some(ref pid) = a.parent_id {
                parent_ids_with_children.insert(pid.clone());
            }
            acct_by_id.insert(a.id.clone(), a.clone());
        }

        let is_investment_acct = |a: &Account| -> bool {
            if a.account_type != AccountType::Asset || a.hidden || a.closed {
                return false;
            }
            if a.asset_category.eq_ignore_ascii_case("Investments")
                || matches!(a.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa)
            {
                return true;
            }
            let mut cur = a.parent_id.as_deref();
            let mut guard = 0;
            while let Some(pid) = cur {
                guard += 1;
                if guard > 16 {
                    break;
                }
                if let Some(p) = acct_by_id.get(pid) {
                    if p.asset_category.eq_ignore_ascii_case("Investments")
                        || matches!(p.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa)
                    {
                        return true;
                    }
                    cur = p.parent_id.as_deref();
                } else {
                    break;
                }
            }
            false
        };

        let mut existing_holding_accts: HashSet<String> = HashSet::new();
        {
            let mut stmt = self.conn.prepare("SELECT DISTINCT account_id FROM holdings")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for r in rows {
                existing_holding_accts.insert(r?);
            }
        }

        let mut split_balances: HashMap<String, Decimal> = HashMap::new();
        {
            let mut stmt = self.conn.prepare("SELECT account_id, amount FROM splits")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            for r in rows {
                let (aid, amt_s) = r?;
                *split_balances.entry(aid).or_insert(Decimal::ZERO) +=
                    Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            }
        }

        let mut created = 0usize;
        for a in &accounts {
            if !is_investment_acct(a) || parent_ids_with_children.contains(&a.id) {
                continue;
            }
            if existing_holding_accts.contains(&a.id) {
                continue;
            }
            let has_disposal_history: i64 = self
                .conn
                .query_row("SELECT COUNT(*) FROM lot_disposals WHERE account_id = ?1", params![&a.id], |r| r.get(0))
                .unwrap_or(0);
            if has_disposal_history > 0 {
                continue;
            }
            let bal = split_balances.get(&a.id).copied().unwrap_or(Decimal::ZERO).round_dp(2);
            if bal <= Decimal::ZERO {
                continue;
            }
            let candidate_sym = a
                .name
                .split(|c: char| !c.is_ascii_alphanumeric()).rfind(|t| !t.is_empty())
                .unwrap_or("CASH");
            let is_reserved_word = matches!(
                candidate_sym,
                "IRA" | "HSA" | "ROTH" | "ETF" | "CD" | "MMF" | "401K" | "403B" | "USD" | "CAD" | "EUR" | "GBP" | "CASH"
                    | "INC" | "COM" | "CORP" | "LTD" | "LLC" | "PLC" | "NV" | "ADS" | "SHS" | "CL" | "NEW" | "ADR" | "LP"
            );
            let is_ticker = !is_reserved_word
                && candidate_sym.len() >= 2
                && candidate_sym.len() <= 5
                && candidate_sym.chars().all(|c| c.is_ascii_uppercase());
            let (ticker, asset_class, sector) = if is_ticker {
                (candidate_sym.to_string(), "US Equity", "Broad Market")
            } else {
                ("CASH".to_string(), "Cash / Core", "Money Market")
            };
            let known_price: Option<Decimal> = if ticker == "CASH" {
                None
            } else {
                self.conn
                    .query_row(
                        "SELECT last_price FROM tickers WHERE UPPER(symbol) = UPPER(?1)",
                        params![&ticker],
                        |r| r.get::<_, String>(0),
                    )
                    .ok()
                    .and_then(|p| Decimal::from_str(&p).ok())
                    .filter(|p| *p > Decimal::ZERO)
            };
            let (shares, init_price) = match known_price {
                Some(px) => ((bal / px).round_dp(6), px),
                None => (bal, Decimal::ONE),
            };
            self.upsert_holding(
                &a.id,
                &ticker,
                asset_class,
                sector,
                shares,
                bal,
                init_price,
                0.03,
                1.50,
            )?;
            created += 1;
        }

        // 2. Backfill share counts from any already-imported QFX/OFX investment ledger rows
        // (e.g. `REINVEST 5.499435665 sh — FTIHX — ...` or `BUYOTHER 10.0 sh — VFIAX — ...`)
        // that have not yet been applied to holdings.
        let _ = self.ensure_holding_tx_sync_table();
        let mut unsynced_rows: Vec<(String, String, String, String, Decimal, String)> = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT t.id, t.date, t.description, s.account_id, s.amount, a.name
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             JOIN accounts a ON a.id = s.account_id
             WHERE t.fitid IS NOT NULL AND t.fitid != ''
               AND a.account_type = 'Asset'
               AND t.description LIKE '% sh %'
               AND t.id NOT IN (SELECT transaction_id FROM holding_tx_sync)
             ORDER BY t.date ASC, t.id ASC",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            }) {
                for r in rows.flatten() {
                    let amt = Decimal::from_str(&r.4).unwrap_or(Decimal::ZERO);
                    unsynced_rows.push((r.0, r.1, r.2, r.3, amt, r.5));
                }
            }
        }
        let mut synced_tx_ids: HashSet<String> = HashSet::new();
        for (tx_id, dt, desc, acct_id, amt, acct_name) in unsynced_rows {
            if synced_tx_ids.contains(&tx_id) {
                continue;
            }
            let name_lc = acct_name.to_ascii_lowercase();
            if name_lc == "cash" || name_lc.contains("money market") || name_lc.contains("core cash") {
                continue;
            }
            let Some((signed_units, ticker)) = Self::parse_ofx_share_description(&desc) else {
                continue;
            };
            if self.mark_holding_tx_synced(&tx_id).is_ok() {
                synced_tx_ids.insert(tx_id);
                if self
                    .apply_imported_holding_delta(&acct_id, &ticker, &dt, signed_units, amt, None)
                    .is_ok()
                {
                    created += 1;
                }
            }
        }

        Ok(created)
    }

    /// Parses `<OFX_ACTION> <UNITS> sh — <TICKER> [— <NAME>]` from an imported QFX/OFX description.
    fn parse_ofx_share_description(desc: &str) -> Option<(Decimal, String)> {
        let (left, right) = desc.split_once(" sh — ").or_else(|| desc.split_once(" sh - "))?;
        let mut parts = left.trim().split_whitespace();
        let action = parts.next()?.to_ascii_uppercase();
        let units_str = parts.next()?.replace(',', "");
        let mut units = Decimal::from_str(&units_str).ok()?;
        if units.is_zero() {
            return None;
        }
        if action.starts_with("BUY") || action == "REINVEST" {
            if units < Decimal::ZERO {
                units = -units;
            }
        } else if action.starts_with("SELL") {
            if units > Decimal::ZERO {
                units = -units;
            }
        } else if action != "TRANSFER" {
            return None;
        }
        let ticker_raw = right
            .split(" — ")
            .next()
            .unwrap_or(right)
            .split(" - ")
            .next()
            .unwrap_or(right)
            .trim();
        if ticker_raw.is_empty() || ticker_raw.len() > 16 || ticker_raw.contains(' ') {
            return None;
        }
        Some((units, ticker_raw.to_ascii_uppercase()))
    }

    pub fn get_investment_rollups(&self) -> Result<Vec<AccountInvestmentRollup>> {
        let holdings = self.list_holdings()?;
        let tree = self.get_account_tree(false, None)?;

        let mut direct_mv: HashMap<String, Decimal> = HashMap::new();
        let mut direct_cb: HashMap<String, Decimal> = HashMap::new();
        let mut direct_div: HashMap<String, Decimal> = HashMap::new();
        let mut direct_fee: HashMap<String, Decimal> = HashMap::new();
        let mut direct_cnt: HashMap<String, usize> = HashMap::new();

        for h in &holdings {
            *direct_mv.entry(h.account_id.clone()).or_insert(Decimal::ZERO) += h.market_value;
            *direct_cb.entry(h.account_id.clone()).or_insert(Decimal::ZERO) += h.cost_basis;
            *direct_div.entry(h.account_id.clone()).or_insert(Decimal::ZERO) += h.est_annual_dividend;
            *direct_fee.entry(h.account_id.clone()).or_insert(Decimal::ZERO) += h.est_annual_fee;
            *direct_cnt.entry(h.account_id.clone()).or_insert(0) += 1;
        }

        let mut out = Vec::new();
        for node in &tree {
            let desc = self.get_descendant_ids(&node.account.id)?;
            let mut mv = Decimal::ZERO;
            let mut cb = Decimal::ZERO;
            let mut div = Decimal::ZERO;
            let mut fee = Decimal::ZERO;
            let mut cnt = 0usize;
            for id in desc {
                mv += direct_mv.get(&id).copied().unwrap_or(Decimal::ZERO);
                cb += direct_cb.get(&id).copied().unwrap_or(Decimal::ZERO);
                div += direct_div.get(&id).copied().unwrap_or(Decimal::ZERO);
                fee += direct_fee.get(&id).copied().unwrap_or(Decimal::ZERO);
                cnt += direct_cnt.get(&id).copied().unwrap_or(0);
            }
            let is_inv_node = node.account.account_type == AccountType::Asset
                && (node.account.asset_category.eq_ignore_ascii_case("Investments")
                    || matches!(node.account.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa)
                    || node.account.name.eq_ignore_ascii_case("Investments")
                    || node.full_path.to_lowercase().contains("investments"));
            if cnt == 0 && mv.is_zero() && !is_inv_node {
                continue;
            }
            let mv_f = mv.to_f64().unwrap_or(0.0);
            let fee_f = fee.to_f64().unwrap_or(0.0);
            let er_pct = if mv_f > 0.0 { ((fee_f / mv_f) * 10000.0).round() / 100.0 } else { 0.0 };
            out.push(AccountInvestmentRollup {
                account_id: node.account.id.clone(),
                parent_id: node.account.parent_id.clone(),
                account_name: node.account.name.clone(),
                full_path: node.full_path.clone(),
                depth: node.depth,
                market_value: mv.round_dp(2),
                cost_basis: cb.round_dp(2),
                unrealized_gain: (mv - cb).round_dp(2),
                est_annual_dividend: div.round_dp(2),
                est_annual_fee: fee.round_dp(2),
                weighted_expense_ratio_pct: er_pct,
                holding_count: cnt,
            });
        }
        Ok(out)
    }


    // --- Tier 3: SimpleFIN Account Mappings ---
    pub fn list_simplefin_mappings(&self) -> Result<Vec<SimpleFinMapping>> {
        let mut stmt = self.conn.prepare(
            "SELECT external_id, external_name, external_org, local_account_id, updated_at
             FROM simplefin_mappings ORDER BY external_name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SimpleFinMapping {
                external_id: r.get(0)?,
                external_name: r.get(1)?,
                external_org: r.get(2)?,
                local_account_id: r.get(3)?,
                updated_at: r.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn upsert_simplefin_mapping(
        &self,
        external_id: &str,
        external_name: &str,
        external_org: &str,
        local_account_id: Option<&str>,
    ) -> Result<()> {
        let now = Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
        self.conn.execute(
            "INSERT INTO simplefin_mappings (external_id, external_name, external_org, local_account_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(external_id) DO UPDATE SET
               external_name = excluded.external_name,
               external_org = excluded.external_org,
               local_account_id = excluded.local_account_id,
               updated_at = excluded.updated_at",
            params![external_id, external_name, external_org, local_account_id, now],
        )?;
        Ok(())
    }

    pub fn delete_simplefin_mapping(&self, external_id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM simplefin_mappings WHERE external_id = ?1", params![external_id])?;
        Ok(())
    }

    // --- Tier 3: Custom Asset / Liability Categories ---
    pub fn list_custom_categories(&self) -> Result<Vec<CustomCategory>> {
        let mut stmt = self.conn.prepare("SELECT id, name, kind FROM custom_categories ORDER BY kind ASC, name ASC")?;
        let rows = stmt.query_map([], |r| {
            Ok(CustomCategory { id: r.get(0)?, name: r.get(1)?, kind: r.get(2)? })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn upsert_custom_category(&self, name: &str, kind: &str) -> Result<CustomCategory> {
        let clean = name.trim();
        if clean.is_empty() {
            return Err(LedgerError::InvalidInput("Category name cannot be empty.".into()));
        }
        let norm_kind = if kind.eq_ignore_ascii_case("Liability") { "Liability" } else { "Asset" };
        let existing: Option<String> = self
            .conn
            .query_row("SELECT id FROM custom_categories WHERE LOWER(name) = LOWER(?1)", params![clean], |r| r.get(0))
            .ok();
        let id = existing.unwrap_or_else(|| Uuid::new_v4().to_string());
        self.conn.execute(
            "INSERT INTO custom_categories (id, name, kind) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, kind = excluded.kind",
            params![id, clean, norm_kind],
        )?;
        Ok(CustomCategory { id, name: clean.to_string(), kind: norm_kind.to_string() })
    }

    pub fn delete_custom_category(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM custom_categories WHERE id = ?1", params![id])?;
        Ok(())
    }

    // --- Tier 3: Local Receipt Attachments ---
    pub fn attach_receipt(
        &self,
        transaction_id: &str,
        source_path: &Path,
        receipts_dir: &Path,
        merchant: &str,
        extracted_total: &str,
        notes: &str,
    ) -> Result<ReceiptAttachment> {
        std::fs::create_dir_all(receipts_dir)?;
        crate::restrict_dir_perms(receipts_dir);
        let orig_name = source_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("receipt.bin")
            .to_string();
        let id = Uuid::new_v4().to_string();
        let ext = source_path.extension().and_then(|e| e.to_str()).unwrap_or("bin").to_ascii_lowercase();
        let mime_type = match ext.as_str() {
            "pdf" => "application/pdf",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "txt" => "text/plain",
            _ => "application/octet-stream",
        }.to_string();
        let dest = receipts_dir.join(format!("{id}_{orig_name}"));
        std::fs::copy(source_path, &dest)?;
        crate::restrict_file_perms(&dest);
        let stored_path = dest.to_string_lossy().to_string();
        let created_at = Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
        self.conn.execute(
            "INSERT INTO receipt_attachments (id, transaction_id, file_name, stored_path, mime_type, merchant, extracted_total, notes, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![id, transaction_id, orig_name, stored_path, mime_type, merchant, extracted_total, notes, created_at],
        )?;
        Ok(ReceiptAttachment {
            id,
            transaction_id: transaction_id.to_string(),
            file_name: orig_name,
            stored_path,
            mime_type,
            merchant: merchant.to_string(),
            extracted_total: extracted_total.to_string(),
            notes: notes.to_string(),
            created_at,
        })
    }

    pub fn list_receipts(&self, transaction_id: Option<&str>) -> Result<Vec<ReceiptAttachment>> {
        let mut out = Vec::new();
        if let Some(tid) = transaction_id {
            let mut stmt = self.conn.prepare(
                "SELECT id, transaction_id, file_name, stored_path, mime_type, merchant, extracted_total, notes, created_at
                 FROM receipt_attachments WHERE transaction_id = ?1 ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map(params![tid], |r| {
                Ok(ReceiptAttachment {
                    id: r.get(0)?, transaction_id: r.get(1)?, file_name: r.get(2)?,
                    stored_path: r.get(3)?, mime_type: r.get(4)?, merchant: r.get(5)?,
                    extracted_total: r.get(6)?, notes: r.get(7)?, created_at: r.get(8)?,
                })
            })?;
            for r in rows { out.push(r?); }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, transaction_id, file_name, stored_path, mime_type, merchant, extracted_total, notes, created_at
                 FROM receipt_attachments ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ReceiptAttachment {
                    id: r.get(0)?, transaction_id: r.get(1)?, file_name: r.get(2)?,
                    stored_path: r.get(3)?, mime_type: r.get(4)?, merchant: r.get(5)?,
                    extracted_total: r.get(6)?, notes: r.get(7)?, created_at: r.get(8)?,
                })
            })?;
            for r in rows { out.push(r?); }
        }
        Ok(out)
    }

    pub fn delete_receipt(&self, id: &str) -> Result<()> {
        if let Ok(path) = self.conn.query_row("SELECT stored_path FROM receipt_attachments WHERE id = ?1", params![id], |r| r.get::<_, String>(0)) {
            let _ = std::fs::remove_file(path);
        }
        self.conn.execute("DELETE FROM receipt_attachments WHERE id = ?1", params![id])?;
        Ok(())
    }

    // --- Tier 3: Insurance Policies & Coverage Gap Checks ---
    pub fn list_insurance_policies(&self) -> Result<Vec<InsurancePolicy>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, policy_type, provider, policy_number, insured_person, coverage_amount, deductible, annual_premium, renewal_date, notes, property_id
             FROM insurance_policies ORDER BY policy_type ASC, provider ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(InsurancePolicy {
                id: r.get(0)?,
                policy_type: r.get(1)?,
                provider: r.get(2)?,
                policy_number: r.get(3)?,
                insured_person: r.get(4)?,
                coverage_amount: Decimal::from_str(&r.get::<_, String>(5)?).unwrap_or(Decimal::ZERO),
                deductible: Decimal::from_str(&r.get::<_, String>(6)?).unwrap_or(Decimal::ZERO),
                annual_premium: Decimal::from_str(&r.get::<_, String>(7)?).unwrap_or(Decimal::ZERO),
                renewal_date: r.get(8)?,
                notes: r.get(9)?,
                property_id: r.get(10)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_insurance_policy(&self, p: &InsurancePolicy) -> Result<String> {
        let id = if p.id.trim().is_empty() { Uuid::new_v4().to_string() } else { p.id.clone() };
        self.conn.execute(
            "INSERT INTO insurance_policies (id, policy_type, provider, policy_number, insured_person, coverage_amount, deductible, annual_premium, renewal_date, notes, property_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
               policy_type = excluded.policy_type,
               provider = excluded.provider,
               policy_number = excluded.policy_number,
               insured_person = excluded.insured_person,
               coverage_amount = excluded.coverage_amount,
               deductible = excluded.deductible,
               annual_premium = excluded.annual_premium,
               renewal_date = excluded.renewal_date,
               notes = excluded.notes,
               property_id = excluded.property_id",
            params![
                id, p.policy_type, p.provider, p.policy_number, p.insured_person,
                p.coverage_amount.to_string(), p.deductible.to_string(), p.annual_premium.to_string(),
                p.renewal_date, p.notes, p.property_id
            ],
        )?;
        Ok(id)
    }

    pub fn delete_insurance_policy(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM insurance_policies WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn check_insurance_coverage_gaps(&self) -> Result<Vec<CoverageGapWarning>> {
        let policies = self.list_insurance_policies()?;
        let tree = self.get_account_tree(false, None)?;
        let mut net_worth = Decimal::ZERO;
        let mut has_home = false;
        let mut has_vehicle = false;
        for n in &tree {
            if !n.has_children {
                if n.account.account_type == AccountType::Asset {
                    net_worth += n.usd_rolled_up_balance;
                    let cat = n.account.asset_category.to_ascii_lowercase();
                    if cat.contains("real estate") || cat.contains("home") { has_home = true; }
                    if cat.contains("vehicle") || cat.contains("auto") { has_vehicle = true; }
                } else if n.account.account_type == AccountType::Liability {
                    net_worth -= n.usd_rolled_up_balance.abs();
                }
            }
        }
        let has_type = |needle: &str| {
            policies.iter().any(|p| p.policy_type.to_ascii_lowercase().contains(needle))
        };
        let mut warnings = Vec::new();
        if has_home && !has_type("home") {
            warnings.push(CoverageGapWarning {
                severity: "warn".into(),
                category: "Homeowners".into(),
                message: "Real estate asset detected with no Homeowners policy recorded.".into(),
            });
        }
        if has_vehicle && !has_type("auto") {
            warnings.push(CoverageGapWarning {
                severity: "warn".into(),
                category: "Auto".into(),
                message: "Vehicle asset detected with no Auto insurance policy recorded.".into(),
            });
        }
        if net_worth >= Decimal::from(500_000) && !has_type("umbrella") {
            warnings.push(CoverageGapWarning {
                severity: "warn".into(),
                category: "Umbrella".into(),
                message: format!("Net worth (${}) exceeds $500k — consider adding a Personal Umbrella liability policy.", net_worth.round_dp(0)),
            });
        }
        if !has_type("life") && !has_type("ltc") {
            warnings.push(CoverageGapWarning {
                severity: "info".into(),
                category: "Life / LTC".into(),
                message: "No Term Life or Long-Term Care (LTC) policy recorded in the binder.".into(),
            });
        }
        let today = Utc::now().date_naive();
        for p in &policies {
            if let Ok(rd) = NaiveDate::parse_from_str(p.renewal_date.trim(), "%Y-%m-%d") {
                let days = (rd - today).num_days();
                if days <= 60 {
                    warnings.push(CoverageGapWarning {
                        severity: if days <= 14 { "alert".into() } else { "info".into() },
                        category: "Renewal".into(),
                        message: format!("{} ({}) renews in {} day(s) on {}.", p.policy_type, p.provider, days, p.renewal_date),
                    });
                }
            }
        }
        Ok(warnings)
    }

    // --- Tier 3: Configurable Alerts & FX Rates ---
    pub fn list_alert_rules(&self) -> Result<Vec<AlertRule>> {
        let mut stmt = self.conn.prepare("SELECT id, rule_type, threshold, enabled, label FROM alert_rules ORDER BY rule_type ASC")?;
        let rows = stmt.query_map([], |r| {
            Ok(AlertRule {
                id: r.get(0)?,
                rule_type: r.get(1)?,
                threshold: Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                enabled: r.get::<_, i32>(3)? != 0,
                label: r.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_alert_rule(&self, id: Option<&str>, rule_type: &str, threshold: Decimal, enabled: bool, label: &str) -> Result<String> {
        let rid = id.filter(|s| !s.trim().is_empty()).map(|s| s.to_string()).unwrap_or_else(|| Uuid::new_v4().to_string());
        self.conn.execute(
            "INSERT INTO alert_rules (id, rule_type, threshold, enabled, label) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET rule_type = excluded.rule_type, threshold = excluded.threshold, enabled = excluded.enabled, label = excluded.label",
            params![rid, rule_type, threshold.to_string(), if enabled { 1 } else { 0 }, label],
        )?;
        Ok(rid)
    }

    pub fn delete_alert_rule(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM alert_rules WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn evaluate_alerts(&self) -> Result<Vec<ActionItem>> {
        let rules = self.list_alert_rules()?;
        let mut items = Vec::new();
        let today = Utc::now().date_naive();
        for rule in rules.into_iter().filter(|r| r.enabled) {
            match rule.rule_type.as_str() {
                "low_checking" => {
                    let tree = self.get_account_tree(false, None)?;
                    for n in tree.into_iter().filter(|n| !n.has_children && n.account.account_type == AccountType::Asset && n.account.asset_category == "Cash") {
                        if n.usd_rolled_up_balance < rule.threshold {
                            items.push(ActionItem {
                                severity: "warn".into(),
                                category: "Cash Alert".into(),
                                title: format!("{} below ${} (${})", n.account.name, rule.threshold.round_dp(2), n.usd_rolled_up_balance.round_dp(2)),
                                detail: if rule.label.is_empty() { "Low cash balance threshold triggered.".into() } else { rule.label.clone() },
                                target_hub: "cashflow".into(),
                                target_id: Some(n.account.id),
                            });
                        }
                    }
                }
                "bill_due_days" => {
                    let horizon = rule.threshold.to_i64().unwrap_or(7).max(1);
                    for b in self.list_recurring_bills()?.into_iter().filter(|b| !b.is_income) {
                        if let Ok(due) = NaiveDate::parse_from_str(b.next_due_date.trim(), "%Y-%m-%d") {
                            let diff = (due - today).num_days();
                            if diff >= 0 && diff <= horizon {
                                items.push(ActionItem {
                                    severity: "info".into(),
                                    category: "Bill Due".into(),
                                    title: format!("{} (${}) due in {} day(s)", b.description, b.amount.round_dp(2), diff),
                                    detail: format!("Next due date: {}", b.next_due_date),
                                    target_hub: "cashflow".into(),
                                    target_id: Some(b.id),
                                });
                            }
                        }
                    }
                }
                "spending_spike" => {
                    if let Ok(cmp) = self.get_period_comparison("mom") {
                        let pct_limit = rule.threshold.to_f64().unwrap_or(25.0);
                        for row in cmp.rows {
                            if row.delta_pct >= pct_limit && row.current_amount > Decimal::from(50) {
                                items.push(ActionItem {
                                    severity: "warn".into(),
                                    category: "Spending Spike".into(),
                                    title: format!("{} up +{:.1}% MoM (${})", row.category, row.delta_pct, row.current_amount.round_dp(2)),
                                    detail: format!("Prior period: ${}", row.prior_amount.round_dp(2)),
                                    target_hub: "cashflow".into(),
                                    target_id: Some(row.account_id),
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(items)
    }

    pub fn list_fx_rates(&self) -> Result<Vec<FxRateRow>> {
        let mut stmt = self.conn.prepare("SELECT currency, usd_rate FROM fx_rates ORDER BY currency ASC")?;
        let rows = stmt.query_map([], |r| Ok(FxRateRow { currency: r.get(0)?, usd_rate: r.get(1)? }))?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_fx_rate(&self, currency: &str, usd_rate: f64) -> Result<()> {
        let code = currency.trim().to_ascii_uppercase();
        if code.len() != 3 || usd_rate <= 0.0 {
            return Err(LedgerError::InvalidInput("Currency must be a 3-letter ISO code with a positive USD rate.".into()));
        }
        let today = Utc::now().format("%Y-%m-%d").to_string();
        self.conn.execute(
            "INSERT INTO fx_rates (currency, usd_rate) VALUES (?1, ?2)
             ON CONFLICT(currency) DO UPDATE SET usd_rate = excluded.usd_rate",
            params![code, usd_rate],
        )?;
        let _ = self.conn.execute(
            "INSERT INTO fx_rate_history (currency, as_of_date, usd_rate) VALUES (?1, ?2, ?3)
             ON CONFLICT(currency, as_of_date) DO UPDATE SET usd_rate = excluded.usd_rate",
            params![code, today, usd_rate],
        );
        Ok(())
    }

    pub fn convert_to_base_currency_on_date(&self, amount: Decimal, currency: &str, as_of_date: &str) -> Decimal {
        let code = currency.trim().to_ascii_uppercase();
        if code.is_empty() || code == "USD" {
            return amount.round_dp(2);
        }
        let hist_rate: Option<f64> = self
            .conn
            .query_row(
                "SELECT usd_rate FROM fx_rate_history WHERE currency = ?1 AND as_of_date <= ?2 ORDER BY as_of_date DESC LIMIT 1",
                params![&code, as_of_date.trim()],
                |r| r.get(0),
            )
            .ok();
        let rate = hist_rate.unwrap_or_else(|| {
            self.conn
                .query_row("SELECT usd_rate FROM fx_rates WHERE currency = ?1", params![&code], |r| r.get(0))
                .unwrap_or(1.0)
        });
        let val = amount.to_f64().unwrap_or(0.0) * rate;
        Decimal::from_str(&format!("{val:.2}")).unwrap_or(amount)
    }

    pub fn detect_anomalies_and_duplicates(&self) -> Result<Vec<ActionItem>> {
        let today = Utc::now().date_naive();
        let cutoff_60 = (today - Duration::days(60)).format("%Y-%m-%d").to_string();
        let cutoff_180 = (today - Duration::days(180)).format("%Y-%m-%d").to_string();
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.date, t.description, s.amount, a.id
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Expense' AND t.date >= ?1
             ORDER BY t.date DESC",
        )?;
        let rows: Vec<(String, String, String, Decimal, String)> = stmt
            .query_map(params![cutoff_180], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                    r.get::<_, String>(4)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter(|(_, _, _, amt, _)| *amt > Decimal::ZERO)
            .collect();

        let mut items = Vec::new();
        // 1) Duplicate charge detection within 3 days over last 60 days
        let recent: Vec<_> = rows.iter().filter(|(_, d, _, _, _)| d >= &cutoff_60).collect();
        let mut seen_dup_keys: HashSet<String> = HashSet::new();
        for i in 0..recent.len() {
            for j in (i + 1)..recent.len() {
                let a = recent[i];
                let b = recent[j];
                if a.3 == b.3 && a.2.trim().eq_ignore_ascii_case(b.2.trim()) {
                    if let (Ok(da), Ok(db)) = (
                        NaiveDate::parse_from_str(&a.1, "%Y-%m-%d"),
                        NaiveDate::parse_from_str(&b.1, "%Y-%m-%d"),
                    ) {
                        if (da - db).num_days().abs() <= 3 {
                            let k = format!("{}:{}", a.2.to_lowercase(), a.3);
                            if seen_dup_keys.insert(k) {
                                items.push(ActionItem {
                                    severity: "warn".into(),
                                    category: "Duplicate Charge?".into(),
                                    title: format!("Possible duplicate: {} (${})", a.2, a.3.round_dp(2)),
                                    detail: format!("Posted on {} and {} for identical amount.", b.1, a.1),
                                    target_hub: "cashflow".into(),
                                    target_id: Some(a.4.clone()),
                                });
                            }
                        }
                    }
                }
            }
        }

        // 2) Merchant spend spike >= 2.5x historical average
        let mut by_merch: HashMap<String, Vec<Decimal>> = HashMap::new();
        for (_, _, desc, amt, _) in &rows {
            by_merch.entry(desc.trim().to_lowercase()).or_default().push(*amt);
        }
        for (_, d, desc, amt, acct_id) in recent.iter().take(40) {
            if *amt < Decimal::from(50) {
                continue;
            }
            if let Some(hist) = by_merch.get(&desc.trim().to_lowercase()) {
                if hist.len() >= 3 {
                    let sum: Decimal = hist.iter().copied().sum();
                    let avg = sum / Decimal::from(hist.len() as i64);
                    if avg > Decimal::ZERO && *amt >= avg * Decimal::new(25, 1) {
                        items.push(ActionItem {
                            severity: "warn".into(),
                            category: "Spend Spike".into(),
                            title: format!("Unusual charge at {}: ${}", desc, amt.round_dp(2)),
                            detail: format!("{} is >=2.5x your ${} average ticket.", d, avg.round_dp(2)),
                            target_hub: "cashflow".into(),
                            target_id: Some(acct_id.clone()),
                        });
                        break;
                    }
                }
            }
        }
        let dismissed: HashSet<String> = self
            .list_dismissed_action_alerts()
            .unwrap_or_default()
            .into_iter()
            .collect();
        if !dismissed.is_empty() {
            items.retain(|item| !dismissed.contains(&Self::action_alert_key(item)));
        }
        Ok(items)
    }

    pub fn action_alert_key(item: &ActionItem) -> String {
        format!(
            "{}|{}|{}",
            item.category,
            item.title,
            item.target_id.as_deref().unwrap_or("")
        )
    }

    pub fn dismiss_action_alert(&self, alert_key: &str) -> Result<()> {
        let key = alert_key.trim();
        if key.is_empty() {
            return Err(LedgerError::InvalidInput("Alert key cannot be empty.".into()));
        }
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO dismissed_alerts (alert_key, dismissed_at)
             VALUES (?1, ?2)
             ON CONFLICT(alert_key) DO UPDATE SET dismissed_at = excluded.dismissed_at",
            params![key, now],
        )?;
        Ok(())
    }

    pub fn clear_dismissed_action_alerts(&self) -> Result<usize> {
        let count = self.conn.execute("DELETE FROM dismissed_alerts", [])?;
        Ok(count)
    }

    pub fn list_dismissed_action_alerts(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT alert_key FROM dismissed_alerts ORDER BY dismissed_at DESC")?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn log_audit(
        &self,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        summary: &str,
        details_json: &str,
    ) {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let _ = self.conn.execute(
            "INSERT INTO ledger_audit_log (id, created_at, action, entity_type, entity_id, summary, details_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, now, action, entity_type, entity_id, summary, details_json],
        );
    }

    pub fn list_ledger_audit_log(
        &self,
        search: Option<&str>,
        action_filter: Option<&str>,
        limit: usize,
    ) -> Result<Vec<LedgerAuditEntry>> {
        let lim = limit.clamp(1, 500) as i64;
        let q = search.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
        let act = action_filter.map(str::trim).filter(|s| !s.is_empty() && *s != "all");
        let mut stmt = self.conn.prepare(
            "SELECT id, created_at, action, entity_type, entity_id, summary, details_json
             FROM ledger_audit_log
             ORDER BY created_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![lim * 3], |r| {
                Ok(LedgerAuditEntry {
                    id: r.get(0)?,
                    created_at: r.get(1)?,
                    action: r.get(2)?,
                    entity_type: r.get(3)?,
                    entity_id: r.get(4)?,
                    summary: r.get(5)?,
                    details_json: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let filtered: Vec<LedgerAuditEntry> = rows
            .into_iter()
            .filter(|e| {
                if let Some(a) = act {
                    if e.action != a {
                        return false;
                    }
                }
                if let Some(ref s) = q {
                    if !e.summary.to_ascii_lowercase().contains(s)
                        && !e.entity_id.to_ascii_lowercase().contains(s)
                        && !e.action.to_ascii_lowercase().contains(s)
                    {
                        return false;
                    }
                }
                true
            })
            .take(lim as usize)
            .collect();
        Ok(filtered)
    }

    // ── v2.0.0: Equity Compensation Grants ───────────────────────────────────

    pub fn list_equity_grants(&self) -> Result<Vec<EquityGrant>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, account_id, company, ticker, grant_type, grant_date, total_shares, vested_shares,
                    strike_price, current_fmv, vest_cadence_months, next_vest_date, shares_per_vest,
                    supplemental_withholding_pct, marginal_tax_pct, notes
             FROM equity_grants
             ORDER BY next_vest_date ASC, company ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(EquityGrant {
                id: r.get(0)?,
                account_id: r.get(1)?,
                company: r.get(2)?,
                ticker: r.get(3)?,
                grant_type: r.get(4)?,
                grant_date: r.get(5)?,
                total_shares: Decimal::from_str(&r.get::<_, String>(6)?).unwrap_or(Decimal::ZERO),
                vested_shares: Decimal::from_str(&r.get::<_, String>(7)?).unwrap_or(Decimal::ZERO),
                strike_price: Decimal::from_str(&r.get::<_, String>(8)?).unwrap_or(Decimal::ZERO),
                current_fmv: Decimal::from_str(&r.get::<_, String>(9)?).unwrap_or(Decimal::ZERO),
                vest_cadence_months: r.get(10)?,
                next_vest_date: r.get(11)?,
                shares_per_vest: Decimal::from_str(&r.get::<_, String>(12)?).unwrap_or(Decimal::ZERO),
                supplemental_withholding_pct: r.get(13)?,
                marginal_tax_pct: r.get(14)?,
                notes: r.get(15)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_equity_grant(&self, g: &EquityGrant) -> Result<String> {
        let id = if g.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            g.id.clone()
        };
        let ticker = g.ticker.trim().to_ascii_uppercase();
        self.conn.execute(
            "INSERT INTO equity_grants (id, account_id, company, ticker, grant_type, grant_date, total_shares, vested_shares,
                                        strike_price, current_fmv, vest_cadence_months, next_vest_date, shares_per_vest,
                                        supplemental_withholding_pct, marginal_tax_pct, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
             ON CONFLICT(id) DO UPDATE SET
               account_id = excluded.account_id, company = excluded.company, ticker = excluded.ticker,
               grant_type = excluded.grant_type, grant_date = excluded.grant_date, total_shares = excluded.total_shares,
               vested_shares = excluded.vested_shares, strike_price = excluded.strike_price, current_fmv = excluded.current_fmv,
               vest_cadence_months = excluded.vest_cadence_months, next_vest_date = excluded.next_vest_date,
               shares_per_vest = excluded.shares_per_vest, supplemental_withholding_pct = excluded.supplemental_withholding_pct,
               marginal_tax_pct = excluded.marginal_tax_pct, notes = excluded.notes",
            params![
                id, g.account_id, g.company, ticker, g.grant_type, g.grant_date,
                g.total_shares.to_string(), g.vested_shares.to_string(),
                g.strike_price.to_string(), g.current_fmv.to_string(),
                g.vest_cadence_months.max(1), g.next_vest_date, g.shares_per_vest.to_string(),
                g.supplemental_withholding_pct, g.marginal_tax_pct, g.notes
            ],
        )?;
        self.log_audit("equity_grant_updated", "equity_grant", &id, &format!("Saved {} {} grant ({} sh)", g.company, g.grant_type, g.total_shares), "{}");
        Ok(id)
    }

    pub fn delete_equity_grant(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM equity_grants WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── v2.0.0: HSA Shoebox Medical Receipts ─────────────────────────────────

    pub fn list_hsa_receipts(&self) -> Result<Vec<HsaReceipt>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, service_date, provider, category, amount, reimbursed, reimbursed_date, receipt_ref, notes, created_at
             FROM hsa_receipts ORDER BY service_date DESC, created_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(HsaReceipt {
                id: r.get(0)?,
                service_date: r.get(1)?,
                provider: r.get(2)?,
                category: r.get(3)?,
                amount: Decimal::from_str(&r.get::<_, String>(4)?).unwrap_or(Decimal::ZERO),
                reimbursed: r.get::<_, i64>(5)? != 0,
                reimbursed_date: r.get(6)?,
                receipt_ref: r.get(7)?,
                notes: r.get(8)?,
                created_at: r.get(9)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_hsa_receipt(&self, rec: &HsaReceipt) -> Result<String> {
        let id = if rec.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            rec.id.clone()
        };
        let created = if rec.created_at.trim().is_empty() {
            Utc::now().to_rfc3339()
        } else {
            rec.created_at.clone()
        };
        self.conn.execute(
            "INSERT INTO hsa_receipts (id, service_date, provider, category, amount, reimbursed, reimbursed_date, receipt_ref, notes, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
               service_date = excluded.service_date, provider = excluded.provider, category = excluded.category,
               amount = excluded.amount, reimbursed = excluded.reimbursed, reimbursed_date = excluded.reimbursed_date,
               receipt_ref = excluded.receipt_ref, notes = excluded.notes",
            params![
                id, rec.service_date, rec.provider, rec.category, rec.amount.round_dp(2).to_string(),
                if rec.reimbursed { 1 } else { 0 }, rec.reimbursed_date, rec.receipt_ref, rec.notes, created
            ],
        )?;
        Ok(id)
    }

    pub fn delete_hsa_receipt(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM hsa_receipts WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── v2.0.0: Charitable Giving / DAF / QCD ────────────────────────────────

    pub fn list_charitable_gifts(&self) -> Result<Vec<CharitableGift>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, gift_date, recipient, vehicle, ticker, shares, fair_market_value, cost_basis, tax_year, notes
             FROM charitable_gifts ORDER BY tax_year DESC, gift_date DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(CharitableGift {
                id: r.get(0)?,
                gift_date: r.get(1)?,
                recipient: r.get(2)?,
                vehicle: r.get(3)?,
                ticker: r.get(4)?,
                shares: Decimal::from_str(&r.get::<_, String>(5)?).unwrap_or(Decimal::ZERO),
                fair_market_value: Decimal::from_str(&r.get::<_, String>(6)?).unwrap_or(Decimal::ZERO),
                cost_basis: Decimal::from_str(&r.get::<_, String>(7)?).unwrap_or(Decimal::ZERO),
                tax_year: r.get(8)?,
                notes: r.get(9)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_charitable_gift(&self, g: &CharitableGift) -> Result<String> {
        let id = if g.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            g.id.clone()
        };
        self.conn.execute(
            "INSERT INTO charitable_gifts (id, gift_date, recipient, vehicle, ticker, shares, fair_market_value, cost_basis, tax_year, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
               gift_date = excluded.gift_date, recipient = excluded.recipient, vehicle = excluded.vehicle,
               ticker = excluded.ticker, shares = excluded.shares, fair_market_value = excluded.fair_market_value,
               cost_basis = excluded.cost_basis, tax_year = excluded.tax_year, notes = excluded.notes",
            params![
                id, g.gift_date, g.recipient, g.vehicle, g.ticker.trim().to_ascii_uppercase(),
                g.shares.to_string(), g.fair_market_value.round_dp(2).to_string(),
                g.cost_basis.round_dp(2).to_string(), g.tax_year, g.notes
            ],
        )?;
        Ok(id)
    }

    pub fn delete_charitable_gift(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM charitable_gifts WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── v2.0.0: Credit Card Rewards ROI & Automated Sweep Rules ──────────────

    pub fn list_credit_card_profiles(&self) -> Result<Vec<CreditCardProfile>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, account_id, card_name, issuer, annual_fee, statement_credits_used,
                    base_rate_pct, dining_rate_pct, travel_rate_pct, grocery_rate_pct, point_value_cents, notes
             FROM credit_card_profiles ORDER BY card_name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(CreditCardProfile {
                id: r.get(0)?,
                account_id: r.get(1)?,
                card_name: r.get(2)?,
                issuer: r.get(3)?,
                annual_fee: Decimal::from_str(&r.get::<_, String>(4)?).unwrap_or(Decimal::ZERO),
                statement_credits_used: Decimal::from_str(&r.get::<_, String>(5)?).unwrap_or(Decimal::ZERO),
                base_rate_pct: r.get(6)?,
                dining_rate_pct: r.get(7)?,
                travel_rate_pct: r.get(8)?,
                grocery_rate_pct: r.get(9)?,
                point_value_cents: r.get(10)?,
                notes: r.get(11)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_credit_card_profile(&self, p: &CreditCardProfile) -> Result<String> {
        let id = if p.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            p.id.clone()
        };
        self.conn.execute(
            "INSERT INTO credit_card_profiles (id, account_id, card_name, issuer, annual_fee, statement_credits_used,
                                               base_rate_pct, dining_rate_pct, travel_rate_pct, grocery_rate_pct, point_value_cents, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(id) DO UPDATE SET
               account_id = excluded.account_id, card_name = excluded.card_name, issuer = excluded.issuer,
               annual_fee = excluded.annual_fee, statement_credits_used = excluded.statement_credits_used,
               base_rate_pct = excluded.base_rate_pct, dining_rate_pct = excluded.dining_rate_pct,
               travel_rate_pct = excluded.travel_rate_pct, grocery_rate_pct = excluded.grocery_rate_pct,
               point_value_cents = excluded.point_value_cents, notes = excluded.notes",
            params![
                id, p.account_id, p.card_name, p.issuer, p.annual_fee.round_dp(2).to_string(),
                p.statement_credits_used.round_dp(2).to_string(), p.base_rate_pct, p.dining_rate_pct,
                p.travel_rate_pct, p.grocery_rate_pct, p.point_value_cents, p.notes
            ],
        )?;
        Ok(id)
    }

    pub fn delete_credit_card_profile(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM credit_card_profiles WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn evaluate_credit_card_roi(&self) -> Result<Vec<CreditCardRoiItem>> {
        let profiles = self.list_credit_card_profiles()?;
        let cutoff = (Utc::now().date_naive() - chrono::Duration::days(365))
            .format("%Y-%m-%d")
            .to_string();
        let mut out = Vec::new();
        for prof in profiles {
            let mut dining = Decimal::ZERO;
            let mut travel = Decimal::ZERO;
            let mut grocery = Decimal::ZERO;
            let mut base = Decimal::ZERO;
            if !prof.account_id.trim().is_empty() {
                let mut stmt = self.conn.prepare(
                    "SELECT t.description, ABS(CAST(s.amount AS REAL)),
                            COALESCE((SELECT GROUP_CONCAT(a2.name, ' ') FROM splits s2 JOIN accounts a2 ON a2.id = s2.account_id WHERE s2.transaction_id = t.id AND s2.account_id != ?1), '')
                     FROM splits s
                     JOIN transactions t ON t.id = s.transaction_id
                     WHERE s.account_id = ?1 AND CAST(s.amount AS REAL) < 0 AND t.date >= ?2",
                )?;
                let rows = stmt.query_map(params![prof.account_id, cutoff], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?, r.get::<_, String>(2)?))
                })?;
                for r in rows.flatten() {
                    let text = format!("{} {}", r.0, r.2).to_ascii_lowercase();
                    let amt = Decimal::from_f64_retain(r.1).unwrap_or(Decimal::ZERO).round_dp(2);
                    if text.contains("dining") || text.contains("restaurant") || text.contains("coffee") || text.contains("cafe") {
                        dining += amt;
                    } else if text.contains("travel") || text.contains("airline") || text.contains("hotel") || text.contains("uber") || text.contains("flight") {
                        travel += amt;
                    } else if text.contains("grocer") || text.contains("supermarket") || text.contains("whole foods") || text.contains("trader joe") {
                        grocery += amt;
                    } else {
                        base += amt;
                    }
                }
            }
            let total_spend = dining + travel + grocery + base;
            // v2.6.0 (gap #2): exact Decimal rewards math - rates cross f64->Decimal once,
            // all accumulation stays in Decimal (no per-category string round-trip).
            let rate = |pct: f64| Decimal::from_f64(pct).unwrap_or(Decimal::ZERO);
            let cpp_d = rate(prof.point_value_cents.max(0.1));
            let rewards = ((dining * rate(prof.dining_rate_pct) + travel * rate(prof.travel_rate_pct))
                + (grocery * rate(prof.grocery_rate_pct) + base * rate(prof.base_rate_pct)))
                / Decimal::from(100)
                * cpp_d;
            let est_rewards = rewards.round_dp(2);
            let net_val = (est_rewards + prof.statement_credits_used - prof.annual_fee).round_dp(2);
            let eff_pct = if total_spend > Decimal::ZERO {
                ((net_val / total_spend) * Decimal::from(100)).to_f64().unwrap_or(0.0)
            } else {
                0.0
            };
            let verdict = if net_val > Decimal::new(100, 0) {
                "Keep — Strong Positive ROI".to_string()
            } else if net_val >= Decimal::ZERO {
                "Keep — Break-Even / Modest ROI".to_string()
            } else {
                "Review / Downgrade — Negative Net ROI".to_string()
            };
            out.push(CreditCardRoiItem {
                profile: prof,
                trailing_12m_spend: total_spend.round_dp(2),
                dining_spend: dining.round_dp(2),
                travel_spend: travel.round_dp(2),
                grocery_spend: grocery.round_dp(2),
                base_spend: base.round_dp(2),
                est_rewards_value: est_rewards,
                net_annual_value: net_val,
                effective_return_pct: (eff_pct * 100.0).round() / 100.0,
                verdict,
            });
        }
        Ok(out)
    }

    pub fn list_sweep_rules(&self) -> Result<Vec<SweepRule>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, source_account_id, target_account_id, threshold_balance, sweep_pct, min_sweep_amount, active, last_run_at
             FROM sweep_rules ORDER BY name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SweepRule {
                id: r.get(0)?,
                name: r.get(1)?,
                source_account_id: r.get(2)?,
                target_account_id: r.get(3)?,
                threshold_balance: Decimal::from_str(&r.get::<_, String>(4)?).unwrap_or(Decimal::ZERO),
                sweep_pct: r.get(5)?,
                min_sweep_amount: Decimal::from_str(&r.get::<_, String>(6)?).unwrap_or(Decimal::ZERO),
                active: r.get::<_, i64>(7)? != 0,
                last_run_at: r.get(8)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_sweep_rule(&self, r: &SweepRule) -> Result<String> {
        let id = if r.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            r.id.clone()
        };
        self.conn.execute(
            "INSERT INTO sweep_rules (id, name, source_account_id, target_account_id, threshold_balance, sweep_pct, min_sweep_amount, active, last_run_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name, source_account_id = excluded.source_account_id,
               target_account_id = excluded.target_account_id, threshold_balance = excluded.threshold_balance,
               sweep_pct = excluded.sweep_pct, min_sweep_amount = excluded.min_sweep_amount, active = excluded.active",
            params![
                id, r.name, r.source_account_id, r.target_account_id,
                r.threshold_balance.round_dp(2).to_string(), r.sweep_pct.clamp(1.0, 100.0),
                r.min_sweep_amount.round_dp(2).to_string(), if r.active { 1 } else { 0 }, r.last_run_at
            ],
        )?;
        Ok(id)
    }

    pub fn delete_sweep_rule(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM sweep_rules WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn evaluate_sweep_rules(&self) -> Result<Vec<SweepRuleEvaluation>> {
        let rules = self.list_sweep_rules()?;
        let tree = self.get_account_tree(false, None)?;
        let find_node = |id: &str| tree.iter().find(|n| n.account.id == id);
        let mut out = Vec::new();
        for rule in rules {
            let src = find_node(&rule.source_account_id);
            let tgt = find_node(&rule.target_account_id);
            let cur_bal = src.map(|n| n.direct_balance).unwrap_or(Decimal::ZERO);
            let excess = (cur_bal - rule.threshold_balance).max(Decimal::ZERO);
            let pct_dec = Decimal::from_f64_retain((rule.sweep_pct / 100.0).clamp(0.0, 1.0)).unwrap_or(Decimal::ONE);
            let rec = (excess * pct_dec).round_dp(2);
            let ready = rule.active && rec >= rule.min_sweep_amount && rec > Decimal::ZERO;
            out.push(SweepRuleEvaluation {
                source_account_name: src.map(|n| n.account.name.clone()).unwrap_or_else(|| "Unknown".into()),
                target_account_name: tgt.map(|n| n.account.name.clone()).unwrap_or_else(|| "Unknown".into()),
                current_source_balance: cur_bal.round_dp(2),
                excess_above_threshold: excess.round_dp(2),
                recommended_sweep: rec,
                ready_to_sweep: ready,
                rule,
            });
        }
        Ok(out)
    }

    pub fn execute_sweep_rule(&self, rule_id: &str) -> Result<String> {
        let evals = self.evaluate_sweep_rules()?;
        let ev = evals
            .into_iter()
            .find(|e| e.rule.id == rule_id)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Sweep rule {} not found", rule_id)))?;
        if !ev.ready_to_sweep || ev.recommended_sweep <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput("Source balance does not exceed threshold by minimum sweep amount.".into()));
        }
        let amt = ev.recommended_sweep;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let tx_id = self.create_transaction_from_inputs(
            &today,
            &format!("Automated Sweep: {}", ev.rule.name),
            &[
                SplitInput {
                    id: None,
                    account_id: ev.rule.source_account_id.clone(),
                    amount: (-amt).to_string(),
                    memo: format!("Sweep to {}", ev.target_account_name),
                    reconcile_state: "C".into(),
                },
                SplitInput {
                    id: None,
                    account_id: ev.rule.target_account_id.clone(),
                    amount: amt.to_string(),
                    memo: format!("Sweep from {}", ev.source_account_name),
                    reconcile_state: "C".into(),
                },
            ],
        )?;
        self.conn.execute("UPDATE sweep_rules SET last_run_at = ?1 WHERE id = ?2", params![today, rule_id])?;
        self.log_audit(
            "sweep_executed",
            "sweep_rule",
            rule_id,
            &format!("Swept ${} from {} to {}", amt, ev.source_account_name, ev.target_account_name),
            "{}",
        );
        Ok(tx_id)
    }

    // ── v2.0.0: Live FI Baseline Metrics ─────────────────────────────────────

    pub fn get_fi_live_baseline(&self) -> Result<FiLiveBaseline> {
        let cutoff = (Utc::now().date_naive() - chrono::Duration::days(365))
            .format("%Y-%m-%d")
            .to_string();
        let mut spend = Decimal::ZERO;
        let mut income = Decimal::ZERO;
        {
            let mut stmt = self.conn.prepare(
                "SELECT a.account_type, s.amount
                 FROM splits s
                 JOIN transactions t ON t.id = s.transaction_id
                 JOIN accounts a ON a.id = s.account_id
                 WHERE t.date >= ?1 AND a.account_type IN ('Expense', 'Income')",
            )?;
            let rows = stmt.query_map(params![cutoff], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for r in rows.flatten() {
                if let Ok(amt) = Decimal::from_str(&r.1) {
                    if r.0 == "Expense" {
                        spend += amt;
                    } else if r.0 == "Income" {
                        income += -amt;
                    }
                }
            }
        }
        let tree = self.get_account_tree(false, None)?;
        let mut liquid_nw = Decimal::ZERO;
        let mut hsa_bal = Decimal::ZERO;
        for n in &tree {
            if n.has_children {
                continue;
            }
            if n.account.account_type == AccountType::Asset {
                let path_lower = n.full_path.to_ascii_lowercase();
                let is_illiquid = path_lower.contains("real estate") || path_lower.contains("property") || path_lower.contains("vehicle") || path_lower.contains("home");
                if !is_illiquid {
                    liquid_nw += n.direct_balance;
                }
                if path_lower.contains("hsa") {
                    hsa_bal += n.direct_balance;
                }
            } else if n.account.account_type == AccountType::Liability {
                let path_lower = n.full_path.to_ascii_lowercase();
                if !path_lower.contains("mortgage") {
                    liquid_nw -= n.direct_balance;
                }
            }
        }
        // Also add holdings market value if holdings aren't already reflected in account balances
        let holdings_mv: Decimal = self
            .list_holdings()?
            .into_iter()
            .map(|h| (h.shares * h.current_price).round_dp(2))
            .sum();
        if holdings_mv > liquid_nw {
            liquid_nw = holdings_mv;
        }
        let spend = spend.max(Decimal::ZERO).round_dp(2);
        let income = income.max(Decimal::ZERO).round_dp(2);
        let savings = (income - spend).round_dp(2);
        // v2.6.0 (gap #2): exact Decimal division; f64 only at the display boundary.
        let sr = if income > Decimal::ZERO {
            ((savings / income) * Decimal::from(100)).to_f64().unwrap_or(0.0)
        } else {
            0.0
        };
        Ok(FiLiveBaseline {
            trailing_12m_spend: spend,
            trailing_12m_income: income,
            annual_savings: savings,
            savings_rate_pct: (sr * 10.0).round() / 10.0,
            liquid_investable_net_worth: liquid_nw.round_dp(2),
            hsa_balance: hsa_bal.round_dp(2),
        })
    }

    pub fn list_beneficiary_designations(&self) -> Result<Vec<BeneficiaryDesignation>> {
        let tree = self.get_account_tree(false, None)?;
        let mut desig_map: std::collections::HashMap<String, (String, f64, String, f64, bool, String, String)> =
            std::collections::HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT account_id, primary_beneficiary, primary_pct, contingent_beneficiary, contingent_pct, per_stirpes, notes, updated_at
                 FROM beneficiary_designations",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    (
                        r.get::<_, String>(1)?,
                        r.get::<_, f64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, f64>(4)?,
                        r.get::<_, i64>(5)? != 0,
                        r.get::<_, String>(6)?,
                        r.get::<_, String>(7)?,
                    ),
                ))
            })?;
            for (aid, val) in rows.flatten() {
                desig_map.insert(aid, val);
            }
        }
        let mut out = Vec::new();
        for node in tree {
            if node.has_children || node.account.closed {
                continue;
            }
            if !matches!(node.account.account_type, AccountType::Asset | AccountType::Liability) {
                continue;
            }
            let (primary, p_pct, contingent, c_pct, per_stirpes, notes, updated_at) = desig_map
                .get(&node.account.id)
                .cloned()
                .unwrap_or_else(|| (node.account.beneficiary.clone(), 100.0, String::new(), 100.0, false, String::new(), String::new()));
            out.push(BeneficiaryDesignation {
                account_id: node.account.id.clone(),
                account_name: node.full_path.clone(),
                account_type: node.account.account_type.as_str().to_string(),
                tax_bucket: node.account.tax_bucket.as_str().to_string(),
                balance: node.direct_balance,
                primary_beneficiary: primary,
                primary_pct: p_pct,
                contingent_beneficiary: contingent,
                contingent_pct: c_pct,
                per_stirpes,
                notes,
                updated_at,
            });
        }
        Ok(out)
    }

    pub fn upsert_beneficiary_designation(
        &self,
        account_id: &str,
        primary_beneficiary: &str,
        primary_pct: f64,
        contingent_beneficiary: &str,
        contingent_pct: f64,
        per_stirpes: bool,
        notes: &str,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO beneficiary_designations (account_id, primary_beneficiary, primary_pct, contingent_beneficiary, contingent_pct, per_stirpes, notes, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(account_id) DO UPDATE SET
               primary_beneficiary = excluded.primary_beneficiary,
               primary_pct = excluded.primary_pct,
               contingent_beneficiary = excluded.contingent_beneficiary,
               contingent_pct = excluded.contingent_pct,
               per_stirpes = excluded.per_stirpes,
               notes = excluded.notes,
               updated_at = excluded.updated_at",
            params![
                account_id,
                primary_beneficiary.trim(),
                primary_pct,
                contingent_beneficiary.trim(),
                contingent_pct,
                per_stirpes as i32,
                notes.trim(),
                now
            ],
        )?;
        self.conn.execute(
            "UPDATE accounts SET beneficiary = ?1 WHERE id = ?2",
            params![primary_beneficiary.trim(), account_id],
        )?;
        self.log_audit(
            "beneficiary_updated",
            "account",
            account_id,
            &format!("Updated beneficiary designation for {}", account_id),
            "{}",
        );
        Ok(())
    }

    pub fn list_paycheck_allocations(&self) -> Result<Vec<PaycheckAllocationRule>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, match_pattern, target_kind, target_id, target_label, pct_or_fixed, amount_or_pct, active
             FROM paycheck_allocations ORDER BY name ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                let amt_s: String = r.get(7)?;
                Ok(PaycheckAllocationRule {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    match_pattern: r.get(2)?,
                    target_kind: r.get(3)?,
                    target_id: r.get(4)?,
                    target_label: r.get(5)?,
                    pct_or_fixed: r.get(6)?,
                    amount_or_pct: Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO),
                    active: r.get::<_, i64>(8)? != 0,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_paycheck_allocation(&self, rule: &PaycheckAllocationRule) -> Result<String> {
        let id = if rule.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            rule.id.trim().to_string()
        };
        if rule.name.trim().is_empty() || rule.target_id.trim().is_empty() {
            return Err(LedgerError::InvalidInput("Allocation rule name and target are required.".into()));
        }
        self.conn.execute(
            "INSERT INTO paycheck_allocations (id, name, match_pattern, target_kind, target_id, target_label, pct_or_fixed, amount_or_pct, active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               match_pattern = excluded.match_pattern,
               target_kind = excluded.target_kind,
               target_id = excluded.target_id,
               target_label = excluded.target_label,
               pct_or_fixed = excluded.pct_or_fixed,
               amount_or_pct = excluded.amount_or_pct,
               active = excluded.active",
            params![
                id,
                rule.name.trim(),
                rule.match_pattern.trim(),
                rule.target_kind.trim(),
                rule.target_id.trim(),
                rule.target_label.trim(),
                rule.pct_or_fixed.trim(),
                rule.amount_or_pct.to_string(),
                rule.active as i32
            ],
        )?;
        Ok(id)
    }

    pub fn delete_paycheck_allocation(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM paycheck_allocations WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn run_paycheck_allocation(
        &self,
        gross_paycheck: Decimal,
        description: Option<&str>,
    ) -> Result<PaycheckAllocationResult> {
        if gross_paycheck <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput("Paycheck amount must be positive.".into()));
        }
        let rules = self.list_paycheck_allocations()?;
        let desc_lower = description.unwrap_or("").trim().to_ascii_lowercase();
        let mut total_allocated = Decimal::ZERO;
        let mut applied = Vec::new();
        let hundred = Decimal::from(100);

        for r in rules.into_iter().filter(|r| r.active) {
            if !desc_lower.is_empty() && !r.match_pattern.trim().is_empty()
                && !desc_lower.contains(&r.match_pattern.trim().to_ascii_lowercase()) {
                    continue;
                }
            let alloc = if r.pct_or_fixed == "pct" {
                ((gross_paycheck * r.amount_or_pct) / hundred).round_dp(2)
            } else {
                r.amount_or_pct.round_dp(2)
            };
            if alloc <= Decimal::ZERO {
                continue;
            }
            if total_allocated + alloc > gross_paycheck {
                continue;
            }
            if r.target_kind == "savings_goal" {
                let cur_s: Option<String> = self
                    .conn
                    .query_row(
                        "SELECT current_amount FROM goals WHERE id = ?1",
                        params![r.target_id],
                        |row| row.get(0),
                    )
                    .ok();
                if let Some(cs) = cur_s {
                    let cur = Decimal::from_str(&cs).unwrap_or(Decimal::ZERO);
                    let next = (cur + alloc).round_dp(2);
                    self.conn.execute(
                        "UPDATE goals SET current_amount = ?1 WHERE id = ?2",
                        params![next.to_string(), r.target_id],
                    )?;
                }
            } else {
                // budget_envelope: target_id is account_id; increase monthly_limit or insert budget
                let existing: Option<(String, String)> = self
                    .conn
                    .query_row(
                        "SELECT id, monthly_limit FROM budgets WHERE account_id = ?1 LIMIT 1",
                        params![r.target_id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .ok();
                if let Some((bid, lim_s)) = existing {
                    let cur = Decimal::from_str(&lim_s).unwrap_or(Decimal::ZERO);
                    let next = (cur + alloc).round_dp(2);
                    self.conn.execute(
                        "UPDATE budgets SET monthly_limit = ?1 WHERE id = ?2",
                        params![next.to_string(), bid],
                    )?;
                } else {
                    self.upsert_budget(None, &r.target_id, alloc, true)?;
                }
            }
            total_allocated += alloc;
            applied.push(PaycheckAllocationApplied {
                rule_name: r.name,
                target_kind: r.target_kind,
                target_label: r.target_label,
                allocated_amount: alloc,
            });
        }

        let remainder = (gross_paycheck - total_allocated).round_dp(2);
        if !applied.is_empty() {
            self.log_audit(
                "paycheck_allocated",
                "allocation",
                "paycheck",
                &format!(
                    "Allocated {} across {} envelope/goal rule(s) (remainder {})",
                    total_allocated,
                    applied.len(),
                    remainder
                ),
                "{}",
            );
        }
        Ok(PaycheckAllocationResult {
            gross_paycheck: gross_paycheck.round_dp(2),
            total_allocated: total_allocated.round_dp(2),
            remainder,
            applied,
        })
    }

    pub fn fetch_fx_rates_online() -> Result<Vec<(String, f64)>> {
        let resp = ureq::get("https://open.er-api.com/v6/latest/USD")
            .timeout(std::time::Duration::from_secs(8))
            .call()
            .map_err(|e| LedgerError::InvalidInput(format!("FX feed unreachable (offline-safe): {e}")))?;
        let val: serde_json::Value = resp
            .into_json()
            .map_err(|e| LedgerError::InvalidInput(format!("Invalid FX JSON: {e}")))?;
        let mut out = Vec::new();
        if let Some(rates) = val["rates"].as_object() {
            for code in ["EUR", "GBP", "CAD", "JPY", "CHF", "AUD", "MXN"] {
                if let Some(per_usd) = rates.get(code).and_then(|v| v.as_f64()) {
                    if per_usd > 0.0 {
                        let usd_rate = (1.0 / per_usd * 10000.0).round() / 10000.0;
                        out.push((code.to_string(), usd_rate));
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn apply_fx_rates(&self, rates: &[(String, f64)]) -> Result<usize> {
        let mut updated = 0usize;
        for (code, rate) in rates {
            self.upsert_fx_rate(code, *rate)?;
            updated += 1;
        }
        Ok(updated)
    }


    pub fn refresh_fx_rates_online(&self) -> Result<usize> {
        let rates = Self::fetch_fx_rates_online()?;
        self.apply_fx_rates(&rates)
    }

    // --- Tier 3: Optional Passphrase Lock (Salted Iterated SHA-256, Pure Rust) ---
    fn sha256_bytes(data: &[u8]) -> [u8; 32] {
        const K: [u32; 64] = [
            0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
            0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
            0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
            0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
            0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
            0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
            0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
            0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
        ];
        let mut h: [u32; 8] = [
            0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,
            0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19,
        ];
        let mut msg = data.to_vec();
        let bit_len = (data.len() as u64) * 8;
        msg.push(0x80);
        while (msg.len() % 64) != 56 { msg.push(0); }
        msg.extend_from_slice(&bit_len.to_be_bytes());
        for chunk in msg.chunks(64) {
            let mut w = [0u32; 64];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]);
            }
            for i in 16..64 {
                let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
                let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
                w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
            }
            let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g; g = f; f = e; e = d.wrapping_add(t1);
                d = c; c = b; b = a; a = t1.wrapping_add(t2);
            }
            h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
        }
        let mut out = [0u8; 32];
        for (i, word) in h.iter().enumerate() {
            out[4*i..4*i+4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn hash_passphrase_rounds(salt: &str, passphrase: &str, rounds: usize) -> String {
        let mut buf = format!("{salt}:{passphrase}").into_bytes();
        for _ in 0..rounds {
            buf = Self::sha256_bytes(&buf).to_vec();
        }
        buf.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn hash_passphrase(salt: &str, passphrase: &str) -> String {
        let dk = Self::pbkdf2_hmac_sha256(passphrase.as_bytes(), salt.as_bytes(), 100_000);
        format!("pbkdf2:{}", Self::hex_encode(&dk))
    }

    pub fn is_vault_locked(&self) -> bool {
        self.get_setting("vault_passphrase_hash")
            .ok()
            .flatten()
            .map(|h| !h.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn set_vault_passphrase(&self, passphrase: &str) -> Result<()> {
        let trimmed = passphrase.trim();
        if trimmed.len() < 4 {
            return Err(LedgerError::InvalidInput("Passphrase must be at least 4 characters.".into()));
        }
        let hash = crate::crypto_v2::hash_passphrase_v2(trimmed)
            .map_err(LedgerError::InvalidInput)?;
        self.set_setting("vault_passphrase_salt", "")?;
        self.set_setting("vault_passphrase_hash", &hash)?;
        Ok(())
    }

    pub fn verify_vault_passphrase(&self, passphrase: &str) -> bool {
        let Some(salt) = self.get_setting("vault_passphrase_salt").ok().flatten() else {
            return true;
        };
        let Some(expected) = self.get_setting("vault_passphrase_hash").ok().flatten() else {
            return true;
        };
        if expected.trim().is_empty() {
            return true;
        }
        let trimmed = passphrase.trim();
        if expected.starts_with(crate::crypto_v2::HASH_PREFIX_V2) {
            crate::crypto_v2::verify_passphrase_v2(&expected, trimmed).unwrap_or(false)
        } else if let Some(hex) = expected.strip_prefix("pbkdf2:") {
            let dk = Self::pbkdf2_hmac_sha256(trimmed.as_bytes(), salt.as_bytes(), 100_000);
            if Self::constant_time_eq(Self::hex_encode(&dk).as_bytes(), hex.as_bytes()) {
                if let Ok(upgraded) = crate::crypto_v2::hash_passphrase_v2(trimmed) {
                    let _ = self.set_setting("vault_passphrase_hash", &upgraded);
                    let _ = self.set_setting("vault_passphrase_salt", "");
                }
                true
            } else {
                false
            }
        } else if let Some(hex) = expected.strip_prefix("v2:") {
            let calc = Self::hash_passphrase_rounds(&salt, trimmed, 100_000);
            if Self::constant_time_eq(calc.as_bytes(), hex.as_bytes()) {
                let _ = self.set_setting("vault_passphrase_hash", &Self::hash_passphrase(&salt, trimmed));
                true
            } else {
                false
            }
        } else if Self::constant_time_eq(Self::hash_passphrase_rounds(&salt, trimmed, 2048).as_bytes(), expected.as_bytes()) {
            let _ = self.set_setting("vault_passphrase_hash", &Self::hash_passphrase(&salt, trimmed));
            true
        } else {
            false
        }
    }

    pub fn clear_vault_passphrase(&self) -> Result<()> {
        self.set_setting("vault_passphrase_salt", "")?;
        self.set_setting("vault_passphrase_hash", "")?;
        Ok(())
    }



    // ===== v1.2.8 Core Methods =====

    pub fn upsert_budget_with_period(
        &self,
        id: Option<&str>,
        account_id: &str,
        monthly_limit: Decimal,
        rollover: bool,
        period: &str,
    ) -> Result<String> {
        let _ = self.ensure_column("budgets", "period", "TEXT NOT NULL DEFAULT 'Monthly'");
        let budget_id = self.upsert_budget(id, account_id, monthly_limit, rollover)?;
        let clean_period = match period.trim() {
            "Biweekly" | "Semimonthly" | "Monthly" => period.trim(),
            _ => "Monthly",
        };
        self.conn.execute(
            "UPDATE budgets SET period = ?1 WHERE id = ?2",
            params![clean_period, &budget_id],
        )?;
        Ok(budget_id)
    }

    pub fn list_subscription_trackers(&self) -> Result<Vec<SubscriptionTracker>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, amount, cadence_days, next_renewal_date, status, cancel_url, notes, last_price
             FROM subscription_trackers ORDER BY next_renewal_date ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let last_p: Option<String> = r.get(8)?;
            Ok(SubscriptionTracker {
                id: r.get(0)?,
                name: r.get(1)?,
                amount: Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                cadence_days: r.get(3)?,
                next_renewal_date: r.get(4)?,
                status: r.get(5)?,
                cancel_url: r.get(6)?,
                notes: r.get(7)?,
                last_price: last_p.and_then(|s| Decimal::from_str(&s).ok()),
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_subscription_tracker(
        &self,
        id: Option<&str>,
        name: &str,
        amount: Decimal,
        cadence_days: i32,
        next_renewal_date: &str,
        status: &str,
        cancel_url: &str,
        notes: &str,
        last_price: Option<Decimal>,
    ) -> Result<String> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return Err(LedgerError::InvalidInput("Subscription name cannot be empty.".into()));
        }
        let sid = id.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let clean_status = match status.trim() {
            "Active" | "To Cancel" | "Canceled" => status.trim(),
            _ => "Active",
        };
        let lp = last_price.map(|d| d.abs().round_dp(2).to_string());
        self.conn.execute(
            "INSERT INTO subscription_trackers (id, name, amount, cadence_days, next_renewal_date, status, cancel_url, notes, last_price)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               amount = excluded.amount,
               cadence_days = excluded.cadence_days,
               next_renewal_date = excluded.next_renewal_date,
               status = excluded.status,
               cancel_url = excluded.cancel_url,
               notes = excluded.notes,
               last_price = COALESCE(excluded.last_price, subscription_trackers.last_price)",
            params![
                sid, clean_name, amount.abs().round_dp(2).to_string(),
                cadence_days.max(1), next_renewal_date.trim(), clean_status,
                cancel_url.trim(), notes.trim(), lp
            ],
        )?;
        Ok(sid)
    }

    pub fn delete_subscription_tracker(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM subscription_trackers WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    pub fn list_sinking_funds(&self) -> Result<Vec<SinkingFund>> {
        let today = Utc::now().date_naive();
        let mut stmt = self.conn.prepare(
            "SELECT id, name, target_amount, current_saved, target_date, category, linked_account_id
             FROM sinking_funds ORDER BY target_date ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                Decimal::from_str(&r.get::<_, String>(2)?).unwrap_or(Decimal::ZERO),
                Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO),
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, name, target, saved, target_date, category, linked_account_id) = row?;
            let months_remaining = NaiveDate::parse_from_str(&target_date, "%Y-%m-%d")
                .map(|dt| (((dt - today).num_days().max(1) as f64) / 30.4375).ceil() as i32)
                .unwrap_or(1)
                .max(1);
            let remaining = (target - saved).max(Decimal::ZERO);
            let monthly_set_aside = (remaining / Decimal::from(months_remaining)).round_dp(2);
            out.push(SinkingFund {
                id, name, target_amount: target.round_dp(2), current_saved: saved.round_dp(2),
                target_date, monthly_set_aside, months_remaining, category, linked_account_id,
            });
        }
        Ok(out)
    }

    pub fn upsert_sinking_fund(
        &self,
        id: Option<&str>,
        name: &str,
        target_amount: Decimal,
        current_saved: Decimal,
        target_date: &str,
        category: &str,
        linked_account_id: Option<&str>,
    ) -> Result<String> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return Err(LedgerError::InvalidInput("Sinking fund name cannot be empty.".into()));
        }
        let fid = id.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let linked = linked_account_id.map(str::trim).filter(|s| !s.is_empty());
        self.conn.execute(
            "INSERT INTO sinking_funds (id, name, target_amount, current_saved, target_date, category, linked_account_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               target_amount = excluded.target_amount,
               current_saved = excluded.current_saved,
               target_date = excluded.target_date,
               category = excluded.category,
               linked_account_id = excluded.linked_account_id",
            params![
                fid, clean_name, target_amount.abs().round_dp(2).to_string(),
                current_saved.max(Decimal::ZERO).round_dp(2).to_string(),
                target_date.trim(), category.trim(), linked
            ],
        )?;
        Ok(fid)
    }

    pub fn delete_sinking_fund(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM sinking_funds WHERE id = ?1", params![id.trim()])?;
        Ok(())
    }

    fn account_direct_balance(&self, account_id: &str) -> Decimal {
        let Ok(mut stmt) = self.conn.prepare("SELECT amount FROM splits WHERE account_id = ?1") else {
            return Decimal::ZERO;
        };
        let Ok(rows) = stmt.query_map(params![account_id], |r| r.get::<_, String>(0)) else {
            return Decimal::ZERO;
        };
        rows.flatten()
            .filter_map(|s| Decimal::from_str(&s).ok())
            .sum::<Decimal>()
            .round_dp(2)
    }

    pub fn convert_to_base_currency(&self, amount: Decimal, currency: &str) -> Decimal {
        let cur = currency.trim().to_uppercase();
        if cur.is_empty() || cur == "USD" {
            return amount.round_dp(2);
        }
        let rate: f64 = self.conn
            .query_row("SELECT usd_rate FROM fx_rates WHERE UPPER(currency) = ?1", params![cur], |r| r.get(0))
            .unwrap_or(1.0);
        let rate_dec = Decimal::from_f64_retain(rate).unwrap_or(Decimal::ONE);
        (amount * rate_dec).round_dp(2)
    }

    pub fn list_account_match_candidates(&self, account_id: &str, limit: usize) -> Result<Vec<LedgerAccountCandidate>> {
        let lim = limit.clamp(10, 500) as i64;
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.date, t.description, s.amount, s.reconcile_state
             FROM transactions t
             INNER JOIN splits s ON s.transaction_id = t.id
             WHERE s.account_id = ?1
             ORDER BY t.date DESC, t.id DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![account_id.trim(), lim], |r| {
            Ok(LedgerAccountCandidate {
                tx_id: r.get(0)?,
                date: r.get(1)?,
                description: r.get(2)?,
                amount: Decimal::from_str(&r.get::<_, String>(3)?).unwrap_or(Decimal::ZERO).round_dp(2),
                reconcile_state: r.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn import_receipt_to_ledger(
        &self,
        source_path: &Path,
        receipts_dir: &Path,
        account_id: &str,
        category_account_id: &str,
        date: &str,
        merchant: &str,
        amount: Decimal,
        notes: &str,
    ) -> Result<ReceiptAttachment> {
        let amt = amount.abs().round_dp(2);
        if amt <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput("Receipt amount must be greater than zero.".into()));
        }
        let desc = if merchant.trim().is_empty() { "Receipt Expense" } else { merchant.trim() };
        let tx_id = Uuid::new_v4().to_string();
        let tx = Transaction {
            id: tx_id.clone(),
            date: date.trim().to_string(),
            description: desc.to_string(),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: category_account_id.trim().to_string(),
                    account_name: String::new(),
                    amount: amt,
                    memo: notes.trim().to_string(),
                    reconcile_state: "N".to_string(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: account_id.trim().to_string(),
                    account_name: String::new(),
                    amount: -amt,
                    memo: notes.trim().to_string(),
                    reconcile_state: "N".to_string(),
                },
            ],
        };
        self.insert_transaction(&tx)?;
        self.attach_receipt(&tx_id, source_path, receipts_dir, desc, &amt.to_string(), notes)
    }

    pub fn get_safe_to_spend(&self) -> Result<SafeToSpendSummary> {
        let today = Utc::now().date_naive();
        let month_prefix = today.format("%Y-%m").to_string();
        let next_month = if today.month() == 12 {
            NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(today.year(), today.month() + 1, 1).unwrap()
        };
        let days_remaining = (next_month - today).num_days().max(1) as i32;

        // Liquid cash accounts (Asset + Cash category)
        let mut liquid_cash = Decimal::ZERO;
        for a in self.list_accounts()? {
            if a.account_type == AccountType::Asset && a.asset_category.eq_ignore_ascii_case("Cash") && !a.closed {
                let bal = self.account_direct_balance(&a.id);
                liquid_cash += self.convert_to_base_currency(bal, &a.currency);
            }
        }

        // Current month income & spending
        let mut monthly_income = Decimal::ZERO;
        let mut spent_this_month = Decimal::ZERO;
        {
            let mut stmt = self.conn.prepare(
                "SELECT a.account_type, a.currency, s.amount
                 FROM splits s
                 JOIN transactions t ON t.id = s.transaction_id
                 JOIN accounts a ON a.id = s.account_id
                 WHERE t.date LIKE ?1",
            )?;
            let like_pat = format!("{month_prefix}%");
            let rows = stmt.query_map(params![like_pat], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })?;
            for row in rows.flatten() {
                let amt = Decimal::from_str(&row.2).unwrap_or(Decimal::ZERO);
                if row.0 == "Income" {
                    monthly_income += self.convert_to_base_currency(-amt, &row.1);
                } else if row.0 == "Expense" {
                    spent_this_month += self.convert_to_base_currency(amt, &row.1);
                }
            }
            monthly_income = monthly_income.max(Decimal::ZERO);
            spent_this_month = spent_this_month.max(Decimal::ZERO);
        }

        // Upcoming 30-day recurring bills
        let horizon = today + Duration::days(30);
        let mut upcoming_bills_30d = Decimal::ZERO;
        for b in self.list_recurring_bills()? {
            if !b.is_income {
                if let Ok(dt) = NaiveDate::parse_from_str(&b.next_due_date, "%Y-%m-%d") {
                    if dt >= today && dt <= horizon {
                        upcoming_bills_30d += b.amount.abs();
                    }
                }
            }
        }

        let sinking_fund_monthly: Decimal = self.list_sinking_funds()?.iter().map(|f| f.monthly_set_aside).sum();
        let committed_budgets: Decimal = self.list_budgets()?.iter().map(|b| b.monthly_limit).sum();

        let base_pool = if monthly_income > Decimal::ZERO { monthly_income } else { liquid_cash };
        let safe_monthly = (base_pool - upcoming_bills_30d - sinking_fund_monthly - spent_this_month)
            .max(Decimal::ZERO)
            .round_dp(2);
        let safe_daily = (safe_monthly / Decimal::from(days_remaining)).round_dp(2);

        // Average daily burn over last 90 days for Age of Money & Cash Runway
        let cutoff_90 = (today - Duration::days(90)).format("%Y-%m-%d").to_string();
        let spend_90: Decimal = {
            let mut stmt = self.conn.prepare(
                "SELECT a.currency, s.amount
                 FROM splits s
                 JOIN transactions t ON t.id = s.transaction_id
                 JOIN accounts a ON a.id = s.account_id
                 WHERE a.account_type = 'Expense' AND t.date >= ?1",
            )?;
            let total: Decimal = stmt.query_map(params![cutoff_90], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                .flatten()
                .map(|(cur, amt_s)| {
                    let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO).abs();
                    self.convert_to_base_currency(amt, &cur)
                })
                .sum();
            total
        };
        // v2.6.0 (gap #2): age-of-money & runway in exact Decimal; convert once at display fields.
        let avg_daily_burn = spend_90 / Decimal::from(90);
        let liquid_d = liquid_cash.max(Decimal::ZERO);
        let age_of_money_days = if avg_daily_burn > Decimal::new(1, 2) {
            (liquid_d / avg_daily_burn).round().min(Decimal::from(999)).to_i32().unwrap_or(0)
        } else {
            0
        };
        let cash_runway_months = if avg_daily_burn > Decimal::new(1, 2) {
            ((liquid_d / (avg_daily_burn * Decimal::new(304375, 4))) * Decimal::from(10)).round().to_f64().unwrap_or(0.0) / 10.0
        } else {
            0.0
        };

        Ok(SafeToSpendSummary {
            base_currency: "USD".to_string(),
            liquid_cash: liquid_cash.round_dp(2),
            monthly_income: monthly_income.round_dp(2),
            upcoming_bills_30d: upcoming_bills_30d.round_dp(2),
            sinking_fund_monthly: sinking_fund_monthly.round_dp(2),
            committed_budgets: committed_budgets.round_dp(2),
            spent_this_month: spent_this_month.round_dp(2),
            safe_to_spend_monthly: safe_monthly,
            safe_to_spend_daily: safe_daily,
            days_remaining_in_month: days_remaining,
            age_of_money_days,
            cash_runway_months,
        })
    }

    pub fn get_cash_flow_calendar(&self, year: i32, month: u32) -> Result<Vec<CalendarDay>> {
        let first = NaiveDate::from_ymd_opt(year, month, 1)
            .ok_or_else(|| LedgerError::InvalidInput("Invalid year/month".into()))?;
        let next_month = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
        };
        let days_in_month = (next_month - first).num_days() as u32;

        // Starting liquid cash balance
        let mut running_bal = Decimal::ZERO;
        for a in self.list_accounts()? {
            if a.account_type == AccountType::Asset && a.asset_category.eq_ignore_ascii_case("Cash") && !a.closed {
                let bal = self.account_direct_balance(&a.id);
                running_bal += self.convert_to_base_currency(bal, &a.currency);
            }
        }

        let bills = self.list_recurring_bills()?;
        let mut out = Vec::with_capacity(days_in_month as usize);

        for d in 1..=days_in_month {
            let dt = NaiveDate::from_ymd_opt(year, month, d).unwrap();
            let mut events = Vec::new();
            let mut net = Decimal::ZERO;
            for b in &bills {
                let Ok(mut due) = NaiveDate::parse_from_str(&b.next_due_date, "%Y-%m-%d") else { continue };
                let step = b.cadence_days.max(1) as i64;
                // Project forward or backward to match dt
                while due < dt {
                    due += Duration::days(step);
                }
                while due > dt && (due - dt).num_days() >= step {
                    due -= Duration::days(step);
                }
                if due == dt {
                    let amt = b.amount.abs().round_dp(2);
                    if b.is_income {
                        net += amt;
                    } else {
                        net -= amt;
                    }
                    events.push(CalendarEvent {
                        title: b.description.clone(),
                        amount: amt,
                        is_income: b.is_income,
                        category: b.category.clone(),
                        source: if b.is_income { "income".into() } else { "bill".into() },
                    });
                }
            }
            running_bal = (running_bal + net).round_dp(2);
            out.push(CalendarDay {
                date: dt.format("%Y-%m-%d").to_string(),
                day: d,
                events,
                net_change: net.round_dp(2),
                projected_balance: running_bal,
            });
        }
        Ok(out)
    }

    pub fn get_merchant_analytics(&self, months: i64) -> Result<Vec<MerchantAnalytics>> {
        let lookback_days = months.clamp(1, 36) * 31;
        let cutoff = (Utc::now().date_naive() - Duration::days(lookback_days))
            .format("%Y-%m-%d")
            .to_string();

        let mut stmt = self.conn.prepare(
            "SELECT t.date, t.description, s.amount, a.name, a.currency
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Expense' AND t.date >= ?1
             ORDER BY t.date ASC",
        )?;

        struct Acc {
            display: String,
            total: Decimal,
            visits: usize,
            last_date: String,
            cats: HashMap<String, usize>,
            months: HashMap<String, Decimal>,
        }
        let mut map: HashMap<String, Acc> = HashMap::new();

        let rows = stmt.query_map(params![cutoff], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;

        for row in rows.flatten() {
            let (date, desc, amt_s, cat, cur) = row;
            let amt = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO).abs();
            if amt <= Decimal::ZERO { continue; }
            let usd = self.convert_to_base_currency(amt, &cur);
            let clean = desc.trim();
            if clean.is_empty() { continue; }
            let key = clean.to_lowercase();
            let ym = if date.len() >= 7 { date[..7].to_string() } else { date.clone() };
            let entry = map.entry(key).or_insert_with(|| Acc {
                display: clean.to_string(),
                total: Decimal::ZERO,
                visits: 0,
                last_date: date.clone(),
                cats: HashMap::new(),
                months: HashMap::new(),
            });
            entry.total += usd;
            entry.visits += 1;
            if date > entry.last_date { entry.last_date = date; }
            *entry.cats.entry(cat).or_insert(0) += 1;
            *entry.months.entry(ym).or_insert(Decimal::ZERO) += usd;
        }

        let mut out: Vec<MerchantAnalytics> = map.into_values().map(|a| {
            let top_cat = a.cats.into_iter().max_by_key(|(_, c)| *c).map(|(k, _)| k).unwrap_or_default();
            let mut trend: Vec<(String, Decimal)> = a.months.into_iter().map(|(m, v)| (m, v.round_dp(2))).collect();
            trend.sort_by(|x, y| x.0.cmp(&y.0));
            let avg = if a.visits > 0 { (a.total / Decimal::from(a.visits as i64)).round_dp(2) } else { Decimal::ZERO };
            MerchantAnalytics {
                merchant: a.display,
                total_spent: a.total.round_dp(2),
                visit_count: a.visits,
                avg_ticket: avg,
                top_category: top_cat,
                last_date: a.last_date,
                monthly_trend: trend,
            }
        }).collect();
        out.sort_by(|a, b| b.total_spent.cmp(&a.total_spent));
        out.truncate(50);
        Ok(out)
    }

    pub fn get_household_summary(&self) -> Result<HouseholdSummary> {
        let month_prefix = Utc::now().date_naive().format("%Y-%m").to_string();
        let like_pat = format!("{month_prefix}%");
        let mut by_owner: HashMap<String, HouseholdOwnerSummary> = HashMap::new();

        for owner in ["Primary", "Spouse", "Joint"] {
            by_owner.insert(owner.to_string(), HouseholdOwnerSummary {
                owner: owner.to_string(),
                assets: Decimal::ZERO,
                liabilities: Decimal::ZERO,
                net_worth: Decimal::ZERO,
                monthly_income: Decimal::ZERO,
                monthly_spend: Decimal::ZERO,
                account_count: 0,
            });
        }

        for a in self.list_accounts()? {
            if a.closed { continue; }
            let owner = if a.owner.trim().is_empty() { "Primary".to_string() } else { a.owner.trim().to_string() };
            let entry = by_owner.entry(owner.clone()).or_insert_with(|| HouseholdOwnerSummary {
                owner,
                assets: Decimal::ZERO,
                liabilities: Decimal::ZERO,
                net_worth: Decimal::ZERO,
                monthly_income: Decimal::ZERO,
                monthly_spend: Decimal::ZERO,
                account_count: 0,
            });
            entry.account_count += 1;
            let bal = self.convert_to_base_currency(self.account_direct_balance(&a.id), &a.currency);
            match a.account_type {
                AccountType::Asset => entry.assets += bal,
                AccountType::Liability => entry.liabilities += bal.abs(),
                _ => {}
            }
        }

        let mut stmt = self.conn.prepare(
            "SELECT COALESCE(NULLIF(TRIM(a.owner), ''), 'Primary'), a.account_type, a.currency, s.amount
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE t.date LIKE ?1 AND a.account_type IN ('Income', 'Expense')",
        )?;
        let rows = stmt.query_map(params![like_pat], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
        })?;
        for row in rows.flatten() {
            let amt = Decimal::from_str(&row.3).unwrap_or(Decimal::ZERO).abs();
            let usd = self.convert_to_base_currency(amt, &row.2);
            if let Some(entry) = by_owner.get_mut(&row.0) {
                if row.1 == "Income" { entry.monthly_income += usd; }
                else if row.1 == "Expense" { entry.monthly_spend += usd; }
            }
        }

        let mut owners: Vec<HouseholdOwnerSummary> = by_owner.into_values().map(|mut o| {
            o.assets = o.assets.round_dp(2);
            o.liabilities = o.liabilities.round_dp(2);
            o.net_worth = (o.assets - o.liabilities).round_dp(2);
            o.monthly_income = o.monthly_income.round_dp(2);
            o.monthly_spend = o.monthly_spend.round_dp(2);
            o
        }).collect();
        owners.sort_by_key(|o| match o.owner.as_str() { "Primary" => 0, "Spouse" => 1, "Joint" => 2, _ => 3 });
        let total_net_worth: Decimal = owners.iter().map(|o| o.net_worth).sum();
        let shared_goals = self.list_goals().unwrap_or_default();

        Ok(HouseholdSummary {
            owners,
            total_net_worth: total_net_worth.round_dp(2),
            shared_goals,
        })
    }

    pub fn get_spend_explorer_summary(
        &self,
        mode: &str,
        exclude_tags: &[String],
    ) -> Result<SpendExplorerSummary> {
        let today = Utc::now().date_naive();
        let cur_year = chrono::Datelike::year(&today);
        let cur_month = chrono::Datelike::month(&today);

        let (cur_prefix, prior_prefix, cur_label, prior_label, norm_mode) =
            if mode.eq_ignore_ascii_case("yoy") {
                let py = cur_year - 1;
                (
                    format!("{cur_year:04}-"),
                    format!("{py:04}-"),
                    format!("{cur_year} YTD"),
                    format!("{py} Full/Prior"),
                    "yoy".to_string(),
                )
            } else {
                let (py, pm) = if cur_month == 1 {
                    (cur_year - 1, 12)
                } else {
                    (cur_year, cur_month - 1)
                };
                (
                    format!("{cur_year:04}-{cur_month:02}-"),
                    format!("{py:04}-{pm:02}-"),
                    format!("{cur_year:04}-{cur_month:02}"),
                    format!("{py:04}-{pm:02}"),
                    "mom".to_string(),
                )
            };

        let norm_excludes: std::collections::HashSet<String> = exclude_tags
            .iter()
            .map(|t| t.trim().to_ascii_lowercase())
            .filter(|t| !t.is_empty())
            .collect();

        // Map transaction_id -> tags
        let mut tx_tags_map: HashMap<String, Vec<String>> = HashMap::new();
        {
            let mut ts = self
                .conn
                .prepare("SELECT transaction_id, tag FROM transaction_tags")?;
            let rows = ts.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for r in rows.flatten() {
                tx_tags_map
                    .entry(r.0)
                    .or_default()
                    .push(r.1.trim().to_ascii_lowercase());
            }
        }

        // Build last 6 month keys (YYYY-MM) for category sparklines
        let mut spark_months: Vec<String> = Vec::with_capacity(6);
        for offset in (0..6).rev() {
            let mut y = cur_year;
            let mut m = cur_month as i32 - offset;
            while m <= 0 {
                m += 12;
                y -= 1;
            }
            spark_months.push(format!("{y:04}-{m:02}"));
        }
        let cutoff_12m = (today - Duration::days(372)).format("%Y-%m-%d").to_string();
        let cutoff_yoy = format!("{}-01-01", cur_year - 1);
        let query_cutoff = if cutoff_yoy < cutoff_12m {
            cutoff_yoy
        } else {
            cutoff_12m.clone()
        };
        let ytd_prefix = format!("{cur_year:04}-");

        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.date, t.description, s.amount, a.id, a.name, a.currency
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Expense' AND t.date >= ?1
             ORDER BY t.date ASC",
        )?;

        struct CatAcc {
            name: String,
            cur: Decimal,
            pri: Decimal,
            monthly: HashMap<String, Decimal>,
        }
        struct MerchAcc {
            display: String,
            ytd: Decimal,
            total_12m: Decimal,
            visits: usize,
            last_date: String,
            cats: HashMap<String, usize>,
            months: HashMap<String, Decimal>,
        }

        let mut cat_map: HashMap<String, CatAcc> = HashMap::new();
        let mut merch_map: HashMap<String, MerchAcc> = HashMap::new();
        let mut excluded_tx_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut excluded_total = Decimal::ZERO;

        let rows = stmt.query_map(params![query_cutoff], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
            ))
        })?;

        for row in rows.flatten() {
            let (tx_id, dt, desc, amt_s, aid, cat_name, cur) = row;
            let raw = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            let amt = self.convert_to_base_currency_on_date(raw, &cur, &dt);

            if !norm_excludes.is_empty() {
                if let Some(tags) = tx_tags_map.get(&tx_id) {
                    if tags.iter().any(|t| norm_excludes.contains(t)) {
                        excluded_tx_ids.insert(tx_id);
                        excluded_total += amt.abs();
                        continue;
                    }
                }
            }

            let ym = if dt.len() >= 7 {
                dt[..7].to_string()
            } else {
                dt.clone()
            };

            let c_entry = cat_map.entry(aid).or_insert_with(|| CatAcc {
                name: cat_name.clone(),
                cur: Decimal::ZERO,
                pri: Decimal::ZERO,
                monthly: HashMap::new(),
            });
            if dt.starts_with(&cur_prefix) {
                c_entry.cur += amt;
            } else if dt.starts_with(&prior_prefix) {
                c_entry.pri += amt;
            }
            if spark_months.contains(&ym) {
                *c_entry.monthly.entry(ym.clone()).or_insert(Decimal::ZERO) += amt;
            }

            // Merchant rollups (trailing 12M + YTD)
            if dt >= cutoff_12m && amt > Decimal::ZERO {
                let clean = desc.trim();
                if !clean.is_empty() {
                    let key = clean.to_lowercase();
                    let m_entry = merch_map.entry(key).or_insert_with(|| MerchAcc {
                        display: clean.to_string(),
                        ytd: Decimal::ZERO,
                        total_12m: Decimal::ZERO,
                        visits: 0,
                        last_date: dt.clone(),
                        cats: HashMap::new(),
                        months: HashMap::new(),
                    });
                    m_entry.total_12m += amt;
                    if dt.starts_with(&ytd_prefix) {
                        m_entry.ytd += amt;
                    }
                    m_entry.visits += 1;
                    if dt > m_entry.last_date {
                        m_entry.last_date = dt.clone();
                    }
                    *m_entry.cats.entry(cat_name).or_insert(0) += 1;
                    *m_entry.months.entry(ym).or_insert(Decimal::ZERO) += amt;
                }
            }
        }

        let mut categories: Vec<CategoryVelocityRow> = Vec::new();
        let mut total_current = Decimal::ZERO;
        let mut total_prior = Decimal::ZERO;
        for (aid, c) in cat_map {
            let cur = c.cur.round_dp(2);
            let pri = c.pri.round_dp(2);
            let delta = (cur - pri).round_dp(2);
            let delta_pct = if pri.is_zero() {
                if cur.is_zero() {
                    0.0
                } else {
                    100.0
                }
            } else {
                let cf = cur.to_f64().unwrap_or(0.0);
                let pf = pri.to_f64().unwrap_or(1.0);
                (((cf - pf) / pf) * 1000.0).round() / 10.0
            };
            let sparkline = spark_months
                .iter()
                .map(|m| (m.clone(), c.monthly.get(m).copied().unwrap_or(Decimal::ZERO).round_dp(2)))
                .collect();
            total_current += cur;
            total_prior += pri;
            categories.push(CategoryVelocityRow {
                account_id: aid,
                category: c.name,
                current_amount: cur,
                prior_amount: pri,
                delta_amount: delta,
                delta_pct,
                monthly_sparkline: sparkline,
            });
        }
        categories.sort_by(|a, b| b.delta_amount.abs().cmp(&a.delta_amount.abs()));

        let cur_ym = format!("{cur_year:04}-{cur_month:02}");
        let mut merchants: Vec<MerchantYtdRow> = merch_map
            .into_values()
            .map(|m| {
                let top_cat = m
                    .cats
                    .into_iter()
                    .max_by_key(|(_, cnt)| *cnt)
                    .map(|(k, _)| k)
                    .unwrap_or_default();
                let mut trend: Vec<(String, Decimal)> = m
                    .months
                    .iter()
                    .map(|(mo, val)| (mo.clone(), val.round_dp(2)))
                    .collect();
                trend.sort_by(|a, b| a.0.cmp(&b.0));

                // Velocity: latest month in cur_ym (or last active month) vs trailing 3 prior months avg
                let latest_val = m.months.get(&cur_ym).copied().unwrap_or(Decimal::ZERO);
                let prior_3_sum: Decimal = spark_months
                    .iter()
                    .filter(|mo| *mo != &cur_ym)
                    .rev()
                    .take(3)
                    .map(|mo| m.months.get(mo).copied().unwrap_or(Decimal::ZERO))
                    .sum();
                let prior_3_avg = prior_3_sum / Decimal::from(3);
                let velocity_pct = if prior_3_avg > Decimal::ZERO {
                    let l = latest_val.to_f64().unwrap_or(0.0);
                    let p = prior_3_avg.to_f64().unwrap_or(1.0);
                    (((l - p) / p) * 1000.0).round() / 10.0
                } else if latest_val > Decimal::ZERO {
                    100.0
                } else {
                    0.0
                };

                let avg = if m.visits > 0 {
                    (m.total_12m / Decimal::from(m.visits as i64)).round_dp(2)
                } else {
                    Decimal::ZERO
                };
                MerchantYtdRow {
                    merchant: m.display,
                    ytd_spent: m.ytd.round_dp(2),
                    total_12m_spent: m.total_12m.round_dp(2),
                    visit_count: m.visits,
                    avg_ticket: avg,
                    velocity_pct,
                    top_category: top_cat,
                    last_date: m.last_date,
                    monthly_trend: trend,
                }
            })
            .collect();
        merchants.sort_by(|a, b| b.ytd_spent.cmp(&a.ytd_spent).then(b.total_12m_spent.cmp(&a.total_12m_spent)));
        merchants.truncate(30);

        Ok(SpendExplorerSummary {
            mode: norm_mode,
            current_label: cur_label,
            prior_label,
            exclude_tags: exclude_tags.to_vec(),
            excluded_tx_count: excluded_tx_ids.len(),
            excluded_total: excluded_total.round_dp(2),
            total_current: total_current.round_dp(2),
            total_prior: total_prior.round_dp(2),
            categories,
            merchants,
        })
    }

    pub fn compute_household_settlement(
        &self,
        partner_a: &str,
        partner_b: &str,
        partner_a_share_pct: Decimal,
        month_prefix: Option<&str>,
        shared_tag: &str,
    ) -> Result<PartnerSettlementResult> {
        let pa = if partner_a.trim().is_empty() { "Primary" } else { partner_a.trim() };
        let pb = if partner_b.trim().is_empty() { "Spouse" } else { partner_b.trim() };
        let share_pct = partner_a_share_pct.clamp(Decimal::ZERO, Decimal::from(100));
        let tag_needle = shared_tag.trim().to_ascii_lowercase();
        let prefix = month_prefix
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
            .map(String::from)
            .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m").to_string());
        let use_all = month_prefix
            .map(|s| s.trim().eq_ignore_ascii_case("all"))
            .unwrap_or(false);

        // Identify tagged transactions
        let mut tagged_txs: std::collections::HashSet<String> = std::collections::HashSet::new();
        if !tag_needle.is_empty() {
            let mut ts = self
                .conn
                .prepare("SELECT transaction_id, tag FROM transaction_tags")?;
            let rows = ts.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for r in rows.flatten() {
                if r.1.trim().eq_ignore_ascii_case(&tag_needle) {
                    tagged_txs.insert(r.0);
                }
            }
        }

        // For each transaction with an Expense split, determine which Asset/Liability account paid it
        let mut tx_payer_owner: HashMap<String, String> = HashMap::new();
        {
            let mut ps = self.conn.prepare(
                "SELECT s.transaction_id, COALESCE(NULLIF(TRIM(a.owner), ''), 'Primary')
                 FROM splits s
                 JOIN accounts a ON a.id = s.account_id
                 WHERE a.account_type IN ('Asset', 'Liability')
                   AND CAST(s.amount AS REAL) < 0",
            )?;
            let rows = ps.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for r in rows.flatten() {
                tx_payer_owner.entry(r.0).or_insert(r.1);
            }
        }

        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.date, a.currency, COALESCE(NULLIF(TRIM(a.owner), ''), 'Primary'), s.amount
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type = 'Expense'",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;

        let mut partner_a_paid = Decimal::ZERO;
        let mut partner_b_paid = Decimal::ZERO;
        let mut joint_paid = Decimal::ZERO;
        let mut counted_txs: std::collections::HashSet<String> = std::collections::HashSet::new();

        for row in rows.flatten() {
            let (tx_id, dt, cur, exp_owner, amt_s) = row;
            if !use_all && !dt.starts_with(&prefix) {
                continue;
            }
            let payer = tx_payer_owner
                .get(&tx_id)
                .cloned()
                .unwrap_or(exp_owner);
            let is_tagged = tagged_txs.contains(&tx_id);
            let is_joint_acct = payer.eq_ignore_ascii_case("Joint");

            if !is_tagged && !is_joint_acct {
                continue;
            }

            let raw = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO).abs();
            let usd = self.convert_to_base_currency_on_date(raw, &cur, &dt);
            counted_txs.insert(tx_id);

            if is_joint_acct {
                joint_paid += usd;
            } else if payer.eq_ignore_ascii_case(pa) {
                partner_a_paid += usd;
            } else if payer.eq_ignore_ascii_case(pb) {
                partner_b_paid += usd;
            } else {
                joint_paid += usd;
            }
        }

        let partner_paid_pool = partner_a_paid + partner_b_paid;
        let total_joint_spend = (partner_paid_pool + joint_paid).round_dp(2);
        let pa_fair = (partner_paid_pool * share_pct / Decimal::from(100)).round_dp(2);
        let pb_fair = (partner_paid_pool - pa_fair).round_dp(2);
        let diff = (pa_fair - partner_a_paid).round_dp(2);

        let (direction, settlement_amt) = if diff > Decimal::ZERO {
            (format!("{pa} owes {pb}"), diff)
        } else if diff < Decimal::ZERO {
            (format!("{pb} owes {pa}"), diff.abs())
        } else {
            ("Settled".to_string(), Decimal::ZERO)
        };

        Ok(PartnerSettlementResult {
            partner_a_label: pa.to_string(),
            partner_b_label: pb.to_string(),
            partner_a_paid_joint: partner_a_paid.round_dp(2),
            partner_b_paid_joint: partner_b_paid.round_dp(2),
            joint_account_paid: joint_paid.round_dp(2),
            total_joint_spend,
            partner_a_share_pct: share_pct,
            partner_a_fair_share: pa_fair,
            partner_b_fair_share: pb_fair,
            settlement_direction: direction,
            settlement_amount: settlement_amt,
            tagged_shared_count: counted_txs.len(),
        })
    }

    pub fn compute_budget_health_audit(&self) -> Result<BudgetHealthAudit> {
        let sts = self.get_safe_to_spend()?;
        let budgets = self.list_budgets()?;
        let subs = self.detect_subscriptions().unwrap_or_default();
        let mut score = 80i32;
        let mut strengths = Vec::new();
        let mut warnings = Vec::new();
        let mut recs = Vec::new();

        if sts.safe_to_spend_monthly > Decimal::ZERO {
            strengths.push(format!("Positive Safe-to-Spend buffer of ${} (${}/day remaining).", sts.safe_to_spend_monthly, sts.safe_to_spend_daily));
        } else {
            score -= 20;
            warnings.push("Safe-to-Spend is at $0.00 after upcoming bills and sinking funds.".into());
            recs.push("Trim discretionary spending or pause non-essential subscriptions for the rest of the month.".into());
        }

        if sts.cash_runway_months >= 6.0 {
            score += 10;
            strengths.push(format!("Strong cash runway of {:.1} months (Age of Money: {} days).", sts.cash_runway_months, sts.age_of_money_days));
        } else if sts.cash_runway_months > 0.0 && sts.cash_runway_months < 3.0 {
            score -= 10;
            warnings.push(format!("Liquid cash runway is {:.1} months (under 3-month target).", sts.cash_runway_months));
            recs.push("Direct surplus cash flow into an Emergency Reserve sinking fund.".into());
        }

        let over_budgets: Vec<&BudgetStatus> = budgets.iter().filter(|b| b.pct_used > 100.0).collect();
        if over_budgets.is_empty() && !budgets.is_empty() {
            score += 5;
            strengths.push(format!("All {} tracked budget categories are within limits.", budgets.len()));
        } else {
            for b in over_budgets.iter().take(3) {
                score -= 8;
                warnings.push(format!("{} is at {:.0}% of its {} budget (${} / ${}).", b.account_name, b.pct_used, b.period, b.actual_spent, b.monthly_limit));
            }
            if !over_budgets.is_empty() {
                recs.push("Rebalance over-budget categories or switch irregular expenses to Sinking Funds.".into());
            }
        }

        let hikes: Vec<&DetectedSubscription> = subs.iter().filter(|s| s.price_hike_detected).collect();
        if !hikes.is_empty() {
            score -= 5;
            for h in hikes.iter().take(2) {
                warnings.push(format!("Subscription price hike detected on {} (+{:.1}%).", h.description, h.price_change_pct.unwrap_or(0.0)));
            }
            recs.push("Review flagged subscriptions in Budgets & Bills and mark unused ones To Cancel.".into());
        }

        if recs.is_empty() {
            recs.push("Keep funding sinking funds automatically and review merchant trends monthly.".into());
        }

        score = score.clamp(10, 100);
        let headline = if score >= 85 {
            "Healthy Cash Flow & Disciplined Spending".to_string()
        } else if score >= 65 {
            "Solid Foundation with a Few Watch Items".to_string()
        } else {
            "Cash-Flow Pressure — Action Recommended".to_string()
        };

        Ok(BudgetHealthAudit {
            score,
            headline,
            strengths,
            warnings,
            recommendations: recs,
            used_ai: false,
        })
    }

    /// Atomically posts a balanced double-entry investment transaction and keeps `holdings` and `tax_lots`/`lot_disposals` synchronized.
    /// Reconcile an investment account's ledger split balance to match its Holdings Market Value
    /// by posting a balanced double-entry adjustment against Equity (`SUM(splits) == 0`).
    pub fn sync_account_ledger_to_holdings(&self, account_id: &str) -> Result<Decimal> {
        let rollups = self.get_investment_rollups()?;
        let target_mv = rollups
            .into_iter()
            .find(|r| r.account_id == account_id)
            .map(|r| r.market_value)
            .unwrap_or(Decimal::ZERO);

        let desc = self.get_descendant_ids(account_id)?;
        let mut ledger_bal = Decimal::ZERO;
        if !desc.is_empty() {
            let ids: Vec<String> = desc.into_iter().collect();
            let placeholders = vec!["?"; ids.len()].join(", ");
            let sql = format!("SELECT amount FROM splits WHERE account_id IN ({placeholders})");
            let mut stmt = self.conn.prepare(&sql)?;
            let db_p: Vec<crate::db_conn::DbParam> = ids.iter().cloned().map(crate::db_conn::DbParam::Text).collect();
            let rows = stmt.query_map(db_p, |r| r.get::<_, String>(0))?;
            for r in rows {
                ledger_bal += Decimal::from_str(&r?).unwrap_or(Decimal::ZERO);
            }
        }
        let diff = (target_mv - ledger_bal).round_dp(2);
        if diff.is_zero() {
            return Ok(Decimal::ZERO);
        }
        let (equity_id, _) = self.find_or_create_category_account("Investment Funding & Equity", "Equity")?;
        let tx_id = Uuid::new_v4().to_string();
        let today = Utc::now().format("%Y-%m-%d").to_string();
        self.insert_transaction(&Transaction {
            id: tx_id.clone(),
            date: today,
            description: "Ledger Sync to Holdings Market Value".to_string(),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: account_id.to_string(),
                    account_name: String::new(),
                    amount: diff,
                    memo: "Market value / ledger reconciliation".to_string(),
                    reconcile_state: "R".to_string(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id,
                    account_id: equity_id,
                    account_name: String::new(),
                    amount: -diff,
                    memo: "Market value / ledger reconciliation".to_string(),
                    reconcile_state: "R".to_string(),
                },
            ],
        })?;
        Ok(diff)
    }

    /// Retroactively re-points historical self-canceling `Security Purchase` / `Security Sale`
    /// (and other same-account Investment) 2-split transactions to `Investment Funding & Equity`
    /// while preserving `SUM(splits) == 0`.
    pub fn repair_self_canceling_brokerage_splits(&self) -> Result<usize> {
        let (equity_id, _) =
            self.find_or_create_category_account("Investment Funding & Equity", "Equity")?;

        struct SplitRow {
            tx_id: String,
            desc: String,
            split_id: String,
            account_id: String,
            amount: String,
            reconcile_state: String,
            account_type: String,
        }

        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.description, s.id, s.account_id, s.amount, s.reconcile_state, a.account_type
             FROM transactions t
             JOIN splits s ON s.transaction_id = t.id
             JOIN accounts a ON a.id = s.account_id
             WHERE t.id IN (
                 SELECT transaction_id
                 FROM splits
                 GROUP BY transaction_id
                 HAVING COUNT(*) = 2 AND COUNT(DISTINCT account_id) = 1
             )
             ORDER BY t.id, s.id",
        )?;

        let rows = stmt
            .query_map([], |r| {
                Ok(SplitRow {
                    tx_id: r.get(0)?,
                    desc: r.get(1)?,
                    split_id: r.get(2)?,
                    account_id: r.get(3)?,
                    amount: r.get(4)?,
                    reconcile_state: r.get(5)?,
                    account_type: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let mut by_tx: std::collections::BTreeMap<String, Vec<SplitRow>> =
            std::collections::BTreeMap::new();
        for row in rows {
            by_tx.entry(row.tx_id.clone()).or_default().push(row);
        }

        self.with_savepoint("mw_repair_splits", || {
            let mut repaired = 0usize;
            for (_tx_id, pair) in by_tx {
                if pair.len() != 2 {
                    continue;
                }
                let s1 = &pair[0];
                let s2 = &pair[1];
                if s1.account_id != s2.account_id || s1.account_id == equity_id {
                    continue;
                }
                let desc_l = s1.desc.to_ascii_lowercase();
                let is_trade_desc = desc_l.contains("security purchase")
                    || desc_l.contains("security sale")
                    || desc_l.contains("you bought")
                    || desc_l.contains("you sold")
                    || desc_l.contains("dividend reinvestment")
                    || desc_l.contains("reinvestment");
                let is_inv_acct = s1.account_type.eq_ignore_ascii_case("Investment");
                if !(is_trade_desc || is_inv_acct) {
                    continue;
                }
                let a1 = Decimal::from_str(&s1.amount).unwrap_or(Decimal::ZERO);
                let a2 = Decimal::from_str(&s2.amount).unwrap_or(Decimal::ZERO);
                if a1.is_zero() || !(a1 + a2).is_zero() {
                    continue;
                }
                let repoint_id = if s1.reconcile_state == "N" && s2.reconcile_state != "N" {
                    &s1.split_id
                } else {
                    &s2.split_id
                };
                self.conn.execute(
                    "UPDATE splits SET account_id = ?1 WHERE id = ?2",
                    params![equity_id, repoint_id],
                )?;
                repaired += 1;
            }
            Ok(repaired)
        })
    }

    pub fn record_investment_trade(&self, req: &InvestmentTradeRequest) -> Result<InvestmentTradeResult> {
        self.with_savepoint("mw_trade", || self.record_investment_trade_inner(req))
    }

    fn record_investment_trade_inner(&self, req: &InvestmentTradeRequest) -> Result<InvestmentTradeResult> {
        let ticker = req.ticker.trim().to_ascii_uppercase();
        if ticker.is_empty() {
            return Err(LedgerError::InvalidInput("Ticker symbol is required.".into()));
        }
        let date = req.date.trim();
        if date.is_empty() {
            return Err(LedgerError::InvalidInput("Trade date is required.".into()));
        }
        let action = req.action.trim().to_ascii_uppercase();
        let fee = req.fee.abs().round_dp(2);
        let existing_holdings = self.list_holdings()?;
        let holding_acct_id = self
            .resolve_holding_account(&req.account_id, &ticker)
            .unwrap_or_else(|_| req.account_id.clone());
        let cur_holding = existing_holdings
            .iter()
            .find(|h| h.account_id == holding_acct_id && h.ticker.eq_ignore_ascii_case(&ticker));

        let fallback_offset = self
            .conn
            .query_row(
                "SELECT id FROM accounts WHERE account_type = 'Equity' ORDER BY id ASC LIMIT 1",
                [],
                |r| r.get::<_, String>(0),
            )
            .ok();
        let ensure_equity = || -> Result<String> {
            if let Some(ref eid) = fallback_offset {
                return Ok(eid.clone());
            }
            let (id, _) = self.find_or_create_category_account("Investment Funding & Equity", "Equity")?;
            Ok(id)
        };

        let tx_id = Uuid::new_v4().to_string();
        let mut lots_created = 0usize;
        let mut lots_disposed = 0usize;
        let mut realized_gain = Decimal::ZERO;

        match action.as_str() {
            "BUY" | "REINVEST" => {
                if req.shares <= Decimal::ZERO || req.price < Decimal::ZERO {
                    return Err(LedgerError::InvalidInput("Shares must be > 0 and price >= 0.".into()));
                }
                let total = (req.shares * req.price + fee).round_dp(2);
                let cash_or_offset = req
                    .offset_account_id
                    .as_deref()
                    .or(req.cash_account_id.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && *s != req.account_id);
                let offset_id = match cash_or_offset {
                    Some(id) => id.to_string(),
                    None if action == "REINVEST" => self.find_or_create_category_account("Dividends & Interest", "Income")?.0,
                    None => ensure_equity()?,
                };
                let desc = if req.memo.trim().is_empty() {
                    format!("{action} {} {ticker} @ ${}", req.shares, req.price)
                } else {
                    req.memo.trim().to_string()
                };
                if total > Decimal::ZERO {
                    self.insert_transaction(&Transaction {
                        id: tx_id.clone(),
                        date: date.to_string(),
                        description: desc,
                        fitid: None,
                        splits: vec![
                            Split {
                                id: Uuid::new_v4().to_string(),
                                transaction_id: tx_id.clone(),
                                account_id: req.account_id.clone(),
                                account_name: String::new(),
                                amount: total,
                                memo: format!("{action} {ticker}"),
                                reconcile_state: "C".into(),
                            },
                            Split {
                                id: Uuid::new_v4().to_string(),
                                transaction_id: tx_id.clone(),
                                account_id: offset_id,
                                account_name: String::new(),
                                amount: -total,
                                memo: format!("{action} {ticker} funding"),
                                reconcile_state: "N".into(),
                            },
                        ],
                    })?;
                }
                let (new_shares, new_basis, ac, sec, er, dy) = match cur_holding {
                    Some(h) => (
                        (h.shares + req.shares).round_dp(6),
                        (h.cost_basis + total).round_dp(2),
                        h.asset_class.clone(),
                        h.sector.clone(),
                        h.expense_ratio_pct,
                        h.dividend_yield_pct,
                    ),
                    None => (
                        req.shares.round_dp(6),
                        total,
                        if req.asset_class.trim().is_empty() { "US Equity".into() } else { req.asset_class.clone() },
                        "Equity".into(),
                        0.05,
                        1.50,
                    ),
                };
                self.upsert_holding(&holding_acct_id, &ticker, &ac, &sec, new_shares, new_basis, req.price, er, dy)?;
                let basis_per_share = (total / req.shares).round_dp(4);
                self.add_tax_lot(&holding_acct_id, &ticker, date, req.shares, basis_per_share)?;
                lots_created = 1;
                Ok(InvestmentTradeResult {
                    transaction_id: tx_id,
                    lots_created,
                    lots_disposed,
                    realized_gain,
                    message: format!("Recorded {action} {} {ticker} @ ${} (ledger, holding & tax lot updated).", req.shares, req.price),
                })
            }
            "SELL" => {
                if req.shares <= Decimal::ZERO || req.price < Decimal::ZERO {
                    return Err(LedgerError::InvalidInput("Shares must be > 0 and price >= 0.".into()));
                }
                let Some(h) = cur_holding else {
                    return Err(LedgerError::InvalidInput(format!("No holding found for {ticker} in this account.")));
                };
                if req.shares > h.shares {
                    return Err(LedgerError::InvalidInput(format!("Cannot sell {} shares; only {} held.", req.shares, h.shares)));
                }
                let proceeds = (req.shares * req.price - fee).max(Decimal::ZERO).round_dp(2);
                let cash_or_offset = req
                    .cash_account_id
                    .as_deref()
                    .or(req.offset_account_id.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && *s != req.account_id);
                let offset_id = match cash_or_offset {
                    Some(id) => id.to_string(),
                    None => ensure_equity()?,
                };

                // Dispose matching open tax lots if sufficient lot shares exist
                let open_lot_shares: Decimal = self
                    .list_tax_lots()?
                    .into_iter()
                    .filter(|l| l.account_id == req.account_id && l.ticker.eq_ignore_ascii_case(&ticker))
                    .map(|l| l.remaining_shares)
                    .sum();
                let mut disposed_cost_basis = Decimal::ZERO;
                if open_lot_shares >= req.shares {
                    let method = req.lot_method.as_deref().unwrap_or("fifo");
                    let disposals = self.dispose_tax_lots(
                        &holding_acct_id,
                        &ticker,
                        date,
                        req.shares,
                        req.price,
                        method,
                        req.specific_lot_id.as_deref(),
                    )?;
                    lots_disposed = disposals.len();
                    realized_gain = disposals.iter().map(|d| d.realized_gain).sum::<Decimal>().round_dp(2);
                    disposed_cost_basis = disposals.iter().map(|d| d.cost_basis).sum::<Decimal>().round_dp(2);
                }

                let rem_shares = (h.shares - req.shares).max(Decimal::ZERO).round_dp(6);
                let rem_basis = if h.shares.is_zero() || rem_shares.is_zero() {
                    Decimal::ZERO
                } else if lots_disposed > 0 {
                    (h.cost_basis - disposed_cost_basis).max(Decimal::ZERO).round_dp(2)
                } else {
                    (h.cost_basis * (rem_shares / h.shares)).round_dp(2)
                };
                if rem_shares.is_zero() {
                    let _ = self.delete_holding(&h.id);
                } else {
                    self.upsert_holding(
                        &holding_acct_id,
                        &ticker,
                        &h.asset_class,
                        &h.sector,
                        rem_shares,
                        rem_basis,
                        req.price,
                        h.expense_ratio_pct,
                        h.dividend_yield_pct,
                    )?;
                }

                if proceeds > Decimal::ZERO {
                    let desc = if req.memo.trim().is_empty() {
                        format!("SELL {} {ticker} @ ${}", req.shares, req.price)
                    } else {
                        req.memo.trim().to_string()
                    };
                    self.insert_transaction(&Transaction {
                        id: tx_id.clone(),
                        date: date.to_string(),
                        description: desc,
                        fitid: None,
                        splits: vec![
                            Split {
                                id: Uuid::new_v4().to_string(),
                                transaction_id: tx_id.clone(),
                                account_id: offset_id,
                                account_name: String::new(),
                                amount: proceeds,
                                memo: format!("Proceeds {ticker}"),
                                reconcile_state: "C".into(),
                            },
                            Split {
                                id: Uuid::new_v4().to_string(),
                                transaction_id: tx_id.clone(),
                                account_id: req.account_id.clone(),
                                account_name: String::new(),
                                amount: -proceeds,
                                memo: format!("SELL {ticker}"),
                                reconcile_state: "C".into(),
                            },
                        ],
                    })?;
                }
                Ok(InvestmentTradeResult {
                    transaction_id: tx_id,
                    lots_created,
                    lots_disposed,
                    realized_gain,
                    message: format!("Sold {} {ticker} @ ${} (gain ${}, {} lot(s) disposed).", req.shares, req.price, realized_gain, lots_disposed),
                })
            }
            "DIVIDEND" | "FEE" => {
                let is_div = action == "DIVIDEND";
                let gross = if req.shares > Decimal::ZERO && req.price > Decimal::ZERO {
                    (req.shares * req.price).round_dp(2)
                } else {
                    req.price.abs().max(fee).round_dp(2)
                };
                if gross <= Decimal::ZERO {
                    return Err(LedgerError::InvalidInput("Dividend or fee amount must be > 0.".into()));
                }
                let cash_acct = req
                    .cash_account_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&req.account_id)
                    .to_string();
                let offset_id = match req.offset_account_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    Some(id) => id.to_string(),
                    None if is_div => self.find_or_create_category_account("Dividends & Interest", "Income")?.0,
                    None => self.find_or_create_category_account("Investment Fees", "Expense")?.0,
                };
                let (acct_amt, off_amt) = if is_div { (gross, -gross) } else { (-gross, gross) };
                let desc = if req.memo.trim().is_empty() {
                    format!("{action} {ticker}")
                } else {
                    req.memo.trim().to_string()
                };
                self.insert_transaction(&Transaction {
                    id: tx_id.clone(),
                    date: date.to_string(),
                    description: desc,
                    fitid: None,
                    splits: vec![
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id.clone(),
                            account_id: cash_acct,
                            account_name: String::new(),
                            amount: acct_amt,
                            memo: format!("{action} {ticker}"),
                            reconcile_state: "C".into(),
                        },
                        Split {
                            id: Uuid::new_v4().to_string(),
                            transaction_id: tx_id.clone(),
                            account_id: offset_id,
                            account_name: String::new(),
                            amount: off_amt,
                            memo: format!("{action} {ticker}"),
                            reconcile_state: "N".into(),
                        },
                    ],
                })?;
                Ok(InvestmentTradeResult {
                    transaction_id: tx_id,
                    lots_created: 0,
                    lots_disposed: 0,
                    realized_gain: Decimal::ZERO,
                    message: format!("Recorded {action} ${gross} for {ticker}."),
                })
            }
            other => Err(LedgerError::InvalidInput(format!("Unsupported investment action: {other}"))),
        }
    }

    pub fn list_fx_rate_history(&self, currency: Option<&str>) -> Result<Vec<(String, String, f64)>> {
        let mut out = Vec::new();
        if let Some(c) = currency.filter(|s| !s.trim().is_empty()) {
            let mut stmt = self.conn.prepare(
                "SELECT currency, as_of_date, usd_rate FROM fx_rate_history WHERE UPPER(currency) = UPPER(?1) ORDER BY as_of_date DESC LIMIT 90",
            )?;
            for r in stmt.query_map(params![c.trim()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT currency, as_of_date, usd_rate FROM fx_rate_history ORDER BY as_of_date DESC, currency ASC LIMIT 200",
            )?;
            for r in stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn get_monthly_cashflow_bars(&self, months: i64) -> Result<Vec<MonthlyCashflowBar>> {
        let n = months.clamp(1, 24);
        let today = Utc::now().date_naive();
        let cutoff = (today - Duration::days(n * 31)).format("%Y-%m-%d").to_string();
        let mut by_month: std::collections::BTreeMap<String, (Decimal, Decimal)> = std::collections::BTreeMap::new();
        for offset in (0..n).rev() {
            let d = today - Duration::days(offset * 30);
            by_month.entry(d.format("%Y-%m").to_string()).or_insert((Decimal::ZERO, Decimal::ZERO));
        }

        let mut stmt = self.conn.prepare(
            "SELECT substr(t.date, 1, 7) AS ym, a.account_type, a.currency, s.amount, t.date
             FROM splits s
             JOIN transactions t ON t.id = s.transaction_id
             JOIN accounts a ON a.id = s.account_id
             WHERE a.account_type IN ('Income', 'Expense') AND t.date >= ?1",
        )?;
        for r in stmt.query_map(params![cutoff], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?.flatten() {
            let (ym, atype, cur, amt_s, dt) = r;
            let raw = Decimal::from_str(&amt_s).unwrap_or(Decimal::ZERO);
            let usd = self.convert_to_base_currency_on_date(raw, &cur, &dt);
            let entry = by_month.entry(ym).or_insert((Decimal::ZERO, Decimal::ZERO));
            if atype == "Income" {
                entry.0 += -usd;
            } else {
                entry.1 += usd;
            }
        }
        Ok(by_month
            .into_iter()
            .map(|(month, (inc, exp))| {
                let inc_c = inc.max(Decimal::ZERO).round_dp(2);
                let exp_c = exp.max(Decimal::ZERO).round_dp(2);
                MonthlyCashflowBar {
                    month,
                    income: inc_c,
                    expense: exp_c,
                    net_savings: (inc_c - exp_c).round_dp(2),
                }
            })
            .collect())
    }

    pub fn get_net_worth_attribution(&self) -> Result<NetWorthAttribution> {
        let hist = self.list_net_worth_history()?;
        let summary = self.get_command_center_summary(None)?;
        let end_nw = summary.net_worth.round_dp(2);
        let today_str = Utc::now().format("%Y-%m-%d").to_string();
        let (start_date, start_nw) = hist
            .iter()
            .rev()
            .nth(1)
            .or_else(|| hist.first())
            .map(|p| (p.date.clone(), p.net_worth.round_dp(2)))
            .unwrap_or_else(|| (today_str.clone(), end_nw));
        let total_change = (end_nw - start_nw).round_dp(2);
        let pct_change = if start_nw.abs() > Decimal::ONE {
            ((total_change.to_f64().unwrap_or(0.0) / start_nw.abs().to_f64().unwrap_or(1.0)) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        let bars = self.get_monthly_cashflow_bars(1)?;
        let cash_savings_est = bars.last().map(|b| b.net_savings).unwrap_or(Decimal::ZERO);
        let unrealized_inv: Decimal = self.list_holdings()?.into_iter().map(|h| h.unrealized_gain).sum();
        let market_gain_est = if total_change.is_zero() {
            Decimal::ZERO
        } else {
            (total_change - cash_savings_est).round_dp(2).min(unrealized_inv.max(total_change))
        };
        let debt_paydown_est = if let Some(prev) = hist.iter().rev().nth(1) {
            (prev.total_liabilities - summary.total_liabilities).max(Decimal::ZERO).round_dp(2)
        } else {
            Decimal::ZERO
        };
        Ok(NetWorthAttribution {
            start_date,
            end_date: today_str,
            start_net_worth: start_nw,
            end_net_worth: end_nw,
            total_change,
            pct_change,
            market_gain_est,
            cash_savings_est,
            debt_paydown_est,
        })
    }

    pub fn project_dividends(&self) -> Result<Vec<DividendProjectionRow>> {
        let holdings = self.list_holdings()?;
        let mut out = Vec::new();
        for h in holdings {
            if h.ticker == "CASH" || h.dividend_yield_pct <= 0.0 || h.market_value <= Decimal::ZERO {
                continue;
            }
            let annual = h.est_annual_dividend.round_dp(2);
            let monthly = (annual / Decimal::from(12)).round_dp(2);
            let qualified_pct = if h.tax_bucket == TaxBucket::Taxable && !h.asset_class.to_ascii_lowercase().contains("bond") && !h.sector.to_ascii_lowercase().contains("reit") {
                0.85
            } else {
                0.0
            };
            let est_qual = (annual * Decimal::from_str(&format!("{qualified_pct:.2}")).unwrap_or(Decimal::ZERO)).round_dp(2);
            let cadence = if h.asset_class.to_ascii_lowercase().contains("bond") || h.ticker == "SGOV" || h.ticker == "BND" {
                "Monthly"
            } else {
                "Quarterly"
            }.to_string();
            out.push(DividendProjectionRow {
                ticker: h.ticker,
                account_name: h.account_name,
                tax_bucket: h.tax_bucket.as_str().to_string(),
                annual_dividend: annual,
                est_monthly_dividend: monthly,
                yield_pct: h.dividend_yield_pct,
                est_annual_qualified: est_qual,
                cadence,
            });
        }
        out.sort_by(|a, b| b.annual_dividend.cmp(&a.annual_dividend));
        Ok(out)
    }

}

#[cfg(test)]
mod register_tests {
    use super::*;

    #[test]
    fn test_register_running_balance_update_and_delete() {
        let db = Database::open_in_memory().expect("in-memory db");
        db.create_starter_accounts().expect("starter accounts");
        let accts = db.list_accounts().expect("list accounts");
        let checking = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let expense = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();
        let income = accts.iter().find(|a| a.name == "Deposits & Income").unwrap().id.clone();

        let tx1 = db
            .create_transaction_from_inputs(
                "2026-01-05",
                "Paycheck",
                &[
                    SplitInput { id: None, account_id: checking.clone(), amount: "2000.00".into(), memo: "".into(), reconcile_state: "C".into() },
                    SplitInput { id: None, account_id: income.clone(), amount: "-2000.00".into(), memo: "".into(), reconcile_state: "N".into() },
                ],
            )
            .expect("create tx1");

        let tx2 = db
            .create_transaction_from_inputs(
                "2026-01-10",
                "Groceries",
                &[
                    SplitInput { id: None, account_id: checking.clone(), amount: "-125.50".into(), memo: "Market".into(), reconcile_state: "N".into() },
                    SplitInput { id: None, account_id: expense.clone(), amount: "125.50".into(), memo: "".into(), reconcile_state: "N".into() },
                ],
            )
            .expect("create tx2");

        let rows = db.get_account_register(Some(&checking), false, None).expect("register");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, tx2);
        assert_eq!(rows[0].account_amount, Decimal::from_str("-125.50").unwrap());
        assert_eq!(rows[0].running_balance, Some(Decimal::from_str("1874.50").unwrap()));
        assert_eq!(rows[1].id, tx1);
        assert_eq!(rows[1].running_balance, Some(Decimal::from_str("2000.00").unwrap()));

        // Reject unbalanced update
        let bad = db.update_transaction_from_inputs(
            &tx2,
            "2026-01-10",
            "Bad Edit",
            None,
            &[
                SplitInput { id: None, account_id: checking.clone(), amount: "-100.00".into(), memo: "".into(), reconcile_state: "N".into() },
                SplitInput { id: None, account_id: expense.clone(), amount: "90.00".into(), memo: "".into(), reconcile_state: "N".into() },
            ],
        );
        assert!(bad.is_err());

        // Balanced update
        db.update_transaction_from_inputs(
            &tx2,
            "2026-01-10",
            "Groceries Updated",
            None,
            &[
                SplitInput { id: None, account_id: checking.clone(), amount: "-150.00".into(), memo: "Edited".into(), reconcile_state: "R".into() },
                SplitInput { id: None, account_id: expense.clone(), amount: "150.00".into(), memo: "".into(), reconcile_state: "N".into() },
            ],
        )
        .expect("update tx2");

        let rows2 = db.get_account_register(Some(&checking), false, None).expect("register after update");
        assert_eq!(rows2[0].description, "Groceries Updated");
        assert_eq!(rows2[0].reconcile_state, "R");
        assert_eq!(rows2[0].running_balance, Some(Decimal::from_str("1850.00").unwrap()));

        // Unlock reconciled split before deleting tx2 (v1.3.0 enforces 'R' lock)
        assert!(db.delete_transaction(&tx2).is_err());
        db.unreconcile_transaction(&tx2).expect("unreconcile tx2");
        db.delete_transaction(&tx2).expect("delete tx2");
        let rows3 = db.get_account_register(Some(&checking), false, None).expect("register after delete");
        assert_eq!(rows3.len(), 1);
        assert_eq!(rows3[0].running_balance, Some(Decimal::from_str("2000.00").unwrap()));
    }
}


#[cfg(test)]
mod v116_tests {
    use super::*;

    #[test]
    fn test_reconcile_splits_and_migration_runner() {
        let db = Database::open_in_memory().expect("in-memory db");
        let ver: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert!(ver >= 12);

        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let checking = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let income = accts.iter().find(|a| a.name == "Deposits & Income").unwrap().id.clone();

        db.create_transaction_from_inputs(
            "2026-02-01",
            "Deposit",
            &[
                SplitInput { id: None, account_id: checking.clone(), amount: "500.00".into(), memo: "".into(), reconcile_state: "N".into() },
                SplitInput { id: None, account_id: income.clone(), amount: "-500.00".into(), memo: "".into(), reconcile_state: "N".into() },
            ],
        )
        .unwrap();

        let rows = db.get_account_register(Some(&checking), false, None).unwrap();
        let sid = rows[0].splits.iter().find(|s| s.account_id == checking).unwrap().id.clone();
        let locked = db.reconcile_splits(&checking, &[sid]).unwrap();
        assert_eq!(locked, 1);

        let rows2 = db.get_account_register(Some(&checking), false, None).unwrap();
        assert_eq!(rows2[0].reconcile_state, "R");
    }
}

#[cfg(test)]
mod v117_tests {
    use super::*;

    fn mk_acct(id: &str, parent_id: Option<&str>, name: &str, account_type: AccountType) -> Account {
        Account {
            id: id.into(),
            parent_id: parent_id.map(|s| s.into()),
            name: name.into(),
            account_type,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Other".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }
    }

    #[test]
    fn credit_normal_display_signs_and_reparenting() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_account(&mk_acct("chk", None, "Checking", AccountType::Asset)).unwrap();
        db.upsert_account(&mk_acct("inc", None, "Income", AccountType::Income)).unwrap();
        db.upsert_account(&mk_acct("cc", None, "Credit Card", AccountType::Liability)).unwrap();
        db.upsert_account(&mk_acct("grp", None, "Banking", AccountType::Asset)).unwrap();

        db.create_transaction_from_inputs(
            "2026-12-01",
            "Paycheck",
            &[
                SplitInput { id: None, account_id: "chk".into(), amount: "500.00".into(), memo: "".into(), reconcile_state: "N".into() },
                SplitInput { id: None, account_id: "inc".into(), amount: "-500.00".into(), memo: "".into(), reconcile_state: "N".into() },
            ],
        ).unwrap();

        let tree = db.get_account_tree(true, None).unwrap();
        let inc_node = tree.iter().find(|n| n.account.id == "inc").unwrap();
        assert_eq!(inc_node.direct_balance, Decimal::from_str("500.00").unwrap());
        assert_eq!(inc_node.rolled_up_balance, Decimal::from_str("500.00").unwrap());

        let reg = db.get_account_register(Some("inc"), true, None).unwrap();
        assert_eq!(reg.len(), 1);
        assert_eq!(reg[0].account_amount, Decimal::from_str("500.00").unwrap());
        assert_eq!(reg[0].running_balance, Some(Decimal::from_str("500.00").unwrap()));

        let moved = db.reparent_accounts(&["chk".into()], Some("grp")).unwrap();
        assert_eq!(moved, 1);
        let tree2 = db.get_account_tree(true, None).unwrap();
        let grp_node = tree2.iter().find(|n| n.account.id == "grp").unwrap();
        assert_eq!(grp_node.rolled_up_balance, Decimal::from_str("500.00").unwrap());

        assert!(db.reparent_accounts(&["grp".into()], Some("chk")).is_err());
    }
}

#[cfg(test)]
mod v118_tests {
    use super::*;

    fn mk_acct(id: &str, name: &str, account_type: AccountType) -> Account {
        Account {
            id: id.into(),
            parent_id: None,
            name: name.into(),
            account_type,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Cash".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }
    }

    #[test]
    fn smart_rules_and_bulk_triage_preserve_double_entry() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_account(&mk_acct("chk", "Checking", AccountType::Asset)).unwrap();
        db.upsert_account(&mk_acct("uncat", "Uncategorized", AccountType::Expense)).unwrap();
        db.upsert_account(&mk_acct("groc", "Groceries", AccountType::Expense)).unwrap();

        let tx = Transaction {
            id: "tx1".into(),
            date: "2026-12-10".into(),
            description: "POS DEBIT 4821 CORNER MARKET #12".into(),
            fitid: Some("fit1".into()),
            splits: vec![
                Split {
                    id: "s1".into(),
                    transaction_id: "tx1".into(),
                    account_id: "chk".into(),
                    account_name: String::new(),
                    amount: Decimal::from_str("-42.50").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
                Split {
                    id: "s2".into(),
                    transaction_id: "tx1".into(),
                    account_id: "uncat".into(),
                    account_name: String::new(),
                    amount: Decimal::from_str("42.50").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
            ],
        };
        db.insert_transaction_with_review(&tx, true).unwrap();

        let reg = db.get_account_register(Some("chk"), true, None).unwrap();
        assert_eq!(reg.len(), 1);
        assert!(reg[0].needs_review);

        let rule_id = db.upsert_smart_rule(None, "CORNER MARKET", "Corner Market", "groc", 10).unwrap();
        let preview = db.preview_smart_rule("CORNER MARKET", "Corner Market", "groc").unwrap();
        assert_eq!(preview.len(), 1);
        assert_eq!(preview[0].proposed_payee, "Corner Market");

        let (matched, recat) = db.apply_smart_rules(true).unwrap();
        assert_eq!(matched, 1);
        assert_eq!(recat, 1);

        assert_eq!(db.bulk_set_needs_review(&["tx1".into()], false).unwrap(), 1);
        let reg2 = db.get_account_register(Some("chk"), true, None).unwrap();
        assert!(!reg2[0].needs_review);
        assert_eq!(reg2[0].description, "Corner Market");
        let sum: Decimal = reg2[0].splits.iter().map(|s| s.amount).sum();
        assert!(sum.is_zero());
        assert!(reg2[0].splits.iter().any(|s| s.account_id == "groc"));

        db.delete_smart_rule(&rule_id).unwrap();
        assert!(db.list_smart_rules().unwrap().is_empty());
    }
}


#[cfg(test)]
mod v119_tests {
    use super::*;

    #[test]
    fn bills_budgets_tags_watchlists_goals_and_debts_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let ver: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert!(ver >= 14);

        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let exp = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();

        // Insert 3 monthly subscription charges (exact double-entry SUM(splits) == 0)
        let mut tx_ids = Vec::new();
        for dt in ["2026-10-05", "2026-11-05", "2026-12-05"] {
            let tid = Uuid::new_v4().to_string();
            let tx = Transaction {
                id: tid.clone(),
                date: dt.to_string(),
                description: "STREAMING PLUS #442".to_string(),
                fitid: None,
                splits: vec![
                    Split {
                        id: Uuid::new_v4().to_string(),
                        transaction_id: tid.clone(),
                        account_id: exp.clone(),
                        account_name: String::new(),
                        amount: Decimal::new(1999, 2),
                        memo: "Monthly plan".into(),
                        reconcile_state: "N".into(),
                    },
                    Split {
                        id: Uuid::new_v4().to_string(),
                        transaction_id: tid.clone(),
                        account_id: chk.clone(),
                        account_name: String::new(),
                        amount: Decimal::new(-1999, 2),
                        memo: String::new(),
                        reconcile_state: "N".into(),
                    },
                ],
            };
            db.insert_transaction(&tx).unwrap();
            tx_ids.push(tid);
        }

        // Subscription detector finds the monthly charge
        let detected = db.detect_subscriptions().unwrap();
        assert_eq!(detected.len(), 1);
        assert_eq!(detected[0].cadence_days, 30);
        assert_eq!(detected[0].estimated_amount, Decimal::new(1999, 2));

        // Recurring bill & budget CRUD
        let bid = db.upsert_recurring_bill(None, "Streaming Plus", Decimal::new(1999, 2), 30, "2027-01-05", "Subscriptions", false).unwrap();
        assert_eq!(db.list_recurring_bills().unwrap().len(), 1);
        db.delete_recurring_bill(&bid).unwrap();
        assert!(db.list_recurring_bills().unwrap().is_empty());

        let bud_id = db.upsert_budget(None, &exp, Decimal::from(500), true).unwrap();
        assert_eq!(db.list_budgets().unwrap().len(), 1);
        db.delete_budget(&bud_id).unwrap();
        assert!(db.list_budgets().unwrap().is_empty());

        // Cross-cutting #tags & Spending Watchlists
        let added = db.bulk_add_tag(&tx_ids, "#Streaming-Sub").unwrap();
        assert_eq!(added, 3);
        let tags = db.list_tags().unwrap();
        assert_eq!(tags[0].tag, "streaming-sub");
        assert_eq!(tags[0].count, 3);

        let reg = db.get_account_register(Some(&chk), true, Some("#streaming-sub")).unwrap();
        assert_eq!(reg.len(), 3);
        assert!(reg[0].tags.contains(&"streaming-sub".to_string()));

        let wid = db.upsert_spending_watchlist(None, "Streaming Watch", "#streaming-sub", None, "", Decimal::from(50), true).unwrap();
        let wl = db.list_spending_watchlists().unwrap();
        assert_eq!(wl.len(), 1);
        assert_eq!(wl[0].tx_count, 3);
        assert_eq!(wl[0].spent_all_time, Decimal::new(5997, 2));
        db.delete_spending_watchlist(&wid).unwrap();

        // Goals (with linked account) & Debt Items CRUD
        let gid = db.upsert_goal_full(None, "Emergency Fund", "Safety", Decimal::from(10000), Decimal::from(2500), "2027-12-31", 1, Some(&chk)).unwrap();
        let goals = db.list_goals().unwrap();
        assert_eq!(goals.len(), 1);
        assert_eq!(goals[0].linked_account_id.as_deref(), Some(chk.as_str()));
        db.delete_goal(&gid).unwrap();

        let did = db.upsert_debt_item(None, "Auto Loan", Decimal::from(18000), 5.9, Decimal::from(350), None).unwrap();
        assert_eq!(db.list_debt_items().unwrap().len(), 1);
        db.delete_debt_item(&did).unwrap();
    }
}

#[cfg(test)]
mod v120_tests {
    use super::*;

    #[test]
    fn tax_lots_snapshots_sankey_and_envelopes_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let ver: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert!(ver >= 15);

        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let exp = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();
        let inc = accts.iter().find(|a| a.name == "Deposits & Income").unwrap().id.clone();

        // 1. Daily net worth snapshot is idempotent
        assert!(db.record_daily_net_worth_snapshot().unwrap());
        assert!(db.record_daily_net_worth_snapshot().unwrap());

        // 2. Tax lots + FIFO disposal (long-term vs short-term)
        let _lot1 = db.add_tax_lot(&chk, "VTI", "2024-01-15", Decimal::from(10), Decimal::from(220)).unwrap();
        let _lot2 = db.add_tax_lot(&chk, "VTI", "2026-09-01", Decimal::from(5), Decimal::from(280)).unwrap();
        let lots = db.list_tax_lots().unwrap();
        assert_eq!(lots.len(), 2);

        let disps = db.dispose_tax_lots(&chk, "VTI", "2026-12-01", Decimal::from(12), Decimal::from(300), "fifo", None).unwrap();
        assert_eq!(disps.len(), 2);
        assert!(disps[0].is_long_term);
        assert_eq!(disps[0].realized_gain, Decimal::from(800));
        assert!(!disps[1].is_long_term);
        assert_eq!(disps[1].realized_gain, Decimal::from(40));

        let tax_sum = db.get_annual_tax_summary(2026).unwrap();
        assert_eq!(tax_sum.long_term_realized_gain, Decimal::from(800));
        assert_eq!(tax_sum.short_term_realized_gain, Decimal::from(40));

        // 3. Cash flow Sankey & Envelope budget mode
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let ym = today[..7].to_string();
        let tx1_id = Uuid::new_v4().to_string();
        db.insert_transaction_with_review(&Transaction {
            id: tx1_id.clone(),
            date: today.clone(),
            description: "Salary".into(),
            fitid: None,
            splits: vec![
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx1_id.clone(), account_id: chk.clone(), account_name: String::new(), amount: Decimal::from(5000), memo: String::new(), reconcile_state: "C".into() },
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx1_id.clone(), account_id: inc.clone(), account_name: String::new(), amount: Decimal::from(-5000), memo: String::new(), reconcile_state: "C".into() },
            ],
        }, false).unwrap();

        let tx2_id = Uuid::new_v4().to_string();
        db.insert_transaction_with_review(&Transaction {
            id: tx2_id.clone(),
            date: today,
            description: "Groceries".into(),
            fitid: None,
            splits: vec![
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx2_id.clone(), account_id: exp.clone(), account_name: String::new(), amount: Decimal::from(600), memo: String::new(), reconcile_state: "C".into() },
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx2_id.clone(), account_id: chk.clone(), account_name: String::new(), amount: Decimal::from(-600), memo: String::new(), reconcile_state: "C".into() },
            ],
        }, false).unwrap();

        let sankey = db.get_cash_flow_sankey(3).unwrap();
        assert_eq!(sankey.total_income, Decimal::from(5000));
        assert_eq!(sankey.total_expenses, Decimal::from(600));
        assert_eq!(sankey.net_savings, Decimal::from(4400));

        db.upsert_budget(None, &exp, Decimal::from(1000), false).unwrap();
        db.set_budget_mode("envelope").unwrap();
        let env = db.get_envelope_budget_summary(Some(&ym)).unwrap();
        assert_eq!(env.mode, "envelope");
        assert_eq!(env.ready_to_assign, Decimal::from(4000));
        assert_eq!(env.envelopes[0].available, Decimal::from(400));
    }
}


#[cfg(test)]
mod v122_bugfix_tests {
    use super::*;
    use crate::io_ofx_csv::inspect_statement_metadata;

    #[test]
    fn qfx_metadata_balance_and_investment_rollup_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let tmp = std::env::temp_dir().join(format!("mimirwell_v122_{}.qfx", Uuid::new_v4()));
        std::fs::write(&tmp, "<OFX><SIGNONMSGSRSV1><FI><ORG>Example Bank</ORG></FI></SIGNONMSGSRSV1><BANKMSGSRSV1><STMTTRNRS><STMTRS><CURDEF>USD</CURDEF><BANKACCTFROM><ACCTID>99887766</ACCTID><ACCTTYPE>CHECKING</ACCTTYPE></BANKACCTFROM><LEDGERBAL><BALAMT>2450.75</BALAMT><DTASOF>20261201120000</DTASOF></LEDGERBAL></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>").unwrap();
        let meta = inspect_statement_metadata(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(meta.suggested_name, "Example Bank Checking (****7766)");
        assert_eq!(meta.ledger_balance, Some(Decimal::from_str("2450.75").unwrap()));

        db.upsert_account(&Account {
            id: "chk_new".into(),
            parent_id: None,
            name: meta.suggested_name.clone(),
            account_type: AccountType::Asset,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Cash".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }).unwrap();
        let adj = db.set_account_ending_balance("chk_new", meta.ledger_balance.unwrap(), meta.balance_as_of.as_deref(), true).unwrap();
        assert!(adj.is_some());
        let tree = db.get_account_tree(false, None).unwrap();
        let chk_node = tree.iter().find(|n| n.account.id == "chk_new").unwrap();
        assert_eq!(chk_node.direct_balance, Decimal::from_str("2450.75").unwrap());

        // Investment parent rollup + auto portfolio creation
        db.upsert_account(&Account {
            id: "inv_parent".into(),
            parent_id: None,
            name: "Investments".into(),
            account_type: AccountType::Asset,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Investments".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "inv_child".into(),
            parent_id: Some("inv_parent".into()),
            name: "Brokerage VTI".into(),
            account_type: AccountType::Asset,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Investments".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }).unwrap();
        db.set_account_ending_balance("inv_child", Decimal::from(15000), Some("2026-12-01"), false).unwrap();

        db.sync_investment_portfolios().unwrap();
        let holdings = db.list_holdings().unwrap();
        assert!(holdings.iter().any(|h| h.account_id == "inv_child" && h.ticker == "VTI" && h.market_value == Decimal::from(15000)));
        let rollups = db.get_investment_rollups().unwrap();
        let parent_rollup = rollups.iter().find(|r| r.account_id == "inv_parent").unwrap();
        assert_eq!(parent_rollup.market_value, Decimal::from(15000));
    }
}

#[cfg(test)]
mod v122_tier3_tests {
    use super::*;

    #[test]
    fn tier3_mappings_categories_insurance_alerts_and_passphrase_work_offline() {
        let db = Database::open_in_memory().unwrap();
        db.seed_demo_data().unwrap();

        // SimpleFIN mapping
        db.upsert_simplefin_mapping("ext_1", "External Checking", "Example Bank", Some("main_chk")).unwrap();
        let maps = db.list_simplefin_mappings().unwrap();
        assert_eq!(maps.len(), 1);
        assert_eq!(maps[0].local_account_id.as_deref(), Some("main_chk"));

        // Custom category
        let cat = db.upsert_custom_category("Collectibles", "Asset").unwrap();
        assert_eq!(cat.name, "Collectibles");
        assert!(db.list_custom_categories().unwrap().iter().any(|c| c.name == "Collectibles"));

        // Insurance policy & gap check
        db.upsert_insurance_policy(&InsurancePolicy {
            id: String::new(),
            policy_type: "Homeowners".into(),
            provider: "Mutual Insurer".into(),
            policy_number: "POL-100".into(),
            insured_person: "Joint".into(),
            coverage_amount: Decimal::from(500_000),
            deductible: Decimal::from(2_500),
            annual_premium: Decimal::from(2_400),
            renewal_date: "2026-12-25".into(),
            notes: "Annual policy".into(),
            property_id: None,
        }).unwrap();
        let gaps = db.check_insurance_coverage_gaps().unwrap();
        assert!(!gaps.is_empty());

        // Configurable alert
        db.upsert_alert_rule(None, "low_checking", Decimal::from(999_999), true, "Keep buffer").unwrap();
        let alerts = db.evaluate_alerts().unwrap();
        assert!(alerts.iter().any(|a| a.category == "Cash Alert"));

        // Passphrase lock
        assert!(!db.is_vault_locked());
        db.set_vault_passphrase("vault-pass-2026").unwrap();
        assert!(db.is_vault_locked());
        assert!(db.verify_vault_passphrase("vault-pass-2026"));
        assert!(!db.verify_vault_passphrase("wrong-pass"));
        db.clear_vault_passphrase().unwrap();
        assert!(!db.is_vault_locked());
    }

    #[test]
    fn vault_without_passphrase_starts_unlocked_for_absent_empty_or_whitespace() {
        let db = Database::open_in_memory().unwrap();
        // Absent row
        assert!(!db.is_vault_locked());
        assert!(db.verify_vault_passphrase(""));
        // Empty string
        db.set_setting("vault_passphrase_hash", "").unwrap();
        assert!(!db.is_vault_locked());
        assert!(db.verify_vault_passphrase(""));
        // Whitespace-only string
        db.set_setting("vault_passphrase_hash", "   \t\n").unwrap();
        assert!(!db.is_vault_locked());
        assert!(db.verify_vault_passphrase(""));
    }
}


#[cfg(test)]
mod v123_tests {
    use super::*;

    #[test]
    fn delete_account_cascade_removes_transactions_and_preserves_balance() {
        let db = Database::open_in_memory().unwrap();
        db.seed_demo_data().unwrap();

        // Safe delete still blocks when splits exist
        assert!(db.delete_account_cascade("main_chk", false).is_err());

        // Parent with sub-accounts is still blocked even with cascade = true
        assert!(db.delete_account_cascade("cash", true).is_err());

        // Cascade delete removes the account and all touching transactions
        let removed = db.delete_account_cascade("main_chk", true).unwrap();
        assert!(removed > 0);

        let remaining_splits: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM splits WHERE account_id = 'main_chk'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(remaining_splits, 0);

        // Verify double-entry invariant SUM(splits) == 0 across all remaining transactions
        let mut stmt = db
            .conn
            .prepare("SELECT transaction_id, amount FROM splits")
            .unwrap();
        let mut sums: std::collections::HashMap<String, Decimal> = std::collections::HashMap::new();
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .unwrap();
        for row in rows {
            let (tx_id, amt_str) = row.unwrap();
            let amt = amt_str.parse::<Decimal>().unwrap();
            *sums.entry(tx_id).or_insert(Decimal::ZERO) += amt;
        }
        for (tx_id, total) in sums {
            assert_eq!(total, Decimal::ZERO, "Transaction {tx_id} became unbalanced");
        }
    }
}


#[cfg(test)]
mod v124_tests {
    use super::*;

    #[test]
    fn ai_config_auto_category_and_dashboards_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let ver: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert!(ver >= 17);

        // 1) AI Config persistence
        let mut cfg = db.get_ai_config().unwrap();
        assert!(!cfg.enabled);
        cfg.enabled = true;
        cfg.provider = "openai".into();
        cfg.base_url = "https://api.example.invalid/".into();
        cfg.model = "gpt-test".into();
        cfg.allow_auto_create_accounts = true;
        db.save_ai_config(&cfg).unwrap();
        let loaded = db.get_ai_config().unwrap();
        assert!(loaded.enabled);
        assert_eq!(loaded.provider, "openai");
        assert_eq!(loaded.base_url, "https://api.example.invalid");
        assert!(loaded.allow_auto_create_accounts);

        // 2) Auto-create category + recategorize preserving SUM(splits) == 0
        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let uncat = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();

        let tx_id = "tx-v124-test".to_string();
        db.insert_transaction(&Transaction {
            id: tx_id.clone(),
            date: "2026-12-10".into(),
            description: "LOCAL MARKET #12".into(),
            fitid: None,
            splits: vec![
                Split {
                    id: "sp-v124-1".into(),
                    transaction_id: tx_id.clone(),
                    account_id: chk.clone(),
                    account_name: String::new(),
                    amount: Decimal::from(-42),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
                Split {
                    id: "sp-v124-2".into(),
                    transaction_id: tx_id.clone(),
                    account_id: uncat.clone(),
                    account_name: String::new(),
                    amount: Decimal::from(42),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
            ],
        })
        .unwrap();

        let res = db
            .apply_ai_categories(
                Some(&chk),
                &[AiCategoryApplyItem {
                    tx_id: tx_id.clone(),
                    target_account_id: None,
                    create_account_name: Some("Groceries".into()),
                    create_account_type: Some("Expense".into()),
                    normalized_payee: Some("Local Market".into()),
                    save_smart_rule: true,
                    rule_pattern: Some("LOCAL MARKET".into()),
                }],
            )
            .unwrap();
        assert_eq!(res.updated_transactions, 1);
        assert_eq!(res.created_accounts, 1);
        assert_eq!(res.created_rules, 1);

        // 3) Default + Custom Dashboards
        let dashes = db.list_dashboards().unwrap();
        assert_eq!(dashes.len(), 1);
        assert_eq!(dashes[0].widgets.len(), 8);
        let custom_id = db.upsert_dashboard(None, "Cash & Bills", false).unwrap();
        let wid = db
            .upsert_dashboard_widget(&DashboardWidgetRecord {
                id: String::new(),
                dashboard_id: custom_id.clone(),
                widget_type: "upcoming_bills".into(),
                title: "Bills 14d".into(),
                col_span: 2,
                sort_order: 0,
                config_json: r#"{"days":14}"#.into(),
            })
            .unwrap();
        assert!(!wid.is_empty());
        db.delete_dashboard(&custom_id).unwrap();
        assert_eq!(db.list_dashboards().unwrap().len(), 1);
    }
}


#[cfg(test)]
mod v125_tests {
    use super::*;

    #[test]
    fn auto_bucket_parent_rollups_and_transfer_creation_preserve_balance() {
        let db = Database::open_in_memory().unwrap();
        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let uncat = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();

        // 1) Auto-bucketed Expense, Income, and Investment categories
        let (groc_id, groc_new) = db.find_or_create_category_account("Groceries", "Expense").unwrap();
        assert!(groc_new);
        let (sal_id, sal_new) = db.find_or_create_category_account("Salary & Wages", "Income").unwrap();
        assert!(sal_new);
        let (inv_id, inv_new) = db.find_or_create_category_account("Brokerage Contributions", "Investment").unwrap();
        assert!(inv_new);

        let all = db.list_accounts().unwrap();
        let groc = all.iter().find(|a| a.id == groc_id).unwrap();
        let exp_parent = all.iter().find(|a| Some(&a.id) == groc.parent_id.as_ref()).unwrap();
        assert_eq!(exp_parent.name, "Expenses");

        let sal = all.iter().find(|a| a.id == sal_id).unwrap();
        let inc_parent = all.iter().find(|a| Some(&a.id) == sal.parent_id.as_ref()).unwrap();
        assert_eq!(inc_parent.name, "Income");

        let inv = all.iter().find(|a| a.id == inv_id).unwrap();
        let inv_parent = all.iter().find(|a| Some(&a.id) == inv.parent_id.as_ref()).unwrap();
        assert_eq!(inv_parent.name, "Investments");
        assert_eq!(inv.asset_category, "Investments");

        // 2) QFX batch commit creating a new Liability transfer account preserves SUM(splits) == 0
        let decisions = vec![StatementImportDecision {
            date: "2026-12-12".into(),
            description: "CARD AUTOPAY".into(),
            amount: Decimal::from(-250),
            memo: "Transfer".into(),
            fitid: Some("FIT-V125-XFER".into()),
            action: "import".into(),
            matched_tx_id: None,
            offset_account_id: None,
            create_account_name: Some("Travel Card".into()),
            create_account_type: Some("Liability".into()),
            normalized_payee: Some("Travel Card Payment".into()),
            target_account_id: None,
            ticker: None,
            shares: None,
            unit_price: None,
        }];
        let res = db.commit_statement_decisions_batch(&chk, &uncat, &decisions).unwrap();
        assert_eq!(res.imported, 1);
        assert_eq!(res.failed, 0);

        let all2 = db.list_accounts().unwrap();
        let card = all2.iter().find(|a| a.name == "Travel Card").unwrap();
        assert_eq!(card.account_type, AccountType::Liability);
        let liab_parent = all2.iter().find(|a| Some(&a.id) == card.parent_id.as_ref()).unwrap();
        assert_eq!(liab_parent.name, "Liabilities");

        let sum: Decimal = db
            .conn
            .prepare("SELECT amount FROM splits")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|r| r.unwrap().parse::<Decimal>().unwrap())
            .sum();
        assert!(sum.is_zero());
    }
}


#[cfg(test)]
mod v126_tests {
    use super::*;

    #[test]
    fn ticker_db_dynamic_valuation_and_date_filters_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let ver: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert!(ver >= 18);

        // Create investment account + holding
        db.upsert_account(&Account {
            id: "inv_dyn".into(),
            parent_id: None,
            name: "Brokerage Core".into(),
            account_type: AccountType::Asset,
            currency: "USD".into(),
            tax_bucket: TaxBucket::Taxable,
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Investments".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }).unwrap();
        db.upsert_holding(
            "inv_dyn", "VTI", "US Equity", "Broad Market",
            Decimal::from(100), Decimal::from(20000), Decimal::from(250), 0.03, 1.4,
        ).unwrap();

        // Sync ticker DB and update manual price to $300 -> dynamic market value = $30,000
        let tickers = db.list_tickers().unwrap();
        assert!(tickers.iter().any(|t| t.symbol == "VTI"));
        let updated = db.set_ticker_manual_price("VTI", Decimal::from(300), true).unwrap();
        assert_eq!(updated.last_price, Decimal::from(300));
        assert!(updated.manual_override);

        db.sync_investment_portfolios().unwrap();
        let holdings = db.list_holdings().unwrap();
        let vti = holdings.iter().find(|h| h.ticker == "VTI").unwrap();
        assert_eq!(vti.current_price, Decimal::from(300));
        assert_eq!(vti.market_value, Decimal::from(30000));

        let rollups = db.get_investment_rollups().unwrap();
        let r = rollups.iter().find(|x| x.account_id == "inv_dyn").unwrap();
        assert_eq!(r.market_value, Decimal::from(30000));

        // Respect manual_override during automated quote refresh
        let n_skipped = db.update_symbol_price_with_source("VTI", Decimal::from(111), "yahoo", true).unwrap();
        assert_eq!(n_skipped, 0);
        assert_eq!(db.list_holdings().unwrap().iter().find(|h| h.ticker == "VTI").unwrap().current_price, Decimal::from(300));

        // Quote settings round-trip
        let mut qs = db.get_quote_settings().unwrap();
        qs.enable_scraping = true;
        qs.providers = vec!["google_finance".into(), "yahoo".into(), "stooq".into()];
        let saved = db.save_quote_settings(&qs).unwrap();
        assert_eq!(saved.providers, vec!["google_finance", "yahoo", "stooq"]);

        // Date-filtered register check
        db.upsert_account(&Account {
            id: "chk_dt".into(),
            parent_id: None,
            name: "Checking".into(),
            account_type: AccountType::Asset,
            currency: "USD".into(),
            tax_bucket: TaxBucket::Taxable,
            owner: "Joint".into(),
            is_liquid: true,
            asset_category: "Cash".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "exp_dt".into(),
            parent_id: None,
            name: "Groceries".into(),
            account_type: AccountType::Expense,
            currency: "USD".into(),
            tax_bucket: TaxBucket::Exempt,
            owner: "Joint".into(),
            is_liquid: false,
            asset_category: "Expense".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        }).unwrap();
        db.insert_transaction(&Transaction {
            id: "tx_dt_1".into(),
            date: "2026-01-15".into(),
            description: "Early Shop".into(),
            fitid: None,
            splits: vec![
                Split { id: "sp_dt_1".into(), transaction_id: "tx_dt_1".into(), account_id: "exp_dt".into(), account_name: String::new(), amount: Decimal::from(50), memo: String::new(), reconcile_state: "n".into() },
                Split { id: "sp_dt_2".into(), transaction_id: "tx_dt_1".into(), account_id: "chk_dt".into(), account_name: String::new(), amount: Decimal::from(-50), memo: String::new(), reconcile_state: "n".into() },
            ],
        }).unwrap();
        db.insert_transaction(&Transaction {
            id: "tx_dt_2".into(),
            date: "2026-09-20".into(),
            description: "Recent Shop".into(),
            fitid: None,
            splits: vec![
                Split { id: "sp_dt_3".into(), transaction_id: "tx_dt_2".into(), account_id: "exp_dt".into(), account_name: String::new(), amount: Decimal::from(80), memo: String::new(), reconcile_state: "n".into() },
                Split { id: "sp_dt_4".into(), transaction_id: "tx_dt_2".into(), account_id: "chk_dt".into(), account_name: String::new(), amount: Decimal::from(-80), memo: String::new(), reconcile_state: "n".into() },
            ],
        }).unwrap();

        let filtered = db.get_account_register_filtered(None, true, None, Some("2026-06-01"), Some("2026-12-31")).unwrap();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].description, "Recent Shop");
    }
}

#[cfg(test)]
mod v127_tests {
    use super::*;

    #[test]
    fn holding_crud_account_organizer_and_screener_sync_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let inv_parent = Account {
            id: "inv-parent".into(),
            parent_id: None,
            name: "Brokerage Parent".into(),
            account_type: AccountType::Asset,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Primary".into(),
            is_liquid: true,
            asset_category: "Investments".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: "".into(),
        };
        let inv_child = Account {
            id: "inv-child".into(),
            parent_id: Some("inv-parent".into()),
            name: "Core Equity".into(),
            ..inv_parent.clone()
        };
        let dup_a = Account {
            id: "chk-1".into(),
            parent_id: None,
            name: "Main Checking".into(),
            account_type: AccountType::Asset,
            tax_bucket: TaxBucket::Exempt,
            currency: "USD".into(),
            owner: "Primary".into(),
            is_liquid: true,
            asset_category: "Cash".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: "".into(),
        };
        let dup_b = Account {
            id: "chk-2".into(),
            name: "Main Checking (2)".into(),
            ..dup_a.clone()
        };
        let eq = Account {
            id: "eq-open".into(),
            name: "Opening Balances".into(),
            account_type: AccountType::Equity,
            asset_category: "Other".into(),
            ..dup_a.clone()
        };
        for a in [&inv_parent, &inv_child, &dup_a, &dup_b, &eq] {
            db.upsert_account(a).unwrap();
        }

        // 1. Holding CRUD + dynamic ticker price valuation
        db.upsert_holding("inv-child", "VTI", "ETF", "Broad Market", Decimal::from_str("10").unwrap(), Decimal::from_str("2000").unwrap(), Decimal::from_str("250").unwrap(), 0.03, 1.4).unwrap();
        let hs = db.list_holdings().unwrap();
        assert_eq!(hs.len(), 1);
        db.update_holding(&hs[0].id, "inv-child", "VTI", "Mutual Fund", "US Equity", Decimal::from_str("12").unwrap(), Decimal::from_str("2400").unwrap(), Decimal::from_str("260").unwrap(), 0.03, 1.4).unwrap();
        let hs2 = db.list_holdings().unwrap();
        assert_eq!(hs2[0].asset_class, "Mutual Fund");
        assert_eq!(hs2[0].market_value, Decimal::from_str("3120.00").unwrap());

        // 2. Screener sync from tickers
        let synced = db.sync_screener_from_tickers().unwrap();
        assert!(synced >= 1);
        assert!(db.list_market_snapshots().unwrap().iter().any(|s| s.ticker == "VTI"));

        // 3. Account organizer duplicate detection + merge preserving SUM(splits) == 0
        let tx_rec = Transaction {
            id: "tx-1".into(),
            date: "2026-12-01".into(),
            description: "Deposit".into(),
            fitid: None,
            splits: vec![
                Split { id: "s1".into(), transaction_id: "tx-1".into(), account_id: "chk-2".into(), account_name: "".into(), amount: Decimal::from_str("500").unwrap(), memo: "".into(), reconcile_state: "n".into() },
                Split { id: "s2".into(), transaction_id: "tx-1".into(), account_id: "eq-open".into(), account_name: "".into(), amount: Decimal::from_str("-500").unwrap(), memo: "".into(), reconcile_state: "n".into() },
            ],
        };
        db.insert_transaction(&tx_rec).unwrap();
        let issues = db.scan_account_issues().unwrap();
        assert!(issues.iter().any(|i| i.issue_type == "duplicate"));
        let moved = db.merge_accounts("chk-2", "chk-1").unwrap();
        assert_eq!(moved, 1);

        // Verify double-entry sum == 0
        let sum: Decimal = db.conn.prepare("SELECT amount FROM splits").unwrap()
            .query_map([], |r| r.get::<_, String>(0)).unwrap()
            .map(|r| Decimal::from_str(&r.unwrap()).unwrap())
            .sum();
        assert_eq!(sum, Decimal::ZERO);

        db.delete_holding(&hs2[0].id).unwrap();
        assert!(db.list_holdings().unwrap().is_empty());
    }
}

#[cfg(test)]
mod v128_tests {
    use super::*;

    #[test]
    fn v128_backlog_engines_work_offline_and_preserve_balance() {
        let db = Database::open_in_memory().expect("open in-memory db");
        let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

        // Create cash, expense, and EUR account
        db.upsert_account(&Account {
            id: "chk_1".into(), parent_id: None, name: "Checking".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Primary".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "exp_sub".into(), parent_id: None, name: "Streaming".into(),
            account_type: AccountType::Expense, tax_bucket: TaxBucket::Exempt,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: false,
            asset_category: "Other".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        // Budget with Biweekly period
        let bid = db.upsert_budget_with_period(None, "exp_sub", Decimal::from_str("100").unwrap(), true, "Biweekly").unwrap();
        let budgets = db.list_budgets().unwrap();
        assert_eq!(budgets.len(), 1);
        assert_eq!(budgets[0].id, bid);
        assert_eq!(budgets[0].period, "Biweekly");

        // Subscription tracker + Sinking fund
        let sid = db.upsert_subscription_tracker(
            None, "StreamBox", Decimal::from_str("19.99").unwrap(), 30, &today, "To Cancel", "https://example.com/cancel", "Review", Some(Decimal::from_str("14.99").unwrap())
        ).unwrap();
        assert_eq!(db.list_subscription_trackers().unwrap().len(), 1);
        db.delete_subscription_tracker(&sid).unwrap();

        let fid = db.upsert_sinking_fund(None, "Property Tax", Decimal::from_str("2400").unwrap(), Decimal::from_str("600").unwrap(), "2027-06-01", "Taxes", None).unwrap();
        let funds = db.list_sinking_funds().unwrap();
        assert_eq!(funds.len(), 1);
        assert!(funds[0].monthly_set_aside > Decimal::ZERO);
        db.delete_sinking_fund(&fid).unwrap();

        // FX rate normalization
        db.upsert_fx_rate("EUR", 1.10).unwrap();
        assert_eq!(db.convert_to_base_currency(Decimal::from_str("100").unwrap(), "EUR"), Decimal::from_str("110.00").unwrap());

        // Receipt import -> balanced double-entry transaction
        let tmp_receipt = std::env::temp_dir().join("mimirwell_v128_test_receipt.txt");
        std::fs::write(&tmp_receipt, b"Test Receipt $42.50").unwrap();
        let tmp_dir = std::env::temp_dir().join("mimirwell_v128_receipts");
        let rec = db.import_receipt_to_ledger(
            &tmp_receipt,
            &tmp_dir,
            "chk_1",
            "exp_sub",
            &today,
            "Coffee Roasters",
            Decimal::from_str("42.50").unwrap(),
            "Team coffee",
        ).unwrap();
        assert_eq!(rec.merchant, "Coffee Roasters");
        let _ = std::fs::remove_file(&tmp_receipt);

        // Verify SUM(splits) == 0
        let sum_splits: Decimal = db.conn
            .prepare("SELECT amount FROM splits").unwrap()
            .query_map([], |r| r.get::<_, String>(0)).unwrap()
            .flatten()
            .filter_map(|s| Decimal::from_str(&s).ok())
            .sum();
        assert_eq!(sum_splits, Decimal::ZERO);

        // Safe-to-Spend, Calendar, Merchant Analytics, Household Summary, Budget Health Audit
        let sts = db.get_safe_to_spend().unwrap();
        assert_eq!(sts.base_currency, "USD");
        let cal = db.get_cash_flow_calendar(2026, 12).unwrap();
        assert_eq!(cal.len(), 31);
        let merchants = db.get_merchant_analytics(12).unwrap();
        assert_eq!(merchants.len(), 1);
        assert_eq!(merchants[0].merchant, "Coffee Roasters");
        let hh = db.get_household_summary().unwrap();
        assert!(hh.owners.len() >= 3);
        let audit = db.compute_budget_health_audit().unwrap();
        assert!(audit.score >= 10 && audit.score <= 100);
        let cands = db.list_account_match_candidates("chk_1", 50).unwrap();
        assert_eq!(cands.len(), 1);
    }

    #[test]
    fn v1213_p0_budgets_gains_and_cash_price_protection() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_account(&Account {
            id: "chk".into(), parent_id: None, name: "Checking".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "exp".into(), parent_id: None, name: "Dining".into(),
            account_type: AccountType::Expense, tax_bucket: TaxBucket::Exempt,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: false,
            asset_category: "Other".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "ira".into(), parent_id: None, name: "Roth IRA".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Roth,
            currency: "USD".into(), owner: "Primary".into(), is_liquid: true,
            asset_category: "Investments".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        let ym = Utc::now().format("%Y-%m").to_string();
        let cur_date = format!("{ym}-05");
        let cur_year = Utc::now().format("%Y").to_string();
        let prev_year = format!("{:04}", Utc::now().year() - 1);

        // Prior-year expense should NOT pollute current-month budget; refund reduces current-month spend
        for (id, date, amt) in [
            ("tx_old", format!("{prev_year}-06-15"), Decimal::from(900)),
            ("tx_cur", cur_date.clone(), Decimal::from(120)),
            ("tx_ref", cur_date.clone(), Decimal::from(-20)),
        ] {
            db.insert_transaction(&Transaction {
                id: id.into(), date, description: "Dining".into(), fitid: None,
                splits: vec![
                    Split { id: format!("{id}_1"), transaction_id: id.into(), account_id: "exp".into(), account_name: String::new(), amount: amt, memo: String::new(), reconcile_state: "N".into() },
                    Split { id: format!("{id}_2"), transaction_id: id.into(), account_id: "chk".into(), account_name: String::new(), amount: -amt, memo: String::new(), reconcile_state: "N".into() },
                ],
            }).unwrap();
        }
        db.upsert_budget(None, "exp", Decimal::from(300), false).unwrap();
        let budgets = db.list_budgets().unwrap();
        assert_eq!(budgets[0].actual_spent, Decimal::from(100));

        // YTD realized gains ignore prior-year disposals and Roth accounts
        db.add_tax_lot("chk", "VTI", &format!("{prev_year}-01-01"), Decimal::from(10), Decimal::from(100)).unwrap();
        db.dispose_tax_lots("chk", "VTI", &format!("{prev_year}-12-01"), Decimal::from(5), Decimal::from(150), "fifo", None).unwrap();
        db.dispose_tax_lots("chk", "VTI", &format!("{cur_year}-03-01"), Decimal::from(5), Decimal::from(140), "fifo", None).unwrap();
        db.add_tax_lot("ira", "VTI", &format!("{cur_year}-01-01"), Decimal::from(10), Decimal::from(100)).unwrap();
        db.dispose_tax_lots("ira", "VTI", &format!("{cur_year}-04-01"), Decimal::from(5), Decimal::from(200), "fifo", None).unwrap();
        let (st, lt) = db.get_ytd_realized_gains().unwrap();
        assert_eq!(st + lt, Decimal::from(200));

        // CASH symbol cannot be overwritten by automated quote updates
        let updated = db.update_symbol_price_with_source("CASH", Decimal::from(42), "yahoo", false).unwrap();
        assert_eq!(updated, 0);
    }

    #[test]
    fn v130_unified_trade_reconcile_lock_bill_autopost_and_backup_restore() {
        let mut db = Database::open_in_memory().unwrap();
        db.create_starter_accounts().unwrap();
        let accts = db.list_accounts().unwrap();
        let chk = accts.iter().find(|a| a.name == "Checking").unwrap().id.clone();
        let exp = accts.iter().find(|a| a.name == "Uncategorized Expenses").unwrap().id.clone();
        let card = accts.iter().find(|a| a.name == "Credit Card").unwrap().id.clone();

        db.upsert_account(&Account {
            id: "brok_1".into(), parent_id: None, name: "Brokerage".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Investments".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        // 1) Atomic BUY -> SELL -> DIVIDEND syncs holdings, tax_lots, lot_disposals & double-entry splits
        let buy_res = db.record_investment_trade(&InvestmentTradeRequest {
            account_id: "brok_1".into(), cash_account_id: Some(chk.clone()), offset_account_id: None,
            ticker: "VTI".into(), asset_class: "US Equity".into(), action: "BUY".into(),
            date: "2026-01-10".into(), shares: Decimal::from(10), price: Decimal::from(200),
            fee: Decimal::ZERO, lot_method: None, specific_lot_id: None, memo: String::new(),
        }).unwrap();
        assert_eq!(buy_res.lots_created, 1);
        assert_eq!(db.list_holdings().unwrap().iter().find(|h| h.ticker == "VTI").unwrap().shares, Decimal::from(10));
        assert_eq!(db.list_tax_lots().unwrap().len(), 1);

        let sell_res = db.record_investment_trade(&InvestmentTradeRequest {
            account_id: "brok_1".into(), cash_account_id: Some(chk.clone()), offset_account_id: None,
            ticker: "VTI".into(), asset_class: "US Equity".into(), action: "SELL".into(),
            date: "2026-06-10".into(), shares: Decimal::from(4), price: Decimal::from(250),
            fee: Decimal::ZERO, lot_method: Some("fifo".into()), specific_lot_id: None, memo: String::new(),
        }).unwrap();
        assert_eq!(sell_res.lots_disposed, 1);
        assert_eq!(sell_res.realized_gain, Decimal::from(200));
        assert_eq!(db.list_holdings().unwrap().iter().find(|h| h.ticker == "VTI").unwrap().shares, Decimal::from(6));

        db.record_investment_trade(&InvestmentTradeRequest {
            account_id: "brok_1".into(), cash_account_id: Some(chk.clone()), offset_account_id: None,
            ticker: "VTI".into(), asset_class: "US Equity".into(), action: "DIVIDEND".into(),
            date: "2026-07-01".into(), shares: Decimal::ZERO, price: Decimal::from(50),
            fee: Decimal::ZERO, lot_method: None, specific_lot_id: None, memo: String::new(),
        }).unwrap();

        // 2) Reconciliation lock blocks edit/delete until unlocked
        let reg = db.get_account_register(Some(&chk), false, None).unwrap();
        let target_tx_id = reg[0].id.clone();
        let target_split_id = reg[0].splits.iter().find(|s| s.account_id == chk).unwrap().id.clone();
        db.reconcile_splits(&chk, &[target_split_id]).unwrap();
        assert_eq!(db.list_reconciliation_sessions(Some(&chk)).unwrap().len(), 1);
        assert!(db.delete_transaction(&target_tx_id).is_err());
        db.unreconcile_transaction(&target_tx_id).unwrap();

        // 3) Recurring bill auto-posting
        let due_date = (Utc::now().date_naive() - Duration::days(1)).format("%Y-%m-%d").to_string();
        db.upsert_recurring_bill_full(
            None, "Fiber Internet", Decimal::from(80), 30, &due_date, "Utilities", false,
            Some(&chk), Some(&exp), true,
        ).unwrap();
        let posted = db.process_due_recurring_bills().unwrap();
        assert_eq!(posted, 1);

        // 4) Debt item syncs live balance from linked liability account
        db.create_transaction_from_inputs("2026-12-01", "Card Charge", &[
            SplitInput { id: None, account_id: exp.clone(), amount: "450".into(), memo: String::new(), reconcile_state: "N".into() },
            SplitInput { id: None, account_id: card.clone(), amount: "-450".into(), memo: String::new(), reconcile_state: "N".into() },
        ]).unwrap();
        db.upsert_debt_item(None, "Visa", Decimal::from(100), 19.99, Decimal::from(35), Some(&card)).unwrap();
        let debts = db.list_debt_items().unwrap();
        assert_eq!(debts[0].balance, Decimal::from(450));

        // 5) Atomic backup + restore roundtrip
        let tmp_dir = std::env::temp_dir().join(format!("mw_v130_bak_{}", Uuid::new_v4()));
        let bak_file = db.backup_to_directory(&tmp_dir, 5).unwrap();
        db.upsert_account(&Account {
            id: "temp_extra".into(), parent_id: None, name: "Temp Extra".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        assert!(db.list_accounts().unwrap().iter().any(|a| a.id == "temp_extra"));
        db.restore_from_backup(&bak_file).unwrap();
        assert!(!db.list_accounts().unwrap().iter().any(|a| a.id == "temp_extra"));
        let _ = std::fs::remove_dir_all(&tmp_dir);

        // 6) Double-entry invariant holds across entire ledger
        let sum_splits: Decimal = db.conn
            .prepare("SELECT amount FROM splits").unwrap()
            .query_map([], |r| r.get::<_, String>(0)).unwrap()
            .flatten()
            .filter_map(|s| Decimal::from_str(&s).ok())
            .sum();
        assert_eq!(sum_splits, Decimal::ZERO);
    }

    #[test]
    fn v140_allocation_targets_estate_crud_and_hifo_mintax_lots() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_account(&Account {
            id: "brok".into(), parent_id: None, name: "Brokerage".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Investments".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        // Allocation targets CRUD
        db.upsert_allocation_target("US Equity", 60.0).unwrap();
        db.upsert_allocation_target("Bonds", 40.0).unwrap();
        let targets = db.list_allocation_targets().unwrap();
        assert_eq!(targets.get("US Equity").copied(), Some(60.0));
        db.delete_allocation_target("Bonds").unwrap();
        assert!(!db.list_allocation_targets().unwrap().contains_key("Bonds"));

        // Estate document CRUD
        let doc_id = db.upsert_estate_document(None, "Living Trust", "Legal", "Safe Box", "Attorney copy", true).unwrap();
        assert_eq!(db.list_estate_documents().unwrap().len(), 1);
        db.delete_estate_document(&doc_id).unwrap();
        assert!(db.list_estate_documents().unwrap().is_empty());

        // HIFO disposes highest-basis lot first
        db.add_tax_lot("brok", "VTI", "2024-01-10", Decimal::from(5), Decimal::from(200)).unwrap();
        db.add_tax_lot("brok", "VTI", "2025-01-10", Decimal::from(5), Decimal::from(280)).unwrap();
        let disp = db.dispose_tax_lots("brok", "VTI", "2026-06-01", Decimal::from(5), Decimal::from(260), "hifo", None).unwrap();
        assert_eq!(disp.len(), 1);
        assert_eq!(disp[0].cost_basis, Decimal::from(1400));
        assert_eq!(disp[0].realized_gain, Decimal::from(-100));
    }

    #[test]
    fn v150_multicurrency_fx_encrypted_backup_anomalies_and_watchlist() {
        let tmp_dir = std::env::temp_dir().join(format!("mw_v150_db_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let db_path = tmp_dir.join("ledger.db");
        let bak_path = tmp_dir.join("vault.mwbak");

        let mut db = Database::open(&db_path).unwrap();
        db.upsert_fx_rate("CAD", 0.75).unwrap();
        assert_eq!(
            db.convert_to_base_currency_on_date(Decimal::from(100), "CAD", "2026-06-01"),
            Decimal::from(75)
        );

        db.upsert_account(&Account {
            id: "usd_chk".into(), parent_id: None, name: "USD Checking".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "cad_exp".into(), parent_id: None, name: "Toronto Travel".into(),
            account_type: AccountType::Expense, tax_bucket: TaxBucket::Taxable,
            currency: "CAD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Other".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        // Cross-currency balanced transaction (-75 USD == +100 CAD * 0.75)
        let tx_id = Uuid::new_v4().to_string();
        db.insert_transaction_with_review(&Transaction {
            id: tx_id.clone(),
            date: "2026-06-01".into(),
            description: "Montreal Hotel".into(),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: "usd_chk".into(),
                    account_name: String::new(),
                    amount: Decimal::from_str("-75.00").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: "cad_exp".into(),
                    account_name: String::new(),
                    amount: Decimal::from_str("100.00").unwrap(),
                    memo: String::new(),
                    reconcile_state: "N".into(),
                },
            ],
        }, false).unwrap();

        // Watchlist add + delete
        db.upsert_watchlist("VTI", Decimal::from(240), "Core ETF").unwrap();
        let wl = db.list_watchlist().unwrap();
        assert_eq!(wl.len(), 1);
        db.delete_watchlist_item(&wl[0].id).unwrap();
        assert!(db.list_watchlist().unwrap().is_empty());

        // Duplicate charge detection
        let dup_date = Utc::now().date_naive().format("%Y-%m-%d").to_string();
        for _ in 0..2 {
            let dup_id = Uuid::new_v4().to_string();
            db.insert_transaction_with_review(&Transaction {
                id: dup_id.clone(),
                date: dup_date.clone(),
                description: "Coffee Roasters".into(),
                fitid: None,
                splits: vec![
                    Split {
                        id: Uuid::new_v4().to_string(),
                        transaction_id: dup_id.clone(),
                        account_id: "usd_chk".into(),
                        account_name: String::new(),
                        amount: Decimal::from_str("-12.50").unwrap(),
                        memo: String::new(),
                        reconcile_state: "N".into(),
                    },
                    Split {
                        id: Uuid::new_v4().to_string(),
                        transaction_id: dup_id.clone(),
                        account_id: "cad_exp".into(),
                        account_name: String::new(),
                        amount: Decimal::from_str("16.67").unwrap(),
                        memo: String::new(),
                        reconcile_state: "N".into(),
                    },
                ],
            }, false).unwrap();
        }
        let alerts = db.detect_anomalies_and_duplicates().unwrap();
        assert!(alerts.iter().any(|a| a.category.contains("Duplicate")));

        // Encrypted .mwbak backup + wrong-passphrase rejection + restore
        db.export_encrypted_backup(&bak_path, "StrongPass!99").unwrap();
        db.clear_all_data().unwrap();
        assert!(db.list_accounts().unwrap().is_empty());
        assert!(db.restore_encrypted_backup(&bak_path, "WrongPass").is_err());
        db.restore_encrypted_backup(&bak_path, "StrongPass!99").unwrap();
        assert_eq!(db.list_accounts().unwrap().len(), 2);

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn v160_avgcost_carryforward_niit_form8949_secrets_and_cashflow() {
        let tmp_dir = std::env::temp_dir().join(format!("mw_v160_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let db = Database::open_in_memory().unwrap();
        db.seed_demo_data().unwrap();

        // 1) Sealed secrets preserve masked "••••" round-trips
        let mut aicfg = db.get_ai_config().unwrap();
        aicfg.api_key = "sk-secret-v160-9999".into();
        db.save_ai_config(&aicfg).unwrap();
        assert_eq!(Database::mask_secret("sk-secret-v160-9999"), "••••9999");
        aicfg.api_key = "••••9999".into();
        db.save_ai_config(&aicfg).unwrap();
        assert_eq!(db.get_ai_config().unwrap().api_key, "sk-secret-v160-9999");

        // 2) avgcost pooled basis & prior-year $3k loss carryforward + Form 8949 export
        db.add_tax_lot("taxable_brok", "VOO", "2024-01-10", Decimal::from(10), Decimal::from(100)).unwrap();
        db.add_tax_lot("taxable_brok", "VOO", "2025-02-10", Decimal::from(10), Decimal::from(200)).unwrap();
        // Pooled avg cost = $150/sh -> disposing 10 shares at $50 yields -$1,000, wait let's dispose 10 at $50 -> -$1000, plus a 2025 loss of -$10,000
        db.add_tax_lot("taxable_brok", "LOSSX", "2024-06-01", Decimal::from(100), Decimal::from(200)).unwrap();
        let d25 = db.dispose_tax_lots("taxable_brok", "LOSSX", "2025-11-15", Decimal::from(100), Decimal::from(100), "fifo", None).unwrap();
        assert_eq!(d25[0].realized_gain, Decimal::from(-10_000));

        let avg_disp = db.dispose_tax_lots("taxable_brok", "VOO", "2026-06-01", Decimal::from(10), Decimal::from(160), "avgcost", None).unwrap();
        assert_eq!(avg_disp[0].cost_basis, Decimal::from(1500));
        assert_eq!(avg_disp[0].realized_gain, Decimal::from(100));

        let tax25 = db.get_annual_tax_summary(2025).unwrap();
        assert_eq!(tax25.ordinary_income_offset, Decimal::from(3000));
        assert_eq!(tax25.next_year_loss_carryforward, Decimal::from(7000));

        let tax26 = db.get_annual_tax_summary(2026).unwrap();
        assert_eq!(tax26.loss_carryforward_applied, Decimal::from(7000));
        assert!(tax26.next_year_loss_carryforward > Decimal::ZERO);

        let f8949_csv = tmp_dir.join("f8949.csv");
        crate::reports::export_financial_report(&db, "form8949", "csv", 2026, &f8949_csv).unwrap();
        let csv_body = std::fs::read_to_string(&f8949_csv).unwrap();
        assert!(csv_body.contains("VOO"));
        assert!(csv_body.contains("2024-01-10"));

        // 3) Monthly cashflow bars, net worth attribution, and dividend projection
        let bars = db.get_monthly_cashflow_bars(6).unwrap();
        assert!(!bars.is_empty());
        let attr = db.get_net_worth_attribution().unwrap();
        assert!(attr.end_net_worth != Decimal::ZERO);
        let divs = db.project_dividends().unwrap();
        assert!(!divs.is_empty());

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn repair_self_canceling_brokerage_splits_preserves_zero_sum() {
        let db = Database::open_in_memory().unwrap();
        db.seed_demo_data().unwrap();

        let tx_id = Uuid::new_v4().to_string();
        db.insert_transaction(&Transaction {
            id: tx_id.clone(),
            date: "2025-05-01".to_string(),
            description: "Security Purchase".to_string(),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: "taxable_brok".to_string(),
                    account_name: String::new(),
                    amount: Decimal::from(2500),
                    memo: "Buy ETF".to_string(),
                    reconcile_state: "C".to_string(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: "taxable_brok".to_string(),
                    account_name: String::new(),
                    amount: Decimal::from(-2500),
                    memo: "Offset".to_string(),
                    reconcile_state: "N".to_string(),
                },
            ],
        })
        .unwrap();

        let fixed = db.repair_self_canceling_brokerage_splits().unwrap();
        assert_eq!(fixed, 1);
        assert_eq!(db.conn_query_imbalance_count().unwrap(), 0);
        // Running a second time is idempotent
        assert_eq!(db.repair_self_canceling_brokerage_splits().unwrap(), 0);
    }

    #[test]
    fn v254_spend_explorer_and_household_settlement_work_offline() {
        let db = Database::open_in_memory().unwrap();
        let today = Utc::now().date_naive();
        let cur_ym = today.format("%Y-%m").to_string();
        let cur_date = today.format("%Y-%m-%d").to_string();

        db.upsert_account(&Account {
            id: "chk_a".into(), parent_id: None, name: "Primary Checking".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Primary".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "chk_b".into(), parent_id: None, name: "Spouse Checking".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Spouse".into(), is_liquid: true,
            asset_category: "Cash".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "exp_groc".into(), parent_id: None, name: "Groceries".into(),
            account_type: AccountType::Expense, tax_bucket: TaxBucket::Exempt,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: false,
            asset_category: "Other".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        // Primary pays $200 shared groceries (tagged joint)
        let tx1 = Uuid::new_v4().to_string();
        db.insert_transaction(&Transaction {
            id: tx1.clone(),
            date: cur_date.clone(),
            description: "Corner Market".into(),
            fitid: None,
            splits: vec![
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx1.clone(), account_id: "chk_a".into(), account_name: String::new(), amount: Decimal::from(-200), memo: String::new(), reconcile_state: "N".into() },
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx1.clone(), account_id: "exp_groc".into(), account_name: String::new(), amount: Decimal::from(200), memo: String::new(), reconcile_state: "N".into() },
            ],
        }).unwrap();
        db.set_transaction_tags(&tx1, &["joint".into()]).unwrap();

        // Primary pays $1000 one-off appliance (tagged one-off)
        let tx2 = Uuid::new_v4().to_string();
        db.insert_transaction(&Transaction {
            id: tx2.clone(),
            date: cur_date.clone(),
            description: "Appliance Depot".into(),
            fitid: None,
            splits: vec![
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx2.clone(), account_id: "chk_a".into(), account_name: String::new(), amount: Decimal::from(-1000), memo: String::new(), reconcile_state: "N".into() },
                Split { id: Uuid::new_v4().to_string(), transaction_id: tx2.clone(), account_id: "exp_groc".into(), account_name: String::new(), amount: Decimal::from(1000), memo: String::new(), reconcile_state: "N".into() },
            ],
        }).unwrap();
        db.set_transaction_tags(&tx2, &["one-off".into()]).unwrap();

        // Spend explorer with one-off exclusion
        let explorer = db.get_spend_explorer_summary("mom", &["one-off".into()]).unwrap();
        assert_eq!(explorer.excluded_tx_count, 1);
        assert_eq!(explorer.excluded_total, Decimal::from(1000));
        assert_eq!(explorer.total_current, Decimal::from(200));
        assert_eq!(explorer.categories.len(), 1);
        assert_eq!(explorer.categories[0].monthly_sparkline.len(), 6);
        assert_eq!(explorer.merchants.len(), 1);
        assert_eq!(explorer.merchants[0].merchant, "Corner Market");
        assert_eq!(explorer.merchants[0].ytd_spent, Decimal::from(200));

        // Household settlement: Primary paid $200, Spouse paid $0, 50/50 -> Spouse owes Primary $100
        let settle = db.compute_household_settlement("Primary", "Spouse", Decimal::from(50), Some(&cur_ym), "joint").unwrap();
        assert_eq!(settle.partner_a_paid_joint, Decimal::from(200));
        assert_eq!(settle.partner_b_paid_joint, Decimal::ZERO);
        assert_eq!(settle.settlement_amount, Decimal::from(100));
        assert_eq!(settle.settlement_direction, "Spouse owes Primary");
        assert_eq!(db.conn_query_imbalance_count().unwrap(), 0);
    }

    #[test]
    #[ignore = "Requires live PostgreSQL 16+ via MIMIRWELL_TEST_PG_URL"]
    fn test_live_postgres_crud_e2e() {
        use crate::backend::{BackendConfig, TlsMode};
        use crate::models::{Account, AccountType, Split, SplitInput, Transaction};
        use rust_decimal::Decimal;
        use std::str::FromStr;
        use uuid::Uuid;

        let raw_url = std::env::var("MIMIRWELL_TEST_PG_URL")
            .expect("MIMIRWELL_TEST_PG_URL must be set to run test_live_postgres_crud_e2e");

        let without_scheme = raw_url
            .strip_prefix("postgres://")
            .or_else(|| raw_url.strip_prefix("postgresql://"))
            .expect("MIMIRWELL_TEST_PG_URL must start with postgres:// or postgresql://");

        let (authority_and_path, query) = without_scheme
            .split_once('?')
            .map(|(a, q)| (a, Some(q)))
            .unwrap_or((without_scheme, None));

        let (userinfo, host_port_db) = authority_and_path
            .rsplit_once('@')
            .expect("MIMIRWELL_TEST_PG_URL must include userinfo@host");

        let (username, password) = userinfo
            .split_once(':')
            .expect("MIMIRWELL_TEST_PG_URL must include user:password");

        let (host_port, database) = host_port_db
            .split_once('/')
            .expect("MIMIRWELL_TEST_PG_URL must include /database");

        let (host, port) = if let Some((h, p)) = host_port.rsplit_once(':') {
            (h.to_string(), p.parse::<u16>().expect("Invalid port in MIMIRWELL_TEST_PG_URL"))
        } else {
            (host_port.to_string(), 5432u16)
        };

        let mut tls_mode = TlsMode::Require;
        if let Some(q) = query {
            for pair in q.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    if k.eq_ignore_ascii_case("sslmode") {
                        tls_mode = match v.to_ascii_lowercase().as_str() {
                            "disable" | "prefer" => TlsMode::Disable,
                            "verify-full" => TlsMode::VerifyFull,
                            "verify-ca" => TlsMode::VerifyCa,
                            _ => TlsMode::Require,
                        };
                    }
                }
            }
        }

        let cfg = BackendConfig::Postgres {
            host,
            port,
            database: database.to_string(),
            username: username.to_string(),
            tls_mode,
            ca_cert_path: None,
            connect_timeout_secs: 10,
        };

        let db = Database::open_postgres(&cfg, password)
            .expect("Failed to open live PostgreSQL connection");
        assert!(db.is_postgres());

        let checking_id = format!("pg-e2e-chk-{}", Uuid::new_v4());
        let expense_id = format!("pg-e2e-exp-{}", Uuid::new_v4());
        let tx_id = format!("pg-e2e-tx-{}", Uuid::new_v4());

        // Start from a clean slate for our test IDs.
        let _ = db.conn.execute("DELETE FROM splits WHERE transaction_id = ?1", params![tx_id]);
        let _ = db.conn.execute("DELETE FROM transactions WHERE id = ?1", params![tx_id]);
        let _ = db.conn.execute("DELETE FROM accounts WHERE id IN (?1, ?2)", params![checking_id, expense_id]);

        // 1. Create two accounts and verify list_accounts returns them.
        let checking = Account {
            id: checking_id.clone(),
            parent_id: None,
            name: "E2E Checking".into(),
            account_type: AccountType::Asset,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Primary".into(),
            is_liquid: true,
            asset_category: "Cash".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        };
        let expense = Account {
            id: expense_id.clone(),
            parent_id: None,
            name: "E2E Groceries".into(),
            account_type: AccountType::Expense,
            tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(),
            owner: "Primary".into(),
            is_liquid: false,
            asset_category: "Other".into(),
            linked_asset_id: None,
            hidden: false,
            closed: false,
            beneficiary: String::new(),
        };
        db.upsert_account(&checking).expect("Failed to insert checking account");
        db.upsert_account(&expense).expect("Failed to insert expense account");

        let accounts = db.list_accounts().expect("list_accounts failed");
        assert!(accounts.iter().any(|a| a.id == checking_id));
        assert!(accounts.iter().any(|a| a.id == expense_id));

        // 2. Post a balanced double-entry transaction and verify readback.
        let amount = Decimal::from_str("123.45").unwrap();
        let tx = Transaction {
            id: tx_id.clone(),
            date: "2026-12-20".into(),
            description: "PG E2E Grocery Run".into(),
            fitid: None,
            splits: vec![
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: checking_id.clone(),
                    account_name: String::new(),
                    amount: -amount,
                    memo: "debit checking".into(),
                    reconcile_state: "N".into(),
                },
                Split {
                    id: Uuid::new_v4().to_string(),
                    transaction_id: tx_id.clone(),
                    account_id: expense_id.clone(),
                    account_name: String::new(),
                    amount,
                    memo: "credit expense".into(),
                    reconcile_state: "N".into(),
                },
            ],
        };
        db.insert_transaction(&tx).expect("Failed to insert balanced transaction");

        let txs = db
            .list_transactions(Some(&checking_id), false, None)
            .expect("list_transactions failed");
        assert!(txs.iter().any(|t| t.id == tx_id && t.description == "PG E2E Grocery Run"));

        let register = db
            .get_account_register(Some(&checking_id), false, None)
            .expect("get_account_register failed");
        assert!(register.iter().any(|r| r.id == tx_id && r.running_balance == Some(-amount)));

        // 3. Update the account and transaction, then reopen a fresh connection and verify persistence.
        let mut updated_checking = checking.clone();
        updated_checking.name = "E2E Checking Updated".into();
        db.upsert_account(&updated_checking).expect("Failed to update account");

        let updated_amount = Decimal::from_str("150.00").unwrap();
        let updated_inputs = vec![
            SplitInput {
                id: None,
                account_id: checking_id.clone(),
                amount: (-updated_amount).to_string(),
                memo: "updated checking".into(),
                reconcile_state: "N".into(),
            },
            SplitInput {
                id: None,
                account_id: expense_id.clone(),
                amount: updated_amount.to_string(),
                memo: "updated expense".into(),
                reconcile_state: "N".into(),
            },
        ];
        db.update_transaction_from_inputs(
            &tx_id,
            "2026-12-20",
            "PG E2E Grocery Run Updated",
            None,
            &updated_inputs,
        )
        .expect("Failed to update transaction");

        drop(db);

        let reopened = Database::open_postgres(&cfg, password)
            .expect("Failed to reopen live PostgreSQL connection");
        let reopened_accounts = reopened.list_accounts().expect("reopened list_accounts failed");
        assert!(reopened_accounts
            .iter()
            .any(|a| a.id == checking_id && a.name == "E2E Checking Updated"));

        let reopened_txs = reopened
            .list_transactions(Some(&checking_id), false, None)
            .expect("reopened list_transactions failed");
        assert!(reopened_txs
            .iter()
            .any(|t| t.id == tx_id && t.description == "PG E2E Grocery Run Updated"));

        let reopened_register = reopened
            .get_account_register(Some(&checking_id), false, None)
            .expect("reopened get_account_register failed");
        assert!(reopened_register
            .iter()
            .any(|r| r.id == tx_id && r.running_balance == Some(-updated_amount)));

        // 4. Clean up test rows.
        reopened.delete_transaction(&tx_id).expect("Failed to delete test transaction");
        reopened
            .conn
            .execute("DELETE FROM accounts WHERE id IN (?1, ?2)", params![checking_id, expense_id])
            .expect("Failed to delete test accounts");
    }
}
