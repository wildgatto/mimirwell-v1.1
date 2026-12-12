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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetStatus {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub monthly_limit: Decimal,
    pub rollover: bool,
    pub actual_spent: Decimal,
    pub remaining: Decimal,
    pub pct_used: f64,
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
