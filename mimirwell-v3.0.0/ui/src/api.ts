import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';

export interface Account {
  id: string; parent_id: string | null; name: string; account_type: string;
  tax_bucket: string; currency: string; owner: string; is_liquid: boolean;
  asset_category: string; linked_asset_id: string | null;
  hidden: boolean; closed: boolean; beneficiary: string;
}
export interface AccountTreeNode {
  account: Account; full_path: string; depth: number;
  direct_balance: string; rolled_up_balance: string; usd_rolled_up_balance: string;
  net_equity: string | null; has_children: boolean; split_count: number;
}
export interface Split {
  id: string; transaction_id: string; account_id: string; account_name: string;
  amount: string; memo: string; reconcile_state: string;
}
export interface Transaction {
  id: string; date: string; description: string; fitid: string | null; splits: Split[];
}
export interface SplitInput {
  id?: string | null;
  account_id: string;
  amount: string;
  memo: string;
  reconcile_state: string;
}
export interface CsvPreview {
  headers: string[];
  sample_rows: string[][];
  detected_preset?: string | null;
  csv_kind?: string;
  suggested_mapping?: CsvColumnMapping | null;
}
export interface CsvPositionsImportResult {
  imported_count: number;
  updated_count: number;
  skipped_count: number;
}
export interface PositionsReconcileItem {
  ticker: string;
  description: string;
  asset_class: string;
  sector: string;
  is_money_market: boolean;
  status: 'new' | 'changed' | 'matched' | 'missing_on_statement';
  resolved_account_id: string | null;
  resolved_account_name: string;
  needs_new_subaccount: boolean;
  suggested_subaccount_name: string;
  stmt_shares: string;
  stmt_price: string;
  stmt_value: string;
  stmt_cost_basis: string;
  cur_holding_id: string | null;
  cur_shares: string;
  cur_price: string;
  cur_value: string;
  cur_cost_basis: string;
  delta_shares: string;
  delta_value: string;
}
export interface PositionsReconcilePreview {
  target_account_id: string;
  is_rollup_parent: boolean;
  detected_account_number: string | null;
  detected_account_name: string | null;
  statement_date: string;
  statement_total_value: string;
  current_total_value: string;
  delta_total_value: string;
  new_count: number;
  changed_count: number;
  matched_count: number;
  missing_count: number;
  items: PositionsReconcileItem[];
}
export interface PositionsReconcileApplyItem {
  ticker: string;
  asset_class: string;
  sector: string;
  is_money_market: boolean;
  shares: string;
  cost_basis: string;
  price: string;
  target_subaccount_id?: string | null;
  create_subaccount_name?: string | null;
}
export interface PositionsReconcileResult {
  upserted_count: number;
  removed_count: number;
  statement_total_value: string;
}
export interface CsvColumnMapping {
  date_col: number;
  desc_col: number;
  amount_col: number | null;
  debit_col: number | null;
  credit_col: number | null;
  memo_col: number | null;
  negate_amount: boolean;
  has_header: boolean;
}
export interface RegisterRow {
  id: string;
  date: string;
  description: string;
  fitid: string | null;
  splits: Split[];
  account_amount: string;
  running_balance: string | null;
  reconcile_state: string;
  transfer_summary: string;
  needs_review?: boolean;
  tags?: string[];
}
export interface SplitTemplateLine {
  account_id: string;
  account_name?: string | null;
  percentage?: string | null;
  fixed_amount?: string | null;
  memo: string;
}

export interface SmartRule {
  id: string;
  pattern: string;
  normalized_payee: string;
  target_account_id: string;
  target_account_name: string;
  priority: number;
  is_regex?: boolean;
  min_amount?: string | null;
  max_amount?: string | null;
  split_template?: SplitTemplateLine[];
}
export interface SmartRuleMatchPreview {
  id: string;
  date: string;
  description: string;
  proposed_payee: string;
  target_account_name: string;
}
export interface ProposedRule {
  pattern: string;
  normalized_payee: string;
  target_account_id: string;
  target_account_name: string;
  sample_count: number;
  reason: string;
}

export interface Holding {
  id: string; account_id: string; account_name: string; tax_bucket: string;
  ticker: string; asset_class: string; sector: string; shares: string;
  cost_basis: string; current_price: string; expense_ratio_pct: number;
  dividend_yield_pct: number; market_value: string; unrealized_gain: string;
  est_annual_dividend: string; est_annual_fee: string;
}
export interface PortfolioAnalytics {
  total_market_value: string; total_cost_basis: string; total_unrealized_gain: string;
  total_return_pct: number;
  twr_pct?: number;
  mwr_irr_pct?: number;
  sector_breakdown?: { sector: string; market_value: string; weight_pct: number }[]; est_annual_dividends: string; portfolio_yield_pct: number;
  weighted_expense_ratio_pct: number; est_annual_fee_drag: string; benchmark_spy_ytd_pct: number;
  benchmark_has_live_data?: boolean;
  top1_weight_pct?: number;
  top3_weight_pct?: number;
  hhi_score?: number;
  concentration_warnings?: string[];
  volatility_pct?: number;
  sharpe_ratio?: number;
  max_drawdown_pct?: number;
  beta_vs_spy?: number;
  benchmark_series?: BenchmarkPoint[];
  dividend_calendar?: {
    month_index: number;
    month_label: string;
    total_payout: string;
    payouts: { ticker: string; amount: string; cadence: string }[];
  }[];
  drift_rows: { asset_class: string; actual_value: string; actual_pct: number; target_pct: number; drift_pct: number; rebalance_action: string; }[];
}
export interface ScreenerResult {
  id: string; run_date: string; ticker: string; name: string; sector: string; price: string;
  total_score: number; value_score: number; quality_score: number; momentum_score: number;
  income_score: number; signal: string; rationale: string; ai_thesis_json: string | null;
}
export interface WatchlistItem {
  id: string; ticker: string; target_buy_price: string; notes: string;
  current_price: string; alert_triggered: boolean;
}
export interface SavingsGoal {
  id: string; name: string; category: string; target_amount: string;
  current_amount: string; target_date: string; priority: number;
  progress_pct: number; monthly_needed: string;
  linked_account_id?: string | null;
  linked_account_name?: string | null;
}
export interface BudgetStatus {
  id: string; account_id: string; account_name: string; monthly_limit: string;
  period?: string;
  rollover: boolean; actual_spent: string; remaining: string; pct_used: number;
}
export interface CashflowForecastPoint {
  date: string; projected_balance: string; delta: string; note: string;
}
export interface EstateDocument {
  id: string; title: string; category: string; location: string; notes: string; verified: boolean;
}
export interface AiThesisCard {
  ticker: string; bull_case: string; bear_case: string; key_risks: string; portfolio_fit: string; source: string;
}
export interface PreTradeSimulation {
  ticker: string; action: string; trade_value: string; target_bucket: string;
  tax_placement_advice: string; wash_sale_risk: boolean; wash_sale_note: string;
  estimated_realized_gain: string; projected_magi: number; irmaa_headroom_after: number;
  irmaa_breached: boolean; post_trade_ticker_weight_pct: number;
}
export interface ActionItem {
  severity: string;
  category: string;
  title: string;
  detail: string;
  target_hub: string;
  target_id: string | null;
}

export function actionAlertKey(item: ActionItem): string {
  return `${item.category}|${item.title}|${item.target_id ?? ''}`;
}
export interface CommandCenterSummary {
  total_assets: string; total_liabilities: string; net_worth: string;
  liquid_net_worth: string; illiquid_net_worth: string; liquid_cash: string; invested_assets: string;
  savings_rate_pct: number; debt_to_asset_pct: number; emergency_runway_months: number;
  ytd_realized_st: string; ytd_realized_lt: string;
  balance_sheet_tree: AccountTreeNode[];
  category_breakdown: { category: string; amount: string; pct: number; }[];
  net_worth_history: { date: string; net_worth: string; liquid_net_worth: string; }[];
  action_inbox: ActionItem[];
}
export interface RetirementInput {
  spouse_a_age: number; spouse_b_age: number; spouse_a_ss_age: number; spouse_b_ss_age: number;
  spouse_a_ss_annual: number; spouse_b_ss_annual: number; taxable_balance: number;
  traditional_balance: number; roth_balance: number; annual_spending: number;
  healthcare_bridge_annual: number; part_time_income_annual: number; part_time_years: number;
  expected_return_pct: number; inflation_pct: number;
  life_event_year_offset: number; life_event_delta: number;
  state_code?: string;
  filing_status?: string;
  enable_roth_ladder?: boolean;
  target_roth_bracket_pct?: number;
  enable_guardrails?: boolean;
}
export interface RothLadderYear {
  year_offset: number;
  spouse_a_age: number;
  converted_amount: number;
  est_conversion_tax: number;
  remaining_traditional: number;
  projected_roth: number;
  bracket_note: string;
}
export interface StressTestResult {
  name: string;
  description: string;
  survived: boolean;
  min_balance: number;
  ending_balance: number;
  years_depleted: number | null;
}
export interface EstateLegacySummary {
  horizon_age_a: number;
  projected_gross_estate_p50: number;
  projected_taxable_bucket: number;
  projected_traditional_bucket: number;
  projected_roth_bucket: number;
  est_heir_income_tax_drag: number;
  projected_after_tax_legacy_p50: number;
}
export interface YearlyProjection {
  year: number; spouse_a_age: number; spouse_b_age: number;
  p10_balance: number; p50_balance: number; p90_balance: number;
  est_magi?: number; est_rmd?: number; est_tax?: number;
}
export interface RetirementResult {
  success_rate_pct: number; irmaa_cliff_mfj_2026: number; current_est_magi: number;
  roth_conversion_headroom_22pct: number; irmaa_headroom: number;
  limits_2026: { k401_base: number; k401_catchup_50: number; ira_base: number; ira_catchup_50: number; hsa_family: number; };
  limits_2027: { k401_base: number; k401_catchup_50: number; ira_base: number; ira_catchup_50: number; hsa_family: number; };
  projections: YearlyProjection[];
  rmd_start_age?: number;
  peak_est_rmd?: number;
  recommended_annual_roth_conversion?: number;
  ss_claiming_notes?: string;
  fire_number?: number;
  coast_fire_target?: number;
  coast_fire_reached?: boolean;
  roth_ladder?: RothLadderYear[];
  stress_tests?: StressTestResult[];
  estate_legacy?: EstateLegacySummary | null;
  est_state_tax_yr1?: number;
}

export interface TlhCandidate {
  lot_id: string;
  account_id: string;
  account_name: string;
  ticker: string;
  acquired_date: string;
  remaining_shares: string;
  unrealized_loss: string;
  est_tax_savings: string;
  is_long_term: boolean;
  wash_sale_conflict: boolean;
  wash_sale_reason: string;
  replacement_etfs: string[];
}
export interface DebtAmortizationPoint {
  month: number;
  snowball_remaining: number;
  avalanche_remaining: number;
}
export interface DebtPayoffComparison {
  snowball_months: number; snowball_interest: number;
  avalanche_months: number; avalanche_interest: number; interest_saved_by_avalanche: number;
  schedule?: DebtAmortizationPoint[];
}


export interface RecurringBill {
  id: string;
  description: string;
  amount: string;
  cadence_days: number;
  next_due_date: string;
  category: string;
  is_income: boolean;
  from_account_id?: string | null;
  category_account_id?: string | null;
  auto_post?: boolean;
  last_posted_date?: string | null;
}

export interface InvestmentTradeRequest {
  account_id: string;
  cash_account_id: string | null;
  offset_account_id: string | null;
  ticker: string;
  asset_class: string;
  action: 'BUY' | 'SELL' | 'DIVIDEND' | 'REINVEST' | 'FEE';
  date: string;
  shares: string;
  price: string;
  fee: string;
  lot_method: string | null;
  specific_lot_id: string | null;
  memo: string;
}

export interface InvestmentTradeResult {
  transaction_id: string;
  lots_created: number;
  lots_disposed: number;
  realized_gain: string;
  message: string;
}

export interface ReconciliationSession {
  id: string;
  account_id: string;
  statement_date: string;
  ending_balance: string;
  cleared_count: number;
  created_at: string;
}

export interface DetectedSubscription {
  description: string;
  estimated_amount: string;
  cadence_days: number;
  occurrences: number;
  last_date: string;
  next_due_date: string;
  category: string;
  previous_amount?: string | null;
  price_change_pct?: number | null;
  price_hike_detected?: boolean;
}

export interface TagSummary {
  tag: string;
  count: number;
}

export interface SpendingWatchlistStatus {
  id: string;
  name: string;
  tag_filter: string;
  account_id: string | null;
  account_name: string | null;
  payee_pattern: string;
  monthly_cap: string;
  pinned: boolean;
  spent_this_month: string;
  spent_all_time: string;
  tx_count: number;
  pct_used: number;
}

export interface DebtItem {
  id: string;
  name: string;
  balance: string;
  apr_pct: number;
  min_payment: string;
  linked_account_id: string | null;
}

export interface StatementImportCandidate {
  row_index: number;
  date: string;
  description: string;
  amount: string;
  memo: string;
  fitid: string | null;
  match_status: 'new' | 'potential_match' | 'exact_fitid' | string;
  matched_tx_id: string | null;
  matched_date: string | null;
  matched_description: string | null;
  matched_amount: string | null;
  matched_reconcile_state: string | null;
  default_action: 'import' | 'match' | 'skip' | string;
  suggested_account_id?: string | null;
  suggested_account_name?: string | null;
  suggested_payee?: string | null;
  matched_rule_pattern?: string | null;
  has_split_template?: boolean;
  matched_target_account_id?: string | null;
  matched_target_account_name?: string | null;
  ticker?: string | null;
  shares?: string | null;
  unit_price?: string | null;
}

export interface StatementImportPreview {
  filtered_out_count?: number;
  detected_account?: OfxAccountMetadata | null;
  file_name: string;
  format: string;
  total_rows: number;
  new_count: number;
  matched_count: number;
  duplicate_count: number;
  candidates: StatementImportCandidate[];
}

export interface StatementImportDecision {
  date: string;
  description: string;
  amount: string;
  memo: string;
  fitid: string | null;
  action: 'import' | 'match' | 'skip';
  matched_tx_id: string | null;
  offset_account_id?: string | null;
  create_account_name?: string | null;
  create_account_type?: string | null;
  normalized_payee?: string | null;
  target_account_id?: string | null;
  ticker?: string | null;
  shares?: string | null;
  unit_price?: string | null;
}

export interface StatementImportCommitResult {
  imported: number;
  matched: number;
  skipped: number;
  failed?: number;
  first_error?: string | null;
}

export interface TaxLot {
  id: string;
  account_id: string;
  account_name: string;
  ticker: string;
  acquired_date: string;
  shares: string;
  remaining_shares: string;
  cost_basis_per_share: string;
  total_cost_basis: string;
  current_price: string;
  market_value: string;
  unrealized_gain: string;
  holding_days: number;
  is_long_term: boolean;
}

export interface LotDisposalRecord {
  id: string;
  account_id: string;
  account_name: string;
  ticker: string;
  acquired_date?: string;
  disposed_date: string;
  shares: string;
  proceeds: string;
  cost_basis: string;
  realized_gain: string;
  is_long_term: boolean;
  lot_id?: string | null;
  wash_sale_disallowed?: string;
  form_8949_box?: string;
}

export interface AnnualTaxSummary {
  year: number;
  dividend_income: string;
  interest_income: string;
  short_term_realized_gain: string;
  long_term_realized_gain: string;
  total_realized_gain: string;
  loss_carryforward_applied?: string;
  ordinary_income_offset?: string;
  next_year_loss_carryforward?: string;
  net_taxable_gain_loss?: string;
  niit_38_est?: string;
  disposals: LotDisposalRecord[];
}

export interface SankeyNode {
  id: string;
  label: string;
  group: 'income' | 'hub' | 'expense' | 'savings' | string;
  amount: string;
  account_id: string | null;
}

export interface SankeyLink {
  source: string;
  target: string;
  amount: string;
}

export interface CashFlowSankey {
  months: number;
  total_income: string;
  total_expenses: string;
  net_savings: string;
  nodes: SankeyNode[];
  links: SankeyLink[];
}

export interface PeriodCompareRow {
  account_id: string;
  category: string;
  current_amount: string;
  prior_amount: string;
  delta_amount: string;
  delta_pct: number;
}

export interface PeriodComparisonReport {
  mode: string;
  current_label: string;
  prior_label: string;
  total_current: string;
  total_prior: string;
  total_delta: string;
  rows: PeriodCompareRow[];
}

export interface EnvelopeRow {
  budget_id: string;
  account_id: string;
  account_name: string;
  assigned: string;
  spent: string;
  rollover_in: string;
  available: string;
  rollover: boolean;
}

export interface EnvelopeBudgetSummary {
  mode: string;
  month: string;
  monthly_income: string;
  total_assigned: string;
  ready_to_assign: string;
  total_spent: string;
  total_available: string;
  envelopes: EnvelopeRow[];
}

export interface BacktestOptions {
  withdrawal_order: 'taxable_first' | 'pro_rata' | 'traditional_first';
  enable_guardrails: boolean;
  guardrail_cut_pct: number;
  guardrail_raise_pct: number;
}

export interface CohortOutcome {
  start_year: number;
  survived: boolean;
  ending_balance: number;
  min_balance: number;
  years_depleted: number | null;
}

export interface BacktestResult {
  total_cohorts: number;
  survived_cohorts: number;
  historical_success_rate_pct: number;
  median_ending_balance: number;
  worst_cohort_year: number;
  worst_ending_balance: number;
  best_cohort_year: number;
  best_ending_balance: number;
  est_lifetime_tax_saved: number;
  cohorts: CohortOutcome[];
}

export interface ScenarioComparison {
  plan_a_label: string;
  plan_b_label: string;
  plan_a_mc_success_pct: number;
  plan_b_mc_success_pct: number;
  plan_a_hist_success_pct: number;
  plan_b_hist_success_pct: number;
  plan_a_p50_end: number;
  plan_b_p50_end: number;
  plan_a_hist_median_end: number;
  plan_b_hist_median_end: number;
  plan_a_backtest: BacktestResult;
  plan_b_backtest: BacktestResult;
}


export interface OfxAccountMetadata {
  suggested_name: string;
  org: string;
  acct_id_masked: string;
  account_type: string;
  asset_category: string;
  currency: string;
  ledger_balance?: string | null;
  balance_as_of?: string | null;
}

export interface AccountInvestmentRollup {
  account_id: string;
  parent_id?: string | null;
  account_name: string;
  full_path: string;
  depth: number;
  market_value: string;
  cost_basis: string;
  unrealized_gain: string;
  est_annual_dividend: string;
  est_annual_fee: string;
  weighted_expense_ratio_pct: number;
  holding_count: number;
}

export interface SimpleFinMapping {
  external_id: string;
  external_name: string;
  external_org: string;
  local_account_id?: string | null;
  updated_at: string;
}

export interface CustomCategory {
  id: string;
  name: string;
  kind: string;
}

export interface ReceiptAttachment {
  id: string;
  transaction_id: string;
  file_name: string;
  stored_path: string;
  mime_type: string;
  merchant: string;
  extracted_total: string;
  notes: string;
  created_at: string;
}

export interface InsurancePolicy {
  id: string;
  policy_type: string;
  provider: string;
  policy_number: string;
  insured_person: string;
  coverage_amount: string;
  deductible: string;
  annual_premium: string;
  renewal_date: string;
  notes: string;
}

export interface CoverageGapWarning {
  severity: string;
  category: string;
  message: string;
}

export interface AlertRule {
  id: string;
  rule_type: string;
  threshold: string;
  enabled: boolean;
  label: string;
}

export interface FxRateRow {
  currency: string;
  usd_rate: number;
}

export interface MortgageRefiInput {
  current_balance: number;
  current_rate_pct: number;
  remaining_months: number;
  new_rate_pct: number;
  new_term_months: number;
  closing_costs: number;
}

export interface MortgageRefiResult {
  current_monthly_payment: number;
  new_monthly_payment: number;
  monthly_savings: number;
  break_even_months?: number | null;
  current_total_interest: number;
  new_total_interest: number;
  net_lifetime_savings: number;
}

export interface RentVsBuyInput {
  home_price: number;
  down_payment_pct: number;
  mortgage_rate_pct: number;
  term_years: number;
  property_tax_pct: number;
  maintenance_pct: number;
  home_appreciation_pct: number;
  monthly_rent: number;
  rent_growth_pct: number;
  investment_return_pct: number;
  horizon_years: number;
}

export interface RentVsBuyResult {
  buy_net_wealth: number;
  rent_net_wealth: number;
  buy_advantage: number;
  break_even_year?: number | null;
  ending_home_value: number;
  ending_mortgage_balance: number;
}


export interface AiConfig {
  enabled: boolean;
  provider: string;
  base_url: string;
  model: string;
  api_key: string;
  timeout_secs: number;
  allow_auto_create_accounts: boolean;
}

export interface AiTestResult {
  ok: boolean;
  latency_ms: number;
  reply: string;
  error?: string | null;
}

export interface AiCategoryInput {
  item_id: string;
  date: string;
  description: string;
  memo: string;
  amount: string;
}

export interface AiCategorySuggestion {
  item_id: string;
  matched_account_id?: string | null;
  matched_account_name?: string | null;
  proposed_new_account_name?: string | null;
  proposed_account_type: string;
  normalized_payee?: string | null;
  confidence: number;
  reason: string;
  source: string;
}

export interface AiCategoryApplyItem {
  tx_id: string;
  target_account_id?: string | null;
  create_account_name?: string | null;
  create_account_type?: string | null;
  normalized_payee?: string | null;
  save_smart_rule: boolean;
  rule_pattern?: string | null;
}

export interface AiCategoryApplyResult {
  updated_transactions: number;
  created_accounts: number;
  created_rules: number;
}

export interface DashboardWidgetRecord {
  id: string;
  dashboard_id: string;
  widget_type: string;
  title: string;
  col_span: number;
  sort_order: number;
  config_json: string;
}

export interface DashboardRecord {
  id: string;
  name: string;
  is_default: boolean;
  sort_order: number;
  widgets: DashboardWidgetRecord[];
}


export interface TickerRecord {
  symbol: string;
  name: string;
  exchange: string;
  asset_class: string;
  sector: string;
  currency: string;
  last_price: string;
  prev_close: string;
  price_source: string;
  manual_override: boolean;
  updated_at: string;
}

export interface TickerPricePoint {
  symbol: string;
  as_of_date: string;
  price: string;
  source: string;
}

export interface QuoteSettings {
  providers: string[];
  finnhub_api_key: string;
  alpha_vantage_api_key: string;
  twelve_data_api_key: string;
  enable_scraping: boolean;
  timeout_secs: number;
  updated_at: string;
}

export interface QuoteFetchResult {
  symbol: string;
  price: string | null;
  source: string;
  status: string;
  error: string | null;
}

export interface QuoteRefreshReport {
  total_tickers: number;
  updated_count: number;
  skipped_manual_count: number;
  failed_count: number;
  results: QuoteFetchResult[];
}


export interface AccountIssue {
  issue_type: string;
  severity: string;
  account_id: string;
  account_name: string;
  full_path: string;
  split_count: number;
  suggested_target_id: string | null;
  suggested_target_name: string | null;
  reason: string;
}



// ===== v1.2.8 Types =====
export interface SubscriptionTracker {
  id: string;
  name: string;
  amount: string;
  cadence_days: number;
  next_renewal_date: string;
  status: string;
  cancel_url: string;
  notes: string;
  last_price?: string | null;
}

export interface SinkingFund {
  id: string;
  name: string;
  target_amount: string;
  current_saved: string;
  target_date: string;
  monthly_set_aside: string;
  months_remaining: number;
  category: string;
  linked_account_id?: string | null;
}

export interface SafeToSpendSummary {
  base_currency: string;
  liquid_cash: string;
  monthly_income: string;
  upcoming_bills_30d: string;
  sinking_fund_monthly: string;
  committed_budgets: string;
  spent_this_month: string;
  safe_to_spend_monthly: string;
  safe_to_spend_daily: string;
  days_remaining_in_month: number;
  age_of_money_days: number;
  cash_runway_months: number;
}

export interface CalendarEvent {
  title: string;
  amount: string;
  is_income: boolean;
  category: string;
  source: string;
}

export interface CalendarDay {
  date: string;
  day: number;
  events: CalendarEvent[];
  net_change: string;
  projected_balance: string;
}

export interface MerchantAnalytics {
  merchant: string;
  total_spent: string;
  visit_count: number;
  avg_ticket: string;
  top_category: string;
  last_date: string;
  monthly_trend: [string, string][];
}

export interface HouseholdOwnerSummary {
  owner: string;
  assets: string;
  liabilities: string;
  net_worth: string;
  monthly_income: string;
  monthly_spend: string;
  account_count: number;
}

export interface HouseholdSummary {
  owners: HouseholdOwnerSummary[];
  total_net_worth: string;
  shared_goals: SavingsGoal[];
}

export interface LedgerAccountCandidate {
  tx_id: string;
  date: string;
  description: string;
  amount: string;
  reconcile_state: string;
}

export interface BudgetHealthAudit {
  score: number;
  headline: string;
  strengths: string[];
  warnings: string[];
  recommendations: string[];
  used_ai: boolean;
}

export interface MonthlyCashflowBar {
  month: string;
  income: string;
  expense: string;
  net_savings: string;
}

export interface NetWorthAttribution {
  start_date: string;
  end_date: string;
  start_net_worth: string;
  end_net_worth: string;
  total_change: string;
  pct_change: number;
  market_gain_est: string;
  cash_savings_est: string;
  debt_paydown_est: string;
}

export interface DividendProjectionRow {
  ticker: string;
  account_name: string;
  tax_bucket: string;
  annual_dividend: string;
  est_monthly_dividend: string;
  yield_pct: number;
  est_annual_qualified: string;
  cadence: string;
}

export interface BenchmarkPoint {
  date: string;
  portfolio_pct: number;
  spy_pct: number;
}

export interface ExtractedReceipt {
  merchant: string;
  total: string;
  notes: string;
  source: string;
}

export interface PropertyAsset {
  id: string;
  name: string;
  property_type: string;
  identifier: string;
  purchase_date: string;
  purchase_price: string;
  current_value: string;
  loan_account_id: string | null;
  asset_account_id: string | null;
  annual_appreciation_pct: string;
  annual_tax_cost: string;
  annual_insurance_cost: string;
  annual_maintenance_budget: string;
  metric_value: number | null;
  year_built_or_model: number | null;
  auto_price_enabled: boolean;
  pricing_provider: string;
  last_valued_at: string;
  notes: string;
  sub_type?: string;
  land_value?: string;
  placed_in_service_date?: string;
  recovery_period_yrs?: string;
  mileage_or_hours_unit?: string;
  condition_grade?: string;
  location_room?: string;
}

export interface PropertyValuation {
  id: string;
  property_id: string;
  valuation_date: string;
  value: string;
  source: string;
  notes: string;
}

export interface PropertyMaintenanceLog {
  id: string;
  property_id: string;
  service_date: string;
  category: string;
  description: string;
  cost: string;
  vendor: string;
  is_capital_improvement: boolean;
  transaction_id?: string | null;
  receipt_id?: string | null;
  odometer_or_hours?: number | null;
}

export interface DynamicValuationResult {
  property_id: string;
  previous_value: string;
  estimated_value: string;
  delta: string;
  delta_pct: string;
  as_of_date: string;
  methodology: string;
}

export interface PropertyTypeBreakdown {
  property_type: string;
  count: number;
  total_value: string;
}

export interface PropertySummary {
  total_count: number;
  total_gross_value: string;
  total_linked_debt: string;
  total_net_equity: string;
  total_cost_basis: string;
  total_capital_improvements?: string;
  total_unrealized_gain: string;
  total_annual_carrying_cost: string;
  total_maintenance_spend: string;
  by_type: PropertyTypeBreakdown[];
}

export interface PropertyLtvPmiStatus {
  property_id: string;
  property_name: string;
  current_value: string;
  linked_debt: string;
  ltv_pct: string;
  pmi_cancellation_eligible_80: boolean;
  pmi_auto_termination_78: boolean;
  principal_to_80_ltv: string;
  principal_to_78_ltv: string;
  status_label: string;
}

export interface PropertyLedgerSyncResult {
  created_count: number;
  updated_count: number;
  linked_loans_count: number;
}

export interface BizCustomer {
  id: string;
  name: string;
  company: string;
  email: string;
  phone: string;
  address: string;
  tax_id: string;
  status: string;
  notes: string;
  created_at: string;
}

export interface BizLead {
  id: string;
  name: string;
  company: string;
  email: string;
  phone: string;
  source: string;
  stage: string;
  estimated_value: string;
  probability_pct: number;
  expected_close_date: string;
  notes: string;
  converted_customer_id: string | null;
  created_at: string;
}

export interface BizLineItem {
  id: string;
  description: string;
  quantity: string;
  unit_price: string;
  line_total: string;
}

export interface BizQuote {
  id: string;
  quote_number: string;
  customer_id: string;
  customer_name: string;
  title: string;
  issue_date: string;
  valid_until: string;
  status: string;
  tax_rate_pct: string;
  discount_amount: string;
  subtotal: string;
  tax_amount: string;
  total: string;
  notes: string;
  items: BizLineItem[];
}

export interface BizInvoice {
  id: string;
  invoice_number: string;
  customer_id: string;
  customer_name: string;
  quote_id: string | null;
  issue_date: string;
  due_date: string;
  status: string;
  tax_rate_pct: string;
  discount_amount: string;
  subtotal: string;
  tax_amount: string;
  total: string;
  amount_paid: string;
  balance_due: string;
  notes: string;
  items: BizLineItem[];
}

export interface BusinessSummary {
  total_customers: number;
  active_leads: number;
  weighted_pipeline_value: string;
  open_quotes_count: number;
  open_quotes_value: string;
  total_invoiced: string;
  total_collected: string;
  accounts_receivable: string;
  overdue_count: number;
  overdue_amount: string;
}

export const api = {
  getCommandCenter: (ownerFilter: string) => invoke<CommandCenterSummary>('get_command_center', { ownerFilter: ownerFilter === 'All' ? null : ownerFilter }),
  getAccountTree: (includeHidden = false, ownerFilter = 'All') => invoke<AccountTreeNode[]>('get_account_tree', { includeHidden, ownerFilter: ownerFilter === 'All' ? null : ownerFilter }),
  deleteAccount: (accountId: string, deleteTransactions = false) => invoke<string>('delete_account', { accountId, deleteTransactions }),
  listTransactions: (accountId: string | null, includeSubaccounts: boolean, search: string) => invoke<Transaction[]>('list_transactions', { accountId, includeSubaccounts, search: search || null }),
  getAccountRegister: (
    accountId: string | null,
    includeSubaccounts: boolean,
    search: string,
    dateFrom?: string | null,
    dateTo?: string | null,
  ) =>
    invoke<RegisterRow[]>('get_account_register', {
      accountId,
      includeSubaccounts,
      search: search || null,
      dateFrom: dateFrom || null,
      dateTo: dateTo || null,
    }),
  createTransaction: (date: string, description: string, splits: SplitInput[]) =>
    invoke<string>('create_transaction', { date, description, splits }),
  updateTransaction: (id: string, date: string, description: string, fitid: string | null, splits: SplitInput[]) =>
    invoke<string>('update_transaction', { id, date, description, fitid, splits }),
  deleteTransaction: (transactionId: string) =>
    invoke<string>('delete_transaction', { transactionId }),
  upsertAccount: (account: Account) => invoke<string>('upsert_account', { account }),
  reparentAccounts: (accountIds: string[], newParentId: string | null) =>
    invoke<string>('reparent_accounts', { accountIds, newParentId }),
  reconcileSplits: (accountId: string, splitIds: string[]) => invoke<string>('reconcile_splits', { accountId, splitIds }),
  listSmartRules: () => invoke<SmartRule[]>('list_smart_rules'),
  upsertSmartRule: (id: string | null, pattern: string, normalizedPayee: string, targetAccountId: string, priority: number) =>
    invoke<string>('upsert_smart_rule', { id, pattern, normalizedPayee, targetAccountId, priority }),
  deleteSmartRule: (id: string) => invoke<string>('delete_smart_rule', { id }),
  previewSmartRule: (pattern: string, normalizedPayee: string, targetAccountId: string) =>
    invoke<SmartRuleMatchPreview[]>('preview_smart_rule', { pattern, normalizedPayee, targetAccountId }),
  applySmartRules: (onlyNeedsReview: boolean) => invoke<string>('apply_smart_rules', { onlyNeedsReview }),
  proposeSmartRules: () => invoke<ProposedRule[]>('propose_smart_rules'),
  bulkSetNeedsReview: (txIds: string[], needsReview: boolean) => invoke<string>('bulk_set_needs_review', { txIds, needsReview }),
  bulkRecategorizeTransactions: (txIds: string[], targetAccountId: string, contextAccountId: string | null) =>
    invoke<string>('bulk_recategorize_transactions', { txIds, targetAccountId, contextAccountId }),
  bulkNormalizePayees: (txIds: string[], newPayee: string) => invoke<string>('bulk_normalize_payees', { txIds, newPayee }),
  previewCsv: (path: string) => invoke<CsvPreview>('preview_csv', { path }),
  importCsvMapped: (path: string, targetAccountId: string, offsetAccountId: string, mapping: CsvColumnMapping) =>
    invoke<string>('import_csv_mapped', { path, targetAccountId, offsetAccountId, mapping }),
  listBudgets: () => invoke<BudgetStatus[]>('list_budgets'),
  upsertBudget: (id: string | null, accountId: string, monthlyLimit: string, rollover: boolean) =>
    invoke<string>('upsert_budget', { id, accountId, monthlyLimit, rollover }),
  deleteBudget: (id: string) => invoke<string>('delete_budget', { id }),
  listRecurringBills: () => invoke<RecurringBill[]>('list_recurring_bills'),
  upsertRecurringBill: (
    id: string | null, description: string, amount: string, cadenceDays: number,
    nextDueDate: string, category: string, isIncome: boolean,
  ) => invoke<string>('upsert_recurring_bill', { id, description, amount, cadenceDays, nextDueDate, category, isIncome }),
  deleteRecurringBill: (id: string) => invoke<string>('delete_recurring_bill', { id }),
  detectSubscriptions: () => invoke<DetectedSubscription[]>('detect_subscriptions'),
  setTransactionTags: (txId: string, tags: string[]) => invoke<string[]>('set_transaction_tags', { txId, tags }),
  bulkAddTag: (txIds: string[], tag: string) => invoke<string>('bulk_add_tag', { txIds, tag }),
  listTags: () => invoke<TagSummary[]>('list_tags'),
  listSpendingWatchlists: () => invoke<SpendingWatchlistStatus[]>('list_spending_watchlists'),
  upsertSpendingWatchlist: (
    id: string | null, name: string, tagFilter: string, accountId: string | null,
    payeePattern: string, monthlyCap: string, pinned: boolean,
  ) => invoke<string>('upsert_spending_watchlist', { id, name, tagFilter, accountId, payeePattern, monthlyCap, pinned }),
  deleteSpendingWatchlist: (id: string) => invoke<string>('delete_spending_watchlist', { id }),
  upsertGoal: (
    id: string | null, name: string, category: string, targetAmount: string,
    currentAmount: string, targetDate: string, priority: number, linkedAccountId: string | null,
  ) => invoke<string>('upsert_goal', { id, name, category, targetAmount, currentAmount, targetDate, priority, linkedAccountId }),
  deleteGoal: (id: string) => invoke<string>('delete_goal', { id }),
  listDebtItems: () => invoke<DebtItem[]>('list_debt_items'),
  upsertDebtItem: (
    id: string | null, name: string, balance: string, aprPct: number,
    minPayment: string, linkedAccountId: string | null,
  ) => invoke<string>('upsert_debt_item', { id, name, balance, aprPct, minPayment, linkedAccountId }),
  deleteDebtItem: (id: string) => invoke<string>('delete_debt_item', { id }),
  forecastCashflow: (daysAhead: number) => invoke<CashflowForecastPoint[]>('forecast_cashflow', { daysAhead }),
  listHoldings: () => invoke<Holding[]>('list_holdings'),
  getPortfolioAnalytics: () => invoke<PortfolioAnalytics>('get_portfolio_analytics'),
  getAdvancedPortfolioAnalytics: () => invoke<any>('get_advanced_portfolio_analytics'),
  syncSubaccountTaxBuckets: () => invoke<number>('sync_subaccount_tax_buckets'),
  optimizeTaxLotsSpecId: (ticker: string, sharesToSell: string, currentPrice: string) =>
    invoke<any[]>('optimize_tax_lots_spec_id', { ticker, sharesToSell, currentPrice }),
  generateRebalanceBasket: () => invoke<any[]>('generate_rebalance_basket'),
  importBrokerage1099bLotsCsv: (accountId: string, csvText: string) =>
    invoke<[number, number]>('import_brokerage_1099b_lots_csv', { accountId, csvText }),
  optimizeMultiYearRothLadder: (
    filingStatus: string,
    baseMagi: number,
    targetBracketCap: number,
    traditionalIraBalance: number,
    years: number,
  ) => invoke<any[]>('optimize_multi_year_roth_ladder', { filingStatus, baseMagi, targetBracketCap, traditionalIraBalance, years }),
  compareDebtVsInvest: (
    debtName: string,
    aprPct: number,
    isTaxDeductibleMortgage: boolean,
    marginalTaxRatePct: number,
    expectedPortfolioReturnPct: number,
    capGainsDragPct: number,
  ) => invoke<any>('compare_debt_vs_invest', { debtName, aprPct, isTaxDeductibleMortgage, marginalTaxRatePct, expectedPortfolioReturnPct, capGainsDragPct }),
  detectSubscriptionPriceHikes: () => invoke<[string, string, string][]>('detect_subscription_price_hikes'),
  getLedgerImbalanceCount: () => invoke<number>('get_ledger_imbalance_count'),
  listEntities: () => invoke<any[]>('list_entities'),
  upsertEntity: (record: { id: string; name: string; entity_type: string; ein_masked: string; notes: string }) =>
    invoke<void>('upsert_entity', { record }),
  deleteEntity: (id: string) => invoke<void>('delete_entity', { id }),
  assignAccountEntity: (accountId: string, entityId: string) =>
    invoke<void>('assign_account_entity', { accountId, entityId }),
  listTrustModels: () => invoke<any[]>('list_trust_models'),
  upsertTrustModel: (record: { id: string; trust_name: string; trust_type: string; initial_principal: string; annual_distribution_pct: number; grantor: string; notes: string }) =>
    invoke<void>('upsert_trust_model', { record }),
  deleteTrustModel: (id: string) => invoke<void>('delete_trust_model', { id }),
  listQsbsLots: () => invoke<any[]>('list_qsbs_lots'),
  upsertQsbsLot: (record: { id: string; issuer: string; acquired_date: string; cost_basis: string; shares: string; is_c_corp: boolean; notes: string }) =>
    invoke<void>('upsert_qsbs_lot', { record }),
  deleteQsbsLot: (id: string) => invoke<void>('delete_qsbs_lot', { id }),
  listBizVendors: () => invoke<any[]>('list_biz_vendors'),
  upsertBizVendor: (record: any) => invoke<void>('upsert_biz_vendor', { record }),
  deleteBizVendor: (id: string) => invoke<void>('delete_biz_vendor', { id }),
  listBizBills: () => invoke<any[]>('list_biz_bills'),
  upsertBizBill: (record: any) => invoke<void>('upsert_biz_bill', { record }),
  deleteBizBill: (id: string) => invoke<void>('delete_biz_bill', { id }),
  recordBizBillPayment: (payment: any) => invoke<void>('record_biz_bill_payment', { payment }),
  listBizProjects: () => invoke<any[]>('list_biz_projects'),
  upsertBizProject: (record: any) => invoke<void>('upsert_biz_project', { record }),
  deleteBizProject: (id: string) => invoke<void>('delete_biz_project', { id }),
  listBizTimeEntries: () => invoke<any[]>('list_biz_time_entries'),
  upsertBizTimeEntry: (record: any) => invoke<void>('upsert_biz_time_entry', { record }),
  deleteBizTimeEntry: (id: string) => invoke<void>('delete_biz_time_entry', { id }),
  listBizMileageLogs: () => invoke<any[]>('list_biz_mileage_logs'),
  upsertBizMileageLog: (record: any) => invoke<void>('upsert_biz_mileage_log', { record }),
  deleteBizMileageLog: (id: string) => invoke<void>('delete_biz_mileage_log', { id }),
  listBizContacts: () => invoke<any[]>('list_biz_contacts'),
  upsertBizContact: (record: any) => invoke<void>('upsert_biz_contact', { record }),
  deleteBizContact: (id: string) => invoke<void>('delete_biz_contact', { id }),
  listBizInteractions: () => invoke<any[]>('list_biz_interactions'),
  upsertBizInteraction: (record: any) => invoke<void>('upsert_biz_interaction', { record }),
  deleteBizInteraction: (id: string) => invoke<void>('delete_biz_interaction', { id }),
  listBizCatalogItems: () => invoke<any[]>('list_biz_catalog_items'),
  upsertBizCatalogItem: (record: any) => invoke<void>('upsert_biz_catalog_item', { record }),
  deleteBizCatalogItem: (id: string) => invoke<void>('delete_biz_catalog_item', { id }),
  getBizOperationsSummary: (cashOnHand: string) => invoke<any>('get_biz_operations_summary', { cashOnHand }),
  getPortfolioBenchmark: (horizon: string) => invoke<any>('get_portfolio_benchmark', { horizon }),
  simulateLifetimeTimeline: (input: any) => invoke<any>('simulate_lifetime_timeline', { input }),
  analyzeEtfOverlapAndFees: (holdings: Array<{ ticker: string; market_value: string }>) =>
    invoke<any>('analyze_etf_overlap_and_fees', { holdings }),
  getTlhReplacementPairs: (soldTicker: string) =>
    invoke<any>('get_tlh_replacement_pairs', { soldTicker }),
  evaluateCashSweepRules: (
    accounts: Array<[string, string]>,
    reserveFloor: string,
    targetTicker: string,
  ) => invoke<any>('evaluate_cash_sweep_rules', { accounts, reserveFloor, targetTicker }),
  getEstateTrustProjections: () => invoke<any>('get_estate_trust_projections'),
  getEntityPnlSummary: (grossRevenue: string, deductibleExpenses: string) =>
    invoke<any>('get_entity_pnl_summary', { grossRevenue, deductibleExpenses }),
  runMonteCarloAndWhatIf: (majorPurchase: string, marketCrashPct: number) =>
    invoke<any>('run_monte_carlo_and_what_if', { majorPurchase, marketCrashPct }),
  getQsbsAndWashSaleSummary: () => invoke<any>('get_qsbs_and_wash_sale_summary'),
  listWatchlist: () => invoke<WatchlistItem[]>('list_watchlist'),
  addWatchlistItem: (ticker: string, targetPrice: string, notes: string) => invoke<string>('add_watchlist_item', { ticker, targetPrice, notes }),
  listGoals: () => invoke<SavingsGoal[]>('list_goals'),
  compareDebts: (debts: { name: string; balance: number; apr_pct: number; min_payment: number }[], extraMonthly: number) => invoke<DebtPayoffComparison>('compare_debts', { debts, extraMonthly }),
  listScreenerResults: () => invoke<ScreenerResult[]>('list_screener_results'),
  runScreener: (weights?: { value_weight: number; quality_weight: number; momentum_weight: number; income_weight: number }) => invoke<ScreenerResult[]>('run_screener', { weights: weights ?? null }),
  generateAiThesis: (ticker: string, ollamaUrl: string, model: string) => invoke<AiThesisCard>('generate_ai_thesis', { ticker, ollamaUrl, model }),
  askAi: (question: string, history?: string | null, ollamaUrl?: string, model?: string) =>
    invoke<string>('ask_ai', { question, history: history ?? null, ollamaUrl: ollamaUrl ?? null, model: model ?? null }),
  findTlhOpportunities: () => invoke<TlhCandidate[]>('find_tlh_opportunities'),
  upsertAllocationTarget: (assetClass: string, targetPct: number) =>
    invoke<void>('upsert_allocation_target', { assetClass, targetPct }),
  deleteAllocationTarget: (assetClass: string) =>
    invoke<void>('delete_allocation_target', { assetClass }),
  upsertEstateDoc: (id: string | null, title: string, category: string, location: string, notes: string, verified: boolean) =>
    invoke<string>('upsert_estate_doc', { id, title, category, location, notes, verified }),
  deleteEstateDoc: (id: string) => invoke<void>('delete_estate_doc', { id }),
  simulateTrade: (req: { account_id: string; ticker: string; action: string; shares: string; price: string; estimated_magi_before: number; lot_method?: string | null; }) => invoke<PreTradeSimulation>('simulate_trade', { req }),
  commitTrade: (args: { accountId: string; ticker: string; assetClass: string; action: string; shares: string; price: string; }) => invoke<string>('commit_trade', args),
  runRetirement: (input: RetirementInput) => invoke<RetirementResult>('run_retirement', { input }),
  runHistoricalBacktest: (input: RetirementInput, options: BacktestOptions) =>
    invoke<BacktestResult>('run_historical_backtest', { input, options }),
  compareRetirementScenarios: (
    planALabel: string, planA: RetirementInput, optsA: BacktestOptions,
    planBLabel: string, planB: RetirementInput, optsB: BacktestOptions
  ) => invoke<ScenarioComparison>('compare_retirement_scenarios', { planALabel, planA, optsA, planBLabel, planB, optsB }),
  recordDailyNetWorthSnapshot: () => invoke<string>('record_daily_net_worth_snapshot'),
  listTaxLots: () => invoke<TaxLot[]>('list_tax_lots'),
  addTaxLot: (accountId: string, ticker: string, acquiredDate: string, shares: string, costBasisPerShare: string) =>
    invoke<string>('add_tax_lot', { accountId, ticker, acquiredDate, shares, costBasisPerShare }),
  deleteTaxLot: (id: string) => invoke<string>('delete_tax_lot', { id }),
  disposeTaxLots: (
    accountId: string, ticker: string, disposedDate: string, sharesToSell: string,
    salePrice: string, method: string, specificLotId: string | null
  ) => invoke<LotDisposalRecord[]>('dispose_tax_lots', { accountId, ticker, disposedDate, sharesToSell, salePrice, method, specificLotId }),
  listLotDisposals: (year: number | null) => invoke<LotDisposalRecord[]>('list_lot_disposals', { year }),
  getAnnualTaxSummary: (year: number) => invoke<AnnualTaxSummary>('get_annual_tax_summary', { year }),
  exportFinancialReport: (reportType: 'net_worth' | 'pnl' | 'tax', format: 'html' | 'csv', year: number, path: string) =>
    invoke<string>('export_financial_report', { reportType, format, year, path }),
  getCashFlowSankey: (months: number) => invoke<CashFlowSankey>('get_cash_flow_sankey', { months }),
  getPeriodComparison: (mode: 'mom' | 'yoy') => invoke<PeriodComparisonReport>('get_period_comparison', { mode }),
  setBudgetMode: (mode: 'flexible' | 'envelope') => invoke<string>('set_budget_mode', { mode }),
  getEnvelopeBudgetSummary: (month: string | null) => invoke<EnvelopeBudgetSummary>('get_envelope_budget_summary', { month }),
  claimSimpleFin: (setupToken: string) => invoke<string>('claim_simplefin', { setupToken }),
  syncSimpleFinNow: (daysBack: number) => invoke<{ message: string }>('sync_simplefin_now', { daysBack }),
  importGnuCash: (path: string, skipHidden: boolean, skipClosed: boolean) => invoke<{ message: string }>('import_gnucash', { path, skipHidden, skipClosed }),
  importStatement: (path: string, targetAccountId: string, offsetAccountId: string) => invoke<string>('import_statement', { path, targetAccountId, offsetAccountId }),
  previewStatementImport: (
    path: string,
    targetAccountId: string,
    csvMapping: CsvColumnMapping | null,
    dateFrom?: string | null,
    dateTo?: string | null,
  ) =>
    invoke<StatementImportPreview>('preview_statement_import', {
      path,
      targetAccountId,
      csvMapping,
      dateFrom: dateFrom || null,
      dateTo: dateTo || null,
    }),
  commitStatementImport: (targetAccountId: string, offsetAccountId: string, decisions: StatementImportDecision[]) =>
    invoke<StatementImportCommitResult>('commit_statement_import', { targetAccountId, offsetAccountId, decisions }),
  clearDatabase: () => invoke<string>('clear_database'),
  loadDemoData: () => invoke<string>('load_demo_data'),
  createStarterAccounts: () => invoke<string>('create_starter_accounts'),
  listEstateDocs: () => invoke<EstateDocument[]>('list_estate_docs'),
  exportIceBinder: (path: string) => invoke<string>('export_ice_binder', { path }),
  exportCsv: (path: string) => invoke<string>('export_csv', { path }),
  runBackup: (dir: string) => invoke<string>('run_backup', { dir }),
  updateQuotes: (provider: string) => invoke<string>('update_quotes', { provider }),
  listTickers: () => invoke<TickerRecord[]>('list_tickers'),
  upsertTicker: (ticker: TickerRecord) => invoke<TickerRecord>('upsert_ticker', { ticker }),
  setTickerManualPrice: (symbol: string, price: string, manualOverride: boolean) =>
    invoke<TickerRecord>('set_ticker_manual_price', { symbol, price, manualOverride }),
  deleteTicker: (symbol: string) => invoke<void>('delete_ticker', { symbol }),
  listTickerPriceHistory: (symbol: string, limit?: number) =>
    invoke<TickerPricePoint[]>('list_ticker_price_history', { symbol, limit: limit ?? 60 }),
  getQuoteSettings: () => invoke<QuoteSettings>('get_quote_settings'),
  saveQuoteSettings: (settings: QuoteSettings) => invoke<QuoteSettings>('save_quote_settings', { settings }),
  testSingleQuote: (symbol: string, exchange?: string | null, settingsOverride?: QuoteSettings | null) =>
    invoke<QuoteFetchResult>('test_single_quote', {
      symbol,
      exchange: exchange || null,
      settingsOverride: settingsOverride || null,
    }),
  refreshQuotesReport: (providerOverride?: string | null, respectManualOverride?: boolean) =>
    invoke<QuoteRefreshReport>('refresh_quotes_report', {
      providerOverride: providerOverride || null,
      respectManualOverride: respectManualOverride ?? true,
    }),
  pickFile: async (title: string) => { const res = await open({ title, multiple: false }); return typeof res === 'string' ? res : null; },
  pickFolder: async (title: string) => { const res = await open({ title, directory: true, multiple: false }); return typeof res === 'string' ? res : null; },
  saveFile: async (title: string, defaultPath: string) => (await save({ title, defaultPath })) ?? null,
  getAppVersion: () => invoke<string>('get_app_version'),
  inspectStatementMetadata: (path: string) => invoke<OfxAccountMetadata>('inspect_statement_metadata', { path }),
  setAccountEndingBalance: (accountId: string, targetBalance: string, asOfDate: string | null, isRawOfxSign: boolean) =>
    invoke<string | null>('set_account_ending_balance', { accountId, targetBalance, asOfDate, isRawOfxSign }),
  syncInvestmentPortfolios: () => invoke<number>('sync_investment_portfolios'),
  getInvestmentRollups: () => invoke<AccountInvestmentRollup[]>('get_investment_rollups'),
  upsertHolding: (p: { accountId: string; ticker: string; assetClass: string; sector: string; shares: string; costBasis: string; currentPrice: string; expenseRatioPct: number; dividendYieldPct: number }) =>
    invoke<string>('upsert_holding', { accountId: p.accountId, ticker: p.ticker, assetClass: p.assetClass, sector: p.sector, shares: p.shares, costBasis: p.costBasis, currentPrice: p.currentPrice, expenseRatioPct: p.expenseRatioPct, dividendYieldPct: p.dividendYieldPct }),
  updateHolding: (p: { id: string; accountId: string; ticker: string; assetClass: string; sector: string; shares: string; costBasis: string; currentPrice: string; expenseRatioPct: number; dividendYieldPct: number }) =>
    invoke<string>('update_holding', { id: p.id, accountId: p.accountId, ticker: p.ticker, assetClass: p.assetClass, sector: p.sector, shares: p.shares, costBasis: p.costBasis, currentPrice: p.currentPrice, expenseRatioPct: p.expenseRatioPct, dividendYieldPct: p.dividendYieldPct }),
  deleteHolding: (id: string) => invoke<string>('delete_holding', { id }),
  upsertMarketSnapshot: (p: { ticker: string; name: string; sector: string; price: string; forwardPe: number; fcfYieldPct: number; dividendYieldPct: number }) =>
    invoke<string>('upsert_market_snapshot', { ticker: p.ticker, name: p.name, sector: p.sector, price: p.price, forwardPe: p.forwardPe, fcfYieldPct: p.fcfYieldPct, dividendYieldPct: p.dividendYieldPct }),
  deleteMarketSnapshot: (ticker: string) => invoke<string>('delete_market_snapshot', { ticker }),
  syncScreenerFromTickers: () => invoke<number>('sync_screener_from_tickers'),
  scanAccountIssues: () => invoke<AccountIssue[]>('scan_account_issues'),
  mergeAccounts: (sourceId: string, targetId: string) => invoke<number>('merge_accounts', { sourceId, targetId }),
  listSimpleFinMappings: () => invoke<SimpleFinMapping[]>('list_simplefin_mappings'),
  upsertSimpleFinMapping: (externalId: string, externalName: string, externalOrg: string, localAccountId: string | null) =>
    invoke<void>('upsert_simplefin_mapping', { externalId, externalName, externalOrg, localAccountId }),
  deleteSimpleFinMapping: (externalId: string) => invoke<void>('delete_simplefin_mapping', { externalId }),
  listCustomCategories: () => invoke<CustomCategory[]>('list_custom_categories'),
  upsertCustomCategory: (name: string, kind: string) => invoke<CustomCategory>('upsert_custom_category', { name, kind }),
  deleteCustomCategory: (id: string) => invoke<void>('delete_custom_category', { id }),
  attachReceipt: (transactionId: string, sourcePath: string, useOllama: boolean, ollamaUrl?: string, ollamaModel?: string) =>
    invoke<ReceiptAttachment>('attach_receipt', { transactionId, sourcePath, useOllama, ollamaUrl: ollamaUrl ?? null, ollamaModel: ollamaModel ?? null }),
  listReceipts: (transactionId?: string | null) => invoke<ReceiptAttachment[]>('list_receipts', { transactionId: transactionId ?? null }),
  deleteReceipt: (id: string) => invoke<void>('delete_receipt', { id }),
  listInsurancePolicies: () => invoke<InsurancePolicy[]>('list_insurance_policies'),
  upsertInsurancePolicy: (policy: InsurancePolicy) => invoke<string>('upsert_insurance_policy', { policy }),
  deleteInsurancePolicy: (id: string) => invoke<void>('delete_insurance_policy', { id }),
  checkInsuranceCoverageGaps: () => invoke<CoverageGapWarning[]>('check_insurance_coverage_gaps'),
  listAlertRules: () => invoke<AlertRule[]>('list_alert_rules'),
  upsertAlertRule: (id: string | null, ruleType: string, threshold: string, enabled: boolean, label: string) =>
    invoke<string>('upsert_alert_rule', { id, ruleType, threshold, enabled, label }),
  deleteAlertRule: (id: string) => invoke<void>('delete_alert_rule', { id }),
  exportBillsIcs: (path: string) => invoke<string>('export_bills_ics', { path }),
  listFxRates: () => invoke<FxRateRow[]>('list_fx_rates'),
  upsertFxRate: (currency: string, usdRate: number) => invoke<void>('upsert_fx_rate', { currency, usdRate }),
  refreshFxRates: () => invoke<number>('refresh_fx_rates'),
  isVaultLocked: () => invoke<boolean>('is_vault_locked'),
  setVaultPassphrase: (passphrase: string) => invoke<void>('set_vault_passphrase', { passphrase }),
  verifyVaultPassphrase: (passphrase: string) => invoke<boolean>('verify_vault_passphrase', { passphrase }),
  lockVault: () => invoke<boolean>('lock_vault'),
  clearVaultPassphrase: (currentPassphrase?: string | null) =>
    invoke<void>('clear_vault_passphrase', { currentPassphrase: currentPassphrase ?? null }),
  restoreBackup: (path: string) => invoke<string>('restore_backup', { path }),
  unreconcileSplits: (accountId: string, splitIds: string[]) =>
    invoke<string>('unreconcile_splits', { accountId, splitIds }),
  unreconcileTransaction: (transactionId: string) =>
    invoke<string>('unreconcile_transaction', { transactionId }),
  listReconciliationSessions: (accountId?: string | null) =>
    invoke<ReconciliationSession[]>('list_reconciliation_sessions', { accountId: accountId ?? null }),
  recordInvestmentTrade: (req: InvestmentTradeRequest) =>
    invoke<InvestmentTradeResult>('record_investment_trade', { req }),
  syncAccountLedgerToHoldings: (accountId: string) =>
    invoke<string>('sync_account_ledger_to_holdings', { accountId }),
  repairSelfCancelingBrokerageSplits: () =>
    invoke<number>('repair_self_canceling_brokerage_splits'),
  upsertRecurringBillFull: (
    id: string | null, description: string, amount: string, cadenceDays: number,
    nextDueDate: string, category: string, isIncome: boolean,
    fromAccountId?: string | null, categoryAccountId?: string | null, autoPost?: boolean
  ) => invoke<string>('upsert_recurring_bill_full', {
    id, description, amount, cadenceDays, nextDueDate, category, isIncome,
    fromAccountId: fromAccountId ?? null,
    categoryAccountId: categoryAccountId ?? null,
    autoPost: autoPost ?? false,
  }),
  processDueRecurringBills: () => invoke<number>('process_due_recurring_bills'),
  exportAdvisorHtmlSnapshot: (path: string) => invoke<string>('export_advisor_html_snapshot', { path }),
  calculateMortgageRefi: (input: MortgageRefiInput) => invoke<MortgageRefiResult>('calculate_mortgage_refi', { input }),
  calculateRentVsBuy: (input: RentVsBuyInput) => invoke<RentVsBuyResult>('calculate_rent_vs_buy', { input }),
  getAiConfig: () => invoke<AiConfig>('get_ai_config'),
  saveAiConfig: (config: AiConfig) => invoke<void>('save_ai_config', { config }),
  testAiConnection: (config: AiConfig) => invoke<AiTestResult>('test_ai_connection', { config }),
  listAiModels: (config: AiConfig) => invoke<string[]>('list_ai_models', { config }),
  listStandardCategories: () => invoke<[string, string][]>('list_standard_categories'),
  suggestAiCategories: (items: AiCategoryInput[], allowAutoCreate?: boolean, forceOffline?: boolean) =>
    invoke<AiCategorySuggestion[]>('suggest_ai_categories', { items, allowAutoCreate, forceOffline }),
  applyAiCategories: (contextAccountId: string | null, items: AiCategoryApplyItem[]) =>
    invoke<AiCategoryApplyResult>('apply_ai_categories', { contextAccountId, items }),
  listDashboards: () => invoke<DashboardRecord[]>('list_dashboards'),
  upsertDashboard: (id: string | null, name: string, isDefault: boolean) =>
    invoke<string>('upsert_dashboard', { id, name, isDefault }),
  deleteDashboard: (id: string) => invoke<void>('delete_dashboard', { id }),
  upsertDashboardWidget: (widget: DashboardWidgetRecord) =>
    invoke<string>('upsert_dashboard_widget', { widget }),
  deleteDashboardWidget: (widgetId: string) => invoke<void>('delete_dashboard_widget', { widgetId }),
  resetDashboardWidgets: (dashboardId: string) => invoke<void>('reset_dashboard_widgets', { dashboardId }),

  upsertBudgetWithPeriod: (id: string | null, accountId: string, monthlyLimit: string, rollover: boolean, period: string) =>
    invoke<string>('upsert_budget_with_period', { id, accountId, monthlyLimit, rollover, period }),
  listSubscriptionTrackers: () => invoke<SubscriptionTracker[]>('list_subscription_trackers'),
  upsertSubscriptionTracker: (
    id: string | null, name: string, amount: string, cadenceDays: number,
    nextRenewalDate: string, status: string, cancelUrl: string, notes: string, lastPrice?: string | null
  ) => invoke<string>('upsert_subscription_tracker', {
    id, name, amount, cadenceDays, nextRenewalDate, status, cancelUrl, notes, lastPrice: lastPrice ?? null
  }),
  deleteSubscriptionTracker: (id: string) => invoke<void>('delete_subscription_tracker', { id }),
  listSinkingFunds: () => invoke<SinkingFund[]>('list_sinking_funds'),
  upsertSinkingFund: (
    id: string | null, name: string, targetAmount: string, currentSaved: string,
    targetDate: string, category: string, linkedAccountId?: string | null
  ) => invoke<string>('upsert_sinking_fund', {
    id, name, targetAmount, currentSaved, targetDate, category, linkedAccountId: linkedAccountId ?? null
  }),
  deleteSinkingFund: (id: string) => invoke<void>('delete_sinking_fund', { id }),
  getSafeToSpend: () => invoke<SafeToSpendSummary>('get_safe_to_spend'),
  getCashFlowCalendar: (year: number, month: number) => invoke<CalendarDay[]>('get_cash_flow_calendar', { year, month }),
  getMerchantAnalytics: (months?: number) => invoke<MerchantAnalytics[]>('get_merchant_analytics', { months: months ?? 12 }),
  getHouseholdSummary: () => invoke<HouseholdSummary>('get_household_summary'),
  listAccountMatchCandidates: (accountId: string, limit?: number) =>
    invoke<LedgerAccountCandidate[]>('list_account_match_candidates', { accountId, limit: limit ?? 150 }),
  importReceiptToLedger: (
    sourcePath: string, accountId: string, categoryAccountId: string,
    date: string, merchant: string, amount: string, notes: string
  ) => invoke<ReceiptAttachment>('import_receipt_to_ledger', {
    sourcePath, accountId, categoryAccountId, date, merchant, amount, notes
  }),
  runBudgetHealthAudit: () => invoke<BudgetHealthAudit>('run_budget_health_audit'),
  deleteWatchlistItem: (id: string) => invoke<void>('delete_watchlist_item', { id }),
  detectAnomalies: () => invoke<ActionItem[]>('detect_anomalies'),
  dismissActionAlert: (alertKey: string) => invoke<void>('dismiss_action_alert', { alertKey }),
  clearDismissedActionAlerts: () => invoke<number>('clear_dismissed_action_alerts'),
  listDismissedActionAlerts: () => invoke<string[]>('list_dismissed_action_alerts'),
  exportEncryptedBackup: (path: string, passphrase: string) =>
    invoke<string>('export_encrypted_backup', { path, passphrase }),
  restoreEncryptedBackup: (path: string, passphrase: string) =>
    invoke<string>('restore_encrypted_backup', { path, passphrase }),
  extractReceiptPreview: (sourcePath: string) =>
    invoke<ExtractedReceipt>('extract_receipt_preview', { sourcePath }),
  getMonthlyCashflowBars: (months?: number) =>
    invoke<MonthlyCashflowBar[]>('get_monthly_cashflow_bars', { months: months ?? 12 }),
  getNetWorthAttribution: () =>
    invoke<NetWorthAttribution>('get_net_worth_attribution'),
  projectDividends: () =>
    invoke<DividendProjectionRow[]>('project_dividends'),
  listFxRateHistory: (currency?: string | null) =>
    invoke<[string, string, number][]>('list_fx_rate_history', { currency: currency ?? null }),
  exportForm8949: (year: number, format: 'csv' | 'html', path: string) =>
    invoke<string>('export_form_8949', { year, format, path }),
  refreshScreenerTechnicals: () =>
    invoke<number>('refresh_screener_technicals'),
  getBudgetMode: () =>
    invoke<string>('get_budget_mode'),
  listPropertyAssets: () => invoke<PropertyAsset[]>('list_property_assets'),
  upsertPropertyAsset: (asset: PropertyAsset) => invoke<PropertyAsset>('upsert_property_asset', { asset }),
  deletePropertyAsset: (id: string) => invoke<void>('delete_property_asset', { id }),
  listPropertyValuations: (propertyId: string) => invoke<PropertyValuation[]>('list_property_valuations', { propertyId }),
  recordPropertyValuation: (propertyId: string, valuationDate: string, value: string, source: string, notes: string) =>
    invoke<PropertyValuation>('record_property_valuation', { propertyId, valuationDate, value, source, notes }),
  listPropertyMaintenance: (propertyId?: string | null) =>
    invoke<PropertyMaintenanceLog[]>('list_property_maintenance', { propertyId: propertyId ?? null }),
  addPropertyMaintenance: (log: PropertyMaintenanceLog) => invoke<PropertyMaintenanceLog>('add_property_maintenance', { log }),
  deletePropertyMaintenance: (id: string) => invoke<void>('delete_property_maintenance', { id }),
  runDynamicPropertyPricing: (propertyId?: string | null, asOfDate?: string | null, marketIndexDeltaPct?: string | null) =>
    invoke<DynamicValuationResult[]>('run_dynamic_property_pricing', {
      propertyId: propertyId ?? null,
      asOfDate: asOfDate ?? null,
      marketIndexDeltaPct: marketIndexDeltaPct ?? null,
    }),
  getPropertySummary: () => invoke<PropertySummary>('get_property_summary'),
  syncPropertiesFromLedgerAccounts: () => invoke<PropertyLedgerSyncResult>('sync_properties_from_ledger_accounts'),
  listBizCustomers: () => invoke<BizCustomer[]>('list_biz_customers'),
  upsertBizCustomer: (customer: BizCustomer) => invoke<BizCustomer>('upsert_biz_customer', { customer }),
  deleteBizCustomer: (id: string) => invoke<void>('delete_biz_customer', { id }),
  listBizLeads: () => invoke<BizLead[]>('list_biz_leads'),
  upsertBizLead: (lead: BizLead) => invoke<BizLead>('upsert_biz_lead', { lead }),
  deleteBizLead: (id: string) => invoke<void>('delete_biz_lead', { id }),
  convertBizLeadToCustomer: (leadId: string) => invoke<BizCustomer>('convert_biz_lead_to_customer', { leadId }),
  listBizQuotes: () => invoke<BizQuote[]>('list_biz_quotes'),
  upsertBizQuote: (quote: BizQuote) => invoke<BizQuote>('upsert_biz_quote', { quote }),
  deleteBizQuote: (id: string) => invoke<void>('delete_biz_quote', { id }),
  convertBizQuoteToInvoice: (quoteId: string, dueDate: string) =>
    invoke<BizInvoice>('convert_biz_quote_to_invoice', { quoteId, dueDate }),
  listBizInvoices: () => invoke<BizInvoice[]>('list_biz_invoices'),
  upsertBizInvoice: (invoice: BizInvoice) => invoke<BizInvoice>('upsert_biz_invoice', { invoice }),
  deleteBizInvoice: (id: string) => invoke<void>('delete_biz_invoice', { id }),
  recordBizInvoicePayment: (
    invoiceId: string,
    paymentAmount: string,
    paymentDate: string,
    depositAccountId?: string | null,
    revenueAccountId?: string | null
  ) =>
    invoke<BizInvoice>('record_biz_invoice_payment', {
      invoiceId,
      paymentAmount,
      paymentDate,
      depositAccountId: depositAccountId ?? null,
      revenueAccountId: revenueAccountId ?? null,
    }),
  getBusinessSummary: () => invoke<BusinessSummary>('get_business_summary'),
  importPositionsCsv: (path: string, targetAccountId: string) =>
    invoke<CsvPositionsImportResult>('import_positions_csv', { path, targetAccountId }),
  previewPositionsReconcile: (path: string, targetAccountId: string) =>
    invoke<PositionsReconcilePreview>('preview_positions_reconcile', { path, targetAccountId }),
  applyPositionsReconcile: (
    targetAccountId: string,
    statementDate: string,
    statementTotalValue: string,
    itemsToApply: PositionsReconcileApplyItem[],
    holdingIdsToRemove: string[],
  ) =>
    invoke<PositionsReconcileResult>('apply_positions_reconcile', {
      targetAccountId,
      statementDate,
      statementTotalValue,
      itemsToApply,
      holdingIdsToRemove,
    }),
  reconcileTransactionsForAccount: (
    accountId: string,
    txIds: string[],
    statementDate: string | null,
    endingBalance: string | null,
  ) =>
    invoke<string>('reconcile_transactions_for_account', {
      accountId,
      txIds,
      statementDate,
      endingBalance,
    }),
  installPredefinedFirmRules: () => invoke<number>('install_predefined_firm_rules'),
  generateAiRulesFromCsv: (path: string, descCol: number) =>
    invoke<number>('generate_ai_rules_from_csv', { path, descCol }),

  // v1.8.0: Smart Rules full (regex + amount range + split template)
  upsertSmartRuleFull: (
    id: string | null,
    pattern: string,
    normalizedPayee: string,
    targetAccountId: string,
    priority: number,
    isRegex: boolean,
    minAmount: string | null,
    maxAmount: string | null,
    splitTemplate: SplitTemplateLine[]
  ) =>
    invoke<string>('upsert_smart_rule_full', {
      id,
      pattern,
      normalizedPayee,
      targetAccountId,
      priority,
      isRegex,
      minAmount,
      maxAmount,
      splitTemplate,
    }),

  // v1.8.0: Property benchmarks & ledger sync
  listPropertyBenchmarks: () =>
    invoke<
      {
        cache_key: string;
        source: string;
        region_or_segment: string;
        index_value: string;
        yoy_change_pct: string;
        as_of_date: string;
        fetched_at: string;
        is_live: boolean;
      }[]
    >('list_property_benchmarks'),
  fetchPropertyBenchmarks: () =>
    invoke<
      {
        cache_key: string;
        source: string;
        region_or_segment: string;
        index_value: string;
        yoy_change_pct: string;
        as_of_date: string;
        fetched_at: string;
        is_live: boolean;
      }[]
    >('fetch_property_benchmarks'),
  syncPropertyValueToLedger: (propertyId: string) =>
    invoke<string>('sync_property_value_to_ledger', { propertyId }),

  // v1.8.0: Business Print/HTML, Recurring Invoices, P&L
  renderBizInvoiceHtml: (invoiceId: string, issuerName: string) =>
    invoke<string>('render_biz_invoice_html', { invoiceId, issuerName }),
  renderBizQuoteHtml: (quoteId: string, issuerName: string) =>
    invoke<string>('render_biz_quote_html', { quoteId, issuerName }),
  listBizRecurringInvoices: () =>
    invoke<
      {
        id: string;
        customer_id: string;
        customer_name: string;
        title: string;
        cadence_days: number;
        next_issue_date: string;
        tax_rate_pct: string;
        discount_amount: string;
        notes: string;
        items: BizLineItem[];
        active: boolean;
        last_generated_date: string | null;
      }[]
    >('list_biz_recurring_invoices'),
  upsertBizRecurringInvoice: (rec: {
    id: string;
    customer_id: string;
    customer_name: string;
    title: string;
    cadence_days: number;
    next_issue_date: string;
    tax_rate_pct: string;
    discount_amount: string;
    notes: string;
    items: BizLineItem[];
    active: boolean;
    last_generated_date: string | null;
  }) =>
    invoke<unknown>('upsert_biz_recurring_invoice', { rec }),
  deleteBizRecurringInvoice: (id: string) =>
    invoke<void>('delete_biz_recurring_invoice', { id }),
  runDueBizRecurringInvoices: (asOfDate?: string | null) =>
    invoke<BizInvoice[]>('run_due_biz_recurring_invoices', { asOfDate: asOfDate ?? null }),
  getBusinessPnlReport: (year: number) =>
    invoke<{
      year: number;
      invoiced_revenue: string;
      collected_revenue: string;
      outstanding_ar: string;
      total_expenses: string;
      net_profit: string;
      expense_lines: { category: string; schedule_c_line: string; amount: string }[];
    }>('get_business_pnl_report', { year }),

  // v1.8.0: Household Sync & Mobile Companion Snapshot
  pushSyncSnapshot: (syncDir: string, passphrase: string, deviceName: string) =>
    invoke<{
      device_name: string;
      exported_at: string;
      schema_version: number;
      tx_count: number;
      account_count: number;
      net_worth: string;
      snapshot_file: string;
    }>('push_sync_snapshot', { syncDir, passphrase, deviceName }),
  inspectSyncSnapshot: (syncDir: string) =>
    invoke<{
      device_name: string;
      exported_at: string;
      schema_version: number;
      tx_count: number;
      account_count: number;
      net_worth: string;
      snapshot_file: string;
    } | null>('inspect_sync_snapshot', { syncDir }),
  pullSyncSnapshot: (syncDir: string, passphrase: string) =>
    invoke<string>('pull_sync_snapshot', { syncDir, passphrase }),
  exportMobileCompanionHtml: (path: string) =>
    invoke<string>('export_mobile_companion_html', { path }),

  // v1.9.0 Property Rental & Schedule E
  listPropertyRentalEntries: (propertyId?: string | null) =>
    invoke<PropertyRentalEntry[]>('list_property_rental_entries', { propertyId: propertyId ?? null }),
  addPropertyRentalEntry: (entry: PropertyRentalEntry) =>
    invoke<PropertyRentalEntry>('add_property_rental_entry', { entry }),
  deletePropertyRentalEntry: (id: string) =>
    invoke<void>('delete_property_rental_entry', { id }),
  getScheduleEReport: (year: number) =>
    invoke<ScheduleEReport>('get_schedule_e_report', { year }),
  // v2.5.5 Phase 1 Property Upgrades
  updatePropertyMaintenance: (log: PropertyMaintenanceLog) =>
    invoke<PropertyMaintenanceLog>('update_property_maintenance', { log }),
  updatePropertyRentalEntry: (entry: PropertyRentalEntry) =>
    invoke<PropertyRentalEntry>('update_property_rental_entry', { entry }),
  postPropertyMaintenanceToLedger: (
    maintenanceId: string,
    fundingAccountId: string,
    categoryAccountId?: string | null,
  ) =>
    invoke<string>('post_property_maintenance_to_ledger', {
      maintenanceId,
      fundingAccountId,
      categoryAccountId: categoryAccountId ?? null,
    }),
  postPropertyRentalToLedger: (
    entryId: string,
    bankAccountId: string,
    categoryAccountId?: string | null,
  ) =>
    invoke<string>('post_property_rental_to_ledger', {
      entryId,
      bankAccountId,
      categoryAccountId: categoryAccountId ?? null,
    }),
  getUnifiedScheduleEReport: (year: number) =>
    invoke<ScheduleEReport>('get_unified_schedule_e_report', { year }),
  exportScheduleECsv: (year: number) =>
    invoke<string>('export_schedule_e_csv', { year }),
  getPropertyLtvPmiStatus: (propertyId: string) =>
    invoke<PropertyLtvPmiStatus>('get_property_ltv_pmi_status', { propertyId }),

  // v1.9.0 Business Partial Payments & AR Aging
  listBizInvoicePayments: (invoiceId: string) =>
    invoke<InvoicePayment[]>('list_biz_invoice_payments', { invoiceId }),
  deleteBizInvoicePayment: (paymentId: string) =>
    invoke<BizInvoice>('delete_biz_invoice_payment', { paymentId }),
  getBizArAging: (asOfDate?: string | null) =>
    invoke<ArAgingReport>('get_biz_ar_aging', { asOfDate: asOfDate ?? null }),
  getTaxPrepPacketHtml: (year: number) =>
    invoke<string>('get_tax_prep_packet_html', { year }),
  exportTaxPrepPacketHtml: (year: number, path: string) =>
    invoke<string>('export_tax_prep_packet_html', { year, path }),

  // v1.10.0 Social Security, 529, Portfolio Risk, Beneficiaries, Inherited IRA, Paycheck Allocator & Audit Log
  analyzeSocialSecurity: (input: SocialSecurityInput) =>
    invoke<SocialSecurityAnalysis>('analyze_social_security', { input }),
  analyzeEducation529: (input: Education529Input) =>
    invoke<Education529Result>('analyze_education_529', { input }),
  modelInheritedIra10Yr: (input: InheritedIraInput) =>
    invoke<InheritedIraComparison>('model_inherited_ira_10yr', { input }),
  getPortfolioRiskAnalysis: () =>
    invoke<PortfolioRiskAnalysis>('get_portfolio_risk_analysis'),
  listBeneficiaryDesignations: () =>
    invoke<BeneficiaryDesignation[]>('list_beneficiary_designations'),
  upsertBeneficiaryDesignation: (
    accountId: string,
    primaryBeneficiary: string,
    primaryPct: number,
    contingentBeneficiary: string,
    contingentPct: number,
    perStirpes: boolean,
    notes: string,
  ) =>
    invoke<void>('upsert_beneficiary_designation', {
      accountId,
      primaryBeneficiary,
      primaryPct,
      contingentBeneficiary,
      contingentPct,
      perStirpes,
      notes,
    }),
  listPaycheckAllocations: () =>
    invoke<PaycheckAllocationRule[]>('list_paycheck_allocations'),
  upsertPaycheckAllocation: (rule: PaycheckAllocationRule) =>
    invoke<string>('upsert_paycheck_allocation', { rule }),
  deletePaycheckAllocation: (id: string) =>
    invoke<void>('delete_paycheck_allocation', { id }),
  runPaycheckAllocation: (grossPaycheck: string, description?: string | null) =>
    invoke<PaycheckAllocationResult>('run_paycheck_allocation', {
      grossPaycheck,
      description: description ?? null,
    }),
  listLedgerAuditLog: (search?: string | null, actionFilter?: string | null, limit?: number) =>
    invoke<LedgerAuditEntry[]>('list_ledger_audit_log', {
      search: search ?? null,
      actionFilter: actionFilter ?? null,
      limit: limit ?? 150,
    }),
  exportBeancount: (path: string) => invoke<string>('export_beancount', { path }),
  exportLedgerAuditCsv: (path: string) => invoke<string>('export_ledger_audit_csv', { path }),
  getSpendExplorerSummary: (mode: 'mom' | 'yoy', excludeTags: string[]) =>
    invoke<SpendExplorerSummary>('get_spend_explorer_summary', { mode, excludeTags }),
  computeHouseholdSettlement: (
    partnerA: string,
    partnerB: string,
    partnerASharePct: string,
    monthPrefix?: string | null,
    sharedTag: string = 'joint'
  ) =>
    invoke<PartnerSettlementResult>('compute_household_settlement', {
      partnerA,
      partnerB,
      partnerASharePct,
      monthPrefix: monthPrefix ?? null,
      sharedTag,
    }),

  // v2.0.0: Equity Compensation, HSA Vault, Charitable/DAF/QCD, FI Tracker, Card ROI & Sweeps
  listEquityGrants: () => invoke<EquityGrant[]>('list_equity_grants'),
  upsertEquityGrant: (grant: EquityGrant) => invoke<string>('upsert_equity_grant', { grant }),
  deleteEquityGrant: (id: string) => invoke<void>('delete_equity_grant', { id }),
  analyzeEquityComp: (filingStatus: string) => invoke<EquityCompAnalysis>('analyze_equity_comp', { filingStatus }),

  listHsaReceipts: () => invoke<HsaReceipt[]>('list_hsa_receipts'),
  upsertHsaReceipt: (receipt: HsaReceipt) => invoke<string>('upsert_hsa_receipt', { receipt }),
  deleteHsaReceipt: (id: string) => invoke<void>('delete_hsa_receipt', { id }),
  projectHsaVault: (input: HsaVaultInput) => invoke<HsaVaultProjection>('project_hsa_vault', { input }),

  listCharitableGifts: () => invoke<CharitableGift[]>('list_charitable_gifts'),
  upsertCharitableGift: (gift: CharitableGift) => invoke<string>('upsert_charitable_gift', { gift }),
  deleteCharitableGift: (id: string) => invoke<void>('delete_charitable_gift', { id }),
  analyzeCharitablePlan: (input: CharitablePlanInput) => invoke<CharitablePlanResult>('analyze_charitable_plan', { input }),

  getFiLiveBaseline: () => invoke<FiLiveBaseline>('get_fi_live_baseline'),
  analyzeFiTracker: (input: FiTrackerInput) => invoke<FiTrackerResult>('analyze_fi_tracker', { input }),

  listCreditCardProfiles: () => invoke<CreditCardProfile[]>('list_credit_card_profiles'),
  upsertCreditCardProfile: (profile: CreditCardProfile) => invoke<string>('upsert_credit_card_profile', { profile }),
  deleteCreditCardProfile: (id: string) => invoke<void>('delete_credit_card_profile', { id }),
  evaluateCreditCardRoi: () => invoke<CreditCardRoiItem[]>('evaluate_credit_card_roi'),

  listSweepRules: () => invoke<SweepRule[]>('list_sweep_rules'),
  upsertSweepRule: (rule: SweepRule) => invoke<string>('upsert_sweep_rule', { rule }),
  deleteSweepRule: (id: string) => invoke<void>('delete_sweep_rule', { id }),
  evaluateSweepRules: () => invoke<SweepRuleEvaluation[]>('evaluate_sweep_rules'),
  executeSweepRule: (ruleId: string) => invoke<string>('execute_sweep_rule', { ruleId }),

  simulateWealthFlight: (input: FlightSimInput) => invoke<FlightSimResult>('simulate_wealth_flight', { input }),
  getPortfolioXray: () => invoke<PortfolioXRayResult>('get_portfolio_xray'),
  getCashflowRadar: () => invoke<CashFlowRadarResult>('get_cashflow_radar'),
  analyzeTaxAlpha: (input: TaxAlphaInput) => invoke<TaxAlphaResult>('analyze_tax_alpha', { input }),
  getNetWorthWaterfall: () => invoke<NetWorthWaterfallResult>('get_net_worth_waterfall'),
};

export interface LifeEvent {
  id: string;
  name: string;
  start_year_offset: number;
  duration_years: number;
  one_time_cost: number;
  annual_income_delta: number;
  annual_spending_delta: number;
  market_shock_pct: number;
}

export interface FlightSimInput {
  current_age: number;
  retirement_age: number;
  horizon_years: number;
  starting_net_worth: number;
  annual_income: number;
  annual_spending: number;
  expected_return_pct: number;
  volatility_pct: number;
  inflation_pct: number;
  fi_target_multiple: number;
  events: LifeEvent[];
}

export interface FlightSimPoint {
  year_offset: number;
  age: number;
  baseline_p50: number;
  scenario_p10: number;
  scenario_p50: number;
  scenario_p90: number;
  active_events: string[];
}

export interface FlightSimResult {
  fi_target: number;
  baseline_fi_year_offset: number | null;
  scenario_fi_year_offset: number | null;
  fi_date_delta_years: number | null;
  baseline_terminal_p50: number;
  scenario_terminal_p10: number;
  scenario_terminal_p50: number;
  scenario_terminal_p90: number;
  points: FlightSimPoint[];
}

export interface TreemapHolding {
  symbol: string;
  name: string;
  asset_class: string;
  tax_bucket: string;
  market_value: number;
  cost_basis: number;
  unrealized_gain: number;
  gain_pct: number;
  weight_pct: number;
}

export interface RebalanceOrder {
  symbol: string;
  asset_class: string;
  tax_bucket: string;
  action: string;
  amount: number;
  estimated_tax_impact: number;
  rationale: string;
}

export interface PortfolioXRayResult {
  total_value: number;
  total_unrealized_gain: number;
  holdings: TreemapHolding[];
  rebalance_orders: RebalanceOrder[];
  estimated_total_tax_drag: number;
}

export interface SubscriptionVampire {
  merchant: string;
  monthly_cost: number;
  annual_cost: number;
  occurrences: number;
  price_hike_pct: number | null;
  flag: string;
}

export interface CashFlowRadarResult {
  liquid_cash: number;
  monthly_current_burn: number;
  monthly_lean_burn: number;
  runway_months_current: number;
  runway_months_lean: number;
  no_spend_streak_days: number;
  total_monthly_subscriptions: number;
  total_annual_subscriptions: number;
  vampires: SubscriptionVampire[];
}

export interface TaxAlphaInput {
  filing_status: string;
  taxable_ordinary_income: number;
  ytd_realized_st_gain: number;
  ytd_realized_lt_gain: number;
  tlh_harvestable_loss: number;
  k401_contributed: number;
  hsa_contributed: number;
  ira_contributed: number;
  daf_contributed: number;
  tax_year: number;
}

export interface TaxAlphaChecklistItem {
  id: string;
  title: string;
  category: string;
  status: string;
  dollar_impact: number;
  detail: string;
}

export interface TaxAlphaResult {
  ltcg_0_pct_headroom: number;
  ltcg_15_pct_headroom: number;
  roth_conversion_headroom: number;
  total_estimated_tax_alpha: number;
  items: TaxAlphaChecklistItem[];
}

export interface WaterfallStep {
  label: string;
  amount: number;
  step_type: string;
}

export interface MilestoneTrophy {
  id: string;
  title: string;
  target_value: number;
  unlocked: boolean;
  progress_pct: number;
}

export interface NetWorthWaterfallResult {
  starting_net_worth: number;
  ending_net_worth: number;
  steps: WaterfallStep[];
  trophies: MilestoneTrophy[];
}

export interface PropertyRentalEntry {
  id: string;
  property_id: string;
  property_name: string;
  entry_date: string;
  kind: string;
  schedule_e_line: string;
  amount: string;
  description: string;
  transaction_id?: string | null;
  unit_id?: string | null;
  receipt_id?: string | null;
}

export interface ScheduleELineTotal {
  line: string;
  amount: string;
}

export interface PropertyScheduleESummary {
  property_id: string;
  property_name: string;
  total_rents: string;
  total_expenses: string;
  net_rental_income: string;
  lines: ScheduleELineTotal[];
}

export interface ScheduleEReport {
  year: number;
  total_rents: string;
  total_expenses: string;
  net_rental_income: string;
  properties: PropertyScheduleESummary[];
}

export interface InvoicePayment {
  id: string;
  invoice_id: string;
  payment_date: string;
  amount: string;
  method: string;
  notes: string;
}

export interface ArAgingBucket {
  bucket: string;
  invoice_count: number;
  total_due: string;
}

export interface ArAgingInvoiceRow {
  invoice_id: string;
  invoice_number: string;
  customer_name: string;
  issue_date: string;
  due_date: string;
  status: string;
  total: string;
  amount_paid: string;
  balance_due: string;
  days_past_due: number;
  bucket: string;
}

export interface ArAgingReport {
  as_of_date: string;
  total_outstanding: string;
  buckets: ArAgingBucket[];
  invoices: ArAgingInvoiceRow[];
}

export interface SocialSecurityInput {
  spouse_a_age: number;
  spouse_a_fra_pia_monthly: number;
  spouse_b_age: number;
  spouse_b_fra_pia_monthly: number;
  fra_age: number;
  cola_pct: number;
  discount_rate_pct: number;
  life_expectancy_a: number;
  life_expectancy_b: number;
  other_retirement_income: number;
  filing_status_mfj: boolean;
}

export interface SocialSecurityPairOutcome {
  age_a: number;
  age_b: number;
  monthly_a_at_claim: number;
  monthly_b_at_claim: number;
  combined_monthly_initial: number;
  survivor_monthly_benefit: number;
  lifetime_nominal: number;
  lifetime_pv: number;
}

export interface SocialSecurityBreakeven {
  label: string;
  early_age: number;
  delayed_age: number;
  breakeven_age: number | null;
  monthly_early: number;
  monthly_delayed: number;
}

export interface SocialSecurityAnalysis {
  grid: SocialSecurityPairOutcome[];
  optimal_pv: SocialSecurityPairOutcome;
  optimal_nominal: SocialSecurityPairOutcome;
  breakevens: SocialSecurityBreakeven[];
  roth_window_years: number;
  annual_ss_at_optimal_pv: number;
  provisional_income_at_optimal_pv: number;
  ss_taxable_pct_est: number;
  irmaa_tier1_headroom: number;
}

export interface Education529Child {
  name: string;
  current_age: number;
  college_start_age: number;
  years_in_college: number;
  current_balance: number;
  monthly_contribution: number;
  annual_tuition_today: number;
  account_opened_years_ago: number;
  prior_roth_rollovers: number;
}

export interface Education529Input {
  children: Education529Child[];
  expected_return_pct: number;
  tuition_inflation_pct: number;
  state_tax_rate_pct: number;
  annual_state_deduction_cap: number;
  annual_roth_ira_limit: number;
}

export interface Education529YearPoint {
  child_age: number;
  start_balance: number;
  contribution: number;
  tuition_draw: number;
  end_balance: number;
  roth_rollover_eligible: boolean;
}

export interface Education529ChildResult {
  name: string;
  current_age: number;
  years_to_college: number;
  projected_balance_at_college: number;
  projected_total_college_cost: number;
  projected_ending_surplus: number;
  funding_coverage_pct: number;
  annual_state_tax_savings: number;
  secure2_years_until_15yr_rule: number;
  secure2_remaining_lifetime_cap: number;
  secure2_max_rollover_from_surplus: number;
  estimated_rollover_years: number;
  schedule: Education529YearPoint[];
}

export interface Education529Result {
  children: Education529ChildResult[];
  total_current_balance: number;
  total_projected_college_cost: number;
  total_projected_surplus: number;
  total_annual_state_tax_savings: number;
  total_secure2_roth_capacity: number;
}

export interface InheritedIraInput {
  account_balance: number;
  expected_return_pct: number;
  heir_marginal_rate_pct: number;
  heir_peak_earning_years_remaining: number;
  heir_post_peak_rate_pct: number;
  decedent_had_begun_rmds: boolean;
  is_roth_ira: boolean;
}

export interface InheritedIraYearRow {
  year: number;
  start_balance: number;
  level_distribution: number;
  level_tax: number;
  lump_sum_distribution: number;
  lump_sum_tax: number;
  smart_distribution: number;
  smart_tax: number;
}

export interface InheritedIraComparison {
  level_total_tax: number;
  level_after_tax_wealth: number;
  year10_cliff_total_tax: number;
  year10_cliff_after_tax_wealth: number;
  smart_bracket_total_tax: number;
  smart_bracket_after_tax_wealth: number;
  tax_savings_smart_vs_cliff: number;
  schedule: InheritedIraYearRow[];
}

export interface GeographyExposure {
  region: string;
  market_value: string;
  weight_pct: number;
}

export interface OverlapWarning {
  severity: string;
  title: string;
  tickers: string[];
  combined_weight_pct: number;
  detail: string;
}

export interface CorrelationMatrix {
  tickers: string[];
  matrix: number[][];
  data_source: string;
}

export interface DrawdownStressTest {
  scenario: string;
  description: string;
  estimated_drawdown_pct: number;
  estimated_loss_usd: string;
  post_shock_value: string;
  worst_hit_ticker: string;
}

export interface PortfolioRiskAnalysis {
  total_market_value: string;
  top_5_concentration_pct: number;
  effective_holdings_count: number;
  geography_breakdown: GeographyExposure[];
  overlap_warnings: OverlapWarning[];
  correlation_matrix: CorrelationMatrix;
  stress_tests: DrawdownStressTest[];
}

export interface BeneficiaryDesignation {
  account_id: string;
  account_name: string;
  account_type: string;
  tax_bucket: string;
  balance: string;
  primary_beneficiary: string;
  primary_pct: number;
  contingent_beneficiary: string;
  contingent_pct: number;
  per_stirpes: boolean;
  notes: string;
  updated_at: string;
}

export interface PaycheckAllocationRule {
  id: string;
  name: string;
  match_pattern: string;
  target_kind: string;
  target_id: string;
  target_label: string;
  pct_or_fixed: string;
  amount_or_pct: string;
  active: boolean;
}

export interface PaycheckAllocationApplied {
  rule_name: string;
  target_kind: string;
  target_label: string;
  allocated_amount: string;
}

export interface PaycheckAllocationResult {
  gross_paycheck: string;
  total_allocated: string;
  remainder: string;
  applied: PaycheckAllocationApplied[];
}

export interface LedgerAuditEntry {
  id: string;
  created_at: string;
  action: string;
  entity_type: string;
  entity_id: string;
  summary: string;
  details_json: string;
}

export interface EquityGrant {
  id: string;
  account_id: string;
  company: string;
  ticker: string;
  grant_type: string;
  grant_date: string;
  total_shares: string;
  vested_shares: string;
  strike_price: string;
  current_fmv: string;
  vest_cadence_months: number;
  next_vest_date: string;
  shares_per_vest: string;
  supplemental_withholding_pct: number;
  marginal_tax_pct: number;
  notes: string;
}
export interface EquityVestEvent {
  company: string;
  ticker: string;
  grant_type: string;
  vest_date: string;
  shares: number;
  gross_value: number;
  supplemental_withheld: number;
  est_marginal_tax: number;
  tax_gap: number;
}
export interface EquityCompAnalysis {
  total_vested_value: number;
  total_unvested_value: number;
  total_equity_value: number;
  next_12m_vest_value: number;
  next_12m_tax_gap: number;
  iso_amt_spread_total: number;
  iso_amt_exemption_mfj: number;
  iso_amt_headroom_mfj: number;
  concentration_pct: number;
  concentration_alert: string | null;
  upcoming_vests: EquityVestEvent[];
}

export interface HsaReceipt {
  id: string;
  service_date: string;
  provider: string;
  category: string;
  amount: string;
  reimbursed: boolean;
  reimbursed_date: string;
  receipt_ref: string;
  notes: string;
  created_at: string;
}
export interface HsaVaultInput {
  current_hsa_balance: number;
  annual_contribution: number;
  expected_return_pct: number;
  marginal_tax_pct: number;
  unreimbursed_receipts_total: number;
  reimbursed_receipts_total: number;
  annual_new_unreimbursed_medical: number;
  years: number;
}
export interface HsaYearPoint {
  year: number;
  hsa_balance: number;
  shoebox_banked_receipts: number;
  tax_free_headroom: number;
}
export interface HsaVaultProjection {
  current_shoebox_banked: number;
  projected_hsa_balance: number;
  projected_shoebox_receipts: number;
  est_triple_tax_alpha_saved: number;
  schedule: HsaYearPoint[];
}

export interface CharitableGift {
  id: string;
  gift_date: string;
  recipient: string;
  vehicle: string;
  ticker: string;
  shares: string;
  fair_market_value: string;
  cost_basis: string;
  tax_year: number;
  notes: string;
}
export interface CharitablePlanInput {
  filing_status: string;
  marginal_tax_pct: number;
  ltcg_tax_pct: number;
  annual_giving_target: number;
  other_itemized_deductions: number;
  appreciated_stock_fmv: number;
  appreciated_stock_basis: number;
  bunching_years: number;
  age: number;
  annual_rmd: number;
  qcd_amount: number;
}
export interface CharitablePlanResult {
  standard_deduction: number;
  annual_itemized_total: number;
  annual_itemized_benefit: number;
  daf_bunched_gift: number;
  daf_bunched_itemized_total: number;
  daf_bunching_tax_saved_over_cycle: number;
  capital_gains_avoided_via_stock: number;
  qcd_eligible: boolean;
  qcd_annual_limit: number;
  qcd_rmd_offset: number;
  qcd_agi_tax_saved: number;
  recommendation: string;
}

export interface FiLiveBaseline {
  trailing_12m_spend: string;
  trailing_12m_income: string;
  annual_savings: string;
  savings_rate_pct: number;
  liquid_investable_net_worth: string;
  hsa_balance: string;
}
export interface FiTrackerInput {
  liquid_investable_net_worth: number;
  annual_spending: number;
  annual_income: number;
  swr_pct: number;
  expected_real_return_pct: number;
  current_age: number;
  target_retirement_age: number;
}
export interface FiSensitivityRow {
  label: string;
  savings_rate_pct: number;
  annual_savings: number;
  years_to_regular_fi: number;
}
export interface FiTrackerResult {
  lean_fi_number: number;
  regular_fi_number: number;
  fat_fi_number: number;
  coast_fi_number: number;
  lean_fi_pct: number;
  regular_fi_pct: number;
  fat_fi_pct: number;
  coast_fi_pct: number;
  coast_fi_reached: boolean;
  current_annual_savings: number;
  current_savings_rate_pct: number;
  years_to_regular_fi: number;
  sensitivity: FiSensitivityRow[];
}

export interface CreditCardProfile {
  id: string;
  account_id: string;
  card_name: string;
  issuer: string;
  annual_fee: string;
  statement_credits_used: string;
  base_rate_pct: number;
  dining_rate_pct: number;
  travel_rate_pct: number;
  grocery_rate_pct: number;
  point_value_cents: number;
  notes: string;
}
export interface CreditCardRoiItem {
  profile: CreditCardProfile;
  trailing_12m_spend: string;
  dining_spend: string;
  travel_spend: string;
  grocery_spend: string;
  base_spend: string;
  est_rewards_value: string;
  net_annual_value: string;
  effective_return_pct: number;
  verdict: string;
}
export interface SweepRule {
  id: string;
  name: string;
  source_account_id: string;
  target_account_id: string;
  threshold_balance: string;
  sweep_pct: number;
  min_sweep_amount: string;
  active: boolean;
  last_run_at: string;
}
export interface SweepRuleEvaluation {
  rule: SweepRule;
  source_account_name: string;
  target_account_name: string;
  current_source_balance: string;
  excess_above_threshold: string;
  recommended_sweep: string;
  ready_to_sweep: boolean;
}

let globalPrivacyMode = false;
export function setPrivacyModeEnabled(v: boolean) {
  globalPrivacyMode = v;
}

export function fmtUsdRaw(v: string | number | null | undefined): string {
  const n = Number(v ?? 0);
  if (!Number.isFinite(n)) return '$0.00';
  return n.toLocaleString('en-US', { style: 'currency', currency: 'USD' });
}

export function fmtUsd(v: string | number | null | undefined): string {
  if (globalPrivacyMode) return '$•••••';
  return fmtUsdRaw(v);
}

// --- v2.3.0 Backlog Engines ---
export const v23Api = {
  analyzeEstimatedTax: (input: any) => invoke<any>('analyze_estimated_tax_cmd', { input }),
  analyzeMagiCliffs: (input: any) => invoke<any>('analyze_magi_cliffs_cmd', { input }),
  optimizeAssetLocation: (holdings: any[]) => invoke<any>('optimize_asset_location_cmd', { holdings }),
  auditTaxReturnVsLedger: (input: any) => invoke<any>('audit_tax_return_vs_ledger_cmd', { input }),
  analyzeAlternativeAssets: (items: any[]) => invoke<any>('analyze_alternative_assets_cmd', { items }),
  analyzeOptionsWheelAndYoc: (trades: any[], dividends: any[]) =>
    invoke<any>('analyze_options_wheel_and_yoc_cmd', { trades, dividends }),
  summarizeReimbursements: (items: any[]) => invoke<any>('summarize_reimbursements_cmd', { items }),
  computeZeroBasedEnvelopes: (monthlyIncome: number, items: any[]) =>
    invoke<any>('compute_zero_based_envelopes_cmd', { monthlyIncome, items }),
  analyzeRealEstateProForma: (input: any) => invoke<any>('analyze_real_estate_pro_forma_cmd', { input }),
  analyzeSoloBusinessBridge: (input: any) => invoke<any>('analyze_solo_business_bridge_cmd', { input }),
  generateExecutiveWealthMemo: (input: any) => invoke<any>('generate_executive_wealth_memo_cmd', { input }),
  buildCpaClosingBinder: (input: any) => invoke<any>('build_cpa_closing_binder_cmd', { input }),
};

// --- v2.5.4 Priority 6 Types ---
export interface CategoryVelocityRow {
  account_id: string;
  category: string;
  current_amount: string;
  prior_amount: string;
  delta_amount: string;
  delta_pct: number;
  monthly_sparkline: [string, string][];
}

export interface MerchantYtdRow {
  merchant: string;
  ytd_spent: string;
  total_12m_spent: string;
  visit_count: number;
  avg_ticket: string;
  velocity_pct: number;
  top_category: string;
  last_date: string;
  monthly_trend: [string, string][];
}

export interface SpendExplorerSummary {
  mode: string;
  current_label: string;
  prior_label: string;
  exclude_tags: string[];
  excluded_tx_count: number;
  excluded_total: string;
  total_current: string;
  total_prior: string;
  categories: CategoryVelocityRow[];
  merchants: MerchantYtdRow[];
}

export interface PartnerSettlementResult {
  partner_a_label: string;
  partner_b_label: string;
  partner_a_paid_joint: string;
  partner_b_paid_joint: string;
  joint_account_paid: string;
  total_joint_spend: string;
  partner_a_share_pct: string;
  partner_a_fair_share: string;
  partner_b_fair_share: string;
  settlement_direction: string;
  settlement_amount: string;
  tagged_shared_count: number;
}

export type BackendTlsMode = 'verify-full' | 'verify-ca' | 'require';

export type BackendConfig =
  | { engine: 'sqlite'; path: string | null }
  | {
      engine: 'postgres';
      host: string;
      port: number;
      database: string;
      username: string;
      tls_mode: BackendTlsMode;
      ca_cert_path: string | null;
      connect_timeout_secs: number;
    };

export interface BackendStatus {
  engine: string;
  display_label: string;
  host?: string | null;
  port?: number | null;
  database?: string | null;
  path?: string | null;
  tls_active: boolean;
  connected: boolean;
  needs_reconnect?: boolean;
  reconnect_count?: number;
  is_first_run?: boolean;
  warning?: string | null;
}

export interface DbCheckReport {
  engine: string;
  server_version: string;
  encoding: string;
  tls_active: boolean;
  can_create_temp_table: boolean;
  latency_ms: number;
}

export interface TableMigrationCount {
  table: string;
  source_rows: number;
  target_rows: number;
}

export interface MigrationReport {
  tables_copied: TableMigrationCount[];
  total_rows_copied: number;
  source_backup_path: string | null;
  imbalance_count_source: number;
  imbalance_count_target: number;
  verified: boolean;
}

export const getBackendConfig = () => invoke<BackendConfig>('get_backend_config');
export const getBackendStatus = () => invoke<BackendStatus>('get_backend_status');
export const testHostedDbConnection = (args: {
  host: string;
  port: number;
  database: string;
  username: string;
  password: string;
  tlsMode: BackendTlsMode;
  caCertPath: string | null;
  connectTimeoutSecs: number;
}) => invoke<DbCheckReport>('test_hosted_db_connection', args);
export const configureBackend = (config: BackendConfig, password: string | null) =>
  invoke<BackendStatus>('configure_backend', { config, password });
export const migrateDatabaseBackend = (
  target: BackendConfig,
  password: string | null,
  forceOverwrite: boolean,
) => invoke<MigrationReport>('migrate_database_backend', { target, password, forceOverwrite });
