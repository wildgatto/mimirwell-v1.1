use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountType {
    Asset,
    Liability,
    Income,
    Expense,
    Equity,
}

impl AccountType {
    pub fn as_str(&self) -> &'static str {
        match self {
            AccountType::Asset => "Asset",
            AccountType::Liability => "Liability",
            AccountType::Income => "Income",
            AccountType::Expense => "Expense",
            AccountType::Equity => "Equity",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "ASSET" | "BANK" | "CASH" | "STOCK" | "MUTUAL" | "RECEIVABLE" => AccountType::Asset,
            "LIABILITY" | "CREDIT" | "PAYABLE" => AccountType::Liability,
            "INCOME" => AccountType::Income,
            "EXPENSE" => AccountType::Expense,
            _ => AccountType::Equity,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaxBucket {
    Taxable,
    Traditional,
    Roth,
    Hsa,
    Exempt,
}

impl TaxBucket {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaxBucket::Taxable => "Taxable",
            TaxBucket::Traditional => "Traditional",
            TaxBucket::Roth => "Roth",
            TaxBucket::Hsa => "HSA",
            TaxBucket::Exempt => "Exempt",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "TRADITIONAL" | "401K" | "IRA" => TaxBucket::Traditional,
            "ROTH" => TaxBucket::Roth,
            "HSA" => TaxBucket::Hsa,
            "EXEMPT" => TaxBucket::Exempt,
            _ => TaxBucket::Taxable,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub account_type: AccountType,
    pub tax_bucket: TaxBucket,
    pub currency: String,
    pub owner: String,           // "Primary", "Spouse", "Joint"
    pub is_liquid: bool,         // true for cash/investments, false for real estate/vehicles
    pub asset_category: String,  // "Cash", "Investments", "Real Estate", "Vehicles", "Crypto", "Debt", "Other"
    pub linked_asset_id: Option<String>, // e.g., mortgage linked to Primary Residence
    pub hidden: bool,
    pub closed: bool,
    pub beneficiary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountTreeNode {
    pub account: Account,
    pub full_path: String,
    pub depth: usize,
    pub direct_balance: Decimal,
    pub rolled_up_balance: Decimal,
    pub usd_rolled_up_balance: Decimal,
    pub net_equity: Option<Decimal>,
    pub has_children: bool,
    pub split_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Split {
    pub id: String,
    pub transaction_id: String,
    pub account_id: String,
    pub account_name: String,
    pub amount: Decimal,
    pub memo: String,
    pub reconcile_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub date: String,
    pub description: String,
    pub fitid: Option<String>,
    pub splits: Vec<Split>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitInput {
    pub id: Option<String>,
    pub account_id: String,
    pub amount: String,
    pub memo: String,
    pub reconcile_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRow {
    pub id: String,
    pub date: String,
    pub description: String,
    pub fitid: Option<String>,
    pub splits: Vec<Split>,
    pub account_amount: Decimal,
    pub running_balance: Option<Decimal>,
    pub reconcile_state: String,
    pub transfer_summary: String,
    #[serde(default)]
    pub needs_review: bool,
    #[serde(default)]
    pub tags: Vec<String>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Holding {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub tax_bucket: TaxBucket,
    pub ticker: String,
    pub asset_class: String,
    pub sector: String,
    pub shares: Decimal,
    pub cost_basis: Decimal,
    pub current_price: Decimal,
    pub expense_ratio_pct: f64,
    pub dividend_yield_pct: f64,
    pub market_value: Decimal,
    pub unrealized_gain: Decimal,
    pub est_annual_dividend: Decimal,
    pub est_annual_fee: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSnapshot {
    pub ticker: String,
    pub name: String,
    pub sector: String,
    pub price: Decimal,
    pub pe_ratio: f64,
    pub forward_pe: f64,
    pub fcf_yield_pct: f64,
    pub dividend_yield_pct: f64,
    pub payout_ratio_pct: f64,
    pub rsi_14: f64,
    pub momentum_6m_pct: f64,
    pub sma_200_ratio: f64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenerResult {
    pub id: String,
    pub run_date: String,
    pub ticker: String,
    pub name: String,
    pub sector: String,
    pub price: Decimal,
    pub total_score: f64,
    pub value_score: f64,
    pub quality_score: f64,
    pub momentum_score: f64,
    pub income_score: f64,
    pub signal: String,
    pub rationale: String,
    pub ai_thesis_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistItem {
    pub id: String,
    pub ticker: String,
    pub target_buy_price: Decimal,
    pub notes: String,
    pub current_price: Decimal,
    pub alert_triggered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavingsGoal {
    pub id: String,
    pub name: String,
    pub category: String,
    pub target_amount: Decimal,
    pub current_amount: Decimal,
    pub target_date: String,
    pub priority: i32,
    pub progress_pct: f64,
    pub monthly_needed: Decimal,
    #[serde(default)]
    pub linked_account_id: Option<String>,
    #[serde(default)]
    pub linked_account_name: Option<String>,
}

fn default_budget_period() -> String {
    "Monthly".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetStatus {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub monthly_limit: Decimal,
    pub rollover: bool,
    #[serde(default = "default_budget_period")]
    pub period: String,
    pub actual_spent: Decimal,
    pub remaining: Decimal,
    pub pct_used: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitTemplateLine {
    pub account_id: String,
    #[serde(default)]
    pub account_name: Option<String>,
    #[serde(default)]
    pub percentage: Option<Decimal>,
    #[serde(default)]
    pub fixed_amount: Option<Decimal>,
    #[serde(default)]
    pub memo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartRule {
    pub id: String,
    pub pattern: String,
    #[serde(default)]
    pub normalized_payee: String,
    pub target_account_id: String,
    pub target_account_name: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub is_regex: bool,
    #[serde(default)]
    pub min_amount: Option<String>,
    #[serde(default)]
    pub max_amount: Option<String>,
    #[serde(default)]
    pub split_template: Vec<SplitTemplateLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartRuleMatchPreview {
    pub id: String,
    pub date: String,
    pub description: String,
    pub proposed_payee: String,
    pub target_account_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposedRule {
    pub pattern: String,
    pub normalized_payee: String,
    pub target_account_id: String,
    pub target_account_name: String,
    pub sample_count: usize,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurringBill {
    pub id: String,
    pub description: String,
    pub amount: Decimal,
    pub cadence_days: i32,
    pub next_due_date: String,
    pub category: String,
    pub is_income: bool,
    #[serde(default)]
    pub from_account_id: Option<String>,
    #[serde(default)]
    pub category_account_id: Option<String>,
    #[serde(default)]
    pub auto_post: bool,
    #[serde(default)]
    pub last_posted_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowForecastPoint {
    pub date: String,
    pub projected_balance: Decimal,
    pub delta: Decimal,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthSnapshot {
    pub date: String,
    pub total_assets: Decimal,
    pub total_liabilities: Decimal,
    pub net_worth: Decimal,
    pub liquid_net_worth: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryBreakdown {
    pub category: String,
    pub amount: Decimal,
    pub pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionItem {
    pub severity: String,
    pub category: String,
    pub title: String,
    pub detail: String,
    pub target_hub: String,
    pub target_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstateDocument {
    pub id: String,
    pub title: String,
    pub category: String, // "Will", "Trust", "Insurance", "Beneficiary", "Vault"
    pub location: String,
    pub notes: String,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandCenterSummary {
    pub total_assets: Decimal,
    pub total_liabilities: Decimal,
    pub net_worth: Decimal,
    pub liquid_net_worth: Decimal,
    pub illiquid_net_worth: Decimal,
    pub liquid_cash: Decimal,
    pub invested_assets: Decimal,
    pub savings_rate_pct: f64,
    pub debt_to_asset_pct: f64,
    pub emergency_runway_months: f64,
    pub ytd_realized_st: Decimal,
    pub ytd_realized_lt: Decimal,
    pub balance_sheet_tree: Vec<AccountTreeNode>,
    pub category_breakdown: Vec<CategoryBreakdown>,
    pub net_worth_history: Vec<NetWorthSnapshot>,
    pub action_inbox: Vec<ActionItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GnuCashImportOptions {
    pub skip_hidden: bool,
    pub skip_closed: bool,
}

impl Default for GnuCashImportOptions {
    fn default() -> Self {
        Self {
            skip_hidden: true,
            skip_closed: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSummary {
    pub accounts_imported: usize,
    pub accounts_skipped: usize,
    pub transactions_imported: usize,
    pub message: String,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvPreview {
    pub headers: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    #[serde(default)]
    pub detected_preset: Option<String>,
    #[serde(default = "default_csv_kind")]
    pub csv_kind: String,
    #[serde(default)]
    pub suggested_mapping: Option<CsvColumnMapping>,
}

fn default_csv_kind() -> String {
    "transactions".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvPositionsImportResult {
    pub imported_count: usize,
    pub updated_count: usize,
    pub skipped_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionsReconcileItem {
    pub ticker: String,
    pub description: String,
    pub asset_class: String,
    pub sector: String,
    pub is_money_market: bool,
    /// "new" | "changed" | "matched" | "missing_on_statement"
    pub status: String,
    pub resolved_account_id: Option<String>,
    pub resolved_account_name: String,
    pub needs_new_subaccount: bool,
    pub suggested_subaccount_name: String,
    pub stmt_shares: Decimal,
    pub stmt_price: Decimal,
    pub stmt_value: Decimal,
    pub stmt_cost_basis: Decimal,
    pub cur_holding_id: Option<String>,
    pub cur_shares: Decimal,
    pub cur_price: Decimal,
    pub cur_value: Decimal,
    pub cur_cost_basis: Decimal,
    pub delta_shares: Decimal,
    pub delta_value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionsReconcilePreview {
    pub target_account_id: String,
    pub is_rollup_parent: bool,
    pub detected_account_number: Option<String>,
    pub detected_account_name: Option<String>,
    pub statement_date: String,
    pub statement_total_value: Decimal,
    pub current_total_value: Decimal,
    pub delta_total_value: Decimal,
    pub new_count: usize,
    pub changed_count: usize,
    pub matched_count: usize,
    pub missing_count: usize,
    pub items: Vec<PositionsReconcileItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionsReconcileApplyItem {
    pub ticker: String,
    pub asset_class: String,
    pub sector: String,
    pub is_money_market: bool,
    pub shares: Decimal,
    pub cost_basis: Decimal,
    pub price: Decimal,
    #[serde(default)]
    pub target_subaccount_id: Option<String>,
    #[serde(default)]
    pub create_subaccount_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionsReconcileResult {
    pub upserted_count: usize,
    pub removed_count: usize,
    pub statement_total_value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvColumnMapping {
    pub date_col: usize,
    pub desc_col: usize,
    pub amount_col: Option<usize>,
    pub debit_col: Option<usize>,
    pub credit_col: Option<usize>,
    pub memo_col: Option<usize>,
    pub negate_amount: bool,
    pub has_header: bool,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedSubscription {
    pub description: String,
    pub estimated_amount: Decimal,
    pub cadence_days: i32,
    pub occurrences: usize,
    pub last_date: String,
    pub next_due_date: String,
    pub category: String,
    #[serde(default)]
    pub previous_amount: Option<Decimal>,
    #[serde(default)]
    pub price_change_pct: Option<f64>,
    #[serde(default)]
    pub price_hike_detected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagSummary {
    pub tag: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpendingWatchlistStatus {
    pub id: String,
    pub name: String,
    pub tag_filter: String,
    pub account_id: Option<String>,
    pub account_name: Option<String>,
    pub payee_pattern: String,
    pub monthly_cap: Decimal,
    pub pinned: bool,
    pub spent_this_month: Decimal,
    pub spent_all_time: Decimal,
    pub tx_count: usize,
    pub pct_used: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebtItem {
    pub id: String,
    pub name: String,
    pub balance: Decimal,
    pub apr_pct: f64,
    pub min_payment: Decimal,
    pub linked_account_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatementImportCandidate {
    pub row_index: usize,
    pub date: String,
    pub description: String,
    pub amount: Decimal,
    pub memo: String,
    pub fitid: Option<String>,
    pub match_status: String,
    pub matched_tx_id: Option<String>,
    pub matched_date: Option<String>,
    pub matched_description: Option<String>,
    pub matched_amount: Option<Decimal>,
    pub matched_reconcile_state: Option<String>,
    pub default_action: String,
    #[serde(default)]
    pub suggested_account_id: Option<String>,
    #[serde(default)]
    pub suggested_account_name: Option<String>,
    #[serde(default)]
    pub suggested_payee: Option<String>,
    #[serde(default)]
    pub matched_rule_pattern: Option<String>,
    #[serde(default)]
    pub has_split_template: bool,
    #[serde(default)]
    pub matched_target_account_id: Option<String>,
    #[serde(default)]
    pub matched_target_account_name: Option<String>,
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub shares: Option<Decimal>,
    #[serde(default)]
    pub unit_price: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatementImportPreview {
    pub file_name: String,
    pub format: String,
    pub total_rows: usize,
    #[serde(default)]
    pub filtered_out_count: usize,
    pub new_count: usize,
    pub matched_count: usize,
    pub duplicate_count: usize,
    pub candidates: Vec<StatementImportCandidate>,
    pub detected_account: Option<OfxAccountMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatementImportDecision {
    pub date: String,
    pub description: String,
    pub amount: Decimal,
    pub memo: String,
    pub fitid: Option<String>,
    pub action: String,
    pub matched_tx_id: Option<String>,
    #[serde(default)]
    pub offset_account_id: Option<String>,
    #[serde(default)]
    pub create_account_name: Option<String>,
    #[serde(default)]
    pub create_account_type: Option<String>,
    #[serde(default)]
    pub normalized_payee: Option<String>,
    #[serde(default)]
    pub target_account_id: Option<String>,
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub shares: Option<Decimal>,
    #[serde(default)]
    pub unit_price: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatementImportCommitResult {
    pub imported: usize,
    pub matched: usize,
    pub skipped: usize,
    pub failed: usize,
    pub first_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxLot {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub ticker: String,
    pub acquired_date: String,
    pub shares: Decimal,
    pub remaining_shares: Decimal,
    pub cost_basis_per_share: Decimal,
    pub total_cost_basis: Decimal,
    pub current_price: Decimal,
    pub market_value: Decimal,
    pub unrealized_gain: Decimal,
    pub holding_days: i64,
    pub is_long_term: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotDisposalRecord {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub ticker: String,
    pub disposed_date: String,
    pub shares: Decimal,
    pub proceeds: Decimal,
    pub cost_basis: Decimal,
    pub realized_gain: Decimal,
    pub is_long_term: bool,
    #[serde(default)]
    pub acquired_date: String,
    #[serde(default)]
    pub lot_id: Option<String>,
    #[serde(default)]
    pub wash_sale_disallowed: Decimal,
    #[serde(default)]
    pub form_8949_box: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyNode {
    pub id: String,
    pub label: String,
    pub group: String,
    pub amount: Decimal,
    pub account_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyLink {
    pub source: String,
    pub target: String,
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowSankey {
    pub months: i64,
    pub total_income: Decimal,
    pub total_expenses: Decimal,
    pub net_savings: Decimal,
    pub nodes: Vec<SankeyNode>,
    pub links: Vec<SankeyLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodCompareRow {
    pub account_id: String,
    pub category: String,
    pub current_amount: Decimal,
    pub prior_amount: Decimal,
    pub delta_amount: Decimal,
    pub delta_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodComparisonReport {
    pub mode: String,
    pub current_label: String,
    pub prior_label: String,
    pub total_current: Decimal,
    pub total_prior: Decimal,
    pub total_delta: Decimal,
    pub rows: Vec<PeriodCompareRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeRow {
    pub budget_id: String,
    pub account_id: String,
    pub account_name: String,
    pub assigned: Decimal,
    pub spent: Decimal,
    pub rollover_in: Decimal,
    pub available: Decimal,
    pub rollover: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeBudgetSummary {
    pub mode: String,
    pub month: String,
    pub monthly_income: Decimal,
    pub total_assigned: Decimal,
    pub ready_to_assign: Decimal,
    pub total_spent: Decimal,
    pub total_available: Decimal,
    pub envelopes: Vec<EnvelopeRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnualTaxSummary {
    pub year: i32,
    pub dividend_income: Decimal,
    pub interest_income: Decimal,
    pub short_term_realized_gain: Decimal,
    pub long_term_realized_gain: Decimal,
    pub total_realized_gain: Decimal,
    #[serde(default)]
    pub loss_carryforward_applied: Decimal,
    #[serde(default)]
    pub ordinary_income_offset: Decimal,
    #[serde(default)]
    pub next_year_loss_carryforward: Decimal,
    #[serde(default)]
    pub net_taxable_gain_loss: Decimal,
    #[serde(default)]
    pub niit_38_est: Decimal,
    pub disposals: Vec<LotDisposalRecord>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfxAccountMetadata {
    pub suggested_name: String,
    pub org: String,
    pub acct_id_masked: String,
    pub account_type: String,
    pub asset_category: String,
    pub currency: String,
    pub ledger_balance: Option<Decimal>,
    pub balance_as_of: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInvestmentRollup {
    pub account_id: String,
    pub parent_id: Option<String>,
    pub account_name: String,
    pub full_path: String,
    pub depth: usize,
    pub market_value: Decimal,
    pub cost_basis: Decimal,
    pub unrealized_gain: Decimal,
    pub est_annual_dividend: Decimal,
    pub est_annual_fee: Decimal,
    pub weighted_expense_ratio_pct: f64,
    pub holding_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimpleFinMapping {
    pub external_id: String,
    pub external_name: String,
    pub external_org: String,
    pub local_account_id: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomCategory {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptAttachment {
    pub id: String,
    pub transaction_id: String,
    pub file_name: String,
    pub stored_path: String,
    pub mime_type: String,
    pub merchant: String,
    pub extracted_total: String,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsurancePolicy {
    pub id: String,
    pub policy_type: String,
    pub provider: String,
    pub policy_number: String,
    pub insured_person: String,
    pub coverage_amount: Decimal,
    pub deductible: Decimal,
    pub annual_premium: Decimal,
    pub renewal_date: String,
    pub notes: String,
    #[serde(default)]
    pub property_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageGapWarning {
    pub severity: String,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub rule_type: String,
    pub threshold: Decimal,
    pub enabled: bool,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FxRateRow {
    pub currency: String,
    pub usd_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub enabled: bool,
    /// "ollama" | "openai" | "anthropic" | "gemini"
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub timeout_secs: u64,
    pub allow_auto_create_accounts: bool,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "ollama".to_string(),
            base_url: "http://localhost:11434".to_string(),
            model: "qwen3:8b".to_string(),
            api_key: String::new(),
            timeout_secs: 45,
            allow_auto_create_accounts: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiTestResult {
    pub ok: bool,
    pub latency_ms: u64,
    pub reply: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardRecord {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub sort_order: i64,
    pub widgets: Vec<DashboardWidgetRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardWidgetRecord {
    pub id: String,
    pub dashboard_id: String,
    pub widget_type: String,
    pub title: String,
    pub col_span: i64,
    pub sort_order: i64,
    pub config_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAccountOption {
    pub id: String,
    pub name: String,
    pub account_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCategoryInput {
    pub item_id: String,
    pub date: String,
    pub description: String,
    pub memo: String,
    pub amount: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCategorySuggestion {
    pub item_id: String,
    pub matched_account_id: Option<String>,
    pub matched_account_name: Option<String>,
    pub proposed_new_account_name: Option<String>,
    /// "Expense" | "Income"
    pub proposed_account_type: String,
    pub normalized_payee: Option<String>,
    pub confidence: f64,
    pub reason: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCategoryApplyItem {
    pub tx_id: String,
    pub target_account_id: Option<String>,
    pub create_account_name: Option<String>,
    /// "Expense" | "Income"
    pub create_account_type: Option<String>,
    pub normalized_payee: Option<String>,
    pub save_smart_rule: bool,
    pub rule_pattern: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCategoryApplyResult {
    pub updated_transactions: usize,
    pub created_accounts: usize,
    pub created_rules: usize,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerRecord {
    pub symbol: String,
    pub name: String,
    pub exchange: String,
    pub asset_class: String,
    pub sector: String,
    pub currency: String,
    pub last_price: Decimal,
    pub prev_close: Decimal,
    pub price_source: String,
    pub manual_override: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerPricePoint {
    pub symbol: String,
    pub as_of_date: String,
    pub price: Decimal,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteSettings {
    pub providers: Vec<String>,
    pub finnhub_api_key: String,
    pub alpha_vantage_api_key: String,
    pub twelve_data_api_key: String,
    pub enable_scraping: bool,
    pub timeout_secs: u64,
    pub updated_at: String,
}

impl Default for QuoteSettings {
    fn default() -> Self {
        Self {
            providers: vec![
                "yahoo".into(),
                "stooq".into(),
                "google_finance".into(),
                "marketwatch".into(),
                "finnhub".into(),
                "twelvedata".into(),
                "alphavantage".into(),
            ],
            finnhub_api_key: String::new(),
            alpha_vantage_api_key: String::new(),
            twelve_data_api_key: String::new(),
            enable_scraping: true,
            timeout_secs: 12,
            updated_at: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteFetchResult {
    pub symbol: String,
    pub price: Option<Decimal>,
    pub source: String,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteRefreshReport {
    pub total_tickers: usize,
    pub updated_count: usize,
    pub skipped_manual_count: usize,
    pub failed_count: usize,
    pub results: Vec<QuoteFetchResult>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountIssue {
    pub issue_type: String,         // "duplicate", "empty", "imbalance_orphan", "broken_parent"
    pub severity: String,           // "high", "medium", "low"
    pub account_id: String,
    pub account_name: String,
    pub full_path: String,
    pub split_count: i64,
    pub suggested_target_id: Option<String>,
    pub suggested_target_name: Option<String>,
    pub reason: String,
}


// ===== v1.2.8 Models =====

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionTracker {
    pub id: String,
    pub name: String,
    pub amount: Decimal,
    pub cadence_days: i32,
    pub next_renewal_date: String,
    pub status: String, // "Active", "To Cancel", "Canceled"
    pub cancel_url: String,
    pub notes: String,
    pub last_price: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SinkingFund {
    pub id: String,
    pub name: String,
    pub target_amount: Decimal,
    pub current_saved: Decimal,
    pub target_date: String,
    pub monthly_set_aside: Decimal,
    pub months_remaining: i32,
    pub category: String,
    pub linked_account_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafeToSpendSummary {
    pub base_currency: String,
    pub liquid_cash: Decimal,
    pub monthly_income: Decimal,
    pub upcoming_bills_30d: Decimal,
    pub sinking_fund_monthly: Decimal,
    pub committed_budgets: Decimal,
    pub spent_this_month: Decimal,
    pub safe_to_spend_monthly: Decimal,
    pub safe_to_spend_daily: Decimal,
    pub days_remaining_in_month: i32,
    pub age_of_money_days: i32,
    pub cash_runway_months: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub title: String,
    pub amount: Decimal,
    pub is_income: bool,
    pub category: String,
    pub source: String, // "bill" | "income" | "sinking_fund"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarDay {
    pub date: String,
    pub day: u32,
    pub events: Vec<CalendarEvent>,
    pub net_change: Decimal,
    pub projected_balance: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerchantAnalytics {
    pub merchant: String,
    pub total_spent: Decimal,
    pub visit_count: usize,
    pub avg_ticket: Decimal,
    pub top_category: String,
    pub last_date: String,
    pub monthly_trend: Vec<(String, Decimal)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseholdOwnerSummary {
    pub owner: String,
    pub assets: Decimal,
    pub liabilities: Decimal,
    pub net_worth: Decimal,
    pub monthly_income: Decimal,
    pub monthly_spend: Decimal,
    pub account_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseholdSummary {
    pub owners: Vec<HouseholdOwnerSummary>,
    pub total_net_worth: Decimal,
    pub shared_goals: Vec<SavingsGoal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FxRateEntry {
    pub currency: String,
    pub usd_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerAccountCandidate {
    pub tx_id: String,
    pub date: String,
    pub description: String,
    pub amount: Decimal,
    pub reconcile_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetHealthAudit {
    pub score: i32,
    pub headline: String,
    pub strengths: Vec<String>,
    pub warnings: Vec<String>,
    pub recommendations: Vec<String>,
    pub used_ai: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestmentTradeRequest {
    pub account_id: String,
    pub cash_account_id: Option<String>,
    pub offset_account_id: Option<String>,
    pub ticker: String,
    pub asset_class: String,
    pub action: String, // "BUY" | "SELL" | "DIVIDEND" | "REINVEST" | "FEE"
    pub date: String,
    pub shares: Decimal,
    pub price: Decimal,
    #[serde(default)]
    pub fee: Decimal,
    pub lot_method: Option<String>,
    pub specific_lot_id: Option<String>,
    #[serde(default)]
    pub memo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestmentTradeResult {
    pub transaction_id: String,
    pub lots_created: usize,
    pub lots_disposed: usize,
    pub realized_gain: Decimal,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconciliationSession {
    pub id: String,
    pub account_id: String,
    pub statement_date: String,
    pub ending_balance: Decimal,
    pub cleared_count: usize,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyCashflowBar {
    pub month: String,
    pub income: Decimal,
    pub expense: Decimal,
    pub net_savings: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthAttribution {
    pub start_date: String,
    pub end_date: String,
    pub start_net_worth: Decimal,
    pub end_net_worth: Decimal,
    pub total_change: Decimal,
    pub pct_change: f64,
    pub market_gain_est: Decimal,
    pub cash_savings_est: Decimal,
    pub debt_paydown_est: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendProjectionRow {
    pub ticker: String,
    pub account_name: String,
    pub tax_bucket: String,
    pub annual_dividend: Decimal,
    pub est_monthly_dividend: Decimal,
    pub yield_pct: f64,
    pub est_annual_qualified: Decimal,
    pub cadence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncSnapshotManifest {
    pub device_name: String,
    pub exported_at: String,
    pub schema_version: i64,
    pub tx_count: i64,
    pub account_count: i64,
    pub net_worth: Decimal,
    pub snapshot_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeneficiaryDesignation {
    pub account_id: String,
    pub account_name: String,
    pub account_type: String,
    pub tax_bucket: String,
    pub balance: Decimal,
    pub primary_beneficiary: String,
    pub primary_pct: f64,
    pub contingent_beneficiary: String,
    pub contingent_pct: f64,
    pub per_stirpes: bool,
    pub notes: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaycheckAllocationRule {
    pub id: String,
    pub name: String,
    pub match_pattern: String,
    pub target_kind: String, // "budget_envelope" | "savings_goal"
    pub target_id: String,
    pub target_label: String,
    pub pct_or_fixed: String, // "pct" | "fixed"
    pub amount_or_pct: Decimal,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaycheckAllocationApplied {
    pub rule_name: String,
    pub target_kind: String,
    pub target_label: String,
    pub allocated_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaycheckAllocationResult {
    pub gross_paycheck: Decimal,
    pub total_allocated: Decimal,
    pub remainder: Decimal,
    pub applied: Vec<PaycheckAllocationApplied>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerAuditEntry {
    pub id: String,
    pub created_at: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub summary: String,
    pub details_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityGrant {
    pub id: String,
    pub account_id: String,
    pub company: String,
    pub ticker: String,
    pub grant_type: String,
    pub grant_date: String,
    pub total_shares: Decimal,
    pub vested_shares: Decimal,
    pub strike_price: Decimal,
    pub current_fmv: Decimal,
    pub vest_cadence_months: i32,
    pub next_vest_date: String,
    pub shares_per_vest: Decimal,
    pub supplemental_withholding_pct: f64,
    pub marginal_tax_pct: f64,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsaReceipt {
    pub id: String,
    pub service_date: String,
    pub provider: String,
    pub category: String,
    pub amount: Decimal,
    pub reimbursed: bool,
    pub reimbursed_date: String,
    pub receipt_ref: String,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharitableGift {
    pub id: String,
    pub gift_date: String,
    pub recipient: String,
    pub vehicle: String,
    pub ticker: String,
    pub shares: Decimal,
    pub fair_market_value: Decimal,
    pub cost_basis: Decimal,
    pub tax_year: i32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditCardProfile {
    pub id: String,
    pub account_id: String,
    pub card_name: String,
    pub issuer: String,
    pub annual_fee: Decimal,
    pub statement_credits_used: Decimal,
    pub base_rate_pct: f64,
    pub dining_rate_pct: f64,
    pub travel_rate_pct: f64,
    pub grocery_rate_pct: f64,
    pub point_value_cents: f64,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditCardRoiItem {
    pub profile: CreditCardProfile,
    pub trailing_12m_spend: Decimal,
    pub dining_spend: Decimal,
    pub travel_spend: Decimal,
    pub grocery_spend: Decimal,
    pub base_spend: Decimal,
    pub est_rewards_value: Decimal,
    pub net_annual_value: Decimal,
    pub effective_return_pct: f64,
    pub verdict: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweepRule {
    pub id: String,
    pub name: String,
    pub source_account_id: String,
    pub target_account_id: String,
    pub threshold_balance: Decimal,
    pub sweep_pct: f64,
    pub min_sweep_amount: Decimal,
    pub active: bool,
    pub last_run_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweepRuleEvaluation {
    pub rule: SweepRule,
    pub source_account_name: String,
    pub target_account_name: String,
    pub current_source_balance: Decimal,
    pub excess_above_threshold: Decimal,
    pub recommended_sweep: Decimal,
    pub ready_to_sweep: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiLiveBaseline {
    pub trailing_12m_spend: Decimal,
    pub trailing_12m_income: Decimal,
    pub annual_savings: Decimal,
    pub savings_rate_pct: f64,
    pub liquid_investable_net_worth: Decimal,
    pub hsa_balance: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryVelocityRow {
    pub account_id: String,
    pub category: String,
    pub current_amount: Decimal,
    pub prior_amount: Decimal,
    pub delta_amount: Decimal,
    pub delta_pct: f64,
    pub monthly_sparkline: Vec<(String, Decimal)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerchantYtdRow {
    pub merchant: String,
    pub ytd_spent: Decimal,
    pub total_12m_spent: Decimal,
    pub visit_count: usize,
    pub avg_ticket: Decimal,
    pub velocity_pct: f64,
    pub top_category: String,
    pub last_date: String,
    pub monthly_trend: Vec<(String, Decimal)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpendExplorerSummary {
    pub mode: String,
    pub current_label: String,
    pub prior_label: String,
    pub exclude_tags: Vec<String>,
    pub excluded_tx_count: usize,
    pub excluded_total: Decimal,
    pub total_current: Decimal,
    pub total_prior: Decimal,
    pub categories: Vec<CategoryVelocityRow>,
    pub merchants: Vec<MerchantYtdRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartnerSettlementResult {
    pub partner_a_label: String,
    pub partner_b_label: String,
    pub partner_a_paid_joint: Decimal,
    pub partner_b_paid_joint: Decimal,
    pub joint_account_paid: Decimal,
    pub total_joint_spend: Decimal,
    pub partner_a_share_pct: Decimal,
    pub partner_a_fair_share: Decimal,
    pub partner_b_fair_share: Decimal,
    pub settlement_direction: String,
    pub settlement_amount: Decimal,
    pub tagged_shared_count: usize,
}
