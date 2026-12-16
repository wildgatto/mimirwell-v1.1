mod property_phase2_commands;
mod property_phase3_commands;

use mimirwell_ai::{
    ask_wealth_assistant_with_tools, extract_receipt_details_with_image,
    generate_stock_thesis_with_config, AiThesisCard, ReadOnlyFinanceToolHost,
};
use mimirwell_core::{
    gnucash_import, io_ofx_csv, simplefin, AccountTreeNode, BudgetStatus, CashflowForecastPoint,
    CommandCenterSummary, Database, EstateDocument, GnuCashImportOptions, Holding, ImportSummary,
    RecurringBill, SavingsGoal, ScreenerResult, WatchlistItem,
};
use mimirwell_market::{
    compute_portfolio_analytics, fetch_yahoo_chart_technicals, find_tlh_candidates,
    run_quantitative_screener, simulate_pre_trade, PortfolioAnalytics, PreTradeRequest,
    PreTradeSimulation, ScreenerWeights, TlhCandidate,
};
use mimirwell_business::{
    BusinessPnlReport, BusinessSummary, Customer, Invoice, Lead, Quote, RecurringInvoice,
};
use mimirwell_planner::{
    compare_debt_payoff, run_retirement_simulation, DebtAccountInput, DebtPayoffComparison,
    RetirementInput, RetirementResult,
};
use mimirwell_property::{
    DynamicValuationResult, PropertyAsset, PropertyMaintenanceLog, PropertyMarketBenchmark,
    PropertySummary, PropertyValuation,
};
use rust_decimal::Decimal;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::State;


#[tauri::command]
fn import_positions_csv(
    state: State<'_, AppState>,
    path: String,
    target_account_id: String,
) -> Result<mimirwell_core::CsvPositionsImportResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::import_positions_csv(&db, &PathBuf::from(path), &target_account_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn preview_positions_reconcile(
    state: State<'_, AppState>,
    path: String,
    target_account_id: String,
) -> Result<mimirwell_core::models::PositionsReconcilePreview, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::preview_positions_reconcile(&db, &PathBuf::from(path), &target_account_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn apply_positions_reconcile(
    state: State<'_, AppState>,
    target_account_id: String,
    statement_date: String,
    statement_total_value: String,
    items_to_apply: Vec<mimirwell_core::models::PositionsReconcileApplyItem>,
    holding_ids_to_remove: Vec<String>,
) -> Result<mimirwell_core::models::PositionsReconcileResult, String> {
    require_unlocked(&state)?;
    let total_dec = Decimal::from_str(&statement_total_value).map_err(|e| e.to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::apply_positions_reconcile(
        &db,
        &target_account_id,
        &statement_date,
        total_dec,
        items_to_apply,
        holding_ids_to_remove,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn install_predefined_firm_rules(state: State<'_, AppState>) -> Result<usize, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::install_predefined_firm_rules(&db).map_err(|e| e.to_string())
}

#[tauri::command]
async fn generate_ai_rules_from_csv(
    state: State<'_, AppState>,
    path: String,
    desc_col: usize,
) -> Result<usize, String> {
    require_unlocked(&state)?;
    let (ai_cfg, items, existing_patterns, acct_opts) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let preview = io_ofx_csv::preview_csv_file(&PathBuf::from(&path)).map_err(|e| e.to_string())?;
        let mut seen = std::collections::HashSet::new();
        let mut cat_inputs = Vec::new();
        for (i, row) in preview.sample_rows.iter().enumerate() {
            if let Some(d) = row.get(desc_col) {
                let clean = d.trim().to_string();
                if !clean.is_empty() && seen.insert(clean.to_ascii_uppercase()) {
                    cat_inputs.push(mimirwell_core::models::AiCategoryInput {
                        item_id: format!("csv-sample-{i}"),
                        description: clean.clone(),
                        memo: clean,
                        amount: "0".into(),
                        date: String::new(),
                    });
                }
            }
        }
        let cfg = db.get_ai_config().map_err(|e| e.to_string())?;
        let rules = db.list_smart_rules().map_err(|e| e.to_string())?;
        let patterns: std::collections::HashSet<String> =
            rules.into_iter().map(|r| r.pattern.to_ascii_uppercase()).collect();
        let opts = db
            .list_accounts()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|a| mimirwell_core::models::AiAccountOption {
                id: a.id,
                name: a.name,
                account_type: format!("{:?}", a.account_type),
            })
            .collect::<Vec<_>>();
        (cfg, cat_inputs, patterns, opts)
    };

    if items.is_empty() {
        return Ok(0);
    }

    let force_offline = !ai_cfg.enabled;
    let suggestions = tauri::async_runtime::spawn_blocking(move || {
        mimirwell_ai::categorizer::suggest_categories_with_options(
            &ai_cfg,
            &items,
            &acct_opts,
            false,
            force_offline,
        )
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?;

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut created = 0usize;
    for s in suggestions {
        let Some(acct_id) = s.matched_account_id else { continue; };
        let Some(ref raw_pat) = s.normalized_payee else { continue; };
        let pattern = raw_pat.trim();
        if pattern.len() < 3 || existing_patterns.contains(&pattern.to_ascii_uppercase()) {
            continue;
        }
        if db.upsert_smart_rule(None, pattern, pattern, &acct_id, 80).is_ok() {
            created += 1;
        }
    }
    Ok(created)
}

#[tauri::command]
fn get_ai_config(state: State<'_, AppState>) -> Result<mimirwell_core::models::AiConfig, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut cfg = db.get_ai_config().map_err(|e| e.to_string())?;
    cfg.api_key = Database::mask_secret(&cfg.api_key);
    Ok(cfg)
}

#[tauri::command]
fn save_ai_config(
    state: State<'_, AppState>,
    config: mimirwell_core::models::AiConfig,
) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.save_ai_config(&config).map_err(|e| e.to_string())
}

fn resolve_ai_config_with_stored_secret(
    state: &State<'_, AppState>,
    mut config: mimirwell_core::models::AiConfig,
) -> Result<mimirwell_core::models::AiConfig, String> {
    if config.api_key.trim().starts_with("••••") {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        config.api_key = db.get_ai_config().map(|c| c.api_key).unwrap_or_default();
    }
    Ok(config)
}

#[tauri::command]
async fn test_ai_connection(
    state: State<'_, AppState>,
    config: mimirwell_core::models::AiConfig,
) -> Result<mimirwell_core::models::AiTestResult, String> {
    require_unlocked(&state)?;
    let eff = resolve_ai_config_with_stored_secret(&state, config)?;
    tauri::async_runtime::spawn_blocking(move || {
        let client = mimirwell_ai::provider::AiClient::new(eff)?;
        Ok(client.test_connection())
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
async fn list_ai_models(
    state: State<'_, AppState>,
    config: mimirwell_core::models::AiConfig,
) -> Result<Vec<String>, String> {
    require_unlocked(&state)?;
    let eff = resolve_ai_config_with_stored_secret(&state, config)?;
    tauri::async_runtime::spawn_blocking(move || {
        let client = mimirwell_ai::provider::AiClient::new(eff)?;
        client.list_models()
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?
}


#[tauri::command]
fn list_dashboards(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::DashboardRecord>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_dashboards().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_dashboard(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    is_default: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_dashboard(id.as_deref(), &name, is_default).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_dashboard(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_dashboard(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_dashboard_widget(
    state: State<'_, AppState>,
    widget: mimirwell_core::models::DashboardWidgetRecord,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_dashboard_widget(&widget).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_dashboard_widget(state: State<'_, AppState>, widget_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_dashboard_widget(&widget_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn reset_dashboard_widgets(state: State<'_, AppState>, dashboard_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.reset_dashboard_widgets(&dashboard_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_standard_categories() -> Vec<(String, String)> {
    mimirwell_ai::categorizer::list_standard_categories()
}

#[tauri::command]
async fn suggest_ai_categories(
    state: State<'_, AppState>,
    items: Vec<mimirwell_core::models::AiCategoryInput>,
    allow_auto_create: Option<bool>,
    force_offline: Option<bool>,
) -> Result<Vec<mimirwell_core::models::AiCategorySuggestion>, String> {
    let (cfg, acct_opts) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let cfg = db.get_ai_config().map_err(|e| e.to_string())?;
        let accts = db.list_accounts().map_err(|e| e.to_string())?;
        let opts = accts
            .into_iter()
            .map(|a| mimirwell_core::models::AiAccountOption {
                id: a.id,
                name: a.name,
                account_type: format!("{:?}", a.account_type),
            })
            .collect::<Vec<_>>();
        (cfg, opts)
    };
    let auto_create = allow_auto_create.unwrap_or(cfg.allow_auto_create_accounts);
    let offline = force_offline.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        mimirwell_ai::categorizer::suggest_categories_with_options(
            &cfg,
            &items,
            &acct_opts,
            auto_create,
            offline,
        )
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))
}


#[tauri::command]
fn apply_ai_categories(
    state: State<'_, AppState>,
    context_account_id: Option<String>,
    items: Vec<mimirwell_core::models::AiCategoryApplyItem>,
) -> Result<mimirwell_core::models::AiCategoryApplyResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.apply_ai_categories(context_account_id.as_deref(), &items)
        .map_err(|e| e.to_string())
}

struct AppState {
    db: Arc<Mutex<Database>>,
    vault_unlocked: AtomicBool,
}

fn require_unlocked(state: &AppState) -> Result<(), String> {
    if state.vault_unlocked.load(Ordering::SeqCst) {
        Ok(())
    } else {
        Err("Vault is locked. Enter your passphrase to unlock first.".into())
    }
}

fn default_db_path() -> PathBuf {
    mimirwell_core::default_db_path()
}

#[tauri::command]
fn get_command_center(state: State<AppState>, owner_filter: Option<String>) -> Result<CommandCenterSummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_command_center_summary(owner_filter.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_account_tree(state: State<AppState>, include_hidden: bool, owner_filter: Option<String>) -> Result<Vec<AccountTreeNode>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_account_tree(include_hidden, owner_filter.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_account(
    state: State<AppState>,
    account_id: String,
    delete_transactions: Option<bool>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let cascade = delete_transactions.unwrap_or(false);
    let deleted_txs = db
        .delete_account_cascade(&account_id, cascade)
        .map_err(|e| e.to_string())?;
    if cascade && deleted_txs > 0 {
        Ok(format!("Account deleted along with {deleted_txs} transaction(s)."))
    } else {
        Ok("Account deleted cleanly.".into())
    }
}

#[tauri::command]
fn list_transactions(state: State<AppState>, account_id: Option<String>, include_subaccounts: bool, search: Option<String>) -> Result<Vec<mimirwell_core::Transaction>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_transactions(account_id.as_deref(), include_subaccounts, search.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_account_register(
    state: State<AppState>,
    account_id: Option<String>,
    include_subaccounts: bool,
    search: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
) -> Result<Vec<mimirwell_core::RegisterRow>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_account_register_filtered(
        account_id.as_deref(),
        include_subaccounts,
        search.as_deref(),
        date_from.as_deref(),
        date_to.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn create_transaction(
    state: State<AppState>,
    date: String,
    description: String,
    splits: Vec<mimirwell_core::SplitInput>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_transaction_from_inputs(&date, &description, &splits)
        .map_err(|e| e.to_string())?;
    Ok("Transaction added.".into())
}

#[tauri::command]
fn update_transaction(
    state: State<AppState>,
    id: String,
    date: String,
    description: String,
    fitid: Option<String>,
    splits: Vec<mimirwell_core::SplitInput>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_transaction_from_inputs(&id, &date, &description, fitid, &splits)
        .map_err(|e| e.to_string())?;
    Ok("Transaction updated.".into())
}

#[tauri::command]
fn delete_transaction(state: State<AppState>, transaction_id: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_transaction(&transaction_id).map_err(|e| e.to_string())?;
    Ok("Transaction deleted.".into())
}

#[tauri::command]
fn upsert_account(state: State<AppState>, mut account: mimirwell_core::Account) -> Result<String, String> {
    if account.id.trim().is_empty() {
        account.id = uuid::Uuid::new_v4().to_string();
    }
    if account.name.trim().is_empty() {
        return Err("Account name is required.".into());
    }
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_account(&account).map_err(|e| e.to_string())?;
    Ok(format!("Saved account '{}'.", account.name))
}

#[tauri::command]
fn reparent_accounts(
    state: State<AppState>,
    account_ids: Vec<String>,
    new_parent_id: Option<String>,
) -> Result<String, String> {
    if account_ids.is_empty() {
        return Err("Select at least one account to move.".into());
    }
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db
        .reparent_accounts(&account_ids, new_parent_id.as_deref())
        .map_err(|e| e.to_string())?;
    Ok(format!("Moved {n} account(s)."))
}

#[tauri::command]
fn list_smart_rules(state: State<AppState>) -> Result<Vec<mimirwell_core::SmartRule>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_smart_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_smart_rule(
    state: State<AppState>,
    id: Option<String>,
    pattern: String,
    normalized_payee: String,
    target_account_id: String,
    priority: i32,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_smart_rule(id.as_deref(), &pattern, &normalized_payee, &target_account_id, priority)
        .map_err(|e| e.to_string())?;
    Ok(format!("Saved smart rule '{pattern}'."))
}

#[tauri::command]
fn upsert_smart_rule_full(
    state: State<AppState>,
    id: Option<String>,
    pattern: String,
    normalized_payee: String,
    target_account_id: String,
    priority: i32,
    is_regex: bool,
    min_amount: Option<String>,
    max_amount: Option<String>,
    split_template: Vec<mimirwell_core::SplitTemplateLine>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_smart_rule_full(
        id.as_deref(),
        &pattern,
        &normalized_payee,
        &target_account_id,
        priority,
        is_regex,
        min_amount.as_deref(),
        max_amount.as_deref(),
        &split_template,
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("Saved smart rule '{pattern}'."))
}

#[tauri::command]
fn delete_smart_rule(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_smart_rule(&id).map_err(|e| e.to_string())?;
    Ok("Smart rule deleted.".into())
}

#[tauri::command]
fn preview_smart_rule(
    state: State<AppState>,
    pattern: String,
    normalized_payee: String,
    target_account_id: String,
) -> Result<Vec<mimirwell_core::SmartRuleMatchPreview>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.preview_smart_rule(&pattern, &normalized_payee, &target_account_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn apply_smart_rules(state: State<AppState>, only_needs_review: bool) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let (matched, recat) = db.apply_smart_rules(only_needs_review).map_err(|e| e.to_string())?;
    Ok(format!("Applied rules to {matched} transaction(s) ({recat} recategorized)."))
}

#[tauri::command]
fn propose_smart_rules(state: State<AppState>) -> Result<Vec<mimirwell_core::ProposedRule>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.suggest_smart_rules_heuristic().map_err(|e| e.to_string())
}

#[tauri::command]
fn bulk_set_needs_review(state: State<AppState>, tx_ids: Vec<String>, needs_review: bool) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.bulk_set_needs_review(&tx_ids, needs_review).map_err(|e| e.to_string())?;
    Ok(if needs_review { format!("Flagged {n} transaction(s) for review.") } else { format!("Approved {n} transaction(s).") })
}

#[tauri::command]
fn bulk_recategorize_transactions(
    state: State<AppState>,
    tx_ids: Vec<String>,
    target_account_id: String,
    context_account_id: Option<String>,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db
        .bulk_recategorize_transactions(&tx_ids, &target_account_id, context_account_id.as_deref())
        .map_err(|e| e.to_string())?;
    Ok(format!("Recategorized {n} transaction(s)."))
}

#[tauri::command]
fn bulk_normalize_payees(state: State<AppState>, tx_ids: Vec<String>, new_payee: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.bulk_normalize_payees(&tx_ids, &new_payee).map_err(|e| e.to_string())?;
    Ok(format!("Normalized payee on {n} transaction(s)."))
}

#[tauri::command]
fn reconcile_splits(state: State<AppState>, account_id: String, split_ids: Vec<String>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.reconcile_splits(&account_id, &split_ids).map_err(|e| e.to_string())?;
    Ok(format!("Reconciled and locked {n} split(s) as R."))
}

#[tauri::command]
fn unreconcile_splits(state: State<AppState>, account_id: String, split_ids: Vec<String>) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.unreconcile_splits(&account_id, &split_ids).map_err(|e| e.to_string())?;
    Ok(format!("Un-reconciled {n} split(s) back to C."))
}

#[tauri::command]
fn unreconcile_transaction(state: State<AppState>, transaction_id: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.unreconcile_transaction(&transaction_id).map_err(|e| e.to_string())?;
    Ok(format!("Unlocked {n} reconciled split(s)."))
}

#[tauri::command]
fn list_reconciliation_sessions(state: State<AppState>, account_id: Option<String>) -> Result<Vec<mimirwell_core::models::ReconciliationSession>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_reconciliation_sessions(account_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn reconcile_transactions_for_account(
    state: State<AppState>,
    account_id: String,
    tx_ids: Vec<String>,
    statement_date: Option<String>,
    ending_balance: Option<String>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let bal = ending_balance
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Decimal::from_str)
        .transpose()
        .map_err(|e| e.to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db
        .reconcile_transactions_for_account(&account_id, &tx_ids, statement_date.as_deref(), bal)
        .map_err(|e| e.to_string())?;
    Ok(format!("Statement reconciled {n} transaction(s) as R."))
}

#[tauri::command]
fn preview_csv(path: String) -> Result<mimirwell_core::CsvPreview, String> {
    mimirwell_core::io_ofx_csv::preview_csv_file(std::path::Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_csv_mapped(
    state: State<AppState>,
    path: String,
    target_account_id: String,
    offset_account_id: String,
    mapping: mimirwell_core::CsvColumnMapping,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = mimirwell_core::io_ofx_csv::import_csv_mapped(
        &db,
        std::path::Path::new(&path),
        &target_account_id,
        &offset_account_id,
        &mapping,
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("Imported {n} transaction(s) from CSV."))
}



#[tauri::command]
fn list_budgets(state: State<AppState>) -> Result<Vec<BudgetStatus>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_budgets().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_recurring_bills(state: State<AppState>) -> Result<Vec<RecurringBill>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_recurring_bills().map_err(|e| e.to_string())
}

#[tauri::command]
fn forecast_cashflow(state: State<AppState>, days_ahead: i64) -> Result<Vec<CashflowForecastPoint>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.forecast_cashflow(days_ahead).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_holdings(state: State<AppState>) -> Result<Vec<Holding>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_holdings().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_portfolio_analytics(state: State<AppState>) -> Result<PortfolioAnalytics, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    compute_portfolio_analytics(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_watchlist(state: State<AppState>) -> Result<Vec<WatchlistItem>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_watchlist().map_err(|e| e.to_string())
}

#[tauri::command]
fn add_watchlist_item(state: State<AppState>, ticker: String, target_price: String, notes: String) -> Result<String, String> {
    let px = Decimal::from_str(target_price.trim()).map_err(|_| "Invalid target price".to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_watchlist(&ticker, px, &notes).map_err(|e| e.to_string())?;
    Ok(format!("Watchlist alert saved for {} at ${}.", ticker.to_uppercase(), px))
}

#[tauri::command]
fn delete_watchlist_item(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_watchlist_item(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_anomalies(state: State<AppState>) -> Result<Vec<mimirwell_core::models::ActionItem>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.detect_anomalies_and_duplicates().map_err(|e| e.to_string())
}

#[tauri::command]
fn dismiss_action_alert(state: State<AppState>, alert_key: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.dismiss_action_alert(&alert_key).map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_dismissed_action_alerts(state: State<AppState>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.clear_dismissed_action_alerts().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_dismissed_action_alerts(state: State<AppState>) -> Result<Vec<String>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_dismissed_action_alerts().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_goals(state: State<AppState>) -> Result<Vec<SavingsGoal>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_goals().map_err(|e| e.to_string())
}

#[tauri::command]
fn compare_debts(debts: Vec<DebtAccountInput>, extra_monthly: f64) -> Result<DebtPayoffComparison, String> {
    Ok(compare_debt_payoff(&debts, extra_monthly))
}

#[tauri::command]
fn run_screener(state: State<AppState>, weights: Option<ScreenerWeights>) -> Result<Vec<ScreenerResult>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    run_quantitative_screener(&db, weights.unwrap_or_default()).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_screener_results(state: State<AppState>) -> Result<Vec<ScreenerResult>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let existing = db.list_screener_results().map_err(|e| e.to_string())?;
    if existing.is_empty() {
        return run_quantitative_screener(&db, ScreenerWeights::default()).map_err(|e| e.to_string());
    }
    Ok(existing)
}

#[tauri::command]
async fn generate_ai_thesis(
    state: State<'_, AppState>,
    ticker: String,
    _ollama_url: Option<String>,
    _model: Option<String>,
) -> Result<AiThesisCard, String> {
    let (cand, cfg) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let list = db.list_screener_results().map_err(|e| e.to_string())?;
        let cand = list
            .into_iter()
            .find(|c| c.ticker.eq_ignore_ascii_case(&ticker))
            .ok_or_else(|| format!("Ticker {ticker} not found"))?;
        let cfg = db.get_ai_config().map_err(|e| e.to_string())?;
        (cand, cfg)
    };
    let cand_clone = cand.clone();
    let card = tauri::async_runtime::spawn_blocking(move || {
        generate_stock_thesis_with_config(&cand_clone, &cfg)
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?;
    let json = serde_json::to_string(&card).map_err(|e| e.to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.attach_ai_thesis(&cand.ticker, &json).map_err(|e| e.to_string())?;
    Ok(card)
}

struct TauriToolHost {
    db: Arc<Mutex<Database>>,
}

impl ReadOnlyFinanceToolHost for TauriToolHost {
    fn execute_tool(&self, tool_name: &str, args: &serde_json::Value) -> Result<String, String> {
        let db = self.db.lock().map_err(|e| e.to_string())?;
        match tool_name {
            "get_accounts_and_net_worth" => {
                let owner = args["owner"].as_str().filter(|o| *o != "All");
                let s = db.get_command_center_summary(owner).map_err(|e| e.to_string())?;
                let tree = db.get_account_tree(false, owner).map_err(|e| e.to_string())?;
                let top_accts: Vec<String> = tree
                    .iter()
                    .filter(|n| !n.account.hidden)
                    .take(25)
                    .map(|n| format!("{} [{}]: ${}", n.full_path, n.account.account_type.as_str(), n.usd_rolled_up_balance))
                    .collect();
                Ok(format!(
                    "NetWorth ${}, Liquid ${}, Debt ${}, Accounts: [{}]",
                    s.net_worth, s.liquid_net_worth, s.total_liabilities, top_accts.join("; ")
                ))
            }
            "get_cashflow_and_spending" => {
                let months = args["months"].as_i64().unwrap_or(6).clamp(1, 24);
                let sankey = db.get_cash_flow_sankey(months).map_err(|e| e.to_string())?;
                let sts = db.get_safe_to_spend().ok();
                let merchants = db.get_merchant_analytics(months).unwrap_or_default();
                let exp_nodes: Vec<String> = sankey
                    .nodes
                    .iter()
                    .filter(|n| n.group == "expense")
                    .take(10)
                    .map(|n| format!("{}: ${}", n.label, n.amount))
                    .collect();
                let top_m: Vec<String> = merchants.iter().take(8).map(|m| format!("{} (${})", m.merchant, m.total_spent)).collect();
                Ok(format!(
                    "{}M Income ${}, Expense ${}, NetSavings ${}. SafeToSpend/mo ${}. TopExpenseCats: [{}]. TopMerchants: [{}]",
                    months,
                    sankey.total_income,
                    sankey.total_expenses,
                    sankey.net_savings,
                    sts.map(|v| v.safe_to_spend_monthly.to_string()).unwrap_or_default(),
                    exp_nodes.join(", "),
                    top_m.join(", ")
                ))
            }
            "get_budgets_bills_debts_goals" => {
                let budgets = db.list_budgets().unwrap_or_default();
                let bills = db.list_recurring_bills().unwrap_or_default();
                let debts = db.list_debt_items().unwrap_or_default();
                let goals = db.list_goals().unwrap_or_default();
                let b_str: Vec<String> = budgets.iter().take(12).map(|b| format!("{} {}/{} ({:.0}%)", b.account_name, b.actual_spent, b.monthly_limit, b.pct_used)).collect();
                let d_str: Vec<String> = debts.iter().take(10).map(|d| format!("{} ${} @ {:.2}%", d.name, d.balance, d.apr_pct)).collect();
                let g_str: Vec<String> = goals.iter().take(10).map(|g| format!("{} ${}/${} ({:.0}%)", g.name, g.current_amount, g.target_amount, g.progress_pct)).collect();
                Ok(format!(
                    "Budgets: [{}]; UpcomingBillsCount: {}; Debts: [{}]; Goals: [{}]",
                    b_str.join(", "), bills.len(), d_str.join(", "), g_str.join(", ")
                ))
            }
            "get_portfolio_lots_and_tlh" => {
                let filter_t = args["ticker"].as_str().map(str::to_ascii_uppercase);
                let mut holdings = db.list_holdings().unwrap_or_default();
                holdings.sort_by(|a, b| b.market_value.cmp(&a.market_value));
                let h_str: Vec<String> = holdings
                    .iter()
                    .filter(|h| filter_t.as_ref().map(|t| h.ticker.eq_ignore_ascii_case(t)).unwrap_or(true))
                    .take(15)
                    .map(|h| format!("{} [{}] MV ${} Basis ${} UG ${}", h.ticker, h.account_name, h.market_value, h.cost_basis, h.unrealized_gain))
                    .collect();
                let tlh = find_tlh_candidates(&db).unwrap_or_default();
                let tlh_str: Vec<String> = tlh.iter().take(8).map(|c| format!("{} loss ${} (wash={})", c.ticker, c.unrealized_loss, c.wash_sale_conflict)).collect();
                Ok(format!("Holdings: [{}]. TLH Candidates: [{}]", h_str.join("; "), tlh_str.join("; ")))
            }
            "search_transactions" => {
                let q = args["query"].as_str().unwrap_or("");
                let lim = args["limit"].as_u64().unwrap_or(20).min(50) as usize;
                let rows = db.get_account_register_filtered(None, true, if q.is_empty() { None } else { Some(q) }, None, None).map_err(|e| e.to_string())?;
                let out: Vec<String> = rows
                    .into_iter()
                    .take(lim)
                    .map(|r| format!("{} | {} | ${} ({})", r.date, r.description, r.account_amount, r.transfer_summary))
                    .collect();
                Ok(format!("Matched transactions ({}): [{}]", out.len(), out.join(" ; ")))
            }
            "get_insurance_and_alerts" => {
                let gaps = db.check_insurance_coverage_gaps().unwrap_or_default();
                let alerts = db.detect_anomalies_and_duplicates().unwrap_or_default();
                Ok(format!(
                    "CoverageGaps: [{}]. RecentAnomalies: [{}]",
                    gaps.iter().map(|g| format!("{}: {}", g.category, g.message)).collect::<Vec<_>>().join("; "),
                    alerts.iter().take(6).map(|a| format!("{}: {}", a.title, a.detail)).collect::<Vec<_>>().join("; ")
                ))
            }
            "simulate_retirement_what_if" => {
                let s = db.get_command_center_summary(None).ok();
                let inv = s.as_ref().map(|x| x.invested_assets.to_string().parse::<f64>().unwrap_or(500_000.0)).unwrap_or(500_000.0);
                let spending = args["annual_spending"].as_f64().unwrap_or(88_000.0);
                let res = run_retirement_simulation(&RetirementInput {
                    taxable_balance: inv * 0.30,
                    traditional_balance: inv * 0.50,
                    roth_balance: inv * 0.20,
                    annual_spending: spending,
                    ..RetirementInput::default()
                });
                Ok(format!(
                    "What-If Spend ${:.0}/yr -> MC Success {:.1}%, FIRE Target ${:.0}, CoastTarget ${:.0}, PeakRMD ${:.0}",
                    spending, res.success_rate_pct, res.fire_number, res.coast_fire_target, res.peak_est_rmd
                ))
            }
            other => Err(format!("Unknown read-only tool: {other}")),
        }
    }
}

#[tauri::command]
async fn ask_ai(
    state: State<'_, AppState>,
    question: String,
    history: Option<String>,
    _ollama_url: Option<String>,
    _model: Option<String>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let (ctx, cfg, parsed_hist) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let s = db.get_command_center_summary(None).map_err(|e| e.to_string())?;
        let p = compute_portfolio_analytics(&db).map_err(|e| e.to_string())?;
        let budgets = db.list_budgets().unwrap_or_default();
        let bills = db.list_recurring_bills().unwrap_or_default();
        let mut holdings = db.list_holdings().unwrap_or_default();
        holdings.sort_by(|a, b| b.market_value.cmp(&a.market_value));
        let tlh = find_tlh_candidates(&db).unwrap_or_default();
        let sankey = db.get_cash_flow_sankey(3).ok();
        let cfg = db.get_ai_config().map_err(|e| e.to_string())?;
        let exp_cats: Vec<String> = sankey
            .as_ref()
            .map(|sk| {
                sk.nodes
                    .iter()
                    .filter(|n| n.group == "expense")
                    .take(6)
                    .map(|n| format!("{}: ${}", n.label, n.amount))
                    .collect()
            })
            .unwrap_or_default();
        let top_holdings: Vec<String> = holdings.iter().take(8).map(|h| format!("{} ${} (gain ${})", h.ticker, h.market_value, h.unrealized_gain)).collect();
        let over_budgets: Vec<String> = budgets.iter().filter(|b| b.pct_used > 90.0).map(|b| format!("{} ({:.0}%)", b.account_name, b.pct_used)).collect();
        let mut parsed_hist: Vec<(String, String)> = Vec::new();
        if let Some(raw_h) = history.as_deref() {
            for line in raw_h.lines() {
                if let Some((r, txt)) = line.split_once(':') {
                    parsed_hist.push((r.trim().to_string(), txt.trim().to_string()));
                }
            }
        }
        let ctx = format!(
            "Net Worth: ${} (Liquid: ${}, Illiquid: ${}, Debt: ${}). Savings Rate: {:.1}%, Emergency Runway: {:.1} mo.\n\
             YTD Realized Gains: ST ${}, LT ${}. TLH Candidates: {}.\n\
             Portfolio: MV ${}, Basis ${}, Unrealized ${}, Est Div ${}/yr (Yield {:.2}%), Weighted ER {:.3}%, Top1 {:.1}%, Sharpe {:.2}.\n\
             3M Expense Categories: [{}]\n\
             Largest Holdings: [{}]\n\
             Upcoming Bills: {} tracked | Budgets >90%: [{}]",
            s.net_worth, s.liquid_net_worth, s.illiquid_net_worth, s.total_liabilities,
            s.savings_rate_pct, s.emergency_runway_months,
            s.ytd_realized_st, s.ytd_realized_lt, tlh.len(),
            p.total_market_value, p.total_cost_basis, p.total_unrealized_gain, p.est_annual_dividends, p.portfolio_yield_pct, p.weighted_expense_ratio_pct, p.top1_weight_pct, p.sharpe_ratio,
            exp_cats.join(", "),
            top_holdings.join(", "),
            bills.len(),
            over_budgets.join(", "),
        );
        (ctx, cfg, parsed_hist)
    };
    let host = TauriToolHost {
        db: Arc::clone(&state.db),
    };
    tauri::async_runtime::spawn_blocking(move || {
        ask_wealth_assistant_with_tools(&question, &ctx, &parsed_hist, &host, &cfg)
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))
}

#[tauri::command]
fn find_tlh_opportunities(state: State<AppState>) -> Result<Vec<TlhCandidate>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    find_tlh_candidates(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_allocation_target(state: State<AppState>, asset_class: String, target_pct: f64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_allocation_target(&asset_class, target_pct).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_allocation_target(state: State<AppState>, asset_class: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_allocation_target(&asset_class).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_advanced_portfolio_analytics(state: State<AppState>) -> Result<mimirwell_market::AdvancedPortfolioAnalytics, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_market::compute_advanced_portfolio_analytics(&db)
}

#[tauri::command]
fn sync_subaccount_tax_buckets(state: State<AppState>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.sync_subaccount_tax_buckets().map_err(|e| e.to_string())
}

#[tauri::command]
fn optimize_tax_lots_spec_id(
    state: State<AppState>,
    ticker: String,
    shares_to_sell: String,
    current_price: String,
) -> Result<Vec<mimirwell_market::SpecIdLotRecommendation>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let shares = Decimal::from_str(shares_to_sell.trim()).unwrap_or(Decimal::ZERO);
    let price = Decimal::from_str(current_price.trim()).unwrap_or(Decimal::ZERO);
    mimirwell_market::optimize_tax_lots_spec_id(&db, &ticker, shares, price).map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_rebalance_basket(state: State<AppState>) -> Result<Vec<mimirwell_market::RebalanceLeg>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_market::generate_rebalance_basket(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_brokerage_1099b_lots_csv(
    state: State<AppState>,
    account_id: String,
    csv_text: String,
) -> Result<(usize, usize), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::io_ofx_csv::import_brokerage_1099b_lots_csv(&db, &account_id, &csv_text)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn optimize_multi_year_roth_ladder(
    filing_status: String,
    base_magi: f64,
    target_bracket_cap: f64,
    traditional_ira_balance: f64,
    years: u32,
) -> Result<Vec<mimirwell_planner::tax_alpha::RothLadderYearPlan>, String> {
    Ok(mimirwell_planner::tax_alpha::optimize_multi_year_roth_ladder(
        &filing_status,
        base_magi,
        target_bracket_cap,
        traditional_ira_balance,
        years,
    ))
}

#[tauri::command]
fn compare_debt_vs_invest(
    debt_name: String,
    apr_pct: f64,
    is_tax_deductible_mortgage: bool,
    marginal_tax_rate_pct: f64,
    expected_portfolio_return_pct: f64,
    cap_gains_drag_pct: f64,
) -> Result<mimirwell_planner::tax_alpha::DebtVsInvestResult, String> {
    Ok(mimirwell_planner::tax_alpha::compare_debt_vs_invest(
        &debt_name,
        apr_pct,
        is_tax_deductible_mortgage,
        marginal_tax_rate_pct,
        expected_portfolio_return_pct,
        cap_gains_drag_pct,
    ))
}

#[tauri::command]
fn detect_subscription_price_hikes(state: State<AppState>) -> Result<Vec<(String, String, String)>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let rows = db.detect_subscription_price_hikes().map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(|(p, prev, cur)| (p, prev.to_string(), cur.to_string())).collect())
}

#[tauri::command]
fn get_ledger_imbalance_count(state: State<AppState>) -> Result<i64, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.conn_query_imbalance_count().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_entities(state: State<AppState>) -> Result<Vec<mimirwell_core::EntityRecord>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_entities().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_entity(state: State<AppState>, record: mimirwell_core::EntityRecord) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_entity(&record).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_entity(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_entity(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn assign_account_entity(state: State<AppState>, account_id: String, entity_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.assign_account_entity(&account_id, &entity_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_trust_models(state: State<AppState>) -> Result<Vec<mimirwell_core::TrustModelRecord>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_trust_models().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_trust_model(state: State<AppState>, record: mimirwell_core::TrustModelRecord) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_trust_model(&record).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_trust_model(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_trust_model(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_qsbs_lots(state: State<AppState>) -> Result<Vec<mimirwell_core::QsbsLotRecord>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_qsbs_lots().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_qsbs_lot(state: State<AppState>, record: mimirwell_core::QsbsLotRecord) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_qsbs_lot(&record).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_qsbs_lot(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_qsbs_lot(&id).map_err(|e| e.to_string())
}

// ── Business & CRM Operations (v2.5.1) ────────────────────────────────────────
#[tauri::command]
fn list_biz_vendors(state: State<AppState>) -> Result<Vec<mimirwell_core::BizVendor>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_vendors().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_vendor(state: State<AppState>, record: mimirwell_core::BizVendor) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_vendor(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_vendor(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_vendor(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_bills(state: State<AppState>) -> Result<Vec<mimirwell_core::BizBill>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_bills().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_bill(state: State<AppState>, record: mimirwell_core::BizBill) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_bill(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_bill(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_bill(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn record_biz_bill_payment(state: State<AppState>, payment: mimirwell_core::BizBillPayment) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.record_biz_bill_payment(&payment).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_projects(state: State<AppState>) -> Result<Vec<mimirwell_core::BizProject>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_projects().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_project(state: State<AppState>, record: mimirwell_core::BizProject) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_project(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_project(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_project(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_time_entries(state: State<AppState>) -> Result<Vec<mimirwell_core::BizTimeEntry>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_time_entries().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_time_entry(state: State<AppState>, record: mimirwell_core::BizTimeEntry) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_time_entry(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_time_entry(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_time_entry(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_mileage_logs(state: State<AppState>) -> Result<Vec<mimirwell_core::BizMileageLog>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_mileage_logs().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_mileage_log(state: State<AppState>, record: mimirwell_core::BizMileageLog) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_mileage_log(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_mileage_log(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_mileage_log(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_contacts(state: State<AppState>) -> Result<Vec<mimirwell_core::BizContact>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_contacts().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_contact(state: State<AppState>, record: mimirwell_core::BizContact) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_contact(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_contact(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_contact(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_interactions(state: State<AppState>) -> Result<Vec<mimirwell_core::BizInteraction>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_interactions().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_interaction(state: State<AppState>, record: mimirwell_core::BizInteraction) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_interaction(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_interaction(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_interaction(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_biz_catalog_items(state: State<AppState>) -> Result<Vec<mimirwell_core::BizCatalogItem>, String> {
    state.db.lock().map_err(|e| e.to_string())?.list_biz_catalog_items().map_err(|e| e.to_string())
}
#[tauri::command]
fn upsert_biz_catalog_item(state: State<AppState>, record: mimirwell_core::BizCatalogItem) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.upsert_biz_catalog_item(&record).map_err(|e| e.to_string())
}
#[tauri::command]
fn delete_biz_catalog_item(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.lock().map_err(|e| e.to_string())?.delete_biz_catalog_item(&id).map_err(|e| e.to_string())
}
#[tauri::command]
fn get_biz_operations_summary(state: State<AppState>, cash_on_hand: String) -> Result<serde_json::Value, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let vendors = db.list_biz_vendors().map_err(|e| e.to_string())?;
    let bills = db.list_biz_bills().map_err(|e| e.to_string())?;
    let catalog = db.list_biz_catalog_items().map_err(|e| e.to_string())?;

    let mut vendor_totals: std::collections::HashMap<String, rust_decimal::Decimal> = std::collections::HashMap::new();
    let mut unpaid_ap = rust_decimal::Decimal::ZERO;
    for b in &bills {
        *vendor_totals.entry(b.vendor_id.clone()).or_insert(rust_decimal::Decimal::ZERO) += b.paid_amount;
        if b.status != "paid" {
            unpaid_ap += (b.amount - b.paid_amount).max(rust_decimal::Decimal::ZERO);
        }
    }
    let nec_input: Vec<(String, rust_decimal::Decimal, bool, bool)> = vendors
        .iter()
        .map(|v| (v.name.clone(), *vendor_totals.get(&v.id).unwrap_or(&rust_decimal::Decimal::ZERO), v.w9_on_file, v.is_1099_eligible))
        .collect();
    let nec_alerts = mimirwell_business::operations::evaluate_1099_nec_alerts(&nec_input);

    let cash = cash_on_hand.trim().parse::<rust_decimal::Decimal>().unwrap_or(rust_decimal::Decimal::ZERO);
    let runway = mimirwell_business::operations::compute_90d_business_cash_runway(cash, rust_decimal::Decimal::ZERO, unpaid_ap, rust_decimal::Decimal::ZERO);

    let cat_input: Vec<(rust_decimal::Decimal, rust_decimal::Decimal, rust_decimal::Decimal)> = catalog
        .iter()
        .map(|c| (c.unit_price, c.cogs, rust_decimal::Decimal::ONE))
        .collect();
    let margin = mimirwell_business::operations::compute_catalog_gross_margin(&cat_input);

    Ok(serde_json::json!({
        "nec_alerts": nec_alerts,
        "cash_runway": runway,
        "catalog_margin": margin,
    }))
}

#[tauri::command]
fn get_portfolio_benchmark(state: State<AppState>, horizon: String) -> Result<mimirwell_market::PortfolioBenchmarkResult, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    Ok(mimirwell_market::compute_portfolio_benchmark(&db, &horizon))
}

#[tauri::command]
fn simulate_lifetime_timeline(input: mimirwell_planner::LifetimeTimelineInput) -> mimirwell_planner::LifetimeTimelineResult {
    mimirwell_planner::simulate_lifetime_timeline(&input)
}

#[tauri::command]
fn analyze_etf_overlap_and_fees(holdings: Vec<mimirwell_market::HoldingWeightInput>) -> mimirwell_market::EtfOverlapAndFeeReport {
    mimirwell_market::analyze_etf_overlap_and_fees(&holdings)
}

#[tauri::command]
fn get_tlh_replacement_pairs(sold_ticker: String) -> Option<mimirwell_market::TlhReplacementPair> {
    mimirwell_market::get_tlh_replacement_pairs(&sold_ticker)
}

#[tauri::command]
fn evaluate_cash_sweep_rules(
    accounts: Vec<(String, rust_decimal::Decimal)>,
    reserve_floor: rust_decimal::Decimal,
    target_ticker: String,
) -> Vec<mimirwell_market::CashSweepRecommendation> {
    mimirwell_market::evaluate_cash_sweep_rules(&accounts, reserve_floor, &target_ticker)
}

#[tauri::command]
fn get_estate_trust_projections(state: State<AppState>) -> Result<mimirwell_planner::EstateTrustSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_planner::compute_estate_trust_summary(&db)
}

#[tauri::command]
fn get_entity_pnl_summary(gross_revenue: String, deductible_expenses: String) -> Result<mimirwell_business::EntityPnlSummary, String> {
    let rev = Decimal::from_str(gross_revenue.trim()).unwrap_or(Decimal::ZERO);
    let exp = Decimal::from_str(deductible_expenses.trim()).unwrap_or(Decimal::ZERO);
    Ok(mimirwell_business::compute_entity_pnl_summary(rev, exp))
}

#[tauri::command]
fn run_monte_carlo_and_what_if(state: State<AppState>, major_purchase: String, market_crash_pct: f64) -> Result<mimirwell_planner::PredictiveModelingResult, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let purchase = Decimal::from_str(major_purchase.trim()).unwrap_or(Decimal::ZERO);
    mimirwell_planner::run_predictive_modeling(&db, purchase, market_crash_pct)
}

#[tauri::command]
fn get_qsbs_and_wash_sale_summary(state: State<AppState>) -> Result<mimirwell_market::QsbsAndWashSaleSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_market::compute_qsbs_and_wash_sale_summary(&db)
}

#[tauri::command]
fn simulate_trade(state: State<AppState>, req: PreTradeRequest) -> Result<PreTradeSimulation, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    simulate_pre_trade(&db, &req).map_err(|e| e.to_string())
}

#[tauri::command]
fn commit_trade(state: State<AppState>, account_id: String, ticker: String, asset_class: String, action: String, shares: String, price: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let sh = Decimal::from_str(shares.trim()).map_err(|_| "Invalid share count".to_string())?;
    let px = Decimal::from_str(price.trim()).map_err(|_| "Invalid share price".to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let res = db.record_investment_trade(&mimirwell_core::models::InvestmentTradeRequest {
        account_id,
        cash_account_id: None,
        offset_account_id: None,
        ticker,
        asset_class,
        action,
        date: today,
        shares: sh,
        price: px,
        fee: Decimal::ZERO,
        lot_method: Some("fifo".into()),
        specific_lot_id: None,
        memo: String::new(),
    }).map_err(|e| e.to_string())?;
    Ok(res.message)
}

#[tauri::command]
fn record_investment_trade(
    state: State<AppState>,
    req: mimirwell_core::models::InvestmentTradeRequest,
) -> Result<mimirwell_core::models::InvestmentTradeResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.record_investment_trade(&req).map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_account_ledger_to_holdings(state: State<'_, AppState>, account_id: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let diff = db.sync_account_ledger_to_holdings(&account_id).map_err(|e| e.to_string())?;
    Ok(diff.to_string())
}

#[tauri::command]
fn repair_self_canceling_brokerage_splits(state: State<'_, AppState>) -> Result<usize, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.repair_self_canceling_brokerage_splits().map_err(|e| e.to_string())
}

#[tauri::command]
fn run_retirement(input: RetirementInput) -> Result<RetirementResult, String> {
    Ok(run_retirement_simulation(&input))
}

#[tauri::command]
async fn claim_simplefin(state: State<'_, AppState>, setup_token: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    let access_url = tauri::async_runtime::spawn_blocking(move || simplefin::claim_setup_token(&setup_token))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let db = db_arc.lock().map_err(|e| e.to_string())?;
    db.set_setting("simplefin_access_url", &access_url).map_err(|e| e.to_string())?;
    Ok("SimpleFIN Bridge linked and stored locally.".into())
}

#[tauri::command]
async fn sync_simplefin_now(state: State<'_, AppState>, days_back: i64) -> Result<ImportSummary, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    let access_url = {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        db.get_setting("simplefin_access_url").map_err(|e| e.to_string())?
            .ok_or_else(|| "No SimpleFIN Bridge linked yet. Claim a setup token first.".to_string())?
    };
    let payload = tauri::async_runtime::spawn_blocking(move || simplefin::fetch_simplefin_payload(&access_url, days_back))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        simplefin::apply_simplefin_payload(&db, &payload).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn import_gnucash(state: State<'_, AppState>, path: String, skip_hidden: bool, skip_closed: bool) -> Result<ImportSummary, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        gnucash_import::import_gnucash_file(&db, std::path::Path::new(path.trim()), GnuCashImportOptions { skip_hidden, skip_closed }).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}


#[tauri::command]
async fn preview_statement_import(
    state: State<'_, AppState>,
    path: String,
    target_account_id: String,
    csv_mapping: Option<mimirwell_core::CsvColumnMapping>,
    date_from: Option<String>,
    date_to: Option<String>,
) -> Result<mimirwell_core::StatementImportPreview, String> {
    let db_arc = Arc::clone(&state.db);
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        io_ofx_csv::preview_statement_import_filtered(
            &db,
            std::path::Path::new(path.trim()),
            target_account_id.trim(),
            csv_mapping.as_ref(),
            date_from.as_deref(),
            date_to.as_deref(),
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn commit_statement_import(
    state: State<'_, AppState>,
    target_account_id: String,
    offset_account_id: String,
    decisions: Vec<mimirwell_core::StatementImportDecision>,
) -> Result<mimirwell_core::StatementImportCommitResult, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        io_ofx_csv::commit_statement_import(
            &db,
            target_account_id.trim(),
            offset_account_id.trim(),
            &decisions,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn import_statement(
    state: State<AppState>,
    path: String,
    target_account_id: String,
    offset_account_id: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let p = std::path::Path::new(path.trim());
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let count = match ext.as_str() {
        "qfx" | "ofx" => io_ofx_csv::import_ofx_file(&db, p, target_account_id.trim(), offset_account_id.trim())
            .map_err(|e| e.to_string())?,
        "qif" => io_ofx_csv::import_qif_file(&db, p, target_account_id.trim(), offset_account_id.trim())
            .map_err(|e| e.to_string())?,
        _ => return Err("Unsupported file type. Please select a .qfx, .ofx, or .qif statement.".into()),
    };
    Ok(format!("Imported {count} transaction(s) from {}", p.file_name().and_then(|n| n.to_str()).unwrap_or(&path)))
}


#[tauri::command]
fn create_starter_accounts(state: State<AppState>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.create_starter_accounts().map_err(|e| e.to_string())?;
    Ok(format!("Created {n} starter account(s): Checking, Credit Card, Uncategorized Expenses, and Deposits & Income."))
}


#[tauri::command]
fn load_demo_data(state: State<AppState>) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.seed_demo_data().map_err(|e| e.to_string())?;
    Ok("Loaded generic demo book.".into())
}

#[tauri::command]
fn clear_database(state: State<AppState>) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.clear_all_data().map_err(|e| e.to_string())?;
    Ok("Database cleared. Ready for a clean import.".into())
}

#[tauri::command]
fn list_estate_docs(state: State<AppState>) -> Result<Vec<EstateDocument>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_estate_documents().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_estate_doc(
    state: State<AppState>,
    id: Option<String>,
    title: String,
    category: String,
    location: String,
    notes: String,
    verified: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_estate_document(id.as_deref(), &title, &category, &location, &notes, verified)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_estate_doc(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_estate_document(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_ice_binder(state: State<AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::export_ice_binder_markdown(&db, std::path::Path::new(path.trim())).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_csv(state: State<AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = io_ofx_csv::export_splits_csv(&db, std::path::Path::new(path.trim())).map_err(|e| e.to_string())?;
    Ok(format!("Exported {n} split rows to {path}"))
}

#[tauri::command]
fn export_beancount(state: State<AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = io_ofx_csv::export_beancount(&db, std::path::Path::new(path.trim())).map_err(|e| e.to_string())?;
    Ok(format!("Exported {n} transactions to Beancount archive {path}"))
}

#[tauri::command]
fn export_ledger_audit_csv(state: State<AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = io_ofx_csv::export_ledger_audit_csv(&db, std::path::Path::new(path.trim())).map_err(|e| e.to_string())?;
    Ok(format!("Exported {n} audit log entries to {path}"))
}

#[tauri::command]
fn get_spend_explorer_summary(
    state: State<AppState>,
    mode: String,
    exclude_tags: Vec<String>,
) -> Result<mimirwell_core::models::SpendExplorerSummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_spend_explorer_summary(&mode, &exclude_tags)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn compute_household_settlement(
    state: State<AppState>,
    partner_a: String,
    partner_b: String,
    partner_a_share_pct: String,
    month_prefix: Option<String>,
    shared_tag: String,
) -> Result<mimirwell_core::models::PartnerSettlementResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let pct = rust_decimal::Decimal::from_str(partner_a_share_pct.trim())
        .map_err(|_| "Invalid share percentage".to_string())?;
    db.compute_household_settlement(&partner_a, &partner_b, pct, month_prefix.as_deref(), &shared_tag)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_backup(state: State<'_, AppState>, dir: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        let dest = db.backup_to_directory(dir.trim(), 14).map_err(|e| e.to_string())?;
        Ok(format!("Atomic backup created at {}", dest.display()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restore_backup(state: State<'_, AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    let (res, has_lock) = tauri::async_runtime::spawn_blocking(move || -> Result<(String, bool), String> {
        let mut db = db_arc.lock().map_err(|e| e.to_string())?;
        let r = db.restore_from_backup(std::path::Path::new(path.trim())).map_err(|e| e.to_string())?;
        let locked = db.is_vault_locked();
        Ok((r, locked))
    })
    .await
    .map_err(|e| e.to_string())??;
    state.vault_unlocked.store(!has_lock, Ordering::SeqCst);
    Ok(res)
}

#[tauri::command]
async fn export_encrypted_backup(state: State<'_, AppState>, path: String, passphrase: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        db.export_encrypted_backup(std::path::Path::new(path.trim()), &passphrase).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restore_encrypted_backup(state: State<'_, AppState>, path: String, passphrase: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db_arc = Arc::clone(&state.db);
    let (res, has_lock) = tauri::async_runtime::spawn_blocking(move || -> Result<(String, bool), String> {
        let mut db = db_arc.lock().map_err(|e| e.to_string())?;
        let r = db.restore_encrypted_backup(std::path::Path::new(path.trim()), &passphrase).map_err(|e| e.to_string())?;
        let locked = db.is_vault_locked();
        Ok((r, locked))
    })
    .await
    .map_err(|e| e.to_string())??;
    state.vault_unlocked.store(!has_lock, Ordering::SeqCst);
    Ok(res)
}

#[tauri::command]
fn list_tickers(state: State<AppState>) -> Result<Vec<mimirwell_core::TickerRecord>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_tickers().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_ticker(
    state: State<AppState>,
    ticker: mimirwell_core::TickerRecord,
) -> Result<mimirwell_core::TickerRecord, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_ticker(&ticker).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_ticker_manual_price(
    state: State<AppState>,
    symbol: String,
    price: String,
    manual_override: bool,
) -> Result<mimirwell_core::TickerRecord, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let px = Decimal::from_str(price.trim()).map_err(|e| format!("Invalid price: {e}"))?;
    db.set_ticker_manual_price(&symbol, px, manual_override).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_ticker(state: State<AppState>, symbol: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_ticker(&symbol).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_ticker_price_history(
    state: State<AppState>,
    symbol: String,
    limit: Option<usize>,
) -> Result<Vec<mimirwell_core::TickerPricePoint>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_ticker_price_history(&symbol, limit.unwrap_or(60)).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_quote_settings(state: State<AppState>) -> Result<mimirwell_core::QuoteSettings, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut cfg = db.get_quote_settings().map_err(|e| e.to_string())?;
    cfg.finnhub_api_key = Database::mask_secret(&cfg.finnhub_api_key);
    cfg.alpha_vantage_api_key = Database::mask_secret(&cfg.alpha_vantage_api_key);
    cfg.twelve_data_api_key = Database::mask_secret(&cfg.twelve_data_api_key);
    Ok(cfg)
}

#[tauri::command]
fn save_quote_settings(
    state: State<AppState>,
    settings: mimirwell_core::QuoteSettings,
) -> Result<mimirwell_core::QuoteSettings, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut saved = db.save_quote_settings(&settings).map_err(|e| e.to_string())?;
    saved.finnhub_api_key = Database::mask_secret(&saved.finnhub_api_key);
    saved.alpha_vantage_api_key = Database::mask_secret(&saved.alpha_vantage_api_key);
    saved.twelve_data_api_key = Database::mask_secret(&saved.twelve_data_api_key);
    Ok(saved)
}

#[tauri::command]
async fn test_single_quote(
    state: State<'_, AppState>,
    symbol: String,
    exchange: Option<String>,
    settings_override: Option<mimirwell_core::QuoteSettings>,
) -> Result<mimirwell_core::QuoteFetchResult, String> {
    require_unlocked(&state)?;
    let stored = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_quote_settings().map_err(|e| e.to_string())?
    };
    let cfg = match settings_override {
        Some(mut c) => {
            if c.finnhub_api_key.trim().starts_with("••••") { c.finnhub_api_key = stored.finnhub_api_key; }
            if c.alpha_vantage_api_key.trim().starts_with("••••") { c.alpha_vantage_api_key = stored.alpha_vantage_api_key; }
            if c.twelve_data_api_key.trim().starts_with("••••") { c.twelve_data_api_key = stored.twelve_data_api_key; }
            c
        }
        None => stored,
    };
    let ex = exchange.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        mimirwell_market::fetch_single_quote(&symbol, &ex, &cfg)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn refresh_quotes_report(
    state: State<'_, AppState>,
    provider_override: Option<String>,
    respect_manual_override: Option<bool>,
) -> Result<mimirwell_core::QuoteRefreshReport, String> {
    let (mut cfg, tickers) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        (
            db.get_quote_settings().map_err(|e| e.to_string())?,
            db.list_tickers().map_err(|e| e.to_string())?,
        )
    };
    if let Some(ref p) = provider_override {
        let trimmed = p.trim().to_lowercase();
        if !trimmed.is_empty() && trimmed != "auto" && trimmed != "configured" {
            if matches!(trimmed.as_str(), "google_finance" | "marketwatch" | "yahoo_scrape") {
                cfg.enable_scraping = true;
            }
            cfg.providers = vec![trimmed];
        }
    }
    let respect_manual = respect_manual_override.unwrap_or(true);
    let results: Vec<(String, mimirwell_core::QuoteFetchResult)> =
        tauri::async_runtime::spawn_blocking(move || {
            let mut out = Vec::with_capacity(tickers.len());
            for t in tickers {
                if respect_manual && t.manual_override {
                    out.push((
                        t.symbol.clone(),
                        mimirwell_core::QuoteFetchResult {
                            symbol: t.symbol,
                            price: None,
                            source: "manual".into(),
                            status: "skipped_manual".into(),
                            error: None,
                        },
                    ));
                    continue;
                }
                let r = mimirwell_market::fetch_single_quote(&t.symbol, &t.exchange, &cfg);
                out.push((t.symbol, r));
                std::thread::sleep(std::time::Duration::from_millis(180));
            }
            out
        })
        .await
        .map_err(|e| e.to_string())?;

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut report = mimirwell_core::QuoteRefreshReport {
        total_tickers: results.len(),
        updated_count: 0,
        skipped_manual_count: 0,
        failed_count: 0,
        results: Vec::with_capacity(results.len()),
    };
    for (sym, r) in results {
        if r.status == "skipped_manual" {
            report.skipped_manual_count += 1;
        } else if let Some(px) = r.price {
            db.update_symbol_price_with_source(&sym, px, &r.source, respect_manual)
                .map_err(|e| e.to_string())?;
            report.updated_count += 1;
        } else {
            report.failed_count += 1;
        }
        report.results.push(r);
    }
    Ok(report)
}

#[tauri::command]
async fn update_quotes(state: State<'_, AppState>, provider: String) -> Result<String, String> {
    let report = refresh_quotes_report(state, Some(provider.clone()), Some(true)).await?;
    Ok(format!(
        "Updated {} / {} ticker(s) ({} manual skipped, {} failed).",
        report.updated_count, report.total_tickers, report.skipped_manual_count, report.failed_count
    ))
}


#[tauri::command]
fn upsert_recurring_bill(
    state: State<AppState>,
    id: Option<String>,
    description: String,
    amount: String,
    cadence_days: i32,
    next_due_date: String,
    category: String,
    is_income: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let amt = rust_decimal::Decimal::from_str(amount.trim()).map_err(|_| "Invalid amount".to_string())?;
    db.upsert_recurring_bill(id.as_deref(), &description, amt, cadence_days, &next_due_date, &category, is_income)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_recurring_bill_full(
    state: State<AppState>,
    id: Option<String>,
    description: String,
    amount: String,
    cadence_days: i32,
    next_due_date: String,
    category: String,
    is_income: bool,
    from_account_id: Option<String>,
    category_account_id: Option<String>,
    auto_post: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let amt = rust_decimal::Decimal::from_str(amount.trim()).map_err(|_| "Invalid amount".to_string())?;
    db.upsert_recurring_bill_full(
        id.as_deref(), &description, amt, cadence_days, &next_due_date, &category, is_income,
        from_account_id.as_deref(), category_account_id.as_deref(), auto_post,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn process_due_recurring_bills(state: State<AppState>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.process_due_recurring_bills().map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_recurring_bill(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_recurring_bill(&id).map_err(|e| e.to_string())?;
    Ok("Recurring bill deleted.".into())
}

#[tauri::command]
fn upsert_budget(
    state: State<AppState>,
    id: Option<String>,
    account_id: String,
    monthly_limit: String,
    rollover: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let lim = rust_decimal::Decimal::from_str(monthly_limit.trim()).map_err(|_| "Invalid monthly limit".to_string())?;
    db.upsert_budget(id.as_deref(), &account_id, lim, rollover).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_budget(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_budget(&id).map_err(|e| e.to_string())?;
    Ok("Budget deleted.".into())
}

#[tauri::command]
fn detect_subscriptions(state: State<AppState>) -> Result<Vec<mimirwell_core::models::DetectedSubscription>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.detect_subscriptions().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_transaction_tags(state: State<AppState>, tx_id: String, tags: Vec<String>) -> Result<Vec<String>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_transaction_tags(&tx_id, &tags).map_err(|e| e.to_string())
}

#[tauri::command]
fn bulk_add_tag(state: State<AppState>, tx_ids: Vec<String>, tag: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = db.bulk_add_tag(&tx_ids, &tag).map_err(|e| e.to_string())?;
    Ok(format!("Added tag to {n} transaction(s)."))
}

#[tauri::command]
fn list_tags(state: State<AppState>) -> Result<Vec<mimirwell_core::models::TagSummary>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_tags().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_spending_watchlists(state: State<AppState>) -> Result<Vec<mimirwell_core::models::SpendingWatchlistStatus>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_spending_watchlists().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_spending_watchlist(
    state: State<AppState>,
    id: Option<String>,
    name: String,
    tag_filter: String,
    account_id: Option<String>,
    payee_pattern: String,
    monthly_cap: String,
    pinned: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let cap = rust_decimal::Decimal::from_str(monthly_cap.trim()).map_err(|_| "Invalid monthly cap".to_string())?;
    db.upsert_spending_watchlist(id.as_deref(), &name, &tag_filter, account_id.as_deref(), &payee_pattern, cap, pinned)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_spending_watchlist(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_spending_watchlist(&id).map_err(|e| e.to_string())?;
    Ok("Spending watchlist deleted.".into())
}

#[tauri::command]
fn upsert_goal(
    state: State<AppState>,
    id: Option<String>,
    name: String,
    category: String,
    target_amount: String,
    current_amount: String,
    target_date: String,
    priority: i32,
    linked_account_id: Option<String>,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let target = rust_decimal::Decimal::from_str(target_amount.trim()).map_err(|_| "Invalid target amount".to_string())?;
    let current = rust_decimal::Decimal::from_str(current_amount.trim()).map_err(|_| "Invalid current amount".to_string())?;
    db.upsert_goal_full(id.as_deref(), &name, &category, target, current, &target_date, priority, linked_account_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_goal(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_goal(&id).map_err(|e| e.to_string())?;
    Ok("Goal deleted.".into())
}

#[tauri::command]
fn list_debt_items(state: State<AppState>) -> Result<Vec<mimirwell_core::models::DebtItem>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_debt_items().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_debt_item(
    state: State<AppState>,
    id: Option<String>,
    name: String,
    balance: String,
    apr_pct: f64,
    min_payment: String,
    linked_account_id: Option<String>,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let bal = rust_decimal::Decimal::from_str(balance.trim()).map_err(|_| "Invalid balance".to_string())?;
    let min_p = rust_decimal::Decimal::from_str(min_payment.trim()).map_err(|_| "Invalid minimum payment".to_string())?;
    db.upsert_debt_item(id.as_deref(), &name, bal, apr_pct, min_p, linked_account_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_debt_item(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_debt_item(&id).map_err(|e| e.to_string())?;
    Ok("Debt item deleted.".into())
}


#[tauri::command]
fn record_daily_net_worth_snapshot(state: State<AppState>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let recorded = db.record_daily_net_worth_snapshot().map_err(|e| e.to_string())?;
    Ok(if recorded { "Daily net worth snapshot recorded.".into() } else { "No accounts in book yet.".into() })
}

#[tauri::command]
fn list_tax_lots(state: State<AppState>) -> Result<Vec<mimirwell_core::TaxLot>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_tax_lots().map_err(|e| e.to_string())
}

#[tauri::command]
fn add_tax_lot(
    state: State<AppState>,
    account_id: String,
    ticker: String,
    acquired_date: String,
    shares: String,
    cost_basis_per_share: String,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let sh = Decimal::from_str(shares.trim()).map_err(|e| e.to_string())?;
    let cb = Decimal::from_str(cost_basis_per_share.trim()).map_err(|e| e.to_string())?;
    db.add_tax_lot(&account_id, &ticker, &acquired_date, sh, cb).map_err(|e| e.to_string())?;
    Ok(format!("Added tax lot for {}.", ticker.trim().to_ascii_uppercase()))
}

#[tauri::command]
fn delete_tax_lot(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_tax_lot(&id).map_err(|e| e.to_string())?;
    Ok("Tax lot deleted.".into())
}

#[tauri::command]
fn dispose_tax_lots(
    state: State<AppState>,
    account_id: String,
    ticker: String,
    disposed_date: String,
    shares_to_sell: String,
    sale_price: String,
    method: String,
    specific_lot_id: Option<String>,
) -> Result<Vec<mimirwell_core::LotDisposalRecord>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let sh = Decimal::from_str(shares_to_sell.trim()).map_err(|e| e.to_string())?;
    let pr = Decimal::from_str(sale_price.trim()).map_err(|e| e.to_string())?;
    db.dispose_tax_lots(
        &account_id,
        &ticker,
        &disposed_date,
        sh,
        pr,
        &method,
        specific_lot_id.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_lot_disposals(state: State<AppState>, year: Option<i32>) -> Result<Vec<mimirwell_core::LotDisposalRecord>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_lot_disposals(year).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_annual_tax_summary(state: State<AppState>, year: i32) -> Result<mimirwell_core::AnnualTaxSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_annual_tax_summary(year).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_financial_report(
    state: State<AppState>,
    report_type: String,
    format: String,
    year: i32,
    path: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::reports::export_financial_report(&db, &report_type, &format, year, std::path::Path::new(path.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_cash_flow_sankey(state: State<AppState>, months: i64) -> Result<mimirwell_core::CashFlowSankey, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_cash_flow_sankey(months).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_period_comparison(state: State<AppState>, mode: String) -> Result<mimirwell_core::PeriodComparisonReport, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_period_comparison(&mode).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_budget_mode(state: State<AppState>, mode: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_budget_mode(&mode).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_envelope_budget_summary(state: State<AppState>, month: Option<String>) -> Result<mimirwell_core::EnvelopeBudgetSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_envelope_budget_summary(month.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_historical_backtest(
    input: mimirwell_planner::RetirementInput,
    options: mimirwell_planner::BacktestOptions,
) -> Result<mimirwell_planner::BacktestResult, String> {
    Ok(mimirwell_planner::run_historical_backtest(&input, &options))
}

#[tauri::command]
fn compare_retirement_scenarios(
    plan_a_label: String,
    plan_a: mimirwell_planner::RetirementInput,
    opts_a: mimirwell_planner::BacktestOptions,
    plan_b_label: String,
    plan_b: mimirwell_planner::RetirementInput,
    opts_b: mimirwell_planner::BacktestOptions,
) -> Result<mimirwell_planner::ScenarioComparison, String> {
    Ok(mimirwell_planner::compare_retirement_scenarios(
        plan_a_label, &plan_a, &opts_a, plan_b_label, &plan_b, &opts_b,
    ))
}


#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
fn inspect_statement_metadata(path: String) -> Result<mimirwell_core::OfxAccountMetadata, String> {
    mimirwell_core::io_ofx_csv::inspect_statement_metadata(std::path::Path::new(path.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_account_ending_balance(
    state: State<AppState>,
    account_id: String,
    target_balance: String,
    as_of_date: Option<String>,
    is_raw_ofx_sign: bool,
) -> Result<Option<String>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let bal = std::str::FromStr::from_str(target_balance.trim())
        .map_err(|e: rust_decimal::Error| e.to_string())?;
    db.set_account_ending_balance(&account_id, bal, as_of_date.as_deref(), is_raw_ofx_sign)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_investment_portfolios(state: State<AppState>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.sync_investment_portfolios().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_holding(
    state: State<AppState>,
    account_id: String,
    ticker: String,
    asset_class: String,
    sector: String,
    shares: String,
    cost_basis: String,
    current_price: String,
    expense_ratio_pct: f64,
    dividend_yield_pct: f64,
) -> Result<String, String> {
    let sh = Decimal::from_str(&shares).map_err(|e| format!("Invalid shares: {e}"))?;
    let cb = Decimal::from_str(&cost_basis).map_err(|e| format!("Invalid cost basis: {e}"))?;
    let pr = Decimal::from_str(&current_price).map_err(|e| format!("Invalid price: {e}"))?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_holding(&account_id, &ticker, &asset_class, &sector, sh, cb, pr, expense_ratio_pct, dividend_yield_pct)
        .map_err(|e| e.to_string())?;
    let sym = ticker.trim().to_uppercase();
    let _ = db.upsert_ticker(&mimirwell_core::TickerRecord {
        symbol: sym.clone(),
        name: sym,
        asset_class,
        sector,
        last_price: pr,
        currency: "USD".into(),
        price_source: "manual".into(),
        manual_override: false,
        updated_at: chrono::Utc::now().to_rfc3339(),
        exchange: String::new(),
        prev_close: Decimal::ZERO,
    });
    Ok("Holding saved.".into())
}

#[tauri::command]
fn update_holding(
    state: State<AppState>,
    id: String,
    account_id: String,
    ticker: String,
    asset_class: String,
    sector: String,
    shares: String,
    cost_basis: String,
    current_price: String,
    expense_ratio_pct: f64,
    dividend_yield_pct: f64,
) -> Result<String, String> {
    let sh = Decimal::from_str(&shares).map_err(|e| format!("Invalid shares: {e}"))?;
    let cb = Decimal::from_str(&cost_basis).map_err(|e| format!("Invalid cost basis: {e}"))?;
    let pr = Decimal::from_str(&current_price).map_err(|e| format!("Invalid price: {e}"))?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_holding(&id, &account_id, &ticker, &asset_class, &sector, sh, cb, pr, expense_ratio_pct, dividend_yield_pct)
        .map_err(|e| e.to_string())?;
    Ok("Holding updated.".into())
}

#[tauri::command]
fn delete_holding(state: State<AppState>, id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_holding(&id).map_err(|e| e.to_string())?;
    Ok("Holding deleted.".into())
}

#[tauri::command]
fn upsert_market_snapshot(
    state: State<AppState>,
    ticker: String,
    name: String,
    sector: String,
    price: String,
    forward_pe: f64,
    fcf_yield_pct: f64,
    dividend_yield_pct: f64,
) -> Result<String, String> {
    let pr = Decimal::from_str(&price).map_err(|e| format!("Invalid price: {e}"))?;
    let snap = mimirwell_core::MarketSnapshot {
        ticker: ticker.trim().to_uppercase(),
        name,
        sector,
        price: pr,
        pe_ratio: forward_pe,
        forward_pe,
        fcf_yield_pct,
        dividend_yield_pct,
        payout_ratio_pct: 40.0,
        rsi_14: 50.0,
        momentum_6m_pct: 6.0,
        sma_200_ratio: 1.04,
        updated_at: chrono::Utc::now().to_rfc3339(),
    };
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_market_snapshot(&snap).map_err(|e| e.to_string())?;
    Ok("Stock added to screener.".into())
}

#[tauri::command]
fn delete_market_snapshot(state: State<AppState>, ticker: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_market_snapshot(&ticker).map_err(|e| e.to_string())?;
    Ok("Stock removed from screener.".into())
}

#[tauri::command]
fn sync_screener_from_tickers(state: State<AppState>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.sync_screener_from_tickers().map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_account_issues(state: State<AppState>) -> Result<Vec<mimirwell_core::models::AccountIssue>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.scan_account_issues().map_err(|e| e.to_string())
}

#[tauri::command]
fn merge_accounts(state: State<AppState>, source_id: String, target_id: String) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.merge_accounts(&source_id, &target_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_investment_rollups(state: State<AppState>) -> Result<Vec<mimirwell_core::AccountInvestmentRollup>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_investment_rollups().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_simplefin_mappings(state: State<AppState>) -> Result<Vec<mimirwell_core::SimpleFinMapping>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_simplefin_mappings().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_simplefin_mapping(
    state: State<AppState>,
    external_id: String,
    external_name: String,
    external_org: String,
    local_account_id: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let lid = local_account_id.filter(|s| !s.trim().is_empty());
    db.upsert_simplefin_mapping(&external_id, &external_name, &external_org, lid.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_simplefin_mapping(state: State<AppState>, external_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_simplefin_mapping(&external_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_custom_categories(state: State<AppState>) -> Result<Vec<mimirwell_core::CustomCategory>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_custom_categories().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_custom_category(state: State<AppState>, name: String, kind: String) -> Result<mimirwell_core::CustomCategory, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_custom_category(&name, &kind).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_custom_category(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_custom_category(&id).map_err(|e| e.to_string())
}

fn extract_receipt_blocking(
    src_read: &std::path::Path,
    fname: &str,
    cfg: &mimirwell_core::AiConfig,
) -> mimirwell_ai::ExtractedReceipt {
    let ext = src_read.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let (hint, img_pair): (String, Option<(Vec<u8>, &'static str)>) = if ext == "pdf" {
        let mut cmd = std::process::Command::new("pdftotext");
        mimirwell_core::configure_background_command(&mut cmd);
        let txt = cmd.arg(src_read).arg("-").output().ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
        (txt, None)
    } else if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "tif" | "tiff") {
        let mut cmd = std::process::Command::new("tesseract");
        mimirwell_core::configure_background_command(&mut cmd);
        let ocr_txt = cmd.arg(src_read).arg("stdout").output().ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
        let mime = match ext.as_str() {
            "png" => "image/png",
            "webp" => "image/webp",
            "tif" | "tiff" => "image/tiff",
            _ => "image/jpeg",
        };
        let img = if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
            std::fs::read(src_read).ok().filter(|b| b.len() <= 8 * 1024 * 1024).map(|b| (b, mime))
        } else {
            None
        };
        (ocr_txt, img)
    } else {
        (std::fs::read_to_string(src_read).unwrap_or_default(), None)
    };
    let snippet: String = hint.chars().take(1500).collect();
    let img_ref = img_pair.as_ref().map(|(b, m)| (b.as_slice(), *m));
    extract_receipt_details_with_image(fname, &snippet, img_ref, cfg)
}

#[tauri::command]
async fn extract_receipt_preview(state: State<'_, AppState>, source_path: String) -> Result<mimirwell_ai::ExtractedReceipt, String> {
    let src_read = std::path::PathBuf::from(source_path.trim());
    let fname = src_read.file_name().and_then(|n| n.to_str()).unwrap_or("receipt").to_string();
    let cfg = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_ai_config().map_err(|e| e.to_string())?
    };
    tauri::async_runtime::spawn_blocking(move || extract_receipt_blocking(&src_read, &fname, &cfg))
        .await
        .map_err(|e| format!("Task join error: {e}"))
}

#[tauri::command]
async fn attach_receipt(
    state: State<'_, AppState>,
    transaction_id: String,
    source_path: String,
    use_ollama: bool,
    _ollama_url: Option<String>,
    _ollama_model: Option<String>,
) -> Result<mimirwell_core::ReceiptAttachment, String> {
    let src_owned = std::path::PathBuf::from(source_path.trim());
    let file_name = src_owned
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("receipt")
        .to_string();
    let cfg = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_ai_config().map_err(|e| e.to_string())?
    };
    let (merchant, total, notes) = if use_ollama {
        let fname = file_name.clone();
        let src_read = src_owned.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let ex = extract_receipt_blocking(&src_read, &fname, &cfg);
            (ex.merchant, ex.total, format!("{} ({})", ex.notes, ex.source))
        })
        .await
        .map_err(|e| format!("Task join error: {e}"))?
    } else {
        (file_name, String::new(), "Attached locally".into())
    };
    let receipts_dir = mimirwell_core::default_receipts_dir();
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.attach_receipt(&transaction_id, &src_owned, &receipts_dir, &merchant, &total, &notes)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_receipts(state: State<AppState>, transaction_id: Option<String>) -> Result<Vec<mimirwell_core::ReceiptAttachment>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_receipts(transaction_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_receipt(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_receipt(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_insurance_policies(state: State<AppState>) -> Result<Vec<mimirwell_core::InsurancePolicy>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_insurance_policies().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_insurance_policy(state: State<AppState>, policy: mimirwell_core::InsurancePolicy) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_insurance_policy(&policy).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_insurance_policy(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_insurance_policy(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn check_insurance_coverage_gaps(state: State<AppState>) -> Result<Vec<mimirwell_core::CoverageGapWarning>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.check_insurance_coverage_gaps().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_alert_rules(state: State<AppState>) -> Result<Vec<mimirwell_core::AlertRule>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_alert_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_alert_rule(
    state: State<AppState>,
    id: Option<String>,
    rule_type: String,
    threshold: String,
    enabled: bool,
    label: String,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let th = std::str::FromStr::from_str(threshold.trim())
        .map_err(|e: rust_decimal::Error| e.to_string())?;
    db.upsert_alert_rule(id.as_deref(), &rule_type, th, enabled, &label)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_alert_rule(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_alert_rule(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_bills_ics(state: State<AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::io_ofx_csv::export_bills_ics(&db, std::path::Path::new(path.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_fx_rates(state: State<AppState>) -> Result<Vec<mimirwell_core::FxRateRow>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_fx_rates().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_fx_rate(state: State<AppState>, currency: String, usd_rate: f64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_fx_rate(&currency, usd_rate).map_err(|e| e.to_string())
}

#[tauri::command]
async fn refresh_fx_rates(state: State<'_, AppState>) -> Result<usize, String> {
    let db_arc = Arc::clone(&state.db);
    let rates = tauri::async_runtime::spawn_blocking(Database::fetch_fx_rates_online)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let db = db_arc.lock().map_err(|e| e.to_string())?;
    db.apply_fx_rates(&rates).map_err(|e| e.to_string())
}

#[tauri::command]
fn is_vault_locked(state: State<AppState>) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let has_pass = db.is_vault_locked();
    if has_pass && !state.vault_unlocked.load(Ordering::SeqCst) {
        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
fn set_vault_passphrase(state: State<AppState>, passphrase: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_vault_passphrase(&passphrase).map_err(|e| e.to_string())?;
    state.vault_unlocked.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
fn verify_vault_passphrase(state: State<AppState>, passphrase: String) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let ok = db.verify_vault_passphrase(&passphrase);
    if ok {
        state.vault_unlocked.store(true, Ordering::SeqCst);
    }
    Ok(ok)
}

#[tauri::command]
fn lock_vault(state: State<AppState>) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    if db.is_vault_locked() {
        state.vault_unlocked.store(false, Ordering::SeqCst);
        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
fn clear_vault_passphrase(state: State<AppState>, current_passphrase: Option<String>) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    if db.is_vault_locked() {
        if let Some(ref cur) = current_passphrase {
            if !db.verify_vault_passphrase(cur) {
                return Err("Current passphrase did not match.".into());
            }
        }
    }
    db.clear_vault_passphrase().map_err(|e| e.to_string())?;
    state.vault_unlocked.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
fn export_advisor_html_snapshot(state: State<AppState>, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::reports::export_advisor_html_snapshot(&db, std::path::Path::new(path.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn calculate_mortgage_refi(input: mimirwell_planner::MortgageRefiInput) -> Result<mimirwell_planner::MortgageRefiResult, String> {
    Ok(mimirwell_planner::calculate_mortgage_refi(&input))
}

#[tauri::command]
fn calculate_rent_vs_buy(input: mimirwell_planner::RentVsBuyInput) -> Result<mimirwell_planner::RentVsBuyResult, String> {
    Ok(mimirwell_planner::calculate_rent_vs_buy(&input))
}



// ===== v1.2.8 Tauri Commands =====

#[tauri::command]
fn upsert_budget_with_period(
    state: State<AppState>,
    id: Option<String>,
    account_id: String,
    monthly_limit: String,
    rollover: bool,
    period: String,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let lim = Decimal::from_str(monthly_limit.trim()).map_err(|e| format!("Invalid limit: {e}"))?;
    db.upsert_budget_with_period(id.as_deref(), &account_id, lim, rollover, &period)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_subscription_trackers(state: State<AppState>) -> Result<Vec<mimirwell_core::models::SubscriptionTracker>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_subscription_trackers().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_subscription_tracker(
    state: State<AppState>,
    id: Option<String>,
    name: String,
    amount: String,
    cadence_days: i32,
    next_renewal_date: String,
    status: String,
    cancel_url: String,
    notes: String,
    last_price: Option<String>,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let amt = Decimal::from_str(amount.trim()).map_err(|e| format!("Invalid amount: {e}"))?;
    let lp = last_price.as_deref().map(str::trim).filter(|s| !s.is_empty()).and_then(|s| Decimal::from_str(s).ok());
    db.upsert_subscription_tracker(id.as_deref(), &name, amt, cadence_days, &next_renewal_date, &status, &cancel_url, &notes, lp)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_subscription_tracker(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_subscription_tracker(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_sinking_funds(state: State<AppState>) -> Result<Vec<mimirwell_core::models::SinkingFund>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_sinking_funds().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_sinking_fund(
    state: State<AppState>,
    id: Option<String>,
    name: String,
    target_amount: String,
    current_saved: String,
    target_date: String,
    category: String,
    linked_account_id: Option<String>,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let target = Decimal::from_str(target_amount.trim()).map_err(|e| format!("Invalid target: {e}"))?;
    let saved = Decimal::from_str(current_saved.trim()).unwrap_or(Decimal::ZERO);
    db.upsert_sinking_fund(id.as_deref(), &name, target, saved, &target_date, &category, linked_account_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_sinking_fund(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_sinking_fund(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_safe_to_spend(state: State<AppState>) -> Result<mimirwell_core::models::SafeToSpendSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_safe_to_spend().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_cash_flow_calendar(state: State<AppState>, year: i32, month: u32) -> Result<Vec<mimirwell_core::models::CalendarDay>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_cash_flow_calendar(year, month).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_merchant_analytics(state: State<AppState>, months: Option<i64>) -> Result<Vec<mimirwell_core::models::MerchantAnalytics>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_merchant_analytics(months.unwrap_or(12)).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_household_summary(state: State<AppState>) -> Result<mimirwell_core::models::HouseholdSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_household_summary().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_account_match_candidates(
    state: State<AppState>,
    account_id: String,
    limit: Option<usize>,
) -> Result<Vec<mimirwell_core::models::LedgerAccountCandidate>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_account_match_candidates(&account_id, limit.unwrap_or(150))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn import_receipt_to_ledger(
    state: State<AppState>,
    source_path: String,
    account_id: String,
    category_account_id: String,
    date: String,
    merchant: String,
    amount: String,
    notes: String,
) -> Result<mimirwell_core::models::ReceiptAttachment, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let amt = Decimal::from_str(amount.trim()).map_err(|e| format!("Invalid amount: {e}"))?;
    let receipts_dir = default_db_path()
        .parent()
        .map(|p| p.join("receipts"))
        .unwrap_or_else(|| std::path::PathBuf::from("receipts"));
    db.import_receipt_to_ledger(
        std::path::Path::new(source_path.trim()),
        &receipts_dir,
        &account_id,
        &category_account_id,
        &date,
        &merchant,
        amt,
        &notes,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_budget_health_audit(state: State<'_, AppState>) -> Result<mimirwell_core::models::BudgetHealthAudit, String> {
    let (base, cfg, ctx) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let base = db.compute_budget_health_audit().map_err(|e| e.to_string())?;
        let cfg = db.get_ai_config().unwrap_or_default();
        let sts = db.get_safe_to_spend().ok();
        let merchants = db.get_merchant_analytics(3).unwrap_or_default();
        let top_m: Vec<String> = merchants.iter().take(5).map(|m| format!("{} (${})", m.merchant, m.total_spent)).collect();
        let ctx = format!(
            "Safe-to-Spend: ${} (${}/day), Liquid Cash: ${}, Upcoming Bills: ${}, Top 3M Merchants: {}",
            sts.as_ref().map(|s| s.safe_to_spend_monthly.to_string()).unwrap_or_default(),
            sts.as_ref().map(|s| s.safe_to_spend_daily.to_string()).unwrap_or_default(),
            sts.as_ref().map(|s| s.liquid_cash.to_string()).unwrap_or_default(),
            sts.as_ref().map(|s| s.upcoming_bills_30d.to_string()).unwrap_or_default(),
            top_m.join(", ")
        );
        (base, cfg, ctx)
    };
    tauri::async_runtime::spawn_blocking(move || {
        mimirwell_ai::run_budget_health_audit_with_config(&base, &ctx, &cfg)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_monthly_cashflow_bars(state: State<AppState>, months: i64) -> Result<Vec<mimirwell_core::MonthlyCashflowBar>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_monthly_cashflow_bars(months).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_net_worth_attribution(state: State<AppState>) -> Result<mimirwell_core::NetWorthAttribution, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_net_worth_attribution().map_err(|e| e.to_string())
}

#[tauri::command]
fn project_dividends(state: State<AppState>) -> Result<Vec<mimirwell_core::DividendProjectionRow>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.project_dividends().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_fx_rate_history(state: State<AppState>, currency: Option<String>) -> Result<Vec<(String, String, f64)>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_fx_rate_history(currency.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_form_8949(state: State<AppState>, year: i32, format: String, path: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::reports::export_financial_report(&db, "form8949", &format, year, std::path::Path::new(path.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_budget_mode(state: State<AppState>) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    Ok(db.get_setting("budget_mode").ok().flatten().unwrap_or_else(|| "flexible".into()))
}

#[tauri::command]
async fn refresh_screener_technicals(state: State<'_, AppState>) -> Result<usize, String> {
    require_unlocked(&state)?;
    let snaps = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.list_market_snapshots().map_err(|e| e.to_string())?
    };
    let fetched = tauri::async_runtime::spawn_blocking(move || {
        let mut updates = Vec::new();
        for mut s in snaps.into_iter().take(25) {
            if let Some(tech) = fetch_yahoo_chart_technicals(&s.ticker, 10) {
                s.price = tech.price;
                s.rsi_14 = tech.rsi_14;
                s.momentum_6m_pct = tech.momentum_6m_pct;
                s.sma_200_ratio = tech.sma_200_ratio;
                updates.push(s);
            }
        }
        updates
    })
    .await
    .map_err(|e| e.to_string())?;

    let count = fetched.len();
    let db = state.db.lock().map_err(|e| e.to_string())?;
    for s in fetched {
        let _ = db.upsert_market_snapshot(&s);
    }
    let _ = run_quantitative_screener(&db, ScreenerWeights::default());
    Ok(count)
}

// ── Property Management & Dynamic Pricing ──────────────────────────────────

#[tauri::command]
fn list_property_assets(state: State<'_, AppState>) -> Result<Vec<PropertyAsset>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_assets().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_property_asset(
    state: State<'_, AppState>,
    asset: PropertyAsset,
) -> Result<PropertyAsset, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_property_asset(asset).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_property_asset(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_property_asset(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_property_valuations(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<Vec<PropertyValuation>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_valuations(&property_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn record_property_valuation(
    state: State<'_, AppState>,
    property_id: String,
    valuation_date: String,
    value: String,
    source: String,
    notes: String,
) -> Result<PropertyValuation, String> {
    require_unlocked(&state)?;
    let val = Decimal::from_str(value.trim()).map_err(|e| format!("Invalid value: {e}"))?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.record_property_valuation(&property_id, &valuation_date, val, &source, &notes)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_property_maintenance(
    state: State<'_, AppState>,
    property_id: Option<String>,
) -> Result<Vec<PropertyMaintenanceLog>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_maintenance(property_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn add_property_maintenance(
    state: State<'_, AppState>,
    log: PropertyMaintenanceLog,
) -> Result<PropertyMaintenanceLog, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.add_property_maintenance(log).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_property_maintenance(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_property_maintenance(&id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn run_dynamic_property_pricing(
    state: State<'_, AppState>,
    property_id: Option<String>,
    as_of_date: Option<String>,
    market_index_delta_pct: Option<String>,
) -> Result<Vec<DynamicValuationResult>, String> {
    require_unlocked(&state)?;
    let idx = match market_index_delta_pct {
        Some(ref s) if !s.trim().is_empty() => {
            Some(Decimal::from_str(s.trim()).map_err(|e| format!("Invalid index delta: {e}"))?)
        }
        _ => None,
    };
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.run_dynamic_property_pricing(property_id.as_deref(), as_of_date.as_deref(), idx)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_properties_from_ledger_accounts(
    state: State<'_, AppState>,
) -> Result<mimirwell_core::property_db::PropertyLedgerSyncResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.sync_properties_from_ledger_accounts()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_property_summary(state: State<'_, AppState>) -> Result<PropertySummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_property_summary().map_err(|e| e.to_string())
}

// ── Business Management (CRM, Quotes, Invoices) ────────────────────────────

#[tauri::command]
fn list_biz_customers(state: State<'_, AppState>) -> Result<Vec<Customer>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_biz_customers().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_biz_customer(state: State<'_, AppState>, customer: Customer) -> Result<Customer, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_biz_customer(customer).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_biz_customer(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_biz_customer(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_biz_leads(state: State<'_, AppState>) -> Result<Vec<Lead>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_biz_leads().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_biz_lead(state: State<'_, AppState>, lead: Lead) -> Result<Lead, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_biz_lead(lead).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_biz_lead(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_biz_lead(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn convert_biz_lead_to_customer(
    state: State<'_, AppState>,
    lead_id: String,
) -> Result<Customer, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.convert_biz_lead_to_customer(&lead_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_biz_quotes(state: State<'_, AppState>) -> Result<Vec<Quote>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_biz_quotes().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_biz_quote(state: State<'_, AppState>, quote: Quote) -> Result<Quote, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_biz_quote(quote).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_biz_quote(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_biz_quote(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn convert_biz_quote_to_invoice(
    state: State<'_, AppState>,
    quote_id: String,
    due_date: String,
) -> Result<Invoice, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.convert_biz_quote_to_invoice(&quote_id, &due_date)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_biz_invoices(state: State<'_, AppState>) -> Result<Vec<Invoice>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_biz_invoices().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_biz_invoice(state: State<'_, AppState>, invoice: Invoice) -> Result<Invoice, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_biz_invoice(invoice).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_biz_invoice(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_biz_invoice(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn record_biz_invoice_payment(
    state: State<'_, AppState>,
    invoice_id: String,
    payment_amount: String,
    payment_date: String,
    deposit_account_id: Option<String>,
    revenue_account_id: Option<String>,
) -> Result<Invoice, String> {
    require_unlocked(&state)?;
    let amt =
        Decimal::from_str(payment_amount.trim()).map_err(|e| format!("Invalid amount: {e}"))?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.record_biz_invoice_payment(
        &invoice_id,
        amt,
        &payment_date,
        deposit_account_id.as_deref(),
        revenue_account_id.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_business_summary(state: State<'_, AppState>) -> Result<BusinessSummary, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_business_summary().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_property_benchmarks(state: State<'_, AppState>) -> Result<Vec<PropertyMarketBenchmark>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_benchmarks().map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_property_benchmarks(state: State<'_, AppState>) -> Result<Vec<PropertyMarketBenchmark>, String> {
    require_unlocked(&state)?;
    // v2.5.5: Run HTTP fetch OUTSIDE state.db.lock() so UI/DB never stalls on network timeout
    let benchmarks = tauri::async_runtime::spawn_blocking(
        mimirwell_core::Database::fetch_live_property_benchmarks_http,
    )
    .await
    .map_err(|e| e.to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.cache_property_benchmarks(&benchmarks).map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_property_value_to_ledger(state: State<'_, AppState>, property_id: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.sync_property_value_to_ledger(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_property_rental_entries(
    state: State<'_, AppState>,
    property_id: Option<String>,
) -> Result<Vec<mimirwell_property::PropertyRentalEntry>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_property_rental_entries(property_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_property_rental_entry(
    state: State<'_, AppState>,
    entry: mimirwell_property::PropertyRentalEntry,
) -> Result<mimirwell_property::PropertyRentalEntry, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.add_property_rental_entry(entry).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_property_rental_entry(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_property_rental_entry(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_schedule_e_report(
    state: State<'_, AppState>,
    year: i32,
) -> Result<mimirwell_property::ScheduleEReport, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_schedule_e_report(year).map_err(|e| e.to_string())
}

// ── v2.5.5 Phase 1 Property Upgrades ───────────────────────────────────────

#[tauri::command]
fn update_property_maintenance(
    state: State<'_, AppState>,
    log: PropertyMaintenanceLog,
) -> Result<PropertyMaintenanceLog, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_property_maintenance(log).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_property_rental_entry(
    state: State<'_, AppState>,
    entry: mimirwell_property::PropertyRentalEntry,
) -> Result<mimirwell_property::PropertyRentalEntry, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_property_rental_entry(entry).map_err(|e| e.to_string())
}

#[tauri::command]
fn post_property_maintenance_to_ledger(
    state: State<'_, AppState>,
    maintenance_id: String,
    funding_account_id: String,
    category_account_id: Option<String>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.post_property_maintenance_to_ledger(
        &maintenance_id,
        &funding_account_id,
        category_account_id.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn post_property_rental_to_ledger(
    state: State<'_, AppState>,
    entry_id: String,
    bank_account_id: String,
    category_account_id: Option<String>,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.post_property_rental_to_ledger(
        &entry_id,
        &bank_account_id,
        category_account_id.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_unified_schedule_e_report(
    state: State<'_, AppState>,
    year: i32,
) -> Result<mimirwell_property::ScheduleEReport, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_unified_schedule_e_report(year).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_schedule_e_csv(state: State<'_, AppState>, year: i32) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.export_schedule_e_csv(year).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_property_ltv_pmi_status(
    state: State<'_, AppState>,
    property_id: String,
) -> Result<mimirwell_property::PropertyLtvPmiStatus, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_property_ltv_pmi_status(&property_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn render_biz_invoice_html(
    state: State<'_, AppState>,
    invoice_id: String,
    issuer_name: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.render_biz_invoice_html(&invoice_id, &issuer_name).map_err(|e| e.to_string())
}

#[tauri::command]
fn render_biz_quote_html(
    state: State<'_, AppState>,
    quote_id: String,
    issuer_name: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.render_biz_quote_html(&quote_id, &issuer_name).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_biz_recurring_invoices(state: State<'_, AppState>) -> Result<Vec<RecurringInvoice>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_biz_recurring_invoices().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_biz_recurring_invoice(
    state: State<'_, AppState>,
    rec: RecurringInvoice,
) -> Result<RecurringInvoice, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_biz_recurring_invoice(rec).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_biz_recurring_invoice(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_biz_recurring_invoice(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_due_biz_recurring_invoices(
    state: State<'_, AppState>,
    as_of_date: Option<String>,
) -> Result<Vec<Invoice>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.run_due_biz_recurring_invoices(as_of_date.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_business_pnl_report(
    state: State<'_, AppState>,
    year: i32,
) -> Result<BusinessPnlReport, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_business_pnl_report(year).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_biz_invoice_payments(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<Vec<mimirwell_business::InvoicePayment>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_biz_invoice_payments(&invoice_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_biz_invoice_payment(
    state: State<'_, AppState>,
    payment_id: String,
) -> Result<Invoice, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_biz_invoice_payment(&payment_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_biz_ar_aging(
    state: State<'_, AppState>,
    as_of_date: Option<String>,
) -> Result<mimirwell_business::ArAgingReport, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_biz_ar_aging(as_of_date.as_deref()).map_err(|e| e.to_string())
}

fn escape_html_tax(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn build_tax_prep_packet_html(db: &mimirwell_core::db::Database, year: i32) -> Result<String, String> {
    let tax = db.get_annual_tax_summary(year).map_err(|e| e.to_string())?;
    let tlh = find_tlh_candidates(db).unwrap_or_default();
    let pnl = db.get_business_pnl_report(year).map_err(|e| e.to_string())?;
    let sched_e = db.get_schedule_e_report(year).map_err(|e| e.to_string())?;
    let limits = mimirwell_planner::get_irs_limits(year as u32);

    let mut tlh_rows = String::new();
    for c in &tlh {
        tlh_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td class='num'>${}</td><td>{}</td><td>{}</td></tr>",
            escape_html_tax(&c.ticker),
            escape_html_tax(&c.account_name),
            c.unrealized_loss,
            escape_html_tax(&c.wash_sale_reason),
            escape_html_tax(&c.replacement_etfs.join(", ")),
        ));
    }
    if tlh_rows.is_empty() {
        tlh_rows.push_str("<tr><td colspan='5'>No open taxable loss-harvesting candidates.</td></tr>");
    }

    let mut sched_c_rows = String::new();
    for line in &pnl.expense_lines {
        sched_c_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td class='num'>${}</td></tr>",
            escape_html_tax(&line.category),
            escape_html_tax(&line.schedule_c_line),
            line.amount,
        ));
    }
    if sched_c_rows.is_empty() {
        sched_c_rows.push_str("<tr><td colspan='3'>No business-tagged expenses recorded.</td></tr>");
    }

    let mut sched_e_rows = String::new();
    for p in &sched_e.properties {
        let lines_str = p
            .lines
            .iter()
            .map(|l| format!("{}: ${}", escape_html_tax(&l.line), l.amount))
            .collect::<Vec<_>>()
            .join(" · ");
        sched_e_rows.push_str(&format!(
            "<tr><td>{}</td><td class='num'>${}</td><td class='num'>${}</td><td class='num'>${}</td><td>{}</td></tr>",
            escape_html_tax(&p.property_name),
            p.total_rents,
            p.total_expenses,
            p.net_rental_income,
            if lines_str.is_empty() { "—".to_string() } else { lines_str },
        ));
    }
    if sched_e_rows.is_empty() {
        sched_e_rows.push_str("<tr><td colspan='5'>No Schedule E rental entries recorded.</td></tr>");
    }

    Ok(format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8" />
<title>MimirWell Tax Prep Packet — {year}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; color: #0f172a; margin: 28px; line-height: 1.45; }}
  h1 {{ margin: 0 0 4px 0; font-size: 22px; }}
  h2 {{ margin: 20px 0 8px 0; font-size: 16px; border-bottom: 1px solid #cbd5e1; padding-bottom: 4px; }}
  .meta {{ color: #475569; font-size: 12px; margin-bottom: 16px; }}
  .grid {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin-bottom: 12px; }}
  .kpi {{ border: 1px solid #cbd5e1; border-radius: 6px; padding: 10px; background: #f8fafc; }}
  .kpi .lbl {{ font-size: 11px; color: #475569; text-transform: uppercase; }}
  .kpi .val {{ font-size: 16px; font-weight: 700; margin-top: 2px; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 12.5px; margin-top: 6px; }}
  th, td {{ border-bottom: 1px solid #e2e8f0; padding: 6px 8px; text-align: left; }}
  th {{ background: #f1f5f9; font-weight: 600; }}
  .num {{ text-align: right; font-variant-numeric: tabular-nums; }}
  @media print {{ body {{ margin: 12mm; }} }}
</style>
</head>
<body>
  <h1>MimirWell Unified Tax Prep Packet ({year})</h1>
  <div class="meta">Generated {now} · Local-First CPA &amp; Year-End Tax Summary (Not formal tax advice)</div>

  <h2>1. Capital Gains, Dividends &amp; Form 8949 Summary</h2>
  <div class="grid">
    <div class="kpi"><div class="lbl">Short-Term Realized</div><div class="val">${st}</div></div>
    <div class="kpi"><div class="lbl">Long-Term Realized</div><div class="val">${lt}</div></div>
    <div class="kpi"><div class="lbl">Net Taxable Gain/Loss</div><div class="val">${net_cg}</div></div>
    <div class="kpi"><div class="lbl">Loss Carryforward</div><div class="val">${cf}</div></div>
    <div class="kpi"><div class="lbl">Ordinary Offset (Max $3k)</div><div class="val">${ord_off}</div></div>
    <div class="kpi"><div class="lbl">Dividends</div><div class="val">${div}</div></div>
    <div class="kpi"><div class="lbl">Interest</div><div class="val">${int_inc}</div></div>
    <div class="kpi"><div class="lbl">Est. NIIT (3.8%)</div><div class="val">${niit}</div></div>
  </div>

  <h2>2. Tax-Loss Harvesting Candidates (Open Taxable Lots)</h2>
  <table>
    <thead><tr><th>Ticker</th><th>Account</th><th class="num">Unrealized Loss</th><th>Wash-Sale Status</th><th>Suggested Replacements</th></tr></thead>
    <tbody>{tlh_rows}</tbody>
  </table>

  <h2>3. Business P&amp;L &amp; IRS Schedule C ({year})</h2>
  <div class="grid">
    <div class="kpi"><div class="lbl">Invoiced Revenue</div><div class="val">${biz_inv}</div></div>
    <div class="kpi"><div class="lbl">Collected Cash</div><div class="val">${biz_col}</div></div>
    <div class="kpi"><div class="lbl">Total Expenses</div><div class="val">${biz_exp}</div></div>
    <div class="kpi"><div class="lbl">Net Business Profit</div><div class="val">${biz_net}</div></div>
  </div>
  <table>
    <thead><tr><th>Category</th><th>Schedule C Line</th><th class="num">Amount</th></tr></thead>
    <tbody>{sched_c_rows}</tbody>
  </table>

  <h2>4. Rental Properties &amp; IRS Schedule E ({year})</h2>
  <div class="grid">
    <div class="kpi"><div class="lbl">Total Rents Received</div><div class="val">${se_rents}</div></div>
    <div class="kpi"><div class="lbl">Total Rental Expenses</div><div class="val">${se_exp}</div></div>
    <div class="kpi"><div class="lbl">Net Rental Income</div><div class="val">${se_net}</div></div>
    <div class="kpi"><div class="lbl">Properties</div><div class="val">{se_cnt}</div></div>
  </div>
  <table>
    <thead><tr><th>Property</th><th class="num">Rents</th><th class="num">Expenses</th><th class="num">Net</th><th>Schedule E Breakdown</th></tr></thead>
    <tbody>{sched_e_rows}</tbody>
  </table>

  <h2>5. IRS Retirement Contribution Limits ({lim_yr})</h2>
  <div class="grid">
    <div class="kpi"><div class="lbl">401(k) / 403(b)</div><div class="val">${k401} (+${k401_c} catch-up)</div></div>
    <div class="kpi"><div class="lbl">IRA / Roth IRA</div><div class="val">${ira} (+${ira_c} catch-up)</div></div>
    <div class="kpi"><div class="lbl">HSA (Self / Family)</div><div class="val">${hsa_s} / ${hsa_f}</div></div>
    <div class="kpi"><div class="lbl">401(k) Super Catch-Up (60-63)</div><div class="val">${super_c}</div></div>
  </div>
</body>
</html>"#,
        year = year,
        now = chrono::Utc::now().format("%Y-%m-%d %H:%M UTC"),
        st = tax.short_term_realized_gain,
        lt = tax.long_term_realized_gain,
        net_cg = tax.net_taxable_gain_loss,
        cf = tax.next_year_loss_carryforward,
        ord_off = tax.ordinary_income_offset,
        div = tax.dividend_income,
        int_inc = tax.interest_income,
        niit = tax.niit_38_est,
        tlh_rows = tlh_rows,
        biz_inv = pnl.invoiced_revenue,
        biz_col = pnl.collected_revenue,
        biz_exp = pnl.total_expenses,
        biz_net = pnl.net_profit,
        sched_c_rows = sched_c_rows,
        se_rents = sched_e.total_rents,
        se_exp = sched_e.total_expenses,
        se_net = sched_e.net_rental_income,
        se_cnt = sched_e.properties.len(),
        sched_e_rows = sched_e_rows,
        lim_yr = limits.tax_year,
        k401 = limits.k401_base as i64,
        k401_c = limits.k401_catchup_50 as i64,
        ira = limits.ira_base as i64,
        ira_c = limits.ira_catchup_50 as i64,
        hsa_s = limits.hsa_self as i64,
        hsa_f = limits.hsa_family as i64,
        super_c = limits.k401_catchup_60_63 as i64,
    ))
}

#[tauri::command]
fn get_tax_prep_packet_html(state: State<'_, AppState>, year: i32) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    build_tax_prep_packet_html(&db, year)
}

#[tauri::command]
fn export_tax_prep_packet_html(
    state: State<'_, AppState>,
    year: i32,
    path: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let html = build_tax_prep_packet_html(&db, year)?;
    std::fs::write(&path, html).map_err(|e| e.to_string())?;
    Ok(format!("Exported {year} Tax Prep Packet to {path}"))
}

#[tauri::command]
async fn push_sync_snapshot(
    state: State<'_, AppState>,
    sync_dir: String,
    passphrase: String,
    device_name: String,
) -> Result<mimirwell_core::SyncSnapshotManifest, String> {
    require_unlocked(&state)?;
    let db_arc = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let db = db_arc.lock().map_err(|e| e.to_string())?;
        db.push_sync_snapshot(std::path::Path::new(sync_dir.trim()), &passphrase, &device_name)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn inspect_sync_snapshot(
    state: State<'_, AppState>,
    sync_dir: String,
) -> Result<Option<mimirwell_core::SyncSnapshotManifest>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.inspect_sync_snapshot(std::path::Path::new(sync_dir.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn pull_sync_snapshot(
    state: State<'_, AppState>,
    sync_dir: String,
    passphrase: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db_arc = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut db = db_arc.lock().map_err(|e| e.to_string())?;
        db.pull_sync_snapshot(std::path::Path::new(sync_dir.trim()), &passphrase)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn export_mobile_companion_html(
    state: State<'_, AppState>,
    path: String,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.export_mobile_companion_html(std::path::Path::new(path.trim()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_social_security(
    input: mimirwell_planner::SocialSecurityInput,
) -> mimirwell_planner::SocialSecurityAnalysis {
    mimirwell_planner::analyze_social_security(&input)
}

#[tauri::command]
fn analyze_education_529(
    input: mimirwell_planner::Education529Input,
) -> mimirwell_planner::Education529Result {
    mimirwell_planner::analyze_education_529(&input)
}

#[tauri::command]
fn model_inherited_ira_10yr(
    input: mimirwell_planner::InheritedIraInput,
) -> mimirwell_planner::InheritedIraComparison {
    mimirwell_planner::model_inherited_ira_10yr(&input)
}

#[tauri::command]
fn get_portfolio_risk_analysis(
    state: State<'_, AppState>,
) -> Result<mimirwell_market::PortfolioRiskAnalysis, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_market::compute_portfolio_risk_analysis(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_beneficiary_designations(
    state: State<'_, AppState>,
) -> Result<Vec<mimirwell_core::BeneficiaryDesignation>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_beneficiary_designations().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_beneficiary_designation(
    state: State<'_, AppState>,
    account_id: String,
    primary_beneficiary: String,
    primary_pct: f64,
    contingent_beneficiary: String,
    contingent_pct: f64,
    per_stirpes: bool,
    notes: String,
) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_beneficiary_designation(
        &account_id,
        &primary_beneficiary,
        primary_pct,
        &contingent_beneficiary,
        contingent_pct,
        per_stirpes,
        &notes,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_paycheck_allocations(
    state: State<'_, AppState>,
) -> Result<Vec<mimirwell_core::PaycheckAllocationRule>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_paycheck_allocations().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_paycheck_allocation(
    state: State<'_, AppState>,
    rule: mimirwell_core::PaycheckAllocationRule,
) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_paycheck_allocation(&rule).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_paycheck_allocation(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_paycheck_allocation(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_paycheck_allocation(
    state: State<'_, AppState>,
    gross_paycheck: String,
    description: Option<String>,
) -> Result<mimirwell_core::PaycheckAllocationResult, String> {
    require_unlocked(&state)?;
    let amt = Decimal::from_str(gross_paycheck.trim()).map_err(|_| "Invalid paycheck amount".to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.run_paycheck_allocation(amt, description.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_ledger_audit_log(
    state: State<'_, AppState>,
    search: Option<String>,
    action_filter: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<mimirwell_core::LedgerAuditEntry>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_ledger_audit_log(search.as_deref(), action_filter.as_deref(), limit.unwrap_or(150))
        .map_err(|e| e.to_string())
}

// ── v2.0.0: Equity Compensation, HSA Vault, Charitable/DAF/QCD, FI Tracker, Card ROI & Sweeps ──

#[tauri::command]
fn list_equity_grants(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::EquityGrant>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_equity_grants().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_equity_grant(state: State<'_, AppState>, grant: mimirwell_core::models::EquityGrant) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_equity_grant(&grant).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_equity_grant(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_equity_grant(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_equity_comp(
    state: State<'_, AppState>,
    filing_status: String,
) -> Result<mimirwell_planner::EquityCompAnalysis, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let grants = db.list_equity_grants().map_err(|e| e.to_string())?;
    let baseline = db.get_fi_live_baseline().map_err(|e| e.to_string())?;
    let inputs: Vec<mimirwell_planner::EquityGrantPlanInput> = grants
        .into_iter()
        .map(|g| mimirwell_planner::EquityGrantPlanInput {
            company: g.company,
            ticker: g.ticker,
            grant_type: g.grant_type,
            total_shares: g.total_shares.to_string().parse().unwrap_or(0.0),
            vested_shares: g.vested_shares.to_string().parse().unwrap_or(0.0),
            strike_price: g.strike_price.to_string().parse().unwrap_or(0.0),
            current_fmv: g.current_fmv.to_string().parse().unwrap_or(0.0),
            vest_cadence_months: g.vest_cadence_months,
            next_vest_date: g.next_vest_date,
            shares_per_vest: g.shares_per_vest.to_string().parse().unwrap_or(0.0),
            supplemental_withholding_pct: g.supplemental_withholding_pct,
            marginal_tax_pct: g.marginal_tax_pct,
        })
        .collect();
    let nw: f64 = baseline.liquid_investable_net_worth.to_string().parse().unwrap_or(0.0);
    Ok(mimirwell_planner::analyze_equity_comp(&inputs, nw, &filing_status))
}

#[tauri::command]
fn list_hsa_receipts(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::HsaReceipt>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_hsa_receipts().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_hsa_receipt(state: State<'_, AppState>, receipt: mimirwell_core::models::HsaReceipt) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_hsa_receipt(&receipt).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_hsa_receipt(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_hsa_receipt(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn project_hsa_vault(input: mimirwell_planner::HsaVaultInput) -> Result<mimirwell_planner::HsaVaultProjection, String> {
    Ok(mimirwell_planner::project_hsa_vault(&input))
}

#[tauri::command]
fn list_charitable_gifts(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::CharitableGift>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_charitable_gifts().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_charitable_gift(state: State<'_, AppState>, gift: mimirwell_core::models::CharitableGift) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_charitable_gift(&gift).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_charitable_gift(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_charitable_gift(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_charitable_plan(input: mimirwell_planner::CharitablePlanInput) -> Result<mimirwell_planner::CharitablePlanResult, String> {
    Ok(mimirwell_planner::analyze_charitable_plan(&input))
}

#[tauri::command]
fn get_fi_live_baseline(state: State<'_, AppState>) -> Result<mimirwell_core::models::FiLiveBaseline, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_fi_live_baseline().map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_fi_tracker(input: mimirwell_planner::FiTrackerInput) -> Result<mimirwell_planner::FiTrackerResult, String> {
    Ok(mimirwell_planner::analyze_fi_tracker(&input))
}

#[tauri::command]
fn simulate_wealth_flight(input: mimirwell_planner::FlightSimInput) -> Result<mimirwell_planner::FlightSimResult, String> {
    Ok(mimirwell_planner::simulate_wealth_flight(&input))
}

#[tauri::command]
fn get_portfolio_xray(state: State<'_, AppState>) -> Result<mimirwell_market::PortfolioXRayResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_market::compute_portfolio_xray_from_db(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_cashflow_radar(state: State<'_, AppState>) -> Result<mimirwell_core::CashFlowRadarResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::compute_cashflow_radar(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_tax_alpha(input: mimirwell_planner::TaxAlphaInput) -> Result<mimirwell_planner::TaxAlphaResult, String> {
    Ok(mimirwell_planner::analyze_tax_alpha(&input))
}

#[tauri::command]
fn get_net_worth_waterfall(state: State<'_, AppState>) -> Result<mimirwell_core::NetWorthWaterfallResult, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    mimirwell_core::compute_net_worth_waterfall(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_credit_card_profiles(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::CreditCardProfile>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_credit_card_profiles().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_credit_card_profile(state: State<'_, AppState>, profile: mimirwell_core::models::CreditCardProfile) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_credit_card_profile(&profile).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_credit_card_profile(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_credit_card_profile(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn evaluate_credit_card_roi(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::CreditCardRoiItem>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.evaluate_credit_card_roi().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_sweep_rules(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::SweepRule>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_sweep_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_sweep_rule(state: State<'_, AppState>, rule: mimirwell_core::models::SweepRule) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.upsert_sweep_rule(&rule).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_sweep_rule(state: State<'_, AppState>, id: String) -> Result<(), String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_sweep_rule(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn evaluate_sweep_rules(state: State<'_, AppState>) -> Result<Vec<mimirwell_core::models::SweepRuleEvaluation>, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.evaluate_sweep_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn execute_sweep_rule(state: State<'_, AppState>, rule_id: String) -> Result<String, String> {
    require_unlocked(&state)?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.execute_sweep_rule(&rule_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_estimated_tax_cmd(input: mimirwell_planner::EstimatedTaxInput) -> mimirwell_planner::EstimatedTaxResult {
    mimirwell_planner::analyze_estimated_tax(&input)
}

#[tauri::command]
fn analyze_magi_cliffs_cmd(input: mimirwell_planner::MagiCliffInput) -> mimirwell_planner::MagiCliffResult {
    mimirwell_planner::analyze_magi_cliffs(&input)
}

#[tauri::command]
fn optimize_asset_location_cmd(holdings: Vec<mimirwell_market::AssetLocationHolding>) -> mimirwell_market::AssetLocationResult {
    mimirwell_market::optimize_asset_location(&holdings)
}

#[tauri::command]
fn audit_tax_return_vs_ledger_cmd(input: mimirwell_planner::TaxReturnAuditInput) -> mimirwell_planner::TaxReturnAuditResult {
    mimirwell_planner::audit_tax_return_vs_ledger(&input)
}

#[tauri::command]
fn analyze_alternative_assets_cmd(items: Vec<mimirwell_market::AlternativeAssetInput>) -> mimirwell_market::AlternativesSummary {
    mimirwell_market::analyze_alternative_assets(&items)
}

#[tauri::command]
fn analyze_options_wheel_and_yoc_cmd(
    trades: Vec<mimirwell_market::OptionWheelTrade>,
    dividends: Vec<mimirwell_market::DividendYocHolding>,
) -> mimirwell_market::OptionsWheelAndYocResult {
    mimirwell_market::analyze_options_wheel_and_yoc(&trades, &dividends)
}

#[tauri::command]
fn summarize_reimbursements_cmd(items: Vec<mimirwell_core::ReimbursableExpense>) -> mimirwell_core::ReimbursementSummary {
    mimirwell_core::summarize_reimbursements(&items)
}

#[tauri::command]
fn compute_zero_based_envelopes_cmd(
    monthly_income: f64,
    items: Vec<mimirwell_core::EnvelopeInput>,
) -> mimirwell_core::ZeroBasedBudgetResult {
    mimirwell_core::compute_zero_based_envelopes(monthly_income, &items)
}

#[tauri::command]
fn analyze_real_estate_pro_forma_cmd(input: mimirwell_property::RealEstateProFormaInput) -> mimirwell_property::RealEstateProFormaResult {
    mimirwell_property::analyze_real_estate_pro_forma(&input)
}

#[tauri::command]
fn analyze_solo_business_bridge_cmd(input: mimirwell_business::SoloBusinessInput) -> mimirwell_business::SoloBusinessResult {
    mimirwell_business::analyze_solo_business_bridge(&input)
}

#[tauri::command]
fn generate_executive_wealth_memo_cmd(input: mimirwell_ai::WealthMemoInput) -> mimirwell_ai::WealthMemoResult {
    mimirwell_ai::generate_executive_wealth_memo(&input)
}

#[tauri::command]
fn build_cpa_closing_binder_cmd(input: mimirwell_core::ClosingBinderInput) -> mimirwell_core::ClosingBinderResult {
    mimirwell_core::build_cpa_closing_binder(&input)
}

pub fn run() {
    let db = Database::open(default_db_path()).expect("Failed to open MimirWell SQLite database");
    let _ = db.process_due_recurring_bills();
    let _ = db.record_daily_net_worth_snapshot();
    // Demo seeding is strictly opt-in via Vault -> Load Demo Book.
    let _ = run_quantitative_screener(&db, ScreenerWeights::default());
    let unlocked_on_start = !db.is_vault_locked();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            db: Arc::new(Mutex::new(db)),
            vault_unlocked: AtomicBool::new(unlocked_on_start),
        })
        .invoke_handler(tauri::generate_handler![
            get_ai_config, save_ai_config, test_ai_connection, list_ai_models, list_standard_categories,
            list_dashboards, upsert_dashboard, delete_dashboard, upsert_dashboard_widget, delete_dashboard_widget, reset_dashboard_widgets, suggest_ai_categories, apply_ai_categories,
            get_command_center, get_account_tree, delete_account, list_transactions, get_account_register, create_transaction, update_transaction, delete_transaction, upsert_account, reparent_accounts, reconcile_splits, unreconcile_splits, unreconcile_transaction, list_reconciliation_sessions, list_smart_rules, upsert_smart_rule, delete_smart_rule, preview_smart_rule, apply_smart_rules, propose_smart_rules, bulk_set_needs_review, bulk_recategorize_transactions, bulk_normalize_payees, preview_csv, import_csv_mapped,
            list_budgets, upsert_budget, delete_budget,
            list_recurring_bills, upsert_recurring_bill, upsert_recurring_bill_full, process_due_recurring_bills, delete_recurring_bill, detect_subscriptions,
            set_transaction_tags, bulk_add_tag, list_tags,
            list_spending_watchlists, upsert_spending_watchlist, delete_spending_watchlist,
            upsert_goal, delete_goal, list_debt_items, upsert_debt_item, delete_debt_item,
            forecast_cashflow,
            list_holdings, sync_subaccount_tax_buckets, optimize_tax_lots_spec_id, generate_rebalance_basket, import_brokerage_1099b_lots_csv, optimize_multi_year_roth_ladder, compare_debt_vs_invest, detect_subscription_price_hikes, get_ledger_imbalance_count,
            list_entities, upsert_entity, delete_entity, assign_account_entity,
            list_trust_models, upsert_trust_model, delete_trust_model,
            list_qsbs_lots, upsert_qsbs_lot, delete_qsbs_lot,
            list_biz_vendors, upsert_biz_vendor, delete_biz_vendor,
            list_biz_bills, upsert_biz_bill, delete_biz_bill, record_biz_bill_payment,
            list_biz_projects, upsert_biz_project, delete_biz_project,
            list_biz_time_entries, upsert_biz_time_entry, delete_biz_time_entry,
            list_biz_mileage_logs, upsert_biz_mileage_log, delete_biz_mileage_log,
            list_biz_contacts, upsert_biz_contact, delete_biz_contact,
            list_biz_interactions, upsert_biz_interaction, delete_biz_interaction,
            list_biz_catalog_items, upsert_biz_catalog_item, delete_biz_catalog_item,
            get_biz_operations_summary,
            get_portfolio_benchmark, simulate_lifetime_timeline, analyze_etf_overlap_and_fees, get_tlh_replacement_pairs, evaluate_cash_sweep_rules, get_portfolio_analytics, get_advanced_portfolio_analytics, get_estate_trust_projections, get_entity_pnl_summary, run_monte_carlo_and_what_if, get_qsbs_and_wash_sale_summary, list_watchlist, add_watchlist_item, delete_watchlist_item, detect_anomalies, dismiss_action_alert, clear_dismissed_action_alerts, list_dismissed_action_alerts,
            list_goals, compare_debts, run_screener, list_screener_results,
            generate_ai_thesis, ask_ai, find_tlh_opportunities, upsert_allocation_target, delete_allocation_target, simulate_trade, commit_trade, record_investment_trade, sync_account_ledger_to_holdings, repair_self_canceling_brokerage_splits,
            run_retirement, run_historical_backtest, compare_retirement_scenarios,
            record_daily_net_worth_snapshot, list_tax_lots, add_tax_lot, delete_tax_lot, dispose_tax_lots, list_lot_disposals, get_annual_tax_summary,
            export_financial_report, get_cash_flow_sankey, get_period_comparison, set_budget_mode, get_envelope_budget_summary, claim_simplefin, sync_simplefin_now, import_gnucash, import_statement, preview_statement_import, commit_statement_import, clear_database, load_demo_data, create_starter_accounts,
            list_estate_docs, upsert_estate_doc, delete_estate_doc, export_ice_binder, export_csv, run_backup, restore_backup, export_encrypted_backup, restore_encrypted_backup, update_quotes,
            get_app_version, inspect_statement_metadata, set_account_ending_balance,
            sync_investment_portfolios, upsert_holding, update_holding, delete_holding, upsert_market_snapshot, delete_market_snapshot, sync_screener_from_tickers, scan_account_issues, merge_accounts, get_investment_rollups,
            list_simplefin_mappings, upsert_simplefin_mapping, delete_simplefin_mapping,
            list_custom_categories, upsert_custom_category, delete_custom_category,
            extract_receipt_preview, attach_receipt, list_receipts, delete_receipt,
            list_insurance_policies, upsert_insurance_policy, delete_insurance_policy, check_insurance_coverage_gaps,
            list_alert_rules, upsert_alert_rule, delete_alert_rule, export_bills_ics,
            list_fx_rates, upsert_fx_rate, refresh_fx_rates,
            is_vault_locked, set_vault_passphrase, verify_vault_passphrase, lock_vault, clear_vault_passphrase,
            export_advisor_html_snapshot, calculate_mortgage_refi, calculate_rent_vs_buy,
            list_tickers, upsert_ticker, set_ticker_manual_price, delete_ticker, list_ticker_price_history,
            get_quote_settings, save_quote_settings, test_single_quote, refresh_quotes_report,
            upsert_budget_with_period, list_subscription_trackers, upsert_subscription_tracker, delete_subscription_tracker,
            list_sinking_funds, upsert_sinking_fund, delete_sinking_fund,
            get_safe_to_spend, get_cash_flow_calendar, get_merchant_analytics, get_household_summary,
            list_account_match_candidates, import_receipt_to_ledger, run_budget_health_audit,
            get_monthly_cashflow_bars, get_net_worth_attribution, project_dividends, list_fx_rate_history, export_form_8949, refresh_screener_technicals, get_budget_mode,
            list_property_assets, upsert_property_asset, delete_property_asset, list_property_valuations, record_property_valuation, list_property_maintenance, add_property_maintenance, delete_property_maintenance, run_dynamic_property_pricing, get_property_summary, sync_properties_from_ledger_accounts,
            list_biz_customers, upsert_biz_customer, delete_biz_customer, list_biz_leads, upsert_biz_lead, delete_biz_lead, convert_biz_lead_to_customer, list_biz_quotes, upsert_biz_quote, delete_biz_quote, convert_biz_quote_to_invoice, list_biz_invoices, upsert_biz_invoice, delete_biz_invoice, record_biz_invoice_payment, get_business_summary,
            import_positions_csv, preview_positions_reconcile, apply_positions_reconcile, reconcile_transactions_for_account, install_predefined_firm_rules, generate_ai_rules_from_csv,
            upsert_smart_rule_full,
            list_property_benchmarks, fetch_property_benchmarks, sync_property_value_to_ledger,
            list_property_rental_entries, add_property_rental_entry, update_property_rental_entry, delete_property_rental_entry, get_schedule_e_report,
            update_property_maintenance, post_property_maintenance_to_ledger, post_property_rental_to_ledger, get_unified_schedule_e_report, export_schedule_e_csv, get_property_ltv_pmi_status,
            property_phase2_commands::list_property_maint_tasks, property_phase2_commands::upsert_property_maint_task, property_phase2_commands::delete_property_maint_task, property_phase2_commands::complete_maint_task_and_log, property_phase2_commands::get_maint_task_alerts,
            property_phase2_commands::list_property_systems, property_phase2_commands::upsert_property_system, property_phase2_commands::delete_property_system, property_phase2_commands::get_property_capex_reserve,
            property_phase2_commands::list_property_units, property_phase2_commands::upsert_property_unit, property_phase2_commands::list_property_leases, property_phase2_commands::upsert_property_lease, property_phase2_commands::post_security_deposit_to_ledger, property_phase2_commands::get_rent_roll_summary,
            property_phase2_commands::list_property_loans, property_phase2_commands::upsert_property_loan, property_phase2_commands::get_property_combined_liens,
            property_phase2_commands::list_vehicle_fuel_logs, property_phase2_commands::add_vehicle_fuel_log, property_phase2_commands::get_vehicle_efficiency_stats,
            property_phase2_commands::list_home_inventory_items, property_phase2_commands::upsert_home_inventory_item, property_phase2_commands::delete_home_inventory_item, property_phase2_commands::get_home_inventory_coverage_gap,
            property_phase3_commands::list_depreciation_schedules, property_phase3_commands::upsert_depreciation_schedule, property_phase3_commands::get_property_macrs_for_year, property_phase3_commands::analyze_property_form_4797,
            property_phase3_commands::list_property_tax_assessments, property_phase3_commands::upsert_property_tax_assessment, property_phase3_commands::get_property_tax_appeal_analysis,
            property_phase3_commands::list_collectible_items, property_phase3_commands::upsert_collectible_item, property_phase3_commands::get_collectibles_tax_summary,
            property_phase3_commands::list_equipment_usage_logs, property_phase3_commands::add_equipment_usage_log, property_phase3_commands::get_equipment_sec179_summary,
            property_phase3_commands::export_insurance_claim_binder_html, property_phase3_commands::export_vehicle_provenance_html, property_phase3_commands::generate_property_action_alerts,
            render_biz_invoice_html, render_biz_quote_html, list_biz_recurring_invoices, upsert_biz_recurring_invoice, delete_biz_recurring_invoice, run_due_biz_recurring_invoices, get_business_pnl_report,
            list_biz_invoice_payments, delete_biz_invoice_payment, get_biz_ar_aging,
            get_tax_prep_packet_html, export_tax_prep_packet_html,
            push_sync_snapshot, inspect_sync_snapshot, pull_sync_snapshot, export_mobile_companion_html,
            analyze_social_security, analyze_education_529, model_inherited_ira_10yr, get_portfolio_risk_analysis,
            list_beneficiary_designations, upsert_beneficiary_designation,
            analyze_estimated_tax_cmd, analyze_magi_cliffs_cmd, optimize_asset_location_cmd, audit_tax_return_vs_ledger_cmd,
            analyze_alternative_assets_cmd, analyze_options_wheel_and_yoc_cmd, summarize_reimbursements_cmd, compute_zero_based_envelopes_cmd,
            analyze_real_estate_pro_forma_cmd, analyze_solo_business_bridge_cmd, generate_executive_wealth_memo_cmd, build_cpa_closing_binder_cmd,
            list_paycheck_allocations, upsert_paycheck_allocation, delete_paycheck_allocation, run_paycheck_allocation,
            list_ledger_audit_log, export_beancount, export_ledger_audit_csv, get_spend_explorer_summary, compute_household_settlement,
            list_equity_grants, upsert_equity_grant, delete_equity_grant, analyze_equity_comp,
            list_hsa_receipts, upsert_hsa_receipt, delete_hsa_receipt, project_hsa_vault,
            list_charitable_gifts, upsert_charitable_gift, delete_charitable_gift, analyze_charitable_plan,
            get_fi_live_baseline, analyze_fi_tracker,
            list_credit_card_profiles, upsert_credit_card_profile, delete_credit_card_profile, evaluate_credit_card_roi,
            list_sweep_rules, upsert_sweep_rule, delete_sweep_rule, evaluate_sweep_rules, execute_sweep_rule,
            simulate_wealth_flight, get_portfolio_xray, get_cashflow_radar, analyze_tax_alpha, get_net_worth_waterfall,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MimirWell Tauri application");
}
