use mimirwell_ai::{ask_wealth_assistant, generate_stock_thesis, AiThesisCard};
use mimirwell_core::{
    gnucash_import, io_ofx_csv, simplefin, AccountTreeNode, BudgetStatus, CashflowForecastPoint,
    CommandCenterSummary, Database, EstateDocument, GnuCashImportOptions, Holding, ImportSummary,
    RecurringBill, SavingsGoal, ScreenerResult, WatchlistItem,
};
use mimirwell_market::{
    compute_portfolio_analytics, refresh_portfolio_quotes, run_quantitative_screener,
    simulate_pre_trade, PortfolioAnalytics, PreTradeRequest, PreTradeSimulation, QuoteProvider,
    ScreenerWeights,
};
use mimirwell_planner::{
    compare_debt_payoff, run_retirement_simulation, DebtAccountInput, DebtPayoffComparison,
    RetirementInput, RetirementResult,
};
use rust_decimal::Decimal;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Mutex;
use tauri::State;

struct AppState {
    db: Mutex<Database>,
}

fn default_db_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/mimirwell/mimirwell.db")
}

#[tauri::command]
fn get_command_center(state: State<AppState>, owner_filter: Option<String>) -> Result<CommandCenterSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_command_center_summary(owner_filter.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_account_tree(state: State<AppState>, include_hidden: bool, owner_filter: Option<String>) -> Result<Vec<AccountTreeNode>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_account_tree(include_hidden, owner_filter.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_account(state: State<AppState>, account_id: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_account(&account_id).map_err(|e| e.to_string())?;
    Ok("Account deleted cleanly.".into())
}

#[tauri::command]
fn list_transactions(state: State<AppState>, account_id: Option<String>, include_subaccounts: bool, search: Option<String>) -> Result<Vec<mimirwell_core::Transaction>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_transactions(account_id.as_deref(), include_subaccounts, search.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_account_register(
    state: State<AppState>,
    account_id: Option<String>,
    include_subaccounts: bool,
    search: Option<String>,
) -> Result<Vec<mimirwell_core::RegisterRow>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_account_register(account_id.as_deref(), include_subaccounts, search.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn create_transaction(
    state: State<AppState>,
    date: String,
    description: String,
    splits: Vec<mimirwell_core::SplitInput>,
) -> Result<String, String> {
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
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_transaction_from_inputs(&id, &date, &description, fitid, &splits)
        .map_err(|e| e.to_string())?;
    Ok("Transaction updated.".into())
}

#[tauri::command]
fn delete_transaction(state: State<AppState>, transaction_id: String) -> Result<String, String> {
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
fn generate_ai_thesis(state: State<AppState>, ticker: String, ollama_url: String, model: String) -> Result<AiThesisCard, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let list = db.list_screener_results().map_err(|e| e.to_string())?;
    let cand = list.into_iter().find(|c| c.ticker.eq_ignore_ascii_case(&ticker))
        .ok_or_else(|| format!("Ticker {ticker} not found"))?;
    let card = generate_stock_thesis(&cand, &ollama_url, &model);
    let json = serde_json::to_string(&card).map_err(|e| e.to_string())?;
    db.attach_ai_thesis(&cand.ticker, &json).map_err(|e| e.to_string())?;
    Ok(card)
}

#[tauri::command]
fn ask_ai(state: State<AppState>, question: String, ollama_url: String, model: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let s = db.get_command_center_summary(None).map_err(|e| e.to_string())?;
    let p = compute_portfolio_analytics(&db).map_err(|e| e.to_string())?;
    let ctx = format!(
        "Net Worth: ${} (Liquid: ${}, Illiquid: ${}, Debt: ${}). Savings Rate: {:.1}%, Emergency Runway: {:.1} mo. Portfolio: ${} (Est. Div: ${}/yr, Weighted ER: {:.3}%).",
        s.net_worth, s.liquid_net_worth, s.illiquid_net_worth, s.total_liabilities,
        s.savings_rate_pct, s.emergency_runway_months, p.total_market_value, p.est_annual_dividends, p.weighted_expense_ratio_pct
    );
    Ok(ask_wealth_assistant(&question, &ctx, &ollama_url, &model))
}

#[tauri::command]
fn simulate_trade(state: State<AppState>, req: PreTradeRequest) -> Result<PreTradeSimulation, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    simulate_pre_trade(&db, &req).map_err(|e| e.to_string())
}

#[tauri::command]
fn commit_trade(state: State<AppState>, account_id: String, ticker: String, asset_class: String, action: String, shares: String, price: String) -> Result<String, String> {
    let sh = Decimal::from_str(shares.trim()).map_err(|_| "Invalid share count".to_string())?;
    let px = Decimal::from_str(price.trim()).map_err(|_| "Invalid share price".to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let holdings = db.list_holdings().map_err(|e| e.to_string())?;
    let existing = holdings.iter().find(|h| h.account_id == account_id && h.ticker.eq_ignore_ascii_case(&ticker));
    let is_buy = action.eq_ignore_ascii_case("BUY");
    let (new_shares, new_basis) = match existing {
        Some(h) if is_buy => (h.shares + sh, h.cost_basis + (sh * px)),
        Some(h) => {
            let rem = (h.shares - sh).max(Decimal::ZERO);
            let ratio = if h.shares.is_zero() { Decimal::ZERO } else { rem / h.shares };
            (rem, (h.cost_basis * ratio).round_dp(2))
        }
        None if is_buy => (sh, (sh * px).round_dp(2)),
        None => return Err("Cannot sell a ticker not held in this account.".into()),
    };
    db.upsert_holding(&account_id, &ticker, &asset_class, "Equity", new_shares, new_basis, px, 0.05, 1.50).map_err(|e| e.to_string())?;
    Ok(format!("Committed {} {} shares of {} @ ${}.", action.to_uppercase(), sh, ticker.to_uppercase(), px))
}

#[tauri::command]
fn run_retirement(input: RetirementInput) -> Result<RetirementResult, String> {
    Ok(run_retirement_simulation(&input))
}

#[tauri::command]
fn claim_simplefin(state: State<AppState>, setup_token: String) -> Result<String, String> {
    let access_url = simplefin::claim_setup_token(&setup_token).map_err(|e| e.to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_setting("simplefin_access_url", &access_url).map_err(|e| e.to_string())?;
    Ok("SimpleFIN Bridge linked and stored locally.".into())
}

#[tauri::command]
fn sync_simplefin_now(state: State<AppState>, days_back: i64) -> Result<ImportSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let access_url = db.get_setting("simplefin_access_url").map_err(|e| e.to_string())?
        .ok_or_else(|| "No SimpleFIN Bridge linked yet. Claim a setup token first.".to_string())?;
    simplefin::sync_simplefin(&db, &access_url, days_back).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_gnucash(state: State<AppState>, path: String, skip_hidden: bool, skip_closed: bool) -> Result<ImportSummary, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    gnucash_import::import_gnucash_file(&db, std::path::Path::new(path.trim()), GnuCashImportOptions { skip_hidden, skip_closed }).map_err(|e| e.to_string())
}


#[tauri::command]
fn preview_statement_import(
    state: State<AppState>,
    path: String,
    target_account_id: String,
    csv_mapping: Option<mimirwell_core::CsvColumnMapping>,
) -> Result<mimirwell_core::StatementImportPreview, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::preview_statement_import(
        &db,
        std::path::Path::new(path.trim()),
        target_account_id.trim(),
        csv_mapping.as_ref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn commit_statement_import(
    state: State<AppState>,
    target_account_id: String,
    offset_account_id: String,
    decisions: Vec<mimirwell_core::StatementImportDecision>,
) -> Result<mimirwell_core::StatementImportCommitResult, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::commit_statement_import(
        &db,
        target_account_id.trim(),
        offset_account_id.trim(),
        &decisions,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn import_statement(
    state: State<AppState>,
    path: String,
    target_account_id: String,
    offset_account_id: String,
) -> Result<String, String> {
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
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.seed_demo_data().map_err(|e| e.to_string())?;
    Ok("Loaded generic demo book.".into())
}

#[tauri::command]
fn clear_database(state: State<AppState>) -> Result<String, String> {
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
fn export_ice_binder(state: State<AppState>, path: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    io_ofx_csv::export_ice_binder_markdown(&db, std::path::Path::new(path.trim())).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_csv(state: State<AppState>, path: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let n = io_ofx_csv::export_splits_csv(&db, std::path::Path::new(path.trim())).map_err(|e| e.to_string())?;
    Ok(format!("Exported {n} split rows to {path}"))
}

#[tauri::command]
fn run_backup(state: State<AppState>, dir: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let dest = db.backup_to_directory(dir.trim(), 14).map_err(|e| e.to_string())?;
    Ok(format!("Atomic backup created at {}", dest.display()))
}

#[tauri::command]
fn update_quotes(state: State<AppState>, provider: String) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let prov = if provider.eq_ignore_ascii_case("finnhub") { QuoteProvider::Finnhub } else { QuoteProvider::Yahoo };
    let n = refresh_portfolio_quotes(&db, prov).map_err(|e| e.to_string())?;
    Ok(format!("Updated {n} live quote(s) via {provider}."))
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

pub fn run() {
    let db = Database::open(default_db_path()).expect("Failed to open MimirWell SQLite database");
    let _ = db.record_daily_net_worth_snapshot();
    // Demo seeding is strictly opt-in via Vault -> Load Demo Book.
    let _ = run_quantitative_screener(&db, ScreenerWeights::default());

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState { db: Mutex::new(db) })
        .invoke_handler(tauri::generate_handler![
            get_command_center, get_account_tree, delete_account, list_transactions, get_account_register, create_transaction, update_transaction, delete_transaction, upsert_account, reparent_accounts, reconcile_splits, list_smart_rules, upsert_smart_rule, delete_smart_rule, preview_smart_rule, apply_smart_rules, propose_smart_rules, bulk_set_needs_review, bulk_recategorize_transactions, bulk_normalize_payees, preview_csv, import_csv_mapped,
            list_budgets, upsert_budget, delete_budget,
            list_recurring_bills, upsert_recurring_bill, delete_recurring_bill, detect_subscriptions,
            set_transaction_tags, bulk_add_tag, list_tags,
            list_spending_watchlists, upsert_spending_watchlist, delete_spending_watchlist,
            upsert_goal, delete_goal, list_debt_items, upsert_debt_item, delete_debt_item,
            forecast_cashflow,
            list_holdings, get_portfolio_analytics, list_watchlist, add_watchlist_item,
            list_goals, compare_debts, run_screener, list_screener_results,
            generate_ai_thesis, ask_ai, simulate_trade, commit_trade,
            run_retirement, run_historical_backtest, compare_retirement_scenarios,
            record_daily_net_worth_snapshot, list_tax_lots, add_tax_lot, delete_tax_lot, dispose_tax_lots, list_lot_disposals, get_annual_tax_summary,
            export_financial_report, get_cash_flow_sankey, get_period_comparison, set_budget_mode, get_envelope_budget_summary, claim_simplefin, sync_simplefin_now, import_gnucash, import_statement, preview_statement_import, commit_statement_import, clear_database, load_demo_data, create_starter_accounts,
            list_estate_docs, export_ice_binder, export_csv, run_backup, update_quotes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MimirWell Tauri application");
}
