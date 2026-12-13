use crate::error::{LedgerError, Result};
use crate::models::{Account, AccountType, SplitInput, TaxBucket};
use crate::Database;
use chrono::Utc;
use mimirwell_property::{
    baseline_market_benchmarks, build_schedule_e_report, estimate_dynamic_value,
    parse_decimal_or_zero, parse_fred_hpi_csv, summarize_properties, DynamicValuationResult,
    PropertyAsset, PropertyMaintenanceLog, PropertyMarketBenchmark, PropertyRentalEntry,
    PropertySummary, PropertyType, PropertyValuation, ScheduleEReport,
};
use rusqlite::params;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyLedgerSyncResult {
    pub created_count: usize,
    pub updated_count: usize,
    pub linked_loans_count: usize,
}

impl Database {
    pub fn list_property_assets(&self) -> Result<Vec<PropertyAsset>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, property_type, identifier, purchase_date, purchase_price,
                    current_value, loan_account_id, asset_account_id, annual_appreciation_pct,
                    annual_tax_cost, annual_insurance_cost, annual_maintenance_budget,
                    metric_value, year_built_or_model, auto_price_enabled, pricing_provider,
                    last_valued_at, notes
             FROM property_assets
             ORDER BY name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let p_str: String = r.get(5)?;
            let c_str: String = r.get(6)?;
            let app_str: String = r.get(9)?;
            let tax_str: String = r.get(10)?;
            let ins_str: String = r.get(11)?;
            let mnt_str: String = r.get(12)?;
            let auto_int: i64 = r.get(15)?;
            Ok(PropertyAsset {
                id: r.get(0)?,
                name: r.get(1)?,
                property_type: r.get(2)?,
                identifier: r.get(3)?,
                purchase_date: r.get(4)?,
                purchase_price: parse_decimal_or_zero(&p_str),
                current_value: parse_decimal_or_zero(&c_str),
                loan_account_id: r.get(7)?,
                asset_account_id: r.get(8)?,
                annual_appreciation_pct: parse_decimal_or_zero(&app_str),
                annual_tax_cost: parse_decimal_or_zero(&tax_str),
                annual_insurance_cost: parse_decimal_or_zero(&ins_str),
                annual_maintenance_budget: parse_decimal_or_zero(&mnt_str),
                metric_value: r.get(13)?,
                year_built_or_model: r.get(14)?,
                auto_price_enabled: auto_int != 0,
                pricing_provider: r.get(16)?,
                last_valued_at: r.get(17)?,
                notes: r.get(18)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_property_asset(&self, mut asset: PropertyAsset) -> Result<PropertyAsset> {
        let is_new = asset.id.trim().is_empty();
        if is_new {
            asset.id = Uuid::new_v4().to_string();
        }
        if asset.last_valued_at.trim().is_empty() {
            asset.last_valued_at = Utc::now().format("%Y-%m-%d").to_string();
        }
        if asset.annual_appreciation_pct == Decimal::ZERO && is_new {
            asset.annual_appreciation_pct =
                PropertyType::from_str_lossy(&asset.property_type).default_annual_rate_pct();
        }
        self.conn.execute(
            "INSERT INTO property_assets (
                id, name, property_type, identifier, purchase_date, purchase_price,
                current_value, loan_account_id, asset_account_id, annual_appreciation_pct,
                annual_tax_cost, annual_insurance_cost, annual_maintenance_budget,
                metric_value, year_built_or_model, auto_price_enabled, pricing_provider,
                last_valued_at, notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                property_type = excluded.property_type,
                identifier = excluded.identifier,
                purchase_date = excluded.purchase_date,
                purchase_price = excluded.purchase_price,
                current_value = excluded.current_value,
                loan_account_id = excluded.loan_account_id,
                asset_account_id = excluded.asset_account_id,
                annual_appreciation_pct = excluded.annual_appreciation_pct,
                annual_tax_cost = excluded.annual_tax_cost,
                annual_insurance_cost = excluded.annual_insurance_cost,
                annual_maintenance_budget = excluded.annual_maintenance_budget,
                metric_value = excluded.metric_value,
                year_built_or_model = excluded.year_built_or_model,
                auto_price_enabled = excluded.auto_price_enabled,
                pricing_provider = excluded.pricing_provider,
                last_valued_at = excluded.last_valued_at,
                notes = excluded.notes",
            params![
                asset.id,
                asset.name,
                asset.property_type,
                asset.identifier,
                asset.purchase_date,
                asset.purchase_price.to_string(),
                asset.current_value.to_string(),
                asset.loan_account_id,
                asset.asset_account_id,
                asset.annual_appreciation_pct.to_string(),
                asset.annual_tax_cost.to_string(),
                asset.annual_insurance_cost.to_string(),
                asset.annual_maintenance_budget.to_string(),
                asset.metric_value,
                asset.year_built_or_model,
                if asset.auto_price_enabled { 1 } else { 0 },
                asset.pricing_provider,
                asset.last_valued_at,
                asset.notes,
            ],
        )?;
        if is_new && asset.current_value > Decimal::ZERO {
            let _ = self.record_property_valuation(
                &asset.id,
                &asset.last_valued_at,
                asset.current_value,
                "Initial",
                "Initial asset valuation",
            );
        }
        Ok(asset)
    }

    pub fn delete_property_asset(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM property_assets WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_property_valuations(&self, property_id: &str) -> Result<Vec<PropertyValuation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, property_id, valuation_date, value, source, notes
             FROM property_valuations
             WHERE property_id = ?1
             ORDER BY valuation_date DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![property_id], |r| {
            let v_str: String = r.get(3)?;
            Ok(PropertyValuation {
                id: r.get(0)?,
                property_id: r.get(1)?,
                valuation_date: r.get(2)?,
                value: parse_decimal_or_zero(&v_str),
                source: r.get(4)?,
                notes: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn record_property_valuation(
        &self,
        property_id: &str,
        valuation_date: &str,
        value: Decimal,
        source: &str,
        notes: &str,
    ) -> Result<PropertyValuation> {
        let val = PropertyValuation {
            id: Uuid::new_v4().to_string(),
            property_id: property_id.to_string(),
            valuation_date: valuation_date.to_string(),
            value: value.round_dp(2),
            source: source.to_string(),
            notes: notes.to_string(),
        };
        self.conn.execute(
            "INSERT INTO property_valuations (id, property_id, valuation_date, value, source, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                val.id,
                val.property_id,
                val.valuation_date,
                val.value.to_string(),
                val.source,
                val.notes,
            ],
        )?;
        self.conn.execute(
            "UPDATE property_assets SET current_value = ?1, last_valued_at = ?2 WHERE id = ?3",
            params![val.value.to_string(), val.valuation_date, val.property_id],
        )?;
        Ok(val)
    }

    pub fn list_property_maintenance(
        &self,
        property_id: Option<&str>,
    ) -> Result<Vec<PropertyMaintenanceLog>> {
        let mut out = Vec::new();
        if let Some(pid) = property_id {
            let mut stmt = self.conn.prepare(
                "SELECT id, property_id, service_date, category, description, cost, vendor, is_capital_improvement
                 FROM property_maintenance
                 WHERE property_id = ?1
                 ORDER BY service_date DESC",
            )?;
            let rows = stmt.query_map(params![pid], |r| {
                let c_str: String = r.get(5)?;
                let cap: i64 = r.get(7)?;
                Ok(PropertyMaintenanceLog {
                    id: r.get(0)?,
                    property_id: r.get(1)?,
                    service_date: r.get(2)?,
                    category: r.get(3)?,
                    description: r.get(4)?,
                    cost: parse_decimal_or_zero(&c_str),
                    vendor: r.get(6)?,
                    is_capital_improvement: cap != 0,
                })
            })?;
            for row in rows {
                out.push(row?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, property_id, service_date, category, description, cost, vendor, is_capital_improvement
                 FROM property_maintenance
                 ORDER BY service_date DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                let c_str: String = r.get(5)?;
                let cap: i64 = r.get(7)?;
                Ok(PropertyMaintenanceLog {
                    id: r.get(0)?,
                    property_id: r.get(1)?,
                    service_date: r.get(2)?,
                    category: r.get(3)?,
                    description: r.get(4)?,
                    cost: parse_decimal_or_zero(&c_str),
                    vendor: r.get(6)?,
                    is_capital_improvement: cap != 0,
                })
            })?;
            for row in rows {
                out.push(row?);
            }
        }
        Ok(out)
    }

    pub fn add_property_maintenance(
        &self,
        mut log: PropertyMaintenanceLog,
    ) -> Result<PropertyMaintenanceLog> {
        if log.id.trim().is_empty() {
            log.id = Uuid::new_v4().to_string();
        }
        self.conn.execute(
            "INSERT INTO property_maintenance (
                id, property_id, service_date, category, description, cost, vendor, is_capital_improvement
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                log.id,
                log.property_id,
                log.service_date,
                log.category,
                log.description,
                log.cost.to_string(),
                log.vendor,
                if log.is_capital_improvement { 1 } else { 0 },
            ],
        )?;
        Ok(log)
    }

    pub fn delete_property_maintenance(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM property_maintenance WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Runs dynamic pricing updates for one property or all auto-priced properties.
    pub fn run_dynamic_property_pricing(
        &self,
        property_id: Option<&str>,
        as_of_date: Option<&str>,
        market_index_delta_pct: Option<Decimal>,
    ) -> Result<Vec<DynamicValuationResult>> {
        let today = as_of_date
            .map(|s| s.to_string())
            .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());
        let assets = self.list_property_assets()?;
        let mut results = Vec::new();
        for asset in assets {
            if let Some(pid) = property_id {
                if asset.id != pid {
                    continue;
                }
            } else if !asset.auto_price_enabled {
                continue;
            }
            let res = estimate_dynamic_value(&asset, &today, market_index_delta_pct);
            if res.estimated_value != res.previous_value {
                self.record_property_valuation(
                    &asset.id,
                    &res.as_of_date,
                    res.estimated_value,
                    &format!("Dynamic ({})", asset.pricing_provider),
                    &res.methodology,
                )?;
            }
            results.push(res);
        }
        Ok(results)
    }

    pub fn get_property_summary(&self) -> Result<PropertySummary> {
        let assets = self.list_property_assets()?;
        let maintenance = self.list_property_maintenance(None)?;
        let mut loan_balances: HashMap<String, Decimal> = HashMap::new();
        for a in &assets {
            if let Some(loan_id) = &a.loan_account_id {
                if !loan_balances.contains_key(loan_id) {
                    let mut stmt = self.conn.prepare(
                        "SELECT COALESCE(base_amount, amount) FROM splits WHERE account_id = ?1",
                    )?;
                    let bal: Decimal = stmt
                        .query_map(params![loan_id], |r| r.get::<_, String>(0))?
                        .filter_map(|res| res.ok())
                        .map(|s| parse_decimal_or_zero(&s))
                        .sum();
                    loan_balances.insert(loan_id.clone(), bal);
                }
            }
        }
        Ok(summarize_properties(&assets, &loan_balances, &maintenance))
    }

    /// Imports or syncs leaf Asset accounts under `Property` / `Real Estate` / `Vehicles`
    /// (or with `asset_category` in RealEstate/Vehicle/Property) into `property_assets`,
    /// linking any Liability accounts whose `linked_asset_id` points to them.
    pub fn sync_properties_from_ledger_accounts(&self) -> Result<PropertyLedgerSyncResult> {
        let tree = self.get_account_tree(true, None)?;
        let existing = self.list_property_assets()?;
        let today = Utc::now().format("%Y-%m-%d").to_string();

        // Map asset_account_id -> liability account_id via accounts.linked_asset_id
        let mut linked_loans: HashMap<String, String> = HashMap::new();
        for node in &tree {
            if let Some(ref la) = node.account.linked_asset_id {
                linked_loans.insert(la.clone(), node.account.id.clone());
            }
        }

        let mut created_count = 0usize;
        let mut updated_count = 0usize;
        let mut linked_loans_count = 0usize;

        for node in &tree {
            if node.account.account_type != crate::models::AccountType::Asset || node.has_children {
                continue;
            }
            let path_low = node.full_path.to_ascii_lowercase();
            let cat_low = node.account.asset_category.to_ascii_lowercase();
            let is_prop_acct = path_low.contains("property")
                || path_low.contains("real estate")
                || path_low.contains("vehicle")
                || cat_low == "realestate"
                || cat_low == "real estate"
                || cat_low == "vehicle"
                || cat_low == "property";
            if !is_prop_acct {
                continue;
            }

            let name_low = node.account.name.to_ascii_lowercase();
            let is_vehicle = cat_low == "vehicle"
                || path_low.contains("vehicle")
                || path_low.contains("auto")
                || ["car", "truck", "suv", "sedan", "van", "motorcycle", "rv", "boat"]
                    .iter()
                    .any(|kw| name_low.contains(kw));
            let ptype = if is_vehicle {
                PropertyType::Vehicle
            } else {
                PropertyType::RealEstate
            };

            let val = node.direct_balance.round_dp(2);
            let loan_id = linked_loans.get(&node.account.id).cloned();
            if loan_id.is_some() {
                linked_loans_count += 1;
            }

            if let Some(mut found) = existing
                .iter()
                .find(|p| {
                    p.asset_account_id.as_deref() == Some(node.account.id.as_str())
                        || p.name.eq_ignore_ascii_case(&node.account.name)
                })
                .cloned()
            {
                found.asset_account_id = Some(node.account.id.clone());
                if found.loan_account_id.is_none() {
                    found.loan_account_id = loan_id;
                }
                if val > Decimal::ZERO && found.current_value != val {
                    found.current_value = val;
                    found.last_valued_at = today.clone();
                    let _ = self.record_property_valuation(
                        &found.id,
                        &today,
                        val,
                        "Ledger Sync",
                        &format!("Synced from account {}", node.full_path),
                    );
                }
                self.upsert_property_asset(found)?;
                updated_count += 1;
            } else {
                self.upsert_property_asset(PropertyAsset {
                    id: String::new(),
                    name: node.account.name.clone(),
                    property_type: ptype.as_str().to_string(),
                    identifier: node.full_path.clone(),
                    purchase_date: today.clone(),
                    purchase_price: val,
                    current_value: val,
                    loan_account_id: loan_id,
                    asset_account_id: Some(node.account.id.clone()),
                    annual_appreciation_pct: ptype.default_annual_rate_pct(),
                    annual_tax_cost: Decimal::ZERO,
                    annual_insurance_cost: Decimal::ZERO,
                    annual_maintenance_budget: Decimal::ZERO,
                    metric_value: None,
                    year_built_or_model: None,
                    auto_price_enabled: true,
                    pricing_provider: "model".to_string(),
                    last_valued_at: today.clone(),
                    notes: format!("Synced from ledger account {}", node.full_path),
                })?;
                created_count += 1;
            }
        }

        Ok(PropertyLedgerSyncResult {
            created_count,
            updated_count,
            linked_loans_count,
        })
    }

    pub fn list_property_benchmarks(&self) -> Result<Vec<PropertyMarketBenchmark>> {
        let mut stmt = self.conn.prepare(
            "SELECT cache_key, source, region_or_segment, index_value, yoy_change_pct, as_of_date, fetched_at
             FROM property_market_cache
             ORDER BY cache_key ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let idx_str: String = r.get(3)?;
            let yoy_str: String = r.get(4)?;
            let src: String = r.get(1)?;
            Ok(PropertyMarketBenchmark {
                cache_key: r.get(0)?,
                is_live: !src.contains("Baseline"),
                source: src,
                region_or_segment: r.get(2)?,
                index_value: parse_decimal_or_zero(&idx_str),
                yoy_change_pct: parse_decimal_or_zero(&yoy_str),
                as_of_date: r.get(5)?,
                fetched_at: r.get(6)?,
            })
        })?;
        let cached: Vec<PropertyMarketBenchmark> = rows.collect::<std::result::Result<Vec<_>, _>>()?;
        if cached.is_empty() {
            let today = Utc::now().format("%Y-%m-%d").to_string();
            return Ok(baseline_market_benchmarks(&today));
        }
        Ok(cached)
    }

    pub fn fetch_and_cache_property_benchmarks(&self) -> Result<Vec<PropertyMarketBenchmark>> {
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let mut benchmarks = baseline_market_benchmarks(&today);

        // Optional live fetch of public FRED FHFA USSTHPI House Price Index CSV (4s timeout).
        // Falls back cleanly to offline baseline when disconnected.
        let agent = ureq::AgentBuilder::new()
            .timeout(std::time::Duration::from_secs(4))
            .build();
        if let Ok(resp) = agent
            .get("https://fred.stlouisfed.org/graph/fredgraph.csv?id=USSTHPI")
            .call()
        {
            if let Ok(csv_text) = resp.into_string() {
                if let Some(live_hpi) = parse_fred_hpi_csv(
                    &csv_text,
                    "fhfa_us_national",
                    "FHFA / FRED (Live)",
                    "US National Housing (HPI)",
                    &today,
                ) {
                    if let Some(slot) = benchmarks.iter_mut().find(|b| b.cache_key == "fhfa_us_national") {
                        *slot = live_hpi;
                    }
                }
            }
        }

        for bm in &benchmarks {
            self.conn.execute(
                "INSERT INTO property_market_cache (
                    cache_key, source, region_or_segment, index_value, yoy_change_pct, as_of_date, fetched_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(cache_key) DO UPDATE SET
                    source = excluded.source,
                    region_or_segment = excluded.region_or_segment,
                    index_value = excluded.index_value,
                    yoy_change_pct = excluded.yoy_change_pct,
                    as_of_date = excluded.as_of_date,
                    fetched_at = excluded.fetched_at",
                params![
                    bm.cache_key,
                    bm.source,
                    bm.region_or_segment,
                    bm.index_value.to_string(),
                    bm.yoy_change_pct.to_string(),
                    bm.as_of_date,
                    bm.fetched_at,
                ],
            )?;
        }
        Ok(benchmarks)
    }

    /// Writes a property's current_value back to its linked ledger Asset account via a balanced
    /// double-entry valuation adjustment transaction (`SUM(splits) == 0`).
    pub fn sync_property_value_to_ledger(&self, property_id: &str) -> Result<String> {
        let asset = self
            .list_property_assets()?
            .into_iter()
            .find(|p| p.id == property_id)
            .ok_or_else(|| LedgerError::InvalidInput("Property asset not found".into()))?;
        let acct_id = asset.asset_account_id.clone().ok_or_else(|| {
            LedgerError::InvalidInput(
                "Property is not linked to a ledger Asset account".into(),
            )
        })?;

        let mut stmt = self
            .conn
            .prepare("SELECT COALESCE(base_amount, amount) FROM splits WHERE account_id = ?1")?;
        let current_ledger_bal: Decimal = stmt
            .query_map(params![acct_id], |r| r.get::<_, String>(0))?
            .filter_map(|res| res.ok())
            .map(|s| parse_decimal_or_zero(&s))
            .sum::<Decimal>()
            .round_dp(2);

        let target_val = asset.current_value.round_dp(2);
        let diff = (target_val - current_ledger_bal).round_dp(2);
        if diff.is_zero() {
            return Ok(format!(
                "{} ledger balance already matches ${}",
                asset.name, target_val
            ));
        }

        // Find or create Equity:Valuation Adjustments account
        let eq_acct_id: String = match self.conn.query_row(
            "SELECT id FROM accounts WHERE name = 'Valuation Adjustments' AND account_type = 'Equity' LIMIT 1",
            [],
            |r| r.get(0),
        ) {
            Ok(id) => id,
            Err(_) => {
                let new_id = Uuid::new_v4().to_string();
                self.upsert_account(&Account {
                    id: new_id.clone(),
                    parent_id: None,
                    name: "Valuation Adjustments".to_string(),
                    account_type: AccountType::Equity,
                    tax_bucket: TaxBucket::Taxable,
                    currency: "USD".to_string(),
                    owner: "Joint".to_string(),
                    is_liquid: false,
                    asset_category: "Equity".to_string(),
                    linked_asset_id: None,
                    hidden: false,
                    closed: false,
                    beneficiary: String::new(),
                })?;
                new_id
            }
        };

        let today = Utc::now().format("%Y-%m-%d").to_string();
        self.create_transaction_from_inputs(
            &today,
            &format!("Property Valuation Adjustment: {}", asset.name),
            &[
                SplitInput {
                    id: None,
                    account_id: acct_id,
                    amount: diff.to_string(),
                    memo: format!(
                        "Mark-to-market ({} -> {})",
                        current_ledger_bal, target_val
                    ),
                    reconcile_state: "C".to_string(),
                },
                SplitInput {
                    id: None,
                    account_id: eq_acct_id,
                    amount: (-diff).to_string(),
                    memo: format!("Unrealized valuation adjustment for {}", asset.name),
                    reconcile_state: "C".to_string(),
                },
            ],
        )?;

        Ok(format!(
            "Synced {} to ledger: adjusted by ${} (new balance ${})",
            asset.name, diff, target_val
        ))
    }

    pub fn list_property_rental_entries(
        &self,
        property_id: Option<&str>,
    ) -> Result<Vec<PropertyRentalEntry>> {
        let prop_names: std::collections::HashMap<String, String> = self
            .list_property_assets()?
            .into_iter()
            .map(|p| (p.id, p.name))
            .collect();
        let sql = if property_id.is_some() {
            "SELECT id, property_id, entry_date, kind, schedule_e_line, amount, description
             FROM property_rental_entries
             WHERE property_id = ?1
             ORDER BY entry_date DESC, created_at DESC"
        } else {
            "SELECT id, property_id, entry_date, kind, schedule_e_line, amount, description
             FROM property_rental_entries
             ORDER BY entry_date DESC, created_at DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map_row = |r: &rusqlite::Row| -> rusqlite::Result<PropertyRentalEntry> {
            let pid: String = r.get(1)?;
            let amt_str: String = r.get(5)?;
            Ok(PropertyRentalEntry {
                id: r.get(0)?,
                property_name: prop_names
                    .get(&pid)
                    .cloned()
                    .unwrap_or_else(|| "Unknown".to_string()),
                property_id: pid,
                entry_date: r.get(2)?,
                kind: r.get(3)?,
                schedule_e_line: r.get(4)?,
                amount: parse_decimal_or_zero(&amt_str),
                description: r.get(6)?,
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

    pub fn add_property_rental_entry(
        &self,
        mut entry: PropertyRentalEntry,
    ) -> Result<PropertyRentalEntry> {
        if entry.property_id.trim().is_empty() {
            return Err(LedgerError::InvalidInput(
                "Property ID is required for rental entry".into(),
            ));
        }
        if entry.amount <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput(
                "Rental entry amount must be > 0".into(),
            ));
        }
        if entry.id.trim().is_empty() {
            entry.id = Uuid::new_v4().to_string();
        }
        if entry.entry_date.trim().is_empty() {
            entry.entry_date = Utc::now().format("%Y-%m-%d").to_string();
        }
        let kind_norm = if entry.kind.eq_ignore_ascii_case("Income") {
            "Income".to_string()
        } else {
            "Expense".to_string()
        };
        entry.kind = kind_norm;
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO property_rental_entries (
                id, property_id, entry_date, kind, schedule_e_line, amount, description, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                entry.id,
                entry.property_id,
                entry.entry_date,
                entry.kind,
                entry.schedule_e_line,
                entry.amount.round_dp(2).to_string(),
                entry.description,
                now,
            ],
        )?;
        Ok(entry)
    }

    pub fn delete_property_rental_entry(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM property_rental_entries WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_schedule_e_report(&self, year: i32) -> Result<ScheduleEReport> {
        let props = self.list_property_assets()?;
        let entries = self.list_property_rental_entries(None)?;
        Ok(build_schedule_e_report(year, &props, &entries))
    }
}
