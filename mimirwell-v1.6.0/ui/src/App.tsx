import React, { useEffect, useRef, useState } from 'react';
import { AiSettingsPanel } from './components/AiSettingsPanel';
import { TickerQuotesPanel } from './components/TickerQuotesPanel';
import { HoldingsManagerPanel } from './components/HoldingsManagerPanel';
import { ScreenerDossierPanel } from './components/ScreenerDossierPanel';
import { AccountOrganizerModal } from './components/AccountOrganizerModal';
import { ReceiptsPanel } from './components/ReceiptsPanel';
import { SpendingInsightsPanel } from './components/SpendingInsightsPanel';
import { AiCategorizeModal } from './components/AiCategorizeModal';
import { CustomDashboardPanel } from './components/CustomDashboardPanel';
import { DonutChart, MonteCarloConeChart } from './components/Charts';
import {
  api, fmtUsd, AccountTreeNode, AiThesisCard, AnnualTaxSummary, BudgetStatus, CashflowForecastPoint, DebtItem, DetectedSubscription, RecurringBill, SpendingWatchlistStatus, TagSummary,
  CommandCenterSummary, DebtPayoffComparison, EstateDocument, Holding, PortfolioAnalytics,
  PreTradeSimulation, RetirementInput, RetirementResult, SavingsGoal, ScreenerResult,
  Account, RegisterRow, SplitInput, CsvPreview, CsvColumnMapping, WatchlistItem, SmartRule, SmartRuleMatchPreview, ProposedRule
, StatementImportPreview, StatementImportDecision, AiCategorySuggestion, TaxLot, LotDisposalRecord, CashFlowSankey, PeriodComparisonReport, EnvelopeBudgetSummary, BacktestOptions, ScenarioComparison, OfxAccountMetadata, AccountInvestmentRollup, LedgerAccountCandidate,
  SimpleFinMapping, CustomCategory, ReceiptAttachment, InsurancePolicy, CoverageGapWarning,
  AlertRule, FxRateRow, MortgageRefiInput, MortgageRefiResult, RentVsBuyInput, RentVsBuyResult, TlhCandidate } from './api';

type Hub = 'command' | 'cash' | 'portfolio' | 'goals' | 'retirement' | 'vault';

export default function App() {
  const [hub, setHub] = useState<Hub>('command');
  const [toast, setToast] = useState<string | null>(null);
  const [ownerFilter, setOwnerFilter] = useState('All');

  const [summary, setSummary] = useState<CommandCenterSummary | null>(null);
  const [collapsedIds, setCollapsedIds] = useState<Record<string, boolean>>({});
  const [aiQuestion, setAiQuestion] = useState('');
  const [aiMessages, setAiMessages] = useState<{ role: 'user' | 'assistant'; text: string }[]>([]);
  const [aiBusy, setAiBusy] = useState(false);
  const [theme, setTheme] = useState<'dark' | 'light'>(() => (localStorage.getItem('mimirwell_theme') === 'light' ? 'light' : 'dark'));
  const [cmdPaletteOpen, setCmdPaletteOpen] = useState(false);
  const [cmdQuery, setCmdQuery] = useState('');

  const [cashTab, setCashTab] = useState<'register' | 'rules' | 'budgets' | 'watchlists' | 'forecast' | 'sankey' | 'receipts' | 'insights'>('register');
  const [reviewOnly, setReviewOnly] = useState(false);
  const [aiCatModalOpen, setAiCatModalOpen] = useState(false);
  const [stmtAiSuggestions, setStmtAiSuggestions] = useState<Record<number, AiCategorySuggestion>>({});
  const [stmtAiBusy, setStmtAiBusy] = useState(false);
  const [stmtAiProgress, setStmtAiProgress] = useState<{ done: number; total: number; label: string } | null>(null);
  const stmtAiCancelRef = useRef(false);
  const [stmtRowOverrides, setStmtRowOverrides] = useState<
    Record<number, { offsetAccountId: string; createName: string; createType: string }>
  >({});
  const [standardCategories, setStandardCategories] = useState<[string, string][]>([]);
  const [stmtQuickAcct, setStmtQuickAcct] = useState<{
    rowIndex: number;
    name: string;
    accountType: string;
    assetCategory: string;
  } | null>(null);

  useEffect(() => {
    api.listStandardCategories().then(setStandardCategories).catch(() => {});
  }, []);
  const [selectedTxIds, setSelectedTxIds] = useState<Record<string, boolean>>({});
  const [bulkCatAcctId, setBulkCatAcctId] = useState('');
  const [bulkPayeeName, setBulkPayeeName] = useState('');
  const [smartRules, setSmartRules] = useState<SmartRule[]>([]);
  const [ruleEditId, setRuleEditId] = useState<string | null>(null);
  const [rulePattern, setRulePattern] = useState('');
  const [ruleNormalizedPayee, setRuleNormalizedPayee] = useState('');
  const [ruleTargetAcctId, setRuleTargetAcctId] = useState('');
  const [rulePriority, setRulePriority] = useState(100);
  const [rulePreview, setRulePreview] = useState<SmartRuleMatchPreview[]>([]);
  const [proposedRules, setProposedRules] = useState<ProposedRule[]>([]);
  const [tree, setTree] = useState<AccountTreeNode[]>([]);
  const [includeHiddenAccts, setIncludeHiddenAccts] = useState(false);
  const [selectedAcctId, setSelectedAcctId] = useState<string | null>(null);
  const [includeSubAccts, setIncludeSubAccts] = useState(true);
  const [search, setSearch] = useState('');
  const [registerRows, setRegisterRows] = useState<RegisterRow[]>([]);
  const [registerSortAsc, setRegisterSortAsc] = useState(false);
  const [registerSortCol, setRegisterSortCol] = useState<'date' | 'description' | 'amount'>('date');
  const [registerPage, setRegisterPage] = useState(0);
  const [vaultSection, setVaultSection] = useState<'all' | 'imports' | 'backups' | 'estate' | 'system'>('all');
  const [encBackupPass, setEncBackupPass] = useState('');
  const [encRestorePass, setEncRestorePass] = useState('');
  const [expandedTxId, setExpandedTxId] = useState<string | null>(null);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [confirmDeleteTxId, setConfirmDeleteTxId] = useState<string | null>(null);
  const [acctEditor, setAcctEditor] = useState<Account | null>(null);
  const [reconcileOpen, setReconcileOpen] = useState(false);
  const [reconcileTarget, setReconcileTarget] = useState('');
  const [reconcileChecked, setReconcileChecked] = useState<Record<string, boolean>>({});
  const [csvPreview, setCsvPreview] = useState<CsvPreview | null>(null);
  const [csvMap, setCsvMap] = useState<CsvColumnMapping>({
    date_col: 0,
    desc_col: 1,
    amount_col: 2,
    debit_col: null,
    credit_col: null,
    memo_col: null,
    negate_amount: false,
    has_header: true,
  });
  const [csvSplitCols, setCsvSplitCols] = useState(false);
  const [txEditor, setTxEditor] = useState<{
    mode: 'create' | 'edit';
    id?: string;
    fitid?: string | null;
    date: string;
    description: string;
    splits: SplitInput[];
  } | null>(null);
  const [budgets, setBudgets] = useState<BudgetStatus[]>([]);
  const [recurringBills, setRecurringBills] = useState<RecurringBill[]>([]);
  const [detectedSubs, setDetectedSubs] = useState<DetectedSubscription[]>([]);
  const [tags, setTags] = useState<TagSummary[]>([]);
  const [spendingWatchlists, setSpendingWatchlists] = useState<SpendingWatchlistStatus[]>([]);
  const [debtItems, setDebtItems] = useState<DebtItem[]>([]);

  // Bulk & inline tag state
  const [bulkTagInput, setBulkTagInput] = useState('');
  const [txTagDraft, setTxTagDraft] = useState<Record<string, string>>({});

  // Budget editor state
  const [budEditId, setBudEditId] = useState<string | null>(null);
  const [budAcctId, setBudAcctId] = useState('');
  const [budLimit, setBudLimit] = useState('500');
  const [budRollover, setBudRollover] = useState(true);

  // Recurring bill editor state
  const [billEditId, setBillEditId] = useState<string | null>(null);
  const [billDesc, setBillDesc] = useState('');
  const [billAmt, setBillAmt] = useState('50.00');
  const [billCadence, setBillCadence] = useState(30);
  const [billDue, setBillDue] = useState(() => new Date().toISOString().slice(0, 10));
  const [billCat, setBillCat] = useState('Subscriptions');
  const [billIsIncome, setBillIsIncome] = useState(false);

  // Spending watchlist editor state
  const [wlEditId, setWlEditId] = useState<string | null>(null);
  const [wlName, setWlName] = useState('');
  const [wlTag, setWlTag] = useState('');
  const [wlAcctId, setWlAcctId] = useState('');
  const [wlPayee, setWlPayee] = useState('');
  const [wlCap, setWlCap] = useState('500');
  const [wlPinned, setWlPinned] = useState(true);

  // Goal editor state
  const [goalEditId, setGoalEditId] = useState<string | null>(null);
  const [goalName, setGoalName] = useState('');
  const [goalCat, setGoalCat] = useState('Savings');
  const [goalTarget, setGoalTarget] = useState('10000');
  const [goalCurrent, setGoalCurrent] = useState('0');
  const [goalDate, setGoalDate] = useState('2027-12-31');
  const [goalPriority, setGoalPriority] = useState(1);
  const [goalLinkedAcct, setGoalLinkedAcct] = useState('');

  // Debt item editor state
  const [debtEditId, setDebtEditId] = useState<string | null>(null);
  const [debtName, setDebtName] = useState('');
  const [debtBal, setDebtBal] = useState('5000');
  const [debtApr, setDebtApr] = useState('6.5');
  const [debtMinPay, setDebtMinPay] = useState('150');
  const [debtLinkedAcct, setDebtLinkedAcct] = useState('');
  const [forecast, setForecast] = useState<CashflowForecastPoint[]>([]);

  const [portTab, setPortTab] = useState<'screener' | 'holdings' | 'ledger' | 'tickers' | 'allocation' | 'taxlots' | 'watchlist' | 'simulator'>('screener');
  const [portLedgerAcctId, setPortLedgerAcctId] = useState<string>('');
  const [portLedgerRows, setPortLedgerRows] = useState<RegisterRow[]>([]);
  const [portLedgerLoading, setPortLedgerLoading] = useState(false);
  const [tradeAction, setTradeAction] = useState<'BUY' | 'SELL' | 'DIVIDEND' | 'REINVEST' | 'FEE'>('BUY');
  const [tradeTicker, setTradeTicker] = useState('VTI');
  const [tradeShares, setTradeShares] = useState('1');
  const [tradePrice, setTradePrice] = useState('290.00');
  const [tradeFee, setTradeFee] = useState('0');
  const [tradeDate, setTradeDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [tradeOffsetAcct, setTradeOffsetAcct] = useState('');
  const [tradeMemo, setTradeMemo] = useState('');
  const [tradeBusy, setTradeBusy] = useState(false);
  const [billFromAcctId, setBillFromAcctId] = useState('');
  const [billCatAcctId, setBillCatAcctId] = useState('');
  const [billAutoPost, setBillAutoPost] = useState(false);
  const [regDatePreset, setRegDatePreset] = useState<'all' | '3m' | '6m' | '9m' | 'custom'>('all');
  const [regDateFrom, setRegDateFrom] = useState('');
  const [regDateTo, setRegDateTo] = useState('');
  const [stmtDatePreset, setStmtDatePreset] = useState<'all' | '3m' | '6m' | '9m' | 'custom'>('all');
  const [stmtDateFrom, setStmtDateFrom] = useState('');
  const [stmtDateTo, setStmtDateTo] = useState('');

  const computeMonthsAgoIso = (months: number) => {
    const d = new Date();
    d.setMonth(d.getMonth() - months);
    return d.toISOString().slice(0, 10);
  };
  const applyRegDatePreset = (preset: 'all' | '3m' | '6m' | '9m' | 'custom') => {
    setRegDatePreset(preset);
    const today = new Date().toISOString().slice(0, 10);
    if (preset === 'all') { setRegDateFrom(''); setRegDateTo(''); }
    else if (preset === '3m') { setRegDateFrom(computeMonthsAgoIso(3)); setRegDateTo(today); }
    else if (preset === '6m') { setRegDateFrom(computeMonthsAgoIso(6)); setRegDateTo(today); }
    else if (preset === '9m') { setRegDateFrom(computeMonthsAgoIso(9)); setRegDateTo(today); }
  };
  const applyStmtDatePreset = (preset: 'all' | '3m' | '6m' | '9m' | 'custom') => {
    setStmtDatePreset(preset);
    const today = new Date().toISOString().slice(0, 10);
    if (preset === 'all') { setStmtDateFrom(''); setStmtDateTo(''); }
    else if (preset === '3m') { setStmtDateFrom(computeMonthsAgoIso(3)); setStmtDateTo(today); }
    else if (preset === '6m') { setStmtDateFrom(computeMonthsAgoIso(6)); setStmtDateTo(today); }
    else if (preset === '9m') { setStmtDateFrom(computeMonthsAgoIso(9)); setStmtDateTo(today); }
  };
  const [holdings, setHoldings] = useState<Holding[]>([]);
  const [analytics, setAnalytics] = useState<PortfolioAnalytics | null>(null);
  const [screener, setScreener] = useState<ScreenerResult[]>([]);
  const [watchlist, setWatchlist] = useState<WatchlistItem[]>([]);
  const [selectedThesis, setSelectedThesis] = useState<AiThesisCard | null>(null);
  const [ollamaUrl, setOllamaUrl] = useState('http://localhost:11434');
  const [ollamaModel, setOllamaModel] = useState('gemma4:12b');
  const [wlTicker, setWlTicker] = useState('');
  const [wlTarget, setWlTarget] = useState('');
  const [wlNotes, setWlNotes] = useState('');

  const [simAcct, setSimAcct] = useState('taxable_brok');
  const [simTicker, setSimTicker] = useState('SCHD');
  const [simAction, setSimAction] = useState('BUY');
  const [simShares, setSimShares] = useState('100');
  const [simPrice, setSimPrice] = useState('84.20');
  const [simMagi, setSimMagi] = useState(145000);
  const [simOut, setSimOut] = useState<PreTradeSimulation | null>(null);

  const [goals, setGoals] = useState<SavingsGoal[]>([]);
  const [extraDebtPay, setExtraDebtPay] = useState(500);
  const [debtCmp, setDebtCmp] = useState<DebtPayoffComparison | null>(null);

  const [retInput, setRetInput] = useState<RetirementInput>({
    spouse_a_age: 57, spouse_b_age: 55, spouse_a_ss_age: 67, spouse_b_ss_age: 67,
    spouse_a_ss_annual: 34000, spouse_b_ss_annual: 26000,
    taxable_balance: 335000, traditional_balance: 685000, roth_balance: 195000,
    annual_spending: 88000, healthcare_bridge_annual: 16000,
    part_time_income_annual: 24000, part_time_years: 4, expected_return_pct: 6.5, inflation_pct: 2.5,
    life_event_year_offset: 2, life_event_delta: -25000,
  });
  const [retOut, setRetOut] = useState<RetirementResult | null>(null);

  const [gncPath, setGncPath] = useState('');
  const [stmtPath, setStmtPath] = useState('');
  const [stmtTargetAcct, setStmtTargetAcct] = useState('');
  const [stmtOffsetAcct, setStmtOffsetAcct] = useState('');
  const [stmtImportPreview, setStmtImportPreview] = useState<StatementImportPreview | null>(null);
  const [stmtManualMatches, setStmtManualMatches] = useState<Record<number, string>>({});
  const [stmtMatchCandidates, setStmtMatchCandidates] = useState<LedgerAccountCandidate[]>([]);
  const [stmtImportActions, setStmtImportActions] = useState<Record<number, 'import' | 'match' | 'skip'>>({});
  const [stmtImportBusy, setStmtImportBusy] = useState(false);
  const [stmtImportNote, setStmtImportNote] = useState<string | null>(null);
  // v1.2.0 Tier 2 state
  const [taxLots, setTaxLots] = useState<TaxLot[]>([]);
  const [lotDisposals, setLotDisposals] = useState<LotDisposalRecord[]>([]);
  const [lotAcctId, setLotAcctId] = useState('');
  const [lotTicker, setLotTicker] = useState('VTI');
  const [lotDate, setLotDate] = useState('2025-01-15');
  const [lotShares, setLotShares] = useState('10');
  const [lotBasis, setLotBasis] = useState('250.00');
  const [sellAcctId, setSellAcctId] = useState('');
  const [sellTicker, setSellTicker] = useState('VTI');
  const [sellDate, setSellDate] = useState('2026-12-11');
  const [sellShares, setSellShares] = useState('5');
  const [sellPrice, setSellPrice] = useState('290.00');
  const [sellMethod, setSellMethod] = useState<'fifo' | 'lifo' | 'hifo' | 'mintax' | 'specific_id'>('fifo');
  const [sellLotId, setSellLotId] = useState('');
  const [tlhCandidates, setTlhCandidates] = useState<TlhCandidate[]>([]);
  const [annualTax, setAnnualTax] = useState<AnnualTaxSummary | null>(null);
  const [allocDrafts, setAllocDrafts] = useState<Record<string, string>>({});
  const [newAllocClass, setNewAllocClass] = useState('');
  const [newAllocPct, setNewAllocPct] = useState('10');
  const [estateForm, setEstateForm] = useState<EstateDocument>({
    id: '', title: '', category: 'Will / Trust', location: '', notes: '', verified: false,
  });

  const [sankeyMonths, setSankeyMonths] = useState(3);
  const [sankeyData, setSankeyData] = useState<CashFlowSankey | null>(null);
  const [compareMode, setCompareMode] = useState<'mom' | 'yoy'>('mom');
  const [compareData, setCompareData] = useState<PeriodComparisonReport | null>(null);
  const [envSummary, setEnvSummary] = useState<EnvelopeBudgetSummary | null>(null);

  const [btOpts, setBtOpts] = useState<BacktestOptions>({
    withdrawal_order: 'taxable_first',
    enable_guardrails: true,
    guardrail_cut_pct: 10,
    guardrail_raise_pct: 5,
  });
  const [planBSpend, setPlanBSpend] = useState(78000);
  const [planBOrder, setPlanBOrder] = useState<'taxable_first' | 'pro_rata' | 'traditional_first'>('taxable_first');
  const [planBGuardrails, setPlanBGuardrails] = useState(true);
  const [scenarioCmp, setScenarioCmp] = useState<ScenarioComparison | null>(null);
  const [reportYear, setReportYear] = useState(2026);
  const [confirmClearDb, setConfirmClearDb] = useState(false);
  const [skipHidden, setSkipHidden] = useState(true);
  const [skipClosed, setSkipClosed] = useState(true);
  const [sfToken, setSfToken] = useState('');
  const [estateDocs, setEstateDocs] = useState<EstateDocument[]>([]);
  const [appVersion, setAppVersion] = useState('1.2.2');
  const [vaultLocked, setVaultLocked] = useState(false);
  const [vaultPassInput, setVaultPassInput] = useState('');
  const [newVaultPass, setNewVaultPass] = useState('');
  const [stmtMeta, setStmtMeta] = useState<OfxAccountMetadata | null>(null);
  const [stmtEndingBal, setStmtEndingBal] = useState('');
  const [stmtApplyBal, setStmtApplyBal] = useState(true);
  const [investmentRollups, setInvestmentRollups] = useState<AccountInvestmentRollup[]>([]);
  const [showAccountOrganizer, setShowAccountOrganizer] = useState(false);
  const [forecastDays, setForecastDays] = useState<number>(90);
  const [customCategories, setCustomCategories] = useState<CustomCategory[]>([]);
  const [newCatName, setNewCatName] = useState('');
  const [newCatKind, setNewCatKind] = useState<'Asset' | 'Liability'>('Asset');
  const [receipts, setReceipts] = useState<ReceiptAttachment[]>([]);
  const [receiptTxId, setReceiptTxId] = useState('');
  const [receiptPath, setReceiptPath] = useState('');
  const [receiptUseOllama, setReceiptUseOllama] = useState(false);
  const [sfMappings, setSfMappings] = useState<SimpleFinMapping[]>([]);
  const [sfNewExtId, setSfNewExtId] = useState('');
  const [sfNewExtName, setSfNewExtName] = useState('');
  const [sfNewExtOrg, setSfNewExtOrg] = useState('');
  const [sfNewLocalId, setSfNewLocalId] = useState('');
  const [policies, setPolicies] = useState<InsurancePolicy[]>([]);
  const [coverageGaps, setCoverageGaps] = useState<CoverageGapWarning[]>([]);
  const [polForm, setPolForm] = useState<InsurancePolicy>({
    id: '', policy_type: 'Homeowners', provider: '', policy_number: '', insured_person: 'Joint',
    coverage_amount: '500000', deductible: '2500', annual_premium: '2400', renewal_date: '2027-06-01', notes: '',
  });
  const [alertRules, setAlertRules] = useState<AlertRule[]>([]);
  const [alertType, setAlertType] = useState('low_checking');
  const [alertThresh, setAlertThresh] = useState('2500');
  const [alertLabel, setAlertLabel] = useState('');
  const [fxRates, setFxRates] = useState<FxRateRow[]>([]);
  const [refiIn, setRefiIn] = useState<MortgageRefiInput>({
    current_balance: 300000, current_rate_pct: 6.75, remaining_months: 300,
    new_rate_pct: 5.5, new_term_months: 300, closing_costs: 4500,
  });
  const [refiOut, setRefiOut] = useState<MortgageRefiResult | null>(null);
  const [rvbIn, setRvbIn] = useState<RentVsBuyInput>({
    home_price: 450000, down_payment_pct: 20, mortgage_rate_pct: 6.25, term_years: 30,
    property_tax_pct: 1.1, maintenance_pct: 1.0, home_appreciation_pct: 3.5,
    monthly_rent: 2600, rent_growth_pct: 3.0, investment_return_pct: 7.0, horizon_years: 10,
  });
  const [rvbOut, setRvbOut] = useState<RentVsBuyResult | null>(null);

  const toastTimerRef = useRef<number | null>(null);
  const notify = (msg: string) => {
    setToast(msg);
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => {
      setToast(null);
      toastTimerRef.current = null;
    }, 5000);
  };

  const refreshAll = async () => {
    try {
      const [s, t, h, an, sc, wl, gl, bd, fc, ed] = await Promise.all([
        api.getCommandCenter(ownerFilter), api.getAccountTree(includeHiddenAccts, ownerFilter),
        api.listHoldings(), api.getPortfolioAnalytics(), api.listScreenerResults(),
        api.listWatchlist(), api.listGoals(), api.listBudgets(),
        api.forecastCashflow(forecastDays), api.listEstateDocs(),
      ]);
      setSummary(s); setTree(t); setHoldings(h); setAnalytics(an);
      setScreener(sc); setWatchlist(wl); setGoals(gl); setBudgets(bd);
      api.listSmartRules().then(setSmartRules).catch(() => {});
      api.listRecurringBills().then(setRecurringBills).catch(() => {});
      api.listTags().then(setTags).catch(() => {});
      api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
      api.listTaxLots().then(setTaxLots).catch(() => {});
      api.listLotDisposals(null).then(setLotDisposals).catch(() => {});
      api.findTlhOpportunities().then(setTlhCandidates).catch(() => {});
      api.getAnnualTaxSummary(reportYear).then(setAnnualTax).catch(() => {});
      api.getCashFlowSankey(sankeyMonths).then(setSankeyData).catch(() => {});
      api.getPeriodComparison(compareMode).then(setCompareData).catch(() => {});
      api.getEnvelopeBudgetSummary(null).then(setEnvSummary).catch(() => {});
      api.getAppVersion().then(setAppVersion).catch(() => {});
      api.getInvestmentRollups().then(setInvestmentRollups).catch(() => {});
      api.listCustomCategories().then(setCustomCategories).catch(() => {});
      api.listReceipts(null).then(setReceipts).catch(() => {});
      api.listSimpleFinMappings().then(setSfMappings).catch(() => {});
      api.listInsurancePolicies().then(setPolicies).catch(() => {});
      api.checkInsuranceCoverageGaps().then(setCoverageGaps).catch(() => {});
      api.listAlertRules().then(setAlertRules).catch(() => {});
      api.listFxRates().then(setFxRates).catch(() => {});
      const dbDebts = await api.listDebtItems().catch(() => [] as DebtItem[]);
      setDebtItems(dbDebts);
      setForecast(fc); setEstateDocs(ed);
      setRetOut(await api.runRetirement(retInput));
      if (dbDebts.length > 0) {
        setDebtCmp(await api.compareDebts(
          dbDebts.map((d) => ({
            name: d.name,
            balance: parseFloat(d.balance) || 0,
            apr_pct: d.apr_pct,
            min_payment: parseFloat(d.min_payment) || 0,
          })),
          extraDebtPay,
        ));
      } else {
        setDebtCmp(null);
      }
    } catch (e) { notify(`Load error: ${e}`); }
  };

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('mimirwell_theme', theme);
  }, [theme]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setCmdPaletteOpen((v) => !v);
        setCmdQuery('');
      } else if (e.key === 'Escape') {
        setCmdPaletteOpen(false);
        setShowAccountOrganizer(false);
        setAiCatModalOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  useEffect(() => { api.isVaultLocked().then(setVaultLocked).catch(() => {}); }, []);
  useEffect(() => { refreshAll(); }, [ownerFilter, includeHiddenAccts]);
  const loadRegister = () => {
    api.getAccountRegister(selectedAcctId, includeSubAccts, search, regDateFrom || null, regDateTo || null).then(setRegisterRows).catch(() => {});
  };
  useEffect(() => {
    loadRegister();
  }, [selectedAcctId, includeSubAccts, search, regDateFrom, regDateTo, hub]);

  useEffect(() => {
    if (investmentRollups.length === 0) {
      if (portLedgerAcctId) setPortLedgerAcctId('');
      setPortLedgerRows([]);
      return;
    }
    if (!portLedgerAcctId || !investmentRollups.some((r) => r.account_id === portLedgerAcctId)) {
      setPortLedgerAcctId(investmentRollups[0].account_id);
    }
  }, [investmentRollups, portLedgerAcctId]);

  useEffect(() => {
    if (hub !== 'portfolio' || portTab !== 'ledger' || !portLedgerAcctId) return;
    setPortLedgerLoading(true);
    api.getAccountRegister(portLedgerAcctId, true, '')
      .then(setPortLedgerRows)
      .catch((e) => notify(`${e}`))
      .finally(() => setPortLedgerLoading(false));
  }, [hub, portTab, portLedgerAcctId]);

  const openNewTransactionEditor = () => {
    const today = new Date().toISOString().slice(0, 10);
    const primaryAcct = selectedAcctId ?? tree[0]?.account.id ?? '';
    const offsetAcct =
      tree.find((n) => n.account.id !== primaryAcct && n.account.account_type === 'Expense')?.account.id ??
      tree.find((n) => n.account.id !== primaryAcct)?.account.id ??
      primaryAcct;
    setConfirmDeleteTxId(null);
    setTxEditor({
      mode: 'create',
      date: today,
      description: '',
      splits: [
        { account_id: primaryAcct, amount: '-0.00', memo: '', reconcile_state: 'N' },
        { account_id: offsetAcct, amount: '0.00', memo: '', reconcile_state: 'N' },
      ],
    });
  };

  const openEditTransactionEditor = (row: RegisterRow) => {
    setConfirmDeleteTxId(null);
    setTxEditor({
      mode: 'edit',
      id: row.id,
      fitid: row.fitid,
      date: row.date,
      description: row.description,
      splits: row.splits.map((s) => ({
        id: s.id,
        account_id: s.account_id,
        amount: s.amount,
        memo: s.memo,
        reconcile_state: s.reconcile_state || 'N',
      })),
    });
  };

  const editorImbalanceCents = txEditor
    ? txEditor.splits.reduce((acc, s) => {
        const n = Number(s.amount);
        return acc + (Number.isFinite(n) ? Math.round(n * 100) : 0);
      }, 0)
    : 0;

  const autoBalanceLastSplit = () => {
    if (!txEditor || txEditor.splits.length < 2) return;
    const sumExceptLast = txEditor.splits.slice(0, -1).reduce((acc, s) => {
      const n = Number(s.amount);
      return acc + (Number.isFinite(n) ? Math.round(n * 100) : 0);
    }, 0);
    const needed = (-sumExceptLast / 100).toFixed(2);
    setTxEditor({
      ...txEditor,
      splits: txEditor.splits.map((s, idx) =>
        idx === txEditor.splits.length - 1 ? { ...s, amount: needed } : s
      ),
    });
  };

  const saveTxEditor = async () => {
    if (!txEditor) return;
    try {
      const msg =
        txEditor.mode === 'create'
          ? await api.createTransaction(txEditor.date, txEditor.description, txEditor.splits)
          : await api.updateTransaction(
              txEditor.id!,
              txEditor.date,
              txEditor.description,
              txEditor.fitid ?? null,
              txEditor.splits
            );
      notify(msg);
      setTxEditor(null);
      await refreshAll();
      loadRegister();
    } catch (e) {
      notify(`${e}`);
    }
  };

  const [moveMode, setMoveMode] = useState(false);
  const [moveTargetParentId, setMoveTargetParentId] = useState<string>('');
  const [moveSelectedIds, setMoveSelectedIds] = useState<Record<string, boolean>>({});

  const openNewParentEditor = () => {
    setMoveMode(false);
    setAcctEditor({
      id: '',
      parent_id: null,
      name: '',
      account_type: selectedNode?.account.account_type ?? 'Asset',
      tax_bucket: 'Exempt',
      currency: 'USD',
      owner: 'Joint',
      is_liquid: false,
      asset_category: 'Other',
      linked_asset_id: null,
      hidden: false,
      closed: false,
      beneficiary: '',
    });
  };

  const applyBulkMove = async () => {
    const ids = Object.keys(moveSelectedIds).filter((id) => moveSelectedIds[id]);
    if (ids.length === 0) return;
    try {
      notify(await api.reparentAccounts(ids, moveTargetParentId || null));
      setMoveSelectedIds({});
      setMoveMode(false);
      await refreshAll();
      loadRegister();
    } catch (e) {
      notify(`${e}`);
    }
  };

  const openNewAccountEditor = () => {
    setAcctEditor({
      id: '',
      parent_id: selectedAcctId,
      name: '',
      account_type: selectedNode?.account.account_type ?? 'Asset',
      tax_bucket: 'Taxable',
      currency: 'USD',
      owner: 'Joint',
      is_liquid: true,
      asset_category: 'Cash',
      linked_asset_id: null,
      hidden: false,
      closed: false,
      beneficiary: '',
    });
  };

  const openEditAccountEditor = (acct: Account) => {
    setAcctEditor({ ...acct });
  };

  const saveAccountEditor = async () => {
    if (!acctEditor) return;
    try {
      notify(await api.upsertAccount(acctEditor));
      setAcctEditor(null);
      await refreshAll();
      loadRegister();
    } catch (e) {
      notify(`${e}`);
    }
  };

  const openReconcileDrawer = () => {
    if (!selectedNode) return;
    const initChecked: Record<string, boolean> = {};
    for (const row of registerRows) {
      for (const s of row.splits) {
        if (s.account_id === selectedNode.account.id && s.reconcile_state === 'C') {
          initChecked[s.id] = true;
        }
      }
    }
    setReconcileChecked(initChecked);
    setReconcileTarget(parseFloat(selectedNode.direct_balance || '0').toFixed(2));
    setReconcileOpen(true);
  };

  const loadCsvPreview = async (path: string) => {
    if (!path.toLowerCase().endsWith('.csv')) {
      setCsvPreview(null);
      return;
    }
    try {
      const prev = await api.previewCsv(path);
      setCsvPreview(prev);
      const lower = prev.headers.map((h) => h.toLowerCase());
      const findIdx = (keys: string[], fallback: number) => {
        const i = lower.findIndex((h) => keys.some((k) => h.includes(k)));
        return i >= 0 ? i : fallback;
      };
      const debitIdx = lower.findIndex((h) => h.includes('debit') || h.includes('withdraw'));
      const creditIdx = lower.findIndex((h) => h.includes('credit') || h.includes('deposit'));
      const amtIdx = lower.findIndex((h) => h.includes('amount'));
      const memoIdx = lower.findIndex((h) => h.includes('memo') || h.includes('note') || h.includes('category'));
      const useSplit = amtIdx < 0 && debitIdx >= 0 && creditIdx >= 0;
      setCsvSplitCols(useSplit);
      setCsvMap({
        date_col: findIdx(['date', 'posted'], 0),
        desc_col: findIdx(['desc', 'payee', 'merchant', 'name'], Math.min(1, Math.max(0, prev.headers.length - 1))),
        amount_col: useSplit ? null : (amtIdx >= 0 ? amtIdx : Math.min(2, Math.max(0, prev.headers.length - 1))),
        debit_col: useSplit ? debitIdx : null,
        credit_col: useSplit ? creditIdx : null,
        memo_col: memoIdx >= 0 ? memoIdx : null,
        negate_amount: false,
        has_header: true,
      });
    } catch (e) {
      notify(`CSV preview failed: ${e}`);
      setCsvPreview(null);
    }
  };

  const openAccountInCashFlow = (accountId: string) => {
    setSelectedAcctId(accountId); setIncludeSubAccts(true); setConfirmDeleteId(null);
    setCashTab('register'); setHub('cash');
  };

  const toggleCollapse = (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    setCollapsedIds((prev) => ({ ...prev, [id]: !prev[id] }));
  };

  const visibleTreeRows = (nodes: AccountTreeNode[]) => {
    const out: AccountTreeNode[] = [];
    const hiddenDepths: number[] = [];
    for (const n of nodes) {
      while (hiddenDepths.length > 0 && n.depth <= hiddenDepths[hiddenDepths.length - 1]) hiddenDepths.pop();
      if (hiddenDepths.length > 0) continue;
      out.push(n);
      if (n.has_children && collapsedIds[n.account.id]) hiddenDepths.push(n.depth);
    }
    return out;
  };

  const selectedNode = tree.find((n) => n.account.id === selectedAcctId) ?? null;

  const signalBadge = (sig: string) => {
    if (sig === 'Strong Buy') return 'badge badge-strong';
    if (sig === 'Buy') return 'badge badge-buy';
    if (sig === 'Watch') return 'badge badge-watch';
    if (sig === 'Trim') return 'badge badge-trim';
    return 'badge badge-hold';
  };

  if (vaultLocked) {
    return (
      <div className="shell" style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', minHeight: '100vh' }}>
        <div className="card" style={{ width: 'min(420px, 92vw)', padding: 24 }}>
          <h2 style={{ marginTop: 0 }}>Unlock MimirWell Vault</h2>
          <p style={{ fontSize: 12, color: 'var(--muted)' }}>Enter your local vault passphrase to open MimirWell v{appVersion}.</p>
          <input
            type="password"
            placeholder="Vault passphrase"
            value={vaultPassInput}
            onChange={(e) => setVaultPassInput(e.target.value)}
            onKeyDown={async (e) => {
              if (e.key === 'Enter') {
                const ok = await api.verifyVaultPassphrase(vaultPassInput);
                if (ok) { setVaultLocked(false); setVaultPassInput(''); } else { notify('Incorrect passphrase.'); }
              }
            }}
            style={{ width: '100%', marginBottom: 12 }}
          />
          <button className="btn btn-primary" style={{ width: '100%' }} onClick={async () => {
            const ok = await api.verifyVaultPassphrase(vaultPassInput);
            if (ok) { setVaultLocked(false); setVaultPassInput(''); } else { notify('Incorrect passphrase.'); }
          }}>Unlock</button>
        </div>
      </div>
    );
  }

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-dot" />
          <div>
            <div style={{ fontWeight: 700, fontSize: 15 }}>MimirWell</div>
            <div style={{ fontSize: 11, color: 'var(--muted)' }}>Wealth OS v{appVersion}</div>
          </div>
        </div>

        <button className={`nav-btn ${hub === 'command' ? 'active' : ''}`} onClick={() => setHub('command')}>1. Command Center</button>
        <button className={`nav-btn ${hub === 'cash' ? 'active' : ''}`} onClick={() => setHub('cash')}>2. Cash &amp; Flow</button>
        <button className={`nav-btn ${hub === 'portfolio' ? 'active' : ''}`} onClick={() => setHub('portfolio')}>3. Investment Portfolio</button>
        <button className={`nav-btn ${hub === 'goals' ? 'active' : ''}`} onClick={() => setHub('goals')}>4. Goals &amp; Debt Lab</button>
        <button className={`nav-btn ${hub === 'retirement' ? 'active' : ''}`} onClick={() => setHub('retirement')}>5. Retirement &amp; Tax</button>
        <button className={`nav-btn ${hub === 'vault' ? 'active' : ''}`} onClick={() => setHub('vault')}>6. Vault &amp; Data Hub</button>

        <div style={{ marginTop: 'auto', padding: '10px 6px', display: 'flex', flexDirection: 'column', gap: 8 }}>
          <button className="btn btn-sm" onClick={() => { setCmdPaletteOpen(true); setCmdQuery(''); }} title="Quick Navigate (Ctrl+K / Cmd+K)">
            ⌘K Quick Jump...
          </button>
          <div style={{ display: 'flex', gap: 6 }}>
            <button
              className="btn btn-sm"
              style={{ flex: 1 }}
              onClick={() => setTheme((t) => (t === 'dark' ? 'light' : 'dark'))}
              title="Toggle Light / Dark theme"
            >
              {theme === 'dark' ? '☀ Light' : '☾ Dark'}
            </button>
            <button
              className="btn btn-sm btn-primary"
              style={{ flex: 1 }}
              onClick={() => { setHub('cash'); setCashTab('register'); openNewTransactionEditor(); }}
              disabled={tree.length < 2}
              title="Add a new transaction"
            >
              + Quick Add
            </button>
          </div>
          <div>
            <div className="kpi-label" style={{ marginBottom: 4 }}>Household View</div>
            <select value={ownerFilter} onChange={(e) => setOwnerFilter(e.target.value)} style={{ width: '100%' }}>
              <option value="All">All Household</option>
              <option value="Primary">Primary + Joint</option>
              <option value="Spouse">Spouse + Joint</option>
              <option value="Joint">Joint Only</option>
            </select>
          </div>
        </div>
      </aside>

      <main className="main">
        {cmdPaletteOpen && (
          <div className="cmd-palette-backdrop" onClick={() => setCmdPaletteOpen(false)}>
            <div className="cmd-palette" onClick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" aria-label="Quick Navigation">
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
                <strong style={{ fontSize: 13 }}>Quick Jump (Hubs &amp; Accounts)</strong>
                <button className="btn btn-sm" onClick={() => setCmdPaletteOpen(false)}>Esc</button>
              </div>
              <input
                autoFocus
                placeholder="Type hub, tab, or account name..."
                value={cmdQuery}
                onChange={(e) => setCmdQuery(e.target.value)}
                style={{ width: '100%', marginBottom: 10 }}
              />
              <div style={{ maxHeight: 280, overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 4 }}>
                {[
                  { label: '1. Command Center', go: () => setHub('command') },
                  { label: '2. Cash & Flow → Register & Splits', go: () => { setHub('cash'); setCashTab('register'); } },
                  { label: '2. Cash & Flow → Budgets & Bills', go: () => { setHub('cash'); setCashTab('budgets'); } },
                  { label: '2. Cash & Flow → Safe-to-Spend & Insights', go: () => { setHub('cash'); setCashTab('insights'); } },
                  { label: '3. Portfolio → Holdings & Fees', go: () => { setHub('portfolio'); setPortTab('holdings'); } },
                  { label: '3. Portfolio → Ledger & Trade Entry', go: () => { setHub('portfolio'); setPortTab('ledger'); } },
                  { label: '3. Portfolio → Tax Lots & TLH Radar', go: () => { setHub('portfolio'); setPortTab('taxlots'); } },
                  { label: '3. Portfolio → Allocation & Rebalance', go: () => { setHub('portfolio'); setPortTab('allocation'); } },
                  { label: '4. Goals & Debt Lab', go: () => setHub('goals') },
                  { label: '5. Retirement & Tax Lab', go: () => setHub('retirement') },
                  { label: '6. Vault & Data Hub', go: () => setHub('vault') },
                  ...tree.map((n) => ({
                    label: `Account: ${n.full_path} (${fmtUsd(n.usd_rolled_up_balance)})`,
                    go: () => { setHub('cash'); setCashTab('register'); setSelectedAcctId(n.account.id); },
                  })),
                ]
                  .filter((item) => !cmdQuery.trim() || item.label.toLowerCase().includes(cmdQuery.toLowerCase()))
                  .slice(0, 14)
                  .map((item, idx) => (
                    <button
                      key={idx}
                      className="nav-btn"
                      style={{ textAlign: 'left' }}
                      onClick={() => { item.go(); setCmdPaletteOpen(false); }}
                    >
                      {item.label}
                    </button>
                  ))}
              </div>
            </div>
          </div>
        )}
        {showAccountOrganizer && (
        <AccountOrganizerModal
          accounts={tree}
          onClose={() => setShowAccountOrganizer(false)}
          onRefresh={refreshAll}
          notify={notify}
        />
      )}
      {toast && <div className="toast">{toast}</div>}

        {hub === 'command' && summary && (
          <>
            <div className="header-row">
              <h1>Command Center</h1>
              <button className="btn" onClick={refreshAll}>Refresh</button>
            </div>
            <div className="kpi-grid">
              <div className="card">
                <div className="kpi-label">Total Net Worth</div>
                <div className="kpi-value tabular pos">{fmtUsd(summary.net_worth)}</div>
                <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>
                  Liquid: {fmtUsd(summary.liquid_net_worth)} · Illiquid: {fmtUsd(summary.illiquid_net_worth)}
                </div>
              </div>
              <div className="card">
                <div className="kpi-label">Savings Rate &amp; Runway</div>
                <div className="kpi-value tabular" style={{ color: 'var(--sky)' }}>{summary.savings_rate_pct}%</div>
                <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>Emergency Runway: {summary.emergency_runway_months} mo</div>
              </div>
              <div className="card">
                <div className="kpi-label">Invested Portfolio</div>
                <div className="kpi-value tabular">{fmtUsd(summary.invested_assets)}</div>
                <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>Liquid Cash: {fmtUsd(summary.liquid_cash)}</div>
              </div>
              <div className="card">
                <div className="kpi-label">Liabilities / Debt Ratio</div>
                <div className="kpi-value tabular neg">{fmtUsd(summary.total_liabilities)}</div>
                <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>Debt-to-Asset: {summary.debt_to_asset_pct}%</div>
              </div>
            </div>
            <CustomDashboardPanel summary={summary} recurringBills={recurringBills} spendingWatchlists={spendingWatchlists} notify={notify} />

            {summary.net_worth_history.length > 0 && (() => {
              const pts = summary.net_worth_history;
              const vals = pts.flatMap((p) => [parseFloat(p.net_worth) || 0, parseFloat(p.liquid_net_worth) || 0]);
              const minV = Math.min(...vals);
              const maxV = Math.max(...vals);
              const span = Math.max(1, maxV - minV);
              const W = 760, H = 170, padL = 68, padR = 16, padT = 14, padB = 26;
              const xAt = (i: number) => pts.length === 1 ? padL + (W - padL - padR) / 2 : padL + (i / (pts.length - 1)) * (W - padL - padR);
              const yAt = (v: number) => padT + (1 - (v - minV) / span) * (H - padT - padB);
              const nwPoly = pts.map((p, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(p.net_worth) || 0).toFixed(1)}`).join(' ');
              const liqPoly = pts.map((p, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(p.liquid_net_worth) || 0).toFixed(1)}`).join(' ');
              return (
                <div className="card" style={{ marginBottom: 16 }}>
                  <div className="header-row" style={{ marginBottom: 8 }}>
                    <h2 style={{ margin: 0 }}>Net Worth Trend (Total vs. Liquid)</h2>
                    <div style={{ display: 'flex', gap: 14, fontSize: 12, color: 'var(--muted)' }}>
                      <span><span style={{ color: '#10b981' }}>●</span> Total Net Worth</span>
                      <span><span style={{ color: '#38bdf8' }}>●</span> Liquid Net Worth</span>
                    </div>
                  </div>
                  <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 170, display: 'block' }}>
                    {[0, 0.5, 1].map((t) => {
                      const v = minV + t * span;
                      const y = yAt(v);
                      return (
                        <g key={t}>
                          <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="rgba(148,163,184,0.18)" strokeDasharray="3 3" />
                          <text x={padL - 8} y={y + 4} textAnchor="end" fontSize="10" fill="#94a3b8">{fmtUsd(v)}</text>
                        </g>
                      );
                    })}
                    {pts.length > 1 && <polyline fill="none" stroke="#10b981" strokeWidth="2.5" points={nwPoly} />}
                    {pts.length > 1 && <polyline fill="none" stroke="#38bdf8" strokeWidth="2" strokeDasharray="5 3" points={liqPoly} />}
                    {pts.map((p, i) => (
                      <g key={p.date + i}>
                        <circle cx={xAt(i)} cy={yAt(parseFloat(p.net_worth) || 0)} r="3.5" fill="#10b981">
                          <title>{`${p.date} — Net Worth: ${fmtUsd(p.net_worth)} | Liquid: ${fmtUsd(p.liquid_net_worth)}`}</title>
                        </circle>
                        {(i === 0 || i === pts.length - 1 || i === Math.floor(pts.length / 2)) && (
                          <text x={xAt(i)} y={H - 6} textAnchor="middle" fontSize="10" fill="#94a3b8">{p.date}</text>
                        )}
                      </g>
                    ))}
                  </svg>
                </div>
              );
            })()}

            <div className="grid-2">
              <div className="card">
                <h2>Linked Balance Sheet Rollups (Equity &amp; Drill-Down)</h2>
                {visibleTreeRows(summary.balance_sheet_tree).map((n) => (
                  <div key={n.account.id} className="tree-row" style={{ paddingLeft: `${8 + n.depth * 18}px` }} onClick={() => openAccountInCashFlow(n.account.id)}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                      {n.has_children ? (
                        <span onClick={(e) => toggleCollapse(n.account.id, e)} style={{ width: 16, color: 'var(--sky)' }}>
                          {collapsedIds[n.account.id] ? '▶' : '▼'}
                        </span>
                      ) : <span style={{ width: 16, color: 'var(--muted)' }}>•</span>}
                      <span style={{ fontWeight: n.has_children ? 600 : 400 }}>{n.account.name}</span>
                      {n.net_equity && <span className="badge badge-buy">Equity: {fmtUsd(n.net_equity)}</span>}
                    </div>
                    <div className={`tabular ${parseFloat(n.usd_rolled_up_balance) < 0 ? 'neg' : ''}`}>{fmtUsd(n.usd_rolled_up_balance)}</div>
                  </div>
                ))}
              </div>

              <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
                {spendingWatchlists.some((w) => w.pinned) && (
                  <div className="card">
                    <div className="header-row" style={{ marginBottom: 8 }}>
                      <h2 style={{ margin: 0 }}>Pinned Spending Watchlists</h2>
                      <button className="btn btn-sm" onClick={() => { setHub('cash'); setCashTab('watchlists'); }}>Manage</button>
                    </div>
                    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                      {spendingWatchlists.filter((w) => w.pinned).map((w) => (
                        <div
                          key={w.id}
                          style={{ padding: 10, borderRadius: 8, background: 'var(--surface-2)', border: '1px solid var(--border)', cursor: 'pointer' }}
                          onClick={() => {
                            setSelectedAcctId(w.account_id);
                            setSearch(w.tag_filter ? `#${w.tag_filter}` : w.payee_pattern);
                            setCashTab('register');
                            setHub('cash');
                          }}
                        >
                          <div className="header-row" style={{ marginBottom: 4 }}>
                            <span>
                              <strong>{w.name}</strong>{' '}
                              {w.tag_filter && <span className="badge badge-buy">#{w.tag_filter}</span>}
                            </span>
                            <span className="tabular" style={{ fontSize: 12 }}>
                              {fmtUsd(w.spent_this_month)} / {fmtUsd(w.monthly_cap)} ({w.pct_used}%)
                            </span>
                          </div>
                          <div className="gauge-bar">
                            <div className="gauge-fill" style={{ width: `${Math.min(100, w.pct_used)}%`, background: w.pct_used > 100 ? '#ef4444' : undefined }} />
                          </div>
                          <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>
                            {w.tx_count} tx · All-time: {fmtUsd(w.spent_all_time)}
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}

                <div className="card">
                  <h2>Action Inbox &amp; Alerts</h2>
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                    {summary.action_inbox.map((item, idx) => (
                      <div key={idx} style={{ padding: 10, borderRadius: 8, background: 'var(--surface-2)', border: '1px solid var(--border)', cursor: 'pointer' }}
                        onClick={() => {
                          if (item.target_hub === 'cashflow' || item.target_hub === 'cash') {
                            setHub('cash');
                            if (item.category.toLowerCase().includes('bill')) {
                              setCashTab('budgets');
                            } else {
                              if (item.target_id) setSelectedAcctId(item.target_id);
                              setCashTab('register');
                            }
                          } else if (item.target_hub === 'goals') {
                            setHub('goals');
                          } else if (item.target_hub === 'retirement') {
                            setHub('retirement');
                          } else if (item.target_hub === 'vault') {
                            setHub('vault');
                          } else {
                            setHub('portfolio');
                            if (item.category.toLowerCase().includes('tax')) {
                              setPortTab('taxlots');
                            } else if (item.category.toLowerCase().includes('watch')) {
                              setPortTab('watchlist');
                            } else {
                              setPortTab('screener');
                            }
                          }
                        }}>
                        <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 4 }}>
                          <span className="badge badge-strong">{item.category}</span>
                          <span style={{ fontSize: 11, color: 'var(--sky)' }}>Open →</span>
                        </div>
                        <div style={{ fontWeight: 600 }}>{item.title}</div>
                        <div style={{ fontSize: 12, color: 'var(--muted)' }}>{item.detail}</div>
                      </div>
                    ))}
                  </div>
                </div>

                {summary.category_breakdown.length > 0 && (
                  <div className="card">
                    <h2>Spending Breakdown (Current Period)</h2>
                    <DonutChart
                      slices={summary.category_breakdown.map((c) => ({ label: c.category, value: Number(c.amount) || 0 }))}
                      centerLabel="Total Spend"
                      centerValue={fmtUsd(summary.category_breakdown.reduce((acc, c) => acc + (Number(c.amount) || 0), 0))}
                      fmtUsd={(v) => fmtUsd(v)}
                    />
                  </div>
                )}

                <div className="card">
                  <div className="header-row" style={{ marginBottom: 8 }}>
                    <h2 style={{ margin: 0 }}>Mimir CFO Wealth Assistant</h2>
                    {aiMessages.length > 0 && (
                      <button className="btn btn-sm" onClick={() => setAiMessages([])}>Clear</button>
                    )}
                  </div>
                  {aiMessages.length > 0 && (
                    <div style={{ maxHeight: 240, overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 8, marginBottom: 10, padding: 8, borderRadius: 8, background: 'var(--surface-2)', border: '1px solid var(--border)' }}>
                      {aiMessages.map((m, i) => (
                        <div key={i} style={{ fontSize: 13, whiteSpace: 'pre-wrap', color: m.role === 'user' ? 'var(--sky)' : 'var(--text)' }}>
                          <b>{m.role === 'user' ? 'You:' : 'Mimir CFO:'}</b> {m.text}
                        </div>
                      ))}
                    </div>
                  )}
                  <div style={{ display: 'flex', gap: 8 }}>
                    <input
                      placeholder="Ask about spending, budgets, tax lots, TLH, net worth, or IRMAA..."
                      value={aiQuestion}
                      onChange={(e) => setAiQuestion(e.target.value)}
                      onKeyDown={async (e) => {
                        if (e.key === 'Enter' && aiQuestion.trim() && !aiBusy) {
                          const q = aiQuestion.trim();
                          setAiQuestion('');
                          const hist = aiMessages.slice(-6).map((m) => `${m.role === 'user' ? 'User' : 'Assistant'}: ${m.text}`).join('\n');
                          setAiMessages((prev) => [...prev, { role: 'user', text: q }]);
                          setAiBusy(true);
                          try {
                            const ans = await api.askAi(q, hist || null);
                            setAiMessages((prev) => [...prev, { role: 'assistant', text: ans }]);
                          } catch (err) {
                            notify(`${err}`);
                          } finally { setAiBusy(false); }
                        }
                      }}
                      style={{ flex: 1 }}
                    />
                    <button
                      className="btn btn-primary"
                      disabled={aiBusy}
                      onClick={async () => {
                        if (!aiQuestion.trim() || aiBusy) return;
                        const q = aiQuestion.trim();
                        setAiQuestion('');
                        const hist = aiMessages.slice(-6).map((m) => `${m.role === 'user' ? 'User' : 'Assistant'}: ${m.text}`).join('\n');
                        setAiMessages((prev) => [...prev, { role: 'user', text: q }]);
                        setAiBusy(true);
                        try {
                          const ans = await api.askAi(q, hist || null);
                          setAiMessages((prev) => [...prev, { role: 'assistant', text: ans }]);
                        } catch (err) {
                          notify(`${err}`);
                        } finally { setAiBusy(false); }
                      }}
                    >
                      {aiBusy ? 'Thinking…' : 'Ask'}
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </>
        )}

        {hub === 'cash' && (
          <>
            <div className="header-row">
              <h1>Cash &amp; Flow</h1>
              <button className="btn btn-sm" onClick={() => setShowAccountOrganizer(true)}>Smart Account Organizer</button>
              <div className="subtabs" style={{ border: 0, padding: 0 }}>
                <button className={`btn ${cashTab === 'register' ? 'btn-primary' : ''}`} onClick={() => setCashTab('register')}>Register &amp; Splits</button>
                <button className={`btn ${cashTab === 'rules' ? 'btn-primary' : ''}`} onClick={() => setCashTab('rules')}>Smart Rules &amp; Payees ({smartRules.length})</button>
                <button className={`btn ${cashTab === 'budgets' ? 'btn-primary' : ''}`} onClick={() => setCashTab('budgets')}>Budgets &amp; Bills</button>
                <button className={`btn ${cashTab === 'watchlists' ? 'btn-primary' : ''}`} onClick={() => setCashTab('watchlists')}>Watchlists &amp; #Tags ({spendingWatchlists.length})</button>
                <button className={`btn ${cashTab === 'forecast' ? 'btn-primary' : ''}`} onClick={() => setCashTab('forecast')}>Cash Forecast</button>
                <button className={`btn ${cashTab === 'receipts' ? 'btn-primary' : ''}`} onClick={() => setCashTab('receipts')}>Receipts</button>
                <button className={`btn ${cashTab === 'insights' ? 'btn-primary' : ''}`} onClick={() => setCashTab('insights')}>Safe-to-Spend &amp; Insights</button>
                <button className={`btn ${cashTab === 'sankey' ? 'btn-primary' : ''}`} onClick={async () => {
                  setCashTab('sankey');
                  api.getCashFlowSankey(sankeyMonths).then(setSankeyData).catch(() => {});
                  api.getPeriodComparison(compareMode).then(setCompareData).catch(() => {});
                }}>Sankey &amp; Compare</button>
              </div>
            </div>

            {cashTab === 'register' && (
              <div className="grid-2" style={{ gridTemplateColumns: '290px minmax(0, 1fr)' }}>
                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10, gap: 6, flexWrap: 'wrap' }}>
                    <h2 style={{ margin: 0 }}>Account Rollup</h2>
                    <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap' }}>
                      <button className="btn btn-sm btn-primary" onClick={openNewParentEditor} title="Create a top-level Parent/Group account">+ Parent</button>
                      <button className="btn btn-sm" onClick={openNewAccountEditor} title="Create a new account">+ Acct</button>
                      <button className={`btn btn-sm ${moveMode ? 'btn-primary' : ''}`} onClick={() => { setMoveMode((v) => !v); setMoveSelectedIds({}); }}>Move</button>
                      <button className={`btn btn-sm ${includeHiddenAccts ? 'btn-primary' : ''}`} onClick={() => setIncludeHiddenAccts((v) => !v)} title="Show hidden and closed accounts">
                        {includeHiddenAccts ? 'Hidden: ON' : 'Hidden: OFF'}
                      </button>
                      <button className="btn btn-sm" onClick={() => { setSelectedAcctId(null); setReconcileOpen(false); }}>All</button>
                    </div>
                  </div>
                  {moveMode && (
                    <div style={{ marginBottom: 10, padding: 8, borderRadius: 6, border: '1px solid var(--sky)', background: 'rgba(56, 189, 248, 0.08)' }}>
                      <div style={{ fontSize: 11, color: 'var(--muted)', marginBottom: 6 }}>
                        Check accounts below, then pick a destination parent:
                      </div>
                      <select
                        value={moveTargetParentId}
                        onChange={(e) => setMoveTargetParentId(e.target.value)}
                        style={{ width: '100%', marginBottom: 6, fontSize: 12 }}
                      >
                        <option value="">(Top-Level Root)</option>
                        {tree.map((n) => (
                          <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                        ))}
                      </select>
                      <div style={{ display: 'flex', gap: 6 }}>
                        <button
                          className="btn btn-sm btn-primary"
                          style={{ flex: 1 }}
                          disabled={Object.values(moveSelectedIds).filter(Boolean).length === 0}
                          onClick={applyBulkMove}
                        >
                          Move ({Object.values(moveSelectedIds).filter(Boolean).length})
                        </button>
                        <button className="btn btn-sm" onClick={() => { setMoveMode(false); setMoveSelectedIds({}); }}>Cancel</button>
                      </div>
                    </div>
                  )}
                  {(() => {
                    const byId = new Map<string, AccountTreeNode>(tree.map((x) => [x.account.id, x]));
                    const isInvNode = (node: AccountTreeNode): boolean => {
                      let cur: AccountTreeNode | undefined = node;
                      let guard = 0;
                      while (cur && guard < 20) {
                        const acct: Account = cur.account;
                        if (
                          acct.asset_category.toLowerCase() === 'investments' ||
                          acct.name.trim().toLowerCase() === 'investments' ||
                          ['Traditional', 'Roth', 'Hsa'].includes(acct.tax_bucket)
                        ) {
                          return true;
                        }
                        cur = acct.parent_id ? byId.get(acct.parent_id) : undefined;
                        guard++;
                      }
                      return false;
                    };
                    const cashNodes = tree.filter((n) => !isInvNode(n));
                    const cashRollupById = new Map<string, number>();
                    for (const c of cashNodes) {
                      cashRollupById.set(c.account.id, parseFloat(c.direct_balance || '0') || 0);
                    }
                    // Bottom-up sum of non-investment descendants
                    const sortedByDepth = [...cashNodes].sort((a, b) => b.depth - a.depth);
                    for (const c of sortedByDepth) {
                      if (c.account.parent_id && cashRollupById.has(c.account.parent_id)) {
                        cashRollupById.set(
                          c.account.parent_id,
                          (cashRollupById.get(c.account.parent_id) || 0) + (cashRollupById.get(c.account.id) || 0)
                        );
                      }
                    }
                    return visibleTreeRows(cashNodes).map((n) => (
                      <div key={n.account.id} className={`tree-row ${selectedAcctId === n.account.id ? 'selected' : ''}`}
                        style={{ paddingLeft: `${6 + n.depth * 14}px`, fontSize: 13 }}
                        onClick={() => {
                          if (moveMode) {
                            setMoveSelectedIds((prev) => ({ ...prev, [n.account.id]: !prev[n.account.id] }));
                          } else {
                            setSelectedAcctId(n.account.id);
                            setConfirmDeleteId(null);
                          }
                        }}>
                        <div style={{ display: 'flex', alignItems: 'center', gap: 5, overflow: 'hidden' }}>
                          {moveMode && (
                            <input
                              type="checkbox"
                              checked={!!moveSelectedIds[n.account.id]}
                              onChange={(e) => {
                                e.stopPropagation();
                                setMoveSelectedIds((prev) => ({ ...prev, [n.account.id]: e.target.checked }));
                              }}
                              onClick={(e) => e.stopPropagation()}
                            />
                          )}
                          {n.has_children ? <span onClick={(e) => toggleCollapse(n.account.id, e)} style={{ color: 'var(--sky)' }}>{collapsedIds[n.account.id] ? '▶' : '▼'}</span> : <span>•</span>}
                          <span style={{ whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{n.account.name}</span>
                        </div>
                        <span className="tabular" style={{ fontSize: 12 }}>{fmtUsd(includeSubAccts ? (cashRollupById.get(n.account.id) ?? 0) : n.direct_balance)}</span>
                      </div>
                    ));
                  })()}
                </div>

                <div className="card">
                  <div className="header-row" style={{ marginBottom: 12, flexWrap: 'wrap', gap: 8 }}>
                    <div>
                      <h2 style={{ margin: 0 }}>{selectedNode ? selectedNode.full_path : 'All Accounts Register'}</h2>
                      <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                        {registerRows.length} {registerRows.length === 1 ? 'entry' : 'entries'}
                        {selectedNode ? ` • Balance: ${fmtUsd(includeSubAccts ? selectedNode.usd_rolled_up_balance : selectedNode.direct_balance)}` : ' • Select an account on the left for full history & running balance'}
                      </div>
                    </div>
                    <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                      <input placeholder="Search..." value={search} onChange={(e) => setSearch(e.target.value)} style={{ width: 160 }} />
                      <button className="btn btn-sm btn-primary" onClick={openNewTransactionEditor} disabled={tree.length < 2}>+ New Transaction</button>
                      <button className="btn btn-sm" onClick={() => setHub('vault')}>Import Statement</button>
                      <button className="btn btn-sm" onClick={() => { setRegisterSortAsc((v) => !v); setRegisterPage(0); }}>Sort ({registerSortCol}): {registerSortAsc ? 'Asc' : 'Desc'}</button>
                      <button className="btn btn-sm" onClick={async () => {
                        const p = await api.saveFile('Export Ledger CSV', 'mimirwell_register.csv');
                        if (p) notify(await api.exportCsv(p));
                      }}>Export CSV</button>
                      <button className="btn btn-sm" onClick={() => window.print()}>Print</button>
                      <button className="btn btn-sm" onClick={() => setIncludeSubAccts((v) => !v)}>Rollup: {includeSubAccts ? 'ON' : 'OFF'}</button>
                      {selectedNode?.account.parent_id && (
                        <button className="btn btn-sm" onClick={() => setSelectedAcctId(selectedNode.account.parent_id)}>↑ Parent</button>
                      )}
                      {selectedNode && (
                        <>
                          <button className="btn btn-sm" onClick={openReconcileDrawer}>Reconcile</button>
                          <button className="btn btn-sm" onClick={() => openEditAccountEditor(selectedNode.account)}>Edit Acct</button>
                        </>
                      )}
                      {selectedNode && (
                        <button
                          className="btn btn-sm btn-danger"
                          onClick={() => setConfirmDeleteId(confirmDeleteId === selectedNode.account.id ? null : selectedNode.account.id)}
                        >
                          {confirmDeleteId === selectedNode.account.id ? 'Cancel Delete' : 'Delete Acct'}
                        </button>
                      )}
                    </div>
                  </div>

                  <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', alignItems: 'center', marginBottom: 12, padding: '6px 10px', borderRadius: 8, background: 'rgba(148, 163, 184, 0.08)' }}>
                    <span style={{ fontSize: 12, color: 'var(--muted)', marginRight: 4 }}>Date Range:</span>
                    {(['all', '3m', '6m', '9m', 'custom'] as const).map((p) => (
                      <button
                        key={p}
                        className={`btn btn-sm ${regDatePreset === p ? 'btn-primary' : ''}`}
                        onClick={() => applyRegDatePreset(p)}
                      >
                        {p === 'all' ? 'All Dates' : p === '3m' ? 'Last 3M' : p === '6m' ? 'Last 6M' : p === '9m' ? 'Last 9M' : 'Custom'}
                      </button>
                    ))}
                    <input
                      type="date"
                      value={regDateFrom}
                      onChange={(e) => { setRegDatePreset('custom'); setRegDateFrom(e.target.value); }}
                      style={{ width: 138 }}
                      title="Start Date"
                    />
                    <span style={{ fontSize: 12, color: 'var(--muted)' }}>to</span>
                    <input
                      type="date"
                      value={regDateTo}
                      onChange={(e) => { setRegDatePreset('custom'); setRegDateTo(e.target.value); }}
                      style={{ width: 138 }}
                      title="End Date"
                    />
                    {(regDateFrom || regDateTo) && (
                      <button className="btn btn-sm" onClick={() => applyRegDatePreset('all')}>Clear</button>
                    )}
                  </div>

                  {selectedNode && confirmDeleteId === selectedNode.account.id && (
                    <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--rose, #f43f5e)', background: 'rgba(244, 63, 94, 0.08)' }}>
                      <div className="header-row" style={{ marginBottom: 8 }}>
                        <strong>Delete Account: {selectedNode.account.name}</strong>
                        <button className="btn btn-sm" onClick={() => setConfirmDeleteId(null)}>Cancel</button>
                      </div>
                      <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 10 }}>
                        {registerRows.length > 0
                          ? `This account has ${registerRows.length} transaction(s) in its register. Deleting with transactions removes every transaction touching this account (including counter-splits in other accounts) while preserving double-entry balance.`
                          : 'This account has no transactions in the current view. Delete it directly, or force-delete any hidden/linked transactions.'}
                      </div>
                      <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                        <button className="btn btn-sm btn-danger" onClick={async () => {
                          try {
                            notify(await api.deleteAccount(selectedNode.account.id, false));
                            setSelectedAcctId(null);
                            setConfirmDeleteId(null);
                            await refreshAll();
                          } catch (e) {
                            notify(`${e}`);
                          }
                        }}>
                          Delete Empty Account Only
                        </button>
                        <button className="btn btn-sm btn-danger" onClick={async () => {
                          try {
                            notify(await api.deleteAccount(selectedNode.account.id, true));
                            setSelectedAcctId(null);
                            setConfirmDeleteId(null);
                            await refreshAll();
                          } catch (e) {
                            notify(`${e}`);
                          }
                        }}>
                          Delete Account &amp; All Transactions
                        </button>
                      </div>
                    </div>
                  )}

                  {acctEditor && (
                    <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--emerald)', background: 'rgba(16, 185, 129, 0.06)' }}>
                      <div className="header-row" style={{ marginBottom: 10 }}>
                        <strong>{acctEditor.id ? `Edit Account: ${acctEditor.name}` : 'Create New Account'}</strong>
                        <button className="btn btn-sm" onClick={() => setAcctEditor(null)}>Close</button>
                      </div>
                      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(160px, 1fr))', gap: 8, marginBottom: 10 }}>
                        <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                          Account Name
                          <input value={acctEditor.name} onChange={(e) => setAcctEditor({ ...acctEditor, name: e.target.value })} style={{ width: '100%', marginTop: 4 }} />
                        </label>
                        <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                          Parent Account
                          <select value={acctEditor.parent_id ?? ''} onChange={(e) => setAcctEditor({ ...acctEditor, parent_id: e.target.value || null })} style={{ width: '100%', marginTop: 4 }}>
                            <option value="">(Top-Level Root)</option>
                            {tree.filter((n) => n.account.id !== acctEditor.id).map((n) => (
                              <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                            ))}
                          </select>
                        </label>
                        <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                          Account Type
                          <select value={acctEditor.account_type} onChange={(e) => setAcctEditor({ ...acctEditor, account_type: e.target.value })} style={{ width: '100%', marginTop: 4 }}>
                            <option value="Asset">Asset</option>
                            <option value="Liability">Liability</option>
                            <option value="Income">Income</option>
                            <option value="Expense">Expense</option>
                            <option value="Equity">Equity</option>
                          </select>
                        </label>
                        <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                          Owner
                          <select value={acctEditor.owner} onChange={(e) => setAcctEditor({ ...acctEditor, owner: e.target.value })} style={{ width: '100%', marginTop: 4 }}>
                            <option value="Joint">Joint</option>
                            <option value="Primary">Primary</option>
                            <option value="Spouse">Spouse</option>
                          </select>
                        </label>
                        <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                          Tax Bucket
                          <select value={acctEditor.tax_bucket} onChange={(e) => setAcctEditor({ ...acctEditor, tax_bucket: e.target.value })} style={{ width: '100%', marginTop: 4 }}>
                            <option value="Taxable">Taxable</option>
                            <option value="Traditional">Traditional</option>
                            <option value="Roth">Roth</option>
                            <option value="Hsa">HSA</option>
                            <option value="Exempt">Exempt</option>
                          </select>
                        </label>
                        <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                          Asset Category
                          <input value={acctEditor.asset_category} onChange={(e) => setAcctEditor({ ...acctEditor, asset_category: e.target.value })} style={{ width: '100%', marginTop: 4 }} />
                        </label>
                      </div>
                      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 10 }}>
                        <div style={{ display: 'flex', gap: 14, fontSize: 12 }}>
                          <label><input type="checkbox" checked={acctEditor.is_liquid} onChange={(e) => setAcctEditor({ ...acctEditor, is_liquid: e.target.checked })} /> Liquid</label>
                          <label><input type="checkbox" checked={acctEditor.hidden} onChange={(e) => setAcctEditor({ ...acctEditor, hidden: e.target.checked })} /> Hidden</label>
                          <label><input type="checkbox" checked={acctEditor.closed} onChange={(e) => setAcctEditor({ ...acctEditor, closed: e.target.checked })} /> Closed</label>
                        </div>
                        <div style={{ display: 'flex', gap: 8 }}>
                          <button className="btn btn-sm" onClick={() => setAcctEditor(null)}>Cancel</button>
                          <button className="btn btn-sm btn-primary" disabled={!acctEditor.name.trim()} onClick={saveAccountEditor}>Save Account</button>
                        </div>
                      </div>
                    </div>
                  )}

                  {reconcileOpen && selectedNode && (() => {
                    const acctSplits = registerRows.flatMap((row) =>
                      row.splits
                        .filter((s) => s.account_id === selectedNode.account.id)
                        .map((s) => ({ ...s, date: row.date, description: row.description }))
                    );
                    const recSign = ['Income', 'Liability', 'Equity'].includes(selectedNode.account.account_type) ? -1 : 1;
                    const lockedCents = acctSplits
                      .filter((s) => s.reconcile_state === 'R')
                      .reduce((acc, s) => acc + Math.round((parseFloat(s.amount) || 0) * recSign * 100), 0);
                    const openSplits = acctSplits.filter((s) => s.reconcile_state !== 'R');
                    const checkedCents = openSplits
                      .filter((s) => reconcileChecked[s.id])
                      .reduce((acc, s) => acc + Math.round((parseFloat(s.amount) || 0) * recSign * 100), 0);
                    const targetCents = Math.round((parseFloat(reconcileTarget) || 0) * 100);
                    const reconciledTotalCents = lockedCents + checkedCents;
                    const diffCents = targetCents - reconciledTotalCents;
                    const checkedIds = openSplits.filter((s) => reconcileChecked[s.id]).map((s) => s.id);
                    return (
                      <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--amber)', background: 'rgba(245, 158, 11, 0.06)' }}>
                        <div className="header-row" style={{ marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
                          <strong>Reconcile Statement — {selectedNode.account.name}</strong>
                          <div style={{ display: 'flex', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
                            <button
                              className="btn btn-sm"
                              disabled={openSplits.length === 0}
                              onClick={() => {
                                const next: Record<string, boolean> = { ...reconcileChecked };
                                for (const s of openSplits) next[s.id] = true;
                                setReconcileChecked(next);
                              }}
                            >Select All ({openSplits.length})</button>
                            <button
                              className="btn btn-sm"
                              disabled={checkedIds.length === 0}
                              onClick={() => {
                                const next: Record<string, boolean> = { ...reconcileChecked };
                                for (const s of openSplits) next[s.id] = false;
                                setReconcileChecked(next);
                              }}
                            >Clear All</button>
                            <span className={`tabular ${diffCents === 0 ? 'pos' : 'neg'}`} style={{ fontWeight: 700, fontSize: 13 }}>
                              Difference: {fmtUsd(diffCents / 100)}
                            </span>
                          </div>
                        </div>
                        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: 8, marginBottom: 10, fontSize: 12 }}>
                          <label style={{ color: 'var(--muted)' }}>
                            Statement Ending Balance ($)
                            <input className="tabular" value={reconcileTarget} onChange={(e) => setReconcileTarget(e.target.value)} style={{ width: '100%', marginTop: 4 }} />
                          </label>
                          <div><div style={{ color: 'var(--muted)' }}>Previously Reconciled (R)</div><div className="tabular" style={{ marginTop: 6, fontWeight: 600 }}>{fmtUsd(lockedCents / 100)}</div></div>
                          <div><div style={{ color: 'var(--muted)' }}>Selected ({checkedIds.length})</div><div className="tabular" style={{ marginTop: 6, fontWeight: 600 }}>{fmtUsd(checkedCents / 100)}</div></div>
                          <div><div style={{ color: 'var(--muted)' }}>New Reconciled Total</div><div className="tabular" style={{ marginTop: 6, fontWeight: 600 }}>{fmtUsd(reconciledTotalCents / 100)}</div></div>
                        </div>
                        <div style={{ maxHeight: 220, overflowY: 'auto', border: '1px solid var(--border)', borderRadius: 6, marginBottom: 10 }}>
                          <table>
                            <thead><tr><th style={{ width: 32 }}><input type="checkbox" title="Select / Deselect All" checked={openSplits.length > 0 && checkedIds.length === openSplits.length} onChange={(e) => { const next: Record<string, boolean> = { ...reconcileChecked }; for (const s of openSplits) next[s.id] = e.target.checked; setReconcileChecked(next); }} /></th><th>Date</th><th>Description</th><th>State</th><th className="right">Amount</th></tr></thead>
                            <tbody>
                              {openSplits.map((s) => (
                                <tr key={s.id} style={{ cursor: 'pointer' }} onClick={() => setReconcileChecked((prev) => ({ ...prev, [s.id]: !prev[s.id] }))}>
                                  <td><input type="checkbox" checked={!!reconcileChecked[s.id]} onChange={() => {}} /></td>
                                  <td className="tabular">{s.date}</td>
                                  <td>{s.description}</td>
                                  <td className="tabular">{s.reconcile_state}</td>
                                  <td className={`right tabular ${parseFloat(s.amount) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(s.amount)}</td>
                                </tr>
                              ))}
                              {openSplits.length === 0 && (
                                <tr><td colSpan={5} style={{ textAlign: 'center', color: 'var(--muted)', padding: 12 }}>All splits in this account are already reconciled (R).</td></tr>
                              )}
                            </tbody>
                          </table>
                        </div>
                        <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
                          <button className="btn btn-sm" onClick={() => setReconcileOpen(false)}>Close</button>
                          <button
                            className="btn btn-sm btn-primary"
                            disabled={checkedIds.length === 0}
                            onClick={async () => {
                              try {
                                notify(await api.reconcileSplits(selectedNode.account.id, checkedIds));
                                setReconcileOpen(false);
                                await refreshAll();
                                loadRegister();
                              } catch (e) { notify(`${e}`); }
                            }}
                          >{diffCents === 0 ? `Finish & Lock (${checkedIds.length}) as R` : `Finish & Lock (${checkedIds.length}) as R (Diff ${fmtUsd(diffCents / 100)})`}</button>
                        </div>
                      </div>
                    );
                  })()}

                  {txEditor && (
                    <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--sky)', background: 'rgba(56, 189, 248, 0.06)' }}>
                      <div className="header-row" style={{ marginBottom: 10 }}>
                        <strong>{txEditor.mode === 'create' ? 'New Double-Entry Transaction' : 'Edit Transaction & Splits'}</strong>
                        <span className={`tabular ${editorImbalanceCents === 0 ? 'pos' : 'neg'}`} style={{ fontSize: 12, fontWeight: 600 }}>
                          {editorImbalanceCents === 0 ? 'Balanced ($0.00)' : `Out of balance by ${fmtUsd(editorImbalanceCents / 100)}`}
                        </span>
                      </div>
                      <div style={{ display: 'grid', gridTemplateColumns: '150px 1fr', gap: 8, marginBottom: 10 }}>
                        <input type="date" value={txEditor.date} onChange={(e) => setTxEditor({ ...txEditor, date: e.target.value })} />
                        <input placeholder="Payee / Description" value={txEditor.description} onChange={(e) => setTxEditor({ ...txEditor, description: e.target.value })} />
                      </div>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 6, marginBottom: 10 }}>
                        {txEditor.splits.map((sp, idx) => (
                          <div key={idx} className="split-editor-row">
                            <select
                              value={sp.account_id}
                              onChange={(e) => setTxEditor({
                                ...txEditor,
                                splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, account_id: e.target.value } : s)),
                              })}
                            >
                              {tree.map((n) => (
                                <option key={n.account.id} value={n.account.id}>
                                  {n.full_path} [{n.account.account_type}]
                                </option>
                              ))}
                            </select>
                            <input
                              placeholder="Memo"
                              value={sp.memo}
                              onChange={(e) => setTxEditor({
                                ...txEditor,
                                splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, memo: e.target.value } : s)),
                              })}
                            />
                            <select
                              value={sp.reconcile_state}
                              onChange={(e) => setTxEditor({
                                ...txEditor,
                                splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, reconcile_state: e.target.value } : s)),
                              })}
                            >
                              <option value="N">N</option>
                              <option value="C">C</option>
                              <option value="R">R</option>
                            </select>
                            <input
                              className="tabular"
                              placeholder="0.00"
                              value={sp.amount}
                              onChange={(e) => setTxEditor({
                                ...txEditor,
                                splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, amount: e.target.value } : s)),
                              })}
                            />
                            <button
                              className="btn btn-sm"
                              disabled={txEditor.splits.length <= 2}
                              title="Remove split"
                              onClick={() => setTxEditor({
                                ...txEditor,
                                splits: txEditor.splits.filter((_, i) => i !== idx),
                              })}
                            >×</button>
                          </div>
                        ))}
                      </div>
                      <div style={{ display: 'flex', justifyContent: 'space-between', flexWrap: 'wrap', gap: 8 }}>
                        <div style={{ display: 'flex', gap: 8 }}>
                          <button
                            className="btn btn-sm"
                            onClick={() => setTxEditor({
                              ...txEditor,
                              splits: [...txEditor.splits, { account_id: tree[0]?.account.id ?? '', amount: '0.00', memo: '', reconcile_state: 'N' }],
                            })}
                          >+ Add Split</button>
                          <button className="btn btn-sm" onClick={autoBalanceLastSplit}>Auto-Balance Last Split</button>
                        </div>
                        <div style={{ display: 'flex', gap: 8 }}>
                          <button className="btn btn-sm" onClick={() => setTxEditor(null)}>Cancel</button>
                          <button
                            className="btn btn-sm btn-primary"
                            disabled={editorImbalanceCents !== 0 || txEditor.splits.length < 2 || !txEditor.description.trim()}
                            onClick={saveTxEditor}
                          >Save Transaction</button>
                        </div>
                      </div>
                    </div>
                  )}

                  {(() => {
                    const needsReviewCount = registerRows.filter((r) => r.needs_review).length;
                    const checkedTxIds = Object.keys(selectedTxIds).filter((id) => selectedTxIds[id]);
                    return (
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 8, marginBottom: 10 }}>
                        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
                          <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
                            <button
                              className={`btn btn-sm ${reviewOnly ? 'btn-primary' : ''}`}
                              onClick={() => setReviewOnly((v) => !v)}
                            >
                              Needs Review ({needsReviewCount})
                            </button>
                            <button
                              className="btn btn-sm"
                              onClick={async () => {
                                try {
                                  notify(await api.applySmartRules(true));
                                  await refreshAll();
                                  loadRegister();
                                } catch (e) { notify(`${e}`); }
                              }}
                            >
                              Run Smart Rules on Review Queue
                            </button>
                            <button
                              className="btn btn-sm btn-primary"
                              onClick={() => setAiCatModalOpen(true)}
                            >
                              AI Categorize
                            </button>
                            <AiCategorizeModal
                              open={aiCatModalOpen}
                              onClose={() => setAiCatModalOpen(false)}
                              contextAccountId={selectedAcctId}
                              rows={registerRows}
                              tree={tree}
                              notify={notify}
                              onApplied={async () => { await refreshAll(); loadRegister(); }}
                            />
                            {tags.slice(0, 6).map((t) => (
                              <button
                                key={t.tag}
                                className={`btn btn-sm ${search.toLowerCase() === `#${t.tag}` ? 'btn-primary' : ''}`}
                                onClick={() => setSearch(search.toLowerCase() === `#${t.tag}` ? '' : `#${t.tag}`)}
                              >
                                #{t.tag} ({t.count})
                              </button>
                            ))}
                          </div>
                        </div>
                        {checkedTxIds.length > 0 && (
                          <div style={{ padding: 10, borderRadius: 8, border: '1px solid var(--sky)', background: 'rgba(56, 189, 248, 0.08)', display: 'flex', gap: 8, flexWrap: 'wrap', alignItems: 'center' }}>
                            <strong style={{ fontSize: 12 }}>{checkedTxIds.length} selected</strong>
                            <button className="btn btn-sm btn-primary" onClick={async () => {
                              try {
                                notify(await api.bulkSetNeedsReview(checkedTxIds, false));
                                setSelectedTxIds({});
                                loadRegister();
                              } catch (e) { notify(`${e}`); }
                            }}>Approve ✓</button>
                            <button className="btn btn-sm" onClick={async () => {
                              try {
                                notify(await api.bulkSetNeedsReview(checkedTxIds, true));
                                setSelectedTxIds({});
                                loadRegister();
                              } catch (e) { notify(`${e}`); }
                            }}>Flag Review</button>
                            <select value={bulkCatAcctId} onChange={(e) => setBulkCatAcctId(e.target.value)} style={{ maxWidth: 200, fontSize: 12 }}>
                              <option value="">Recategorize to...</option>
                              {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                            </select>
                            <button className="btn btn-sm" disabled={!bulkCatAcctId} onClick={async () => {
                              try {
                                notify(await api.bulkRecategorizeTransactions(checkedTxIds, bulkCatAcctId, selectedAcctId));
                                setSelectedTxIds({});
                                await refreshAll();
                                loadRegister();
                              } catch (e) { notify(`${e}`); }
                            }}>Apply Cat</button>
                            <input placeholder="Normalize payee..." value={bulkPayeeName} onChange={(e) => setBulkPayeeName(e.target.value)} style={{ width: 150, fontSize: 12 }} />
                            <button className="btn btn-sm" disabled={!bulkPayeeName.trim()} onClick={async () => {
                              try {
                                notify(await api.bulkNormalizePayees(checkedTxIds, bulkPayeeName));
                                setBulkPayeeName('');
                                setSelectedTxIds({});
                                loadRegister();
                              } catch (e) { notify(`${e}`); }
                            }}>Rename</button>
                            <input placeholder="#tag..." value={bulkTagInput} onChange={(e) => setBulkTagInput(e.target.value)} style={{ width: 110, fontSize: 12 }} />
                            <button className="btn btn-sm" disabled={!bulkTagInput.trim()} onClick={async () => {
                              try {
                                notify(await api.bulkAddTag(checkedTxIds, bulkTagInput));
                                setBulkTagInput('');
                                setSelectedTxIds({});
                                api.listTags().then(setTags).catch(() => {});
                                api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
                                loadRegister();
                              } catch (e) { notify(`${e}`); }
                            }}>+ Tag</button>
                            <button className="btn btn-sm" onClick={() => setSelectedTxIds({})}>Clear</button>
                          </div>
                        )}
                      </div>
                    );
                  })()}

                  {(() => {
                    const filteredReg = registerRows.filter((r) => !reviewOnly || r.needs_review);
                    const sortedReg = [...filteredReg].sort((a, b) => {
                      let cmp = 0;
                      if (registerSortCol === 'date') {
                        cmp = a.date.localeCompare(b.date);
                      } else if (registerSortCol === 'description') {
                        cmp = a.description.localeCompare(b.description);
                      } else {
                        cmp = (parseFloat(a.account_amount) || 0) - (parseFloat(b.account_amount) || 0);
                      }
                      return registerSortAsc ? cmp : -cmp;
                    });
                    const regPageSize = 50;
                    const regTotalPages = Math.max(1, Math.ceil(sortedReg.length / regPageSize));
                    const safeRegPage = Math.min(registerPage, regTotalPages - 1);
                    const pageReg = sortedReg.slice(safeRegPage * regPageSize, (safeRegPage + 1) * regPageSize);
                    const toggleColSort = (col: 'date' | 'description' | 'amount') => {
                      if (registerSortCol === col) setRegisterSortAsc((v) => !v);
                      else { setRegisterSortCol(col); setRegisterSortAsc(col === 'description'); }
                      setRegisterPage(0);
                    };
                    const sortArrow = (col: 'date' | 'description' | 'amount') =>
                      registerSortCol === col ? (registerSortAsc ? ' ↑' : ' ↓') : '';
                    return (
                      <>
                        {sortedReg.length > 0 && (
                          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8, fontSize: 12, color: 'var(--muted)' }}>
                            <span>
                              Showing {safeRegPage * regPageSize + 1}–{Math.min((safeRegPage + 1) * regPageSize, sortedReg.length)} of {sortedReg.length}
                            </span>
                            <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                              <button className="btn btn-sm" disabled={safeRegPage <= 0} onClick={() => setRegisterPage((p) => Math.max(0, p - 1))}>Prev</button>
                              <span>Page {safeRegPage + 1} / {regTotalPages}</span>
                              <button className="btn btn-sm" disabled={safeRegPage >= regTotalPages - 1} onClick={() => setRegisterPage((p) => Math.min(regTotalPages - 1, p + 1))}>Next</button>
                            </div>
                          </div>
                        )}
                  <table>
                    <thead>
                      <tr>
                        <th style={{ width: 28 }}>
                          <input
                            type="checkbox"
                            onChange={(e) => {
                              const next: Record<string, boolean> = {};
                              if (e.target.checked) pageReg.forEach((r) => { next[r.id] = true; });
                              setSelectedTxIds(next);
                            }}
                          />
                        </th>
                        <th style={{ cursor: 'pointer' }} onClick={() => toggleColSort('date')}>Date{sortArrow('date')}</th>
                        <th style={{ cursor: 'pointer' }} onClick={() => toggleColSort('description')}>Description{sortArrow('description')}</th>
                        <th>Transfer / Splits</th>
                        <th>R</th>
                        <th className="right" style={{ cursor: 'pointer' }} onClick={() => toggleColSort('amount')}>Amount{sortArrow('amount')}</th>
                        {selectedAcctId && <th className="right">Balance</th>}
                        <th className="right">Actions</th>
                      </tr>
                    </thead>
                    <tbody>
                      {pageReg.map((row) => {
                        const isExp = expandedTxId === row.id;
                        const colSpan = selectedAcctId ? 8 : 7;
                        return (
                          <React.Fragment key={row.id}>
                            <tr style={{ cursor: 'pointer' }} onClick={() => setExpandedTxId(isExp ? null : row.id)}>
                              <td onClick={(e) => e.stopPropagation()}>
                                <input
                                  type="checkbox"
                                  checked={!!selectedTxIds[row.id]}
                                  onChange={(e) => setSelectedTxIds((prev) => ({ ...prev, [row.id]: e.target.checked }))}
                                />
                              </td>
                              <td className="tabular">{row.date}</td>
                              <td>
                                {row.description}
                                {row.needs_review && <span className="badge badge-buy" style={{ marginLeft: 6 }}>Review</span>}
                                {(row.tags ?? []).map((tg) => (
                                  <span
                                    key={tg}
                                    className="badge badge-hold"
                                    style={{ marginLeft: 5, cursor: 'pointer' }}
                                    onClick={(e) => { e.stopPropagation(); setSearch(`#${tg}`); }}
                                  >
                                    #{tg}
                                  </span>
                                ))}
                              </td>
                              <td style={{ color: 'var(--muted)', fontSize: 12 }}>
                                {row.transfer_summary} ({row.splits.length} legs) {isExp ? '▼' : '▶'}
                              </td>
                              <td className="tabular" style={{ fontSize: 12 }}>{row.reconcile_state}</td>
                              <td className={`right tabular ${parseFloat(row.account_amount) < 0 ? 'neg' : 'pos'}`}>
                                {fmtUsd(row.account_amount)}
                              </td>
                              {selectedAcctId && (
                                <td className="right tabular">
                                  {row.running_balance !== null ? fmtUsd(row.running_balance) : '—'}
                                </td>
                              )}
                              <td className="right" onClick={(e) => e.stopPropagation()} style={{ display: 'flex', gap: 4, justifyContent: 'flex-end' }}>
                                {row.reconcile_state === 'R' && (
                                  <button
                                    className="btn btn-sm"
                                    title="Unlock reconciled splits so this entry can be edited"
                                    onClick={async () => {
                                      try {
                                        notify(await api.unreconcileTransaction(row.id));
                                        loadRegister();
                                      } catch (e) { notify(`${e}`); }
                                    }}
                                  >Unlock</button>
                                )}
                                <button className="btn btn-sm" onClick={() => openEditTransactionEditor(row)}>Edit</button>
                              </td>
                            </tr>
                            {isExp && (
                              <tr>
                                <td colSpan={colSpan}>
                                  <div className="split-drawer">
                                    <div style={{ display: 'flex', gap: 6, alignItems: 'center', marginBottom: 8, flexWrap: 'wrap' }}>
                                      <span style={{ fontSize: 12, color: 'var(--muted)' }}>Tags:</span>
                                      {(row.tags ?? []).map((tg) => (
                                        <span key={tg} className="badge badge-hold" style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
                                          #{tg}
                                          <button
                                            style={{ background: 'none', border: 0, color: 'inherit', cursor: 'pointer', padding: 0, fontSize: 11 }}
                                            onClick={async (e) => {
                                              e.stopPropagation();
                                              const next = (row.tags ?? []).filter((x) => x !== tg);
                                              await api.setTransactionTags(row.id, next);
                                              api.listTags().then(setTags).catch(() => {});
                                              api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
                                              loadRegister();
                                            }}
                                          >×</button>
                                        </span>
                                      ))}
                                      <input
                                        placeholder="Add #tag..."
                                        value={txTagDraft[row.id] ?? ''}
                                        onChange={(e) => setTxTagDraft((prev) => ({ ...prev, [row.id]: e.target.value }))}
                                        style={{ width: 120, fontSize: 12, padding: '2px 6px' }}
                                      />
                                      <button className="btn btn-sm" onClick={async () => {
                                        const val = (txTagDraft[row.id] ?? '').trim();
                                        if (!val) return;
                                        const next = [...(row.tags ?? []), ...val.split(/[,\s]+/).filter(Boolean)];
                                        await api.setTransactionTags(row.id, next);
                                        setTxTagDraft((prev) => ({ ...prev, [row.id]: '' }));
                                        api.listTags().then(setTags).catch(() => {});
                                        api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
                                        loadRegister();
                                      }}>+ Add Tag</button>
                                    </div>
                                    {row.splits.map((s) => (
                                      <div key={s.id} style={{ display: 'flex', justifyContent: 'space-between', padding: '3px 0', gap: 12 }}>
                                        <span>
                                          <strong>{s.account_name}</strong> ({s.reconcile_state})
                                          {s.memo ? <span style={{ color: 'var(--muted)', marginLeft: 8 }}>— {s.memo}</span> : null}
                                        </span>
                                        <span className={`tabular ${parseFloat(s.amount) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(s.amount)}</span>
                                      </div>
                                    ))}
                                    <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 8, paddingTop: 8, borderTop: '1px solid var(--border)' }}>
                                      <button className="btn btn-sm" onClick={() => openEditTransactionEditor(row)}>Edit Splits</button>
                                      {confirmDeleteTxId === row.id ? (
                                        <>
                                          <button className="btn btn-sm btn-danger" onClick={async () => {
                                            try {
                                              notify(await api.deleteTransaction(row.id));
                                              setConfirmDeleteTxId(null);
                                              setExpandedTxId(null);
                                              await refreshAll();
                                              loadRegister();
                                            } catch (e) { notify(`${e}`); setConfirmDeleteTxId(null); }
                                          }}>Confirm Delete</button>
                                          <button className="btn btn-sm" onClick={() => setConfirmDeleteTxId(null)}>Cancel</button>
                                        </>
                                      ) : (
                                        <button className="btn btn-sm btn-danger" onClick={() => setConfirmDeleteTxId(row.id)}>Delete</button>
                                      )}
                                    </div>
                                  </div>
                                </td>
                              </tr>
                            )}
                          </React.Fragment>
                        );
                      })}
                      {pageReg.length === 0 && (
                        <tr>
                          <td colSpan={selectedAcctId ? 8 : 7} style={{ textAlign: 'center', color: 'var(--muted)', padding: 16 }}>
                            No transactions match this view.
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                        {regTotalPages > 1 && (
                          <div style={{ display: 'flex', justifyContent: 'flex-end', alignItems: 'center', marginTop: 8, gap: 6, fontSize: 12, color: 'var(--muted)' }}>
                            <button className="btn btn-sm" disabled={safeRegPage <= 0} onClick={() => setRegisterPage((p) => Math.max(0, p - 1))}>Prev</button>
                            <span>Page {safeRegPage + 1} / {regTotalPages}</span>
                            <button className="btn btn-sm" disabled={safeRegPage >= regTotalPages - 1} onClick={() => setRegisterPage((p) => Math.min(regTotalPages - 1, p + 1))}>Next</button>
                          </div>
                        )}
                      </>
                    );
                  })()}
                </div>
              </div>
            )}

            {cashTab === 'rules' && (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
                    <h2 style={{ margin: 0 }}>{ruleEditId ? 'Edit Smart Rule' : 'Create Smart Rule & Payee Normalizer'}</h2>
                    <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                      <button className="btn btn-sm" onClick={async () => {
                        try {
                          notify(await api.applySmartRules(true));
                          await refreshAll();
                          loadRegister();
                        } catch (e) { notify(`${e}`); }
                      }}>Run on Review Queue</button>
                      <button className="btn btn-sm" onClick={async () => {
                        try {
                          notify(await api.applySmartRules(false));
                          await refreshAll();
                          loadRegister();
                        } catch (e) { notify(`${e}`); }
                      }}>Run on All Transactions</button>
                    </div>
                  </div>
                  <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: 8, marginBottom: 10 }}>
                    <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                      Match Pattern (contains)
                      <input placeholder="e.g. COSTCO WHSE" value={rulePattern} onChange={(e) => setRulePattern(e.target.value)} style={{ width: '100%', marginTop: 4 }} />
                    </label>
                    <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                      Clean Payee Name (optional)
                      <input placeholder="e.g. Costco" value={ruleNormalizedPayee} onChange={(e) => setRuleNormalizedPayee(e.target.value)} style={{ width: '100%', marginTop: 4 }} />
                    </label>
                    <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                      Target Category / Account
                      <select value={ruleTargetAcctId} onChange={(e) => setRuleTargetAcctId(e.target.value)} style={{ width: '100%', marginTop: 4 }}>
                        <option value="">Select category...</option>
                        {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path} [{n.account.account_type}]</option>)}
                      </select>
                    </label>
                    <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                      Priority (lower runs first)
                      <input type="number" value={rulePriority} onChange={(e) => setRulePriority(parseInt(e.target.value || '100', 10))} style={{ width: '100%', marginTop: 4 }} />
                    </label>
                  </div>
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    <button
                      className="btn btn-sm"
                      disabled={!rulePattern.trim() || !ruleTargetAcctId}
                      onClick={async () => {
                        try {
                          setRulePreview(await api.previewSmartRule(rulePattern, ruleNormalizedPayee, ruleTargetAcctId));
                        } catch (e) { notify(`${e}`); }
                      }}
                    >Test Live</button>
                    <button
                      className="btn btn-sm btn-primary"
                      disabled={!rulePattern.trim() || !ruleTargetAcctId}
                      onClick={async () => {
                        try {
                          notify(await api.upsertSmartRule(ruleEditId, rulePattern, ruleNormalizedPayee, ruleTargetAcctId, rulePriority));
                          setRuleEditId(null);
                          setRulePattern('');
                          setRuleNormalizedPayee('');
                          setRulePriority(100);
                          setRulePreview([]);
                          await refreshAll();
                        } catch (e) { notify(`${e}`); }
                      }}
                    >{ruleEditId ? 'Update Rule' : 'Save Rule'}</button>
                    {ruleEditId && (
                      <button className="btn btn-sm" onClick={() => { setRuleEditId(null); setRulePattern(''); setRuleNormalizedPayee(''); setRulePriority(100); }}>Cancel Edit</button>
                    )}
                  </div>
                  {rulePreview.length > 0 && (
                    <div style={{ marginTop: 12 }}>
                      <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 6 }}>Live Preview ({rulePreview.length} matching transactions):</div>
                      <table>
                        <thead><tr><th>Date</th><th>Current Description</th><th>Clean Payee</th><th>Target Category</th></tr></thead>
                        <tbody>
                          {rulePreview.slice(0, 10).map((m) => (
                            <tr key={m.id}><td className="tabular">{m.date}</td><td>{m.description}</td><td>{m.proposed_payee}</td><td>{m.target_account_name}</td></tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  )}
                </div>

                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <h2 style={{ margin: 0 }}>Saved Smart Rules ({smartRules.length})</h2>
                    <button className="btn btn-sm" onClick={async () => {
                      try { setProposedRules(await api.proposeSmartRules()); }
                      catch (e) { notify(`${e}`); }
                    }}>Scan &amp; Propose Rules</button>
                  </div>
                  <table>
                    <thead><tr><th>Priority</th><th>Pattern</th><th>Normalized Payee</th><th>Target Account</th><th className="right">Actions</th></tr></thead>
                    <tbody>
                      {smartRules.map((r) => (
                        <tr key={r.id}>
                          <td className="tabular">{r.priority}</td>
                          <td><code>{r.pattern}</code></td>
                          <td>{r.normalized_payee || <span style={{ color: 'var(--muted)' }}>—</span>}</td>
                          <td>{r.target_account_name}</td>
                          <td className="right" style={{ display: 'flex', justifyContent: 'flex-end', gap: 6 }}>
                            <button className="btn btn-sm" onClick={() => {
                              setRuleEditId(r.id);
                              setRulePattern(r.pattern);
                              setRuleNormalizedPayee(r.normalized_payee || '');
                              setRuleTargetAcctId(r.target_account_id);
                              setRulePriority(r.priority ?? 100);
                            }}>Edit</button>
                            <button className="btn btn-sm btn-danger" onClick={async () => {
                              if (!window.confirm(`Delete smart rule "${r.pattern}"?`)) return;
                              try { notify(await api.deleteSmartRule(r.id)); await refreshAll(); }
                              catch (e) { notify(`${e}`); }
                            }}>Delete</button>
                          </td>
                        </tr>
                      ))}
                      {smartRules.length === 0 && (
                        <tr><td colSpan={5} style={{ textAlign: 'center', color: 'var(--muted)', padding: 14 }}>No smart rules yet. Create one above or click Scan &amp; Propose Rules.</td></tr>
                      )}
                    </tbody>
                  </table>
                </div>

                {proposedRules.length > 0 && (
                  <div className="card">
                    <h2>Proposed Rules From Register History</h2>
                    <table>
                      <thead><tr><th>Pattern</th><th>Clean Payee</th><th>Matches</th><th>Suggested Category</th><th className="right">Action</th></tr></thead>
                      <tbody>
                        {proposedRules.map((pr, idx) => (
                          <tr key={idx}>
                            <td><code>{pr.pattern}</code></td>
                            <td>{pr.normalized_payee}</td>
                            <td className="tabular">{pr.sample_count}</td>
                            <td>
                              <select
                                value={pr.target_account_id}
                                onChange={(e) => setProposedRules((prev) => prev.map((x, i) => i === idx ? { ...x, target_account_id: e.target.value } : x))}
                                style={{ fontSize: 12 }}
                              >
                                {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                              </select>
                            </td>
                            <td className="right">
                              <button className="btn btn-sm btn-primary" onClick={async () => {
                                try {
                                  notify(await api.upsertSmartRule(null, pr.pattern, pr.normalized_payee, pr.target_account_id, 100));
                                  setProposedRules((prev) => prev.filter((_, i) => i !== idx));
                                  await refreshAll();
                                } catch (e) { notify(`${e}`); }
                              }}>Accept Rule</button>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>
            )}

            {cashTab === 'budgets' && (
              <div className="grid-2">
                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <h2 style={{ margin: 0 }}>{envSummary?.mode === 'envelope' ? 'Zero-Based Envelope Budgets' : 'Flexible Category Budgets'}</h2>
                    <div style={{ display: 'flex', gap: 6 }}>
                      <button className={`btn btn-sm ${envSummary?.mode !== 'envelope' ? 'btn-primary' : ''}`} onClick={async () => {
                        await api.setBudgetMode('flexible');
                        setEnvSummary(await api.getEnvelopeBudgetSummary(null));
                      }}>Flexible</button>
                      <button className={`btn btn-sm ${envSummary?.mode === 'envelope' ? 'btn-primary' : ''}`} onClick={async () => {
                        await api.setBudgetMode('envelope');
                        setEnvSummary(await api.getEnvelopeBudgetSummary(null));
                      }}>Zero-Based Envelope</button>
                    </div>
                  </div>
                  {envSummary && envSummary.mode === 'envelope' && (
                    <div style={{ padding: 10, marginBottom: 12, borderRadius: 6, border: '1px solid var(--sky)', background: 'rgba(56,189,248,0.08)' }}>
                      <div style={{ display: 'flex', justifyContent: 'space-between', flexWrap: 'wrap', gap: 8, fontSize: 12 }}>
                        <div><b>Month:</b> {envSummary.month}</div>
                        <div><b>Income:</b> {fmtUsd(envSummary.monthly_income)}</div>
                        <div><b>Assigned:</b> {fmtUsd(envSummary.total_assigned)}</div>
                        <div><b>Ready to Assign:</b> <span className={Number(envSummary.ready_to_assign) < 0 ? 'neg' : 'pos'}><b>{fmtUsd(envSummary.ready_to_assign)}</b></span></div>
                        <div><b>Available:</b> {fmtUsd(envSummary.total_available)}</div>
                      </div>
                      {envSummary.envelopes.length > 0 && (
                        <table style={{ marginTop: 8, fontSize: 12 }}>
                          <thead><tr><th>Envelope</th><th style={{ textAlign: 'right' }}>Assigned</th><th style={{ textAlign: 'right' }}>Rollover</th><th style={{ textAlign: 'right' }}>Spent</th><th style={{ textAlign: 'right' }}>Available</th></tr></thead>
                          <tbody>
                            {envSummary.envelopes.map((ev) => (
                              <tr key={ev.budget_id}>
                                <td>{ev.account_name}</td>
                                <td style={{ textAlign: 'right' }}>{fmtUsd(ev.assigned)}</td>
                                <td style={{ textAlign: 'right' }}>{fmtUsd(ev.rollover_in)}</td>
                                <td style={{ textAlign: 'right' }}>{fmtUsd(ev.spent)}</td>
                                <td style={{ textAlign: 'right' }} className={Number(ev.available) < 0 ? 'neg' : 'pos'}><b>{fmtUsd(ev.available)}</b></td>
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      )}
                    </div>
                  )}
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginBottom: 14, alignItems: 'center' }}>
                    <select value={budAcctId} onChange={(e) => setBudAcctId(e.target.value)} style={{ flex: 1, minWidth: 160 }}>
                      <option value="">Select expense category...</option>
                      {tree.filter((n) => n.account.account_type === 'Expense').map((n) => (
                        <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                      ))}
                    </select>
                    <input type="number" step="0.01" value={budLimit} onChange={(e) => setBudLimit(e.target.value)} placeholder="Monthly limit" style={{ width: 110 }} />
                    <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 12 }}>
                      <input type="checkbox" checked={budRollover} onChange={(e) => setBudRollover(e.target.checked)} /> Rollover
                    </label>
                    <button className="btn btn-primary btn-sm" onClick={async () => {
                      if (!budAcctId) { notify('Select a category first.'); return; }
                      try {
                        await api.upsertBudget(budEditId, budAcctId, budLimit, budRollover);
                        setBudEditId(null); setBudAcctId(''); setBudLimit('500');
                        notify('Budget saved.');
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>{budEditId ? 'Update' : '+ Save Budget'}</button>
                    {budEditId && <button className="btn btn-sm" onClick={() => { setBudEditId(null); setBudAcctId(''); }}>Cancel</button>}
                  </div>
                  {budgets.length === 0 && <div style={{ color: 'var(--muted)', fontSize: 13 }}>No category budgets yet. Add one above.</div>}
                  {budgets.map((b) => (
                    <div key={b.id} style={{ marginBottom: 14 }}>
                      <div className="header-row">
                        <span><b>{b.account_name}</b> {b.rollover && <span className="badge badge-buy">Rollover</span>}</span>
                        <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                          <span className="tabular">{fmtUsd(b.actual_spent)} / {fmtUsd(b.monthly_limit)} ({b.pct_used}%)</span>
                          <button className="btn btn-sm" onClick={() => { setBudEditId(b.id); setBudAcctId(b.account_id); setBudLimit(b.monthly_limit); setBudRollover(b.rollover); }}>Edit</button>
                          <button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete budget "${b.account_name}"?`)) return; await api.deleteBudget(b.id); notify('Budget deleted.'); await refreshAll(); }}>Del</button>
                        </span>
                      </div>
                      <div className="gauge-bar"><div className="gauge-fill" style={{ width: `${Math.min(100, b.pct_used)}%`, background: b.pct_used > 100 ? '#ef4444' : undefined }} /></div>
                    </div>
                  ))}
                </div>

                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <h2 style={{ margin: 0 }}>Recurring Bills &amp; Subscriptions</h2>
                    <div style={{ display: 'flex', gap: 6 }}>
                      <button className="btn btn-sm" onClick={async () => {
                        try {
                          const n = await api.processDueRecurringBills();
                          notify(n > 0 ? `Auto-posted ${n} due recurring bill(s).` : 'No auto-post bills due today.');
                          await refreshAll();
                        } catch (e) { notify(`${e}`); }
                      }}>Post Due Bills</button>
                      <button className="btn btn-sm" onClick={async () => {
                        try {
                          const found = await api.detectSubscriptions();
                          setDetectedSubs(found);
                          notify(found.length > 0 ? `Detected ${found.length} recurring charge(s).` : 'No new recurring subscriptions detected.');
                        } catch (e) { notify(`${e}`); }
                      }}>Detect Subscriptions</button>
                    </div>
                  </div>

                  <div style={{ display: 'grid', gridTemplateColumns: '1.3fr 0.8fr 0.7fr 0.9fr', gap: 6, marginBottom: 8 }}>
                    <input placeholder="Description (e.g. Fiber Internet)" value={billDesc} onChange={(e) => setBillDesc(e.target.value)} />
                    <input type="number" step="0.01" placeholder="Amount" value={billAmt} onChange={(e) => setBillAmt(e.target.value)} />
                    <input type="number" min={7} max={366} placeholder="Days" value={billCadence} onChange={(e) => setBillCadence(Number(e.target.value))} title="Cadence in days (14=biweekly, 30=monthly, 365=annual)" />
                    <input type="date" value={billDue} onChange={(e) => setBillDue(e.target.value)} />
                  </div>
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 8, flexWrap: 'wrap' }}>
                    <select value={billFromAcctId} onChange={(e) => setBillFromAcctId(e.target.value)} style={{ flex: 1, minWidth: 140 }}>
                      <option value="">Pay From Account (optional)...</option>
                      {tree.filter((n) => n.account.account_type === 'Asset' || n.account.account_type === 'Liability').map((n) => (
                        <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                      ))}
                    </select>
                    <select value={billCatAcctId} onChange={(e) => setBillCatAcctId(e.target.value)} style={{ flex: 1, minWidth: 140 }}>
                      <option value="">Category Account (optional)...</option>
                      {tree.filter((n) => n.account.account_type === 'Expense' || n.account.account_type === 'Income').map((n) => (
                        <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                      ))}
                    </select>
                    <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 12 }}>
                      <input type="checkbox" checked={billAutoPost} onChange={(e) => setBillAutoPost(e.target.checked)} /> Auto-post
                    </label>
                  </div>
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 12, flexWrap: 'wrap' }}>
                    <input placeholder="Category" value={billCat} onChange={(e) => setBillCat(e.target.value)} style={{ width: 150 }} />
                    <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 12 }}>
                      <input type="checkbox" checked={billIsIncome} onChange={(e) => setBillIsIncome(e.target.checked)} /> Income
                    </label>
                    <button className="btn btn-primary btn-sm" onClick={async () => {
                      if (!billDesc.trim()) { notify('Enter a description.'); return; }
                      try {
                        await api.upsertRecurringBillFull(billEditId, billDesc, billAmt, billCadence, billDue, billCat, billIsIncome, billFromAcctId || null, billCatAcctId || null, billAutoPost);
                        setBillEditId(null); setBillDesc(''); setBillAmt('50.00'); setBillAutoPost(false);
                        notify('Recurring bill saved.');
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>{billEditId ? 'Update Bill' : '+ Add Bill'}</button>
                    {billEditId && <button className="btn btn-sm" onClick={() => { setBillEditId(null); setBillDesc(''); setBillAutoPost(false); }}>Cancel</button>}
                  </div>

                  {detectedSubs.length > 0 && (
                    <div style={{ marginBottom: 12, padding: 10, borderRadius: 8, border: '1px solid var(--sky)', background: 'rgba(56, 189, 248, 0.08)' }}>
                      <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 6 }}>Detected Recurring Charges ({detectedSubs.length})</div>
                      {detectedSubs.map((sub, i) => (
                        <div key={i} className="header-row" style={{ fontSize: 12, padding: '4px 0' }}>
                          <span><b>{sub.description}</b> · {fmtUsd(sub.estimated_amount)} every {sub.cadence_days}d ({sub.occurrences}x · next {sub.next_due_date})</span>
                          <button className="btn btn-sm btn-primary" onClick={async () => {
                            await api.upsertRecurringBill(null, sub.description, sub.estimated_amount, sub.cadence_days, sub.next_due_date, sub.category, false);
                            setDetectedSubs((prev) => prev.filter((_, idx) => idx !== i));
                            notify(`Added ${sub.description} to recurring bills.`);
                            await refreshAll();
                          }}>+ Add Bill</button>
                        </div>
                      ))}
                    </div>
                  )}

                  <table>
                    <thead><tr><th>Description</th><th>Next Due</th><th>Cadence</th><th className="right">Amount</th><th className="right">Actions</th></tr></thead>
                    <tbody>
                      {recurringBills.map((b) => (
                        <tr key={b.id}>
                          <td><b>{b.description}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>({b.category})</span></td>
                          <td className="tabular">{b.next_due_date}</td>
                          <td className="tabular">{b.cadence_days}d</td>
                          <td className={`right tabular ${b.is_income ? 'pos' : 'neg'}`}>{b.is_income ? '+' : '-'}{fmtUsd(b.amount)}</td>
                          <td className="right">
                            <button className="btn btn-sm" onClick={() => {
                              setBillEditId(b.id); setBillDesc(b.description); setBillAmt(b.amount);
                              setBillCadence(b.cadence_days); setBillDue(b.next_due_date); setBillCat(b.category); setBillIsIncome(b.is_income);
                            }}>Edit</button>{' '}
                            <button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete recurring bill "${b.description}"?`)) return; await api.deleteRecurringBill(b.id); notify('Recurring bill deleted.'); await refreshAll(); }}>Del</button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {cashTab === 'watchlists' && (
              <div className="grid-2">
                <div className="card">
                  <h2>Custom Spending Watchlists</h2>
                  <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 8 }}>
                    <input placeholder="Watchlist name (e.g. Home Remodel)" value={wlName} onChange={(e) => setWlName(e.target.value)} />
                    <input placeholder="#tag filter (e.g. #remodel)" value={wlTag} onChange={(e) => setWlTag(e.target.value)} />
                    <select value={wlAcctId} onChange={(e) => setWlAcctId(e.target.value)}>
                      <option value="">Any account / category</option>
                      {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                    </select>
                    <input placeholder="Payee contains (optional)" value={wlPayee} onChange={(e) => setWlPayee(e.target.value)} />
                  </div>
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 14, flexWrap: 'wrap' }}>
                    <input type="number" step="0.01" value={wlCap} onChange={(e) => setWlCap(e.target.value)} placeholder="Monthly cap" style={{ width: 120 }} />
                    <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 12 }}>
                      <input type="checkbox" checked={wlPinned} onChange={(e) => setWlPinned(e.target.checked)} /> Pin to Command Center
                    </label>
                    <button className="btn btn-primary btn-sm" onClick={async () => {
                      try {
                        await api.upsertSpendingWatchlist(wlEditId, wlName, wlTag, wlAcctId || null, wlPayee, wlCap, wlPinned);
                        setWlEditId(null); setWlName(''); setWlTag(''); setWlAcctId(''); setWlPayee(''); setWlCap('500'); setWlPinned(true);
                        notify('Spending watchlist saved.');
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>{wlEditId ? 'Update Watchlist' : '+ Save Watchlist'}</button>
                    {wlEditId && <button className="btn btn-sm" onClick={() => { setWlEditId(null); setWlName(''); }}>Cancel</button>}
                  </div>
                  {spendingWatchlists.length === 0 && <div style={{ color: 'var(--muted)', fontSize: 13 }}>No watchlists yet. Track cross-account spending by #tag, category, or payee.</div>}
                  {spendingWatchlists.map((w) => (
                    <div key={w.id} style={{ marginBottom: 12, padding: 10, borderRadius: 8, background: 'var(--surface-2)', border: '1px solid var(--border)' }}>
                      <div className="header-row">
                        <span>
                          <b>{w.name}</b>{' '}
                          {w.tag_filter && <span className="badge badge-buy">#{w.tag_filter}</span>}{' '}
                          {w.pinned && <span className="badge badge-strong">Pinned</span>}
                        </span>
                        <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                          <span className="tabular">{fmtUsd(w.spent_this_month)} / {fmtUsd(w.monthly_cap)} ({w.pct_used}%)</span>
                          <button className="btn btn-sm" onClick={() => {
                            setWlEditId(w.id); setWlName(w.name); setWlTag(w.tag_filter); setWlAcctId(w.account_id ?? '');
                            setWlPayee(w.payee_pattern); setWlCap(w.monthly_cap); setWlPinned(w.pinned);
                          }}>Edit</button>
                          <button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete watchlist "${w.name}"?`)) return; await api.deleteSpendingWatchlist(w.id); notify('Watchlist deleted.'); await refreshAll(); }}>Del</button>
                        </span>
                      </div>
                      <div className="gauge-bar" style={{ marginTop: 6 }}><div className="gauge-fill" style={{ width: `${Math.min(100, w.pct_used)}%`, background: w.pct_used > 100 ? '#ef4444' : undefined }} /></div>
                      <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>
                        {w.tx_count} matching tx · All-time: {fmtUsd(w.spent_all_time)}
                        {w.account_name ? ` · Account: ${w.account_name}` : ''}
                        {w.payee_pattern ? ` · Payee: "${w.payee_pattern}"` : ''}
                      </div>
                    </div>
                  ))}
                </div>

                <div className="card">
                  <h2>Active #Tags Across Accounts</h2>
                  {tags.length === 0 && <div style={{ color: 'var(--muted)', fontSize: 13 }}>No tags yet. Select transactions in Register &amp; Splits to add #tags.</div>}
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    {tags.map((t) => (
                      <button
                        key={t.tag}
                        className="btn btn-sm"
                        onClick={() => { setSearch(`#${t.tag}`); setCashTab('register'); }}
                      >
                        #{t.tag} ({t.count})
                      </button>
                    ))}
                  </div>
                </div>
              </div>
            )}

            {cashTab === 'forecast' && (
              <div className="card">
                <div className="header-row" style={{ marginBottom: 10 }}>
                  <h2 style={{ margin: 0 }}>{forecastDays}-Day Cash Flow &amp; Projected Liquid Balance</h2>
                  <div style={{ display: 'flex', gap: 6 }}>
                    {[30, 90, 180, 365].map((d) => (
                      <button key={d} className={`btn btn-sm ${forecastDays === d ? 'btn-primary' : ''}`} onClick={async () => {
                        setForecastDays(d);
                        api.forecastCashflow(d).then(setForecast).catch(() => {});
                      }}>{d}d</button>
                    ))}
                  </div>
                </div>
                {forecast.length > 0 && (() => {
                  const vals = forecast.map((f) => parseFloat(f.projected_balance) || 0);
                  const minV = Math.min(...vals);
                  const maxV = Math.max(...vals);
                  const span = Math.max(1, maxV - minV);
                  const W = 760, H = 170, padL = 68, padR = 16, padT = 14, padB = 26;
                  const xAt = (i: number) => forecast.length === 1 ? padL + (W - padL - padR) / 2 : padL + (i / (forecast.length - 1)) * (W - padL - padR);
                  const yAt = (v: number) => padT + (1 - (v - minV) / span) * (H - padT - padB);
                  const linePts = forecast.map((f, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(f.projected_balance) || 0).toFixed(1)}`).join(' ');
                  const areaPts = `${padL},${H - padB} ${linePts} ${xAt(forecast.length - 1).toFixed(1)},${H - padB}`;
                  return (
                    <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 170, display: 'block', marginBottom: 14 }}>
                      {[0, 0.5, 1].map((t) => {
                        const v = minV + t * span;
                        const y = yAt(v);
                        return (
                          <g key={t}>
                            <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="rgba(148,163,184,0.18)" strokeDasharray="3 3" />
                            <text x={padL - 8} y={y + 4} textAnchor="end" fontSize="10" fill="#94a3b8">{fmtUsd(v)}</text>
                          </g>
                        );
                      })}
                      {forecast.length > 1 && <polygon fill="rgba(56, 189, 248, 0.14)" points={areaPts} />}
                      {forecast.length > 1 && <polyline fill="none" stroke="#38bdf8" strokeWidth="2.5" points={linePts} />}
                      {forecast.map((f, i) => (
                        <g key={f.date + i}>
                          <circle cx={xAt(i)} cy={yAt(parseFloat(f.projected_balance) || 0)} r="3.5" fill={parseFloat(f.delta) < 0 ? '#ef4444' : '#10b981'}>
                            <title>{`${f.date} — ${f.note}: ${fmtUsd(f.delta)} → ${fmtUsd(f.projected_balance)}`}</title>
                          </circle>
                          {(i === 0 || i === forecast.length - 1 || i === Math.floor(forecast.length / 2)) && (
                            <text x={xAt(i)} y={H - 6} textAnchor="middle" fontSize="10" fill="#94a3b8">{f.date}</text>
                          )}
                        </g>
                      ))}
                    </svg>
                  );
                })()}
                <table>
                  <thead><tr><th>Date</th><th>Scheduled Event</th><th className="right">Cash Delta</th><th className="right">Projected Cash</th></tr></thead>
                  <tbody>
                    {forecast.map((f, i) => (
                      <tr key={i}>
                        <td className="tabular">{f.date}</td>
                        <td>{f.note}</td>
                        <td className={`right tabular ${parseFloat(f.delta) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(f.delta)}</td>
                        <td className="right tabular"><b>{fmtUsd(f.projected_balance)}</b></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
            {cashTab === 'insights' && (
              <SpendingInsightsPanel
                onFilterMerchant={(merchant) => {
                  setSearch(merchant);
                  setCashTab('register');
                }}
                onToast={notify}
              />
            )}

            {cashTab === 'receipts' && (
              <ReceiptsPanel
                accounts={tree.map((n) => n.account)}
                receipts={receipts}
                onRefresh={async () => {
                  await refreshAll();
                  api.listReceipts(null).then(setReceipts).catch(() => {});
                }}
                onToast={notify}
              />
            )}

            {cashTab === 'sankey' && (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <div>
                      <h2 style={{ margin: 0 }}>Interactive Cash Flow Sankey</h2>
                      <div style={{ fontSize: 12, color: 'var(--muted)' }}>Click any Income or Expense node to drill straight into its Register.</div>
                    </div>
                    <div style={{ display: 'flex', gap: 6 }}>
                      {[1, 3, 6, 12].map((m) => (
                        <button key={m} className={`btn btn-sm ${sankeyMonths === m ? 'btn-primary' : ''}`} onClick={async () => {
                          setSankeyMonths(m);
                          setSankeyData(await api.getCashFlowSankey(m));
                        }}>{m}M</button>
                      ))}
                    </div>
                  </div>
                  {sankeyData && (
                    <>
                      <div style={{ display: 'flex', gap: 18, fontSize: 13, marginBottom: 10, flexWrap: 'wrap' }}>
                        <span><b>Income:</b> <span className="pos">{fmtUsd(sankeyData.total_income)}</span></span>
                        <span><b>Expenses:</b> <span className="neg">{fmtUsd(sankeyData.total_expenses)}</span></span>
                        <span><b>Net Savings:</b> <span className={Number(sankeyData.net_savings) >= 0 ? 'pos' : 'neg'}>{fmtUsd(sankeyData.net_savings)}</span></span>
                      </div>
                      {(() => {
                        const incs = sankeyData.nodes.filter((n) => n.group === 'income');
                        const outs = sankeyData.nodes.filter((n) => n.group === 'expense' || n.group === 'savings');
                        const W = 760, H = Math.max(260, Math.max(incs.length, outs.length) * 38 + 30);
                        const totIn = Math.max(1, incs.reduce((s, n) => s + Number(n.amount), 0));
                        const totOut = Math.max(1, outs.reduce((s, n) => s + Number(n.amount), 0));
                        const usable = H - 30;
                        let yL = 15, yR = 15;
                        const leftPos = incs.map((n) => {
                          const h = Math.max(18, (Number(n.amount) / totIn) * (usable - incs.length * 6));
                          const item = { n, y: yL, h };
                          yL += h + 6;
                          return item;
                        });
                        const rightPos = outs.map((n) => {
                          const h = Math.max(18, (Number(n.amount) / totOut) * (usable - outs.length * 6));
                          const item = { n, y: yR, h };
                          yR += h + 6;
                          return item;
                        });
                        const hubX = 365, hubW = 18;
                        return (
                          <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 'auto', maxHeight: 420 }}>
                            <rect x={hubX} y={15} width={hubW} height={Math.max(40, Math.max(yL, yR) - 21)} rx={4} fill="#38bdf8" />
                            {leftPos.map((l) => (
                              <g key={l.n.id} style={{ cursor: l.n.account_id ? 'pointer' : 'default' }} onClick={() => {
                                if (l.n.account_id) { setSelectedAcctId(l.n.account_id); setCashTab('register'); }
                              }}>
                                <path d={`M 175 ${l.y + l.h / 2} C 270 ${l.y + l.h / 2}, 270 ${H / 2}, ${hubX} ${H / 2}`} fill="none" stroke="rgba(52,211,153,0.35)" strokeWidth={Math.max(3, l.h * 0.65)} />
                                <rect x={15} y={l.y} width={160} height={l.h} rx={4} fill="#10b981" fillOpacity={0.22} stroke="#10b981" />
                                <text x={22} y={l.y + l.h / 2 + 4} fill="#e2e8f0" fontSize="11">{l.n.label.slice(0, 18)} ({fmtUsd(l.n.amount)})</text>
                              </g>
                            ))}
                            {rightPos.map((r) => {
                              const isSav = r.n.group === 'savings';
                              const col = isSav ? '#38bdf8' : '#f87171';
                              return (
                                <g key={r.n.id} style={{ cursor: r.n.account_id ? 'pointer' : 'default' }} onClick={() => {
                                  if (r.n.account_id) { setSelectedAcctId(r.n.account_id); setCashTab('register'); }
                                }}>
                                  <path d={`M ${hubX + hubW} ${H / 2} C 470 ${H / 2}, 470 ${r.y + r.h / 2}, 560 ${r.y + r.h / 2}`} fill="none" stroke={isSav ? 'rgba(56,189,248,0.4)' : 'rgba(248,113,113,0.35)'} strokeWidth={Math.max(3, r.h * 0.65)} />
                                  <rect x={560} y={r.y} width={185} height={r.h} rx={4} fill={col} fillOpacity={0.22} stroke={col} />
                                  <text x={567} y={r.y + r.h / 2 + 4} fill="#e2e8f0" fontSize="11">{r.n.label.slice(0, 19)} ({fmtUsd(r.n.amount)})</text>
                                </g>
                              );
                            })}
                          </svg>
                        );
                      })()}
                    </>
                  )}
                </div>

                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <h2 style={{ margin: 0 }}>Period-over-Period Category Variance</h2>
                    <div style={{ display: 'flex', gap: 6 }}>
                      <button className={`btn btn-sm ${compareMode === 'mom' ? 'btn-primary' : ''}`} onClick={async () => {
                        setCompareMode('mom');
                        setCompareData(await api.getPeriodComparison('mom'));
                      }}>Month-over-Month</button>
                      <button className={`btn btn-sm ${compareMode === 'yoy' ? 'btn-primary' : ''}`} onClick={async () => {
                        setCompareMode('yoy');
                        setCompareData(await api.getPeriodComparison('yoy'));
                      }}>Year-over-Year</button>
                    </div>
                  </div>
                  {compareData && (
                    <table>
                      <thead>
                        <tr>
                          <th>Category (Click to Drill Down)</th>
                          <th style={{ textAlign: 'right' }}>{compareData.current_label}</th>
                          <th style={{ textAlign: 'right' }}>{compareData.prior_label}</th>
                          <th style={{ textAlign: 'right' }}>Variance ($)</th>
                          <th style={{ textAlign: 'right' }}>Variance (%)</th>
                        </tr>
                      </thead>
                      <tbody>
                        {compareData.rows.map((r) => (
                          <tr key={r.account_id} style={{ cursor: 'pointer' }} onClick={() => { setSelectedAcctId(r.account_id); setCashTab('register'); }}>
                            <td><b>{r.category}</b></td>
                            <td style={{ textAlign: 'right' }}>{fmtUsd(r.current_amount)}</td>
                            <td style={{ textAlign: 'right' }}>{fmtUsd(r.prior_amount)}</td>
                            <td style={{ textAlign: 'right' }} className={Number(r.delta_amount) > 0 ? 'neg' : 'pos'}>
                              {Number(r.delta_amount) > 0 ? '+' : ''}{fmtUsd(r.delta_amount)}
                            </td>
                            <td style={{ textAlign: 'right' }} className={r.delta_pct > 0 ? 'neg' : 'pos'}>
                              {r.delta_pct > 0 ? '+' : ''}{r.delta_pct.toFixed(1)}%
                            </td>
                          </tr>
                        ))}
                        {compareData.rows.length === 0 && (
                          <tr><td colSpan={5} style={{ color: 'var(--muted)' }}>No expense variance rows for this period yet.</td></tr>
                        )}
                      </tbody>
                    </table>
                  )}
                </div>
              </div>
            )}

          </>
        )}

        {hub === 'portfolio' && (
          <>
            <div className="header-row">
              <h1>Investment Portfolio</h1>
              <div style={{ display: 'flex', gap: 8 }}>
                <button className="btn" onClick={() => api.updateQuotes('auto').then((m) => { notify(m); refreshAll(); }).catch((e) => notify(`${e}`))}>Sync Live Quotes</button>
                <button className="btn btn-primary" onClick={async () => { setScreener(await api.runScreener()); notify('Screener refreshed.'); }}>Run Screener</button>
              </div>
            </div>

            {analytics && (
<div className="kpi-grid">
                <div className="card"><div className="kpi-label">Portfolio Value</div><div className="kpi-value tabular">{fmtUsd(analytics.total_market_value)}</div></div>
                <div className="card"><div className="kpi-label">Total Return vs SPY</div><div className="kpi-value tabular pos">+{analytics.total_return_pct}%</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>SPY Benchmark: +{analytics.benchmark_spy_ytd_pct}%</div></div>
                <div className="card"><div className="kpi-label">Est. Annual Dividends</div><div className="kpi-value tabular pos">{fmtUsd(analytics.est_annual_dividends)}</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>Yield: {analytics.portfolio_yield_pct}%</div></div>
                <div className="card"><div className="kpi-label">Weighted Expense Ratio</div><div className="kpi-value tabular">{analytics.weighted_expense_ratio_pct}%</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>Est. Fee Drag: {fmtUsd(analytics.est_annual_fee_drag)}/yr</div></div>
              </div>
            )}

            <div className="subtabs">
              <button className={`btn ${portTab === 'screener' ? 'btn-primary' : ''}`} onClick={() => setPortTab('screener')}>Screener &amp; AI Dossier</button>
              <button className={`btn ${portTab === 'holdings' ? 'btn-primary' : ''}`} onClick={() => setPortTab('holdings')}>Holdings &amp; Fees</button>
              <button className={`btn ${portTab === 'ledger' ? 'btn-primary' : ''}`} onClick={() => setPortTab('ledger')}>Ledger</button>
              <button className={`btn ${portTab === 'tickers' ? 'btn-primary' : ''}`} onClick={() => setPortTab('tickers')}>Ticker DB &amp; Quotes</button>
              <button className={`btn ${portTab === 'allocation' ? 'btn-primary' : ''}`} onClick={() => setPortTab('allocation')}>Allocation &amp; Rebalance</button>
              <button className={`btn ${portTab === 'taxlots' ? 'btn-primary' : ''}`} onClick={() => setPortTab('taxlots')}>Tax Lots &amp; Gains ({taxLots.length})</button>
              <button className={`btn ${portTab === 'watchlist' ? 'btn-primary' : ''}`} onClick={() => setPortTab('watchlist')}>Watchlist &amp; Alerts</button>
              <button className={`btn ${portTab === 'simulator' ? 'btn-primary' : ''}`} onClick={() => setPortTab('simulator')}>Pre-Trade Simulator</button>
            </div>

            {portTab === 'screener' && (
              <ScreenerDossierPanel
                screener={screener}
                setScreener={setScreener}
                selectedThesis={selectedThesis}
                setSelectedThesis={setSelectedThesis}
                ollamaUrl={ollamaUrl}
                ollamaModel={ollamaModel}
                fmtUsd={fmtUsd}
                signalBadge={signalBadge}
                notify={notify}
                onSimulate={(t, p) => { setSimTicker(t); setSimPrice(p); setSimAction('BUY'); setPortTab('simulator'); }}
              />
            )}

            {portTab === 'holdings' && (
              <HoldingsManagerPanel
                onImportStatement={() => setHub('vault')}
                accounts={tree}
                holdings={holdings}
                investmentRollups={investmentRollups}
                fmtUsd={fmtUsd}
                notify={notify}
                onRefresh={refreshAll}
              />
            )}

            {portTab === 'ledger' && (
              <div className="card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 12, flexWrap: 'wrap', marginBottom: 12 }}>
                  <h2 style={{ margin: 0 }}>Investment Account Ledger</h2>
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
                    <select
                      value={portLedgerAcctId}
                      onChange={(e) => setPortLedgerAcctId(e.target.value)}
                      style={{ minWidth: 220 }}
                    >
                      {investmentRollups.length === 0 && <option value="">No investment accounts</option>}
                      {investmentRollups.map((r) => (
                        <option key={r.account_id} value={r.account_id}>
                          {r.account_name} ({fmtUsd(r.market_value)})
                        </option>
                      ))}
                    </select>
                    <button
                      className="btn btn-sm"
                      disabled={!portLedgerAcctId || portLedgerLoading}
                      onClick={async () => {
                        if (!portLedgerAcctId) return;
                        setPortLedgerLoading(true);
                        try {
                          setPortLedgerRows(await api.getAccountRegister(portLedgerAcctId, true, ''));
                        } catch (e) {
                          notify(`${e}`);
                        } finally {
                          setPortLedgerLoading(false);
                        }
                      }}
                    >
                      {portLedgerLoading ? 'Loading…' : 'Refresh'}
                    </button>
                    {portLedgerAcctId && (
                      <button
                        className="btn btn-sm"
                        onClick={() => {
                          setSelectedAcctId(portLedgerAcctId);
                          setHub('cash');
                        }}
                      >
                        Open Full Register
                      </button>
                    )}
                  </div>
                </div>
                {portLedgerAcctId && (
                  <div style={{ padding: 10, borderRadius: 8, border: '1px solid var(--border)', background: 'rgba(148, 163, 184, 0.06)', marginBottom: 12 }}>
                    <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 8 }}>Record Investment Trade / Dividend (Syncs Ledger, Holdings &amp; Tax Lots)</div>
                    <div style={{ display: 'grid', gridTemplateColumns: '0.8fr 0.8fr 0.8fr 0.8fr 0.7fr 1fr 1.2fr auto', gap: 6, alignItems: 'center' }}>
                      <select value={tradeAction} onChange={(e) => setTradeAction(e.target.value as 'BUY' | 'SELL' | 'DIVIDEND' | 'REINVEST' | 'FEE')}>
                        <option value="BUY">Buy</option>
                        <option value="SELL">Sell</option>
                        <option value="DIVIDEND">Dividend</option>
                        <option value="REINVEST">DRIP</option>
                        <option value="FEE">Fee</option>
                      </select>
                      <input placeholder="Ticker" value={tradeTicker} onChange={(e) => setTradeTicker(e.target.value.toUpperCase())} />
                      <input type="number" step="0.0001" placeholder="Shares" value={tradeShares} onChange={(e) => setTradeShares(e.target.value)} disabled={tradeAction === 'FEE'} />
                      <input type="number" step="0.01" placeholder={tradeAction === 'DIVIDEND' || tradeAction === 'FEE' ? 'Amount $' : 'Price $'} value={tradePrice} onChange={(e) => setTradePrice(e.target.value)} />
                      <input type="number" step="0.01" placeholder="Fee $" value={tradeFee} onChange={(e) => setTradeFee(e.target.value)} />
                      <input type="date" value={tradeDate} onChange={(e) => setTradeDate(e.target.value)} />
                      <select value={tradeOffsetAcct} onChange={(e) => setTradeOffsetAcct(e.target.value)}>
                        <option value="">Auto Cash/Category Offset</option>
                        {tree.filter((n) => n.account.id !== portLedgerAcctId).map((n) => (
                          <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                        ))}
                      </select>
                      <button
                        className="btn btn-sm btn-primary"
                        disabled={tradeBusy || !tradeTicker.trim()}
                        onClick={async () => {
                          setTradeBusy(true);
                          try {
                            const res = await api.recordInvestmentTrade({
                              account_id: portLedgerAcctId,
                              cash_account_id: tradeOffsetAcct || null,
                              offset_account_id: tradeOffsetAcct || null,
                              ticker: tradeTicker.trim().toUpperCase(),
                              asset_class: 'US Equity',
                              action: tradeAction,
                              date: tradeDate,
                              shares: tradeAction === 'DIVIDEND' || tradeAction === 'FEE' ? '0' : (tradeShares || '0'),
                              price: tradePrice || '0',
                              fee: tradeFee || '0',
                              lot_method: 'fifo',
                              specific_lot_id: null,
                              memo: tradeMemo,
                            });
                            notify(res.message);
                            setTradeMemo('');
                            setPortLedgerRows(await api.getAccountRegister(portLedgerAcctId, true, ''));
                            await refreshAll();
                          } catch (e) { notify(`${e}`); } finally { setTradeBusy(false); }
                        }}
                      >{tradeBusy ? 'Saving…' : 'Post Trade'}</button>
                    </div>
                  </div>
                )}
                {!portLedgerAcctId ? (
                  <div style={{ fontSize: 13, color: 'var(--muted)' }}>No investment accounts found.</div>
                ) : portLedgerRows.length === 0 ? (
                  <div style={{ fontSize: 13, color: 'var(--muted)' }}>
                    {portLedgerLoading ? 'Loading transactions…' : 'No transactions recorded for this investment account.'}
                  </div>
                ) : (
                  <table>
                    <thead>
                      <tr>
                        <th>Date</th>
                        <th>Description</th>
                        <th>Counter-Account / Transfer</th>
                        <th>Status</th>
                        <th className="right">Amount</th>
                        <th className="right">Running Balance</th>
                      </tr>
                    </thead>
                    <tbody>
                      {portLedgerRows.map((row) => (
                        <tr key={row.id}>
                          <td className="tabular">{row.date}</td>
                          <td>
                            {row.description}
                            {row.needs_review && (
                              <span className="badge badge-warn" style={{ marginLeft: 6 }}>Review</span>
                            )}
                          </td>
                          <td style={{ color: 'var(--muted)', fontSize: 12 }}>{row.transfer_summary}</td>
                          <td>{row.reconcile_state}</td>
                          <td className={`right tabular ${parseFloat(row.account_amount) < 0 ? 'neg' : 'pos'}`}>
                            {fmtUsd(row.account_amount)}
                          </td>
                          <td className="right tabular">
                            {row.running_balance !== null ? fmtUsd(row.running_balance) : '—'}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            )}

            {portTab === 'tickers' && (
              <TickerQuotesPanel notify={notify} onPricesUpdated={refreshAll} />
            )}

            {portTab === 'allocation' && analytics && (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
                <div className="card">
                  <h2>Portfolio Asset Allocation Mix</h2>
                  <DonutChart
                    slices={analytics.drift_rows.map((r) => ({ label: r.asset_class, value: Number(r.actual_value) || 0 }))}
                    centerLabel="Portfolio MV"
                    centerValue={fmtUsd(analytics.total_market_value)}
                    fmtUsd={(v) => fmtUsd(v)}
                  />
                </div>
                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <h2 style={{ margin: 0 }}>Target Allocation Drift &amp; Rebalancing Plan</h2>
                    <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                      <input placeholder="New Asset Class" value={newAllocClass} onChange={(e) => setNewAllocClass(e.target.value)} style={{ width: 140 }} />
                      <input type="number" step="1" placeholder="Target %" value={newAllocPct} onChange={(e) => setNewAllocPct(e.target.value)} style={{ width: 80 }} />
                      <button className="btn btn-sm btn-primary" onClick={async () => {
                        if (!newAllocClass.trim()) return;
                        try {
                          await api.upsertAllocationTarget(newAllocClass.trim(), Number(newAllocPct) || 0);
                          setNewAllocClass('');
                          notify('Allocation target saved.');
                          await refreshAll();
                        } catch (e) { notify(`${e}`); }
                      }}>+ Target</button>
                    </div>
                  </div>
                  <table>
                    <thead><tr><th>Asset Class</th><th className="right">Actual Value</th><th className="right">Actual %</th><th className="right">Target %</th><th className="right">Drift</th><th>Action</th><th></th></tr></thead>
                    <tbody>
                      {analytics.drift_rows.map((r) => (
                        <tr key={r.asset_class}>
                          <td><b>{r.asset_class}</b></td>
                          <td className="right tabular">{fmtUsd(r.actual_value)}</td>
                          <td className="right tabular">{r.actual_pct}%</td>
                          <td className="right tabular">
                            <input
                              type="number"
                              step="0.5"
                              value={allocDrafts[r.asset_class] ?? String(r.target_pct)}
                              onChange={(e) => setAllocDrafts((p) => ({ ...p, [r.asset_class]: e.target.value }))}
                              style={{ width: 72, textAlign: 'right' }}
                            />%
                          </td>
                          <td className={`right tabular ${Math.abs(r.drift_pct) >= 5 ? 'warn' : ''}`}>{r.drift_pct > 0 ? `+${r.drift_pct}%` : `${r.drift_pct}%`}</td>
                          <td><span className="badge badge-buy">{r.rebalance_action}</span></td>
                          <td className="right">
                            <button className="btn btn-sm" onClick={async () => {
                              try {
                                const val = Number(allocDrafts[r.asset_class] ?? r.target_pct);
                                await api.upsertAllocationTarget(r.asset_class, val);
                                notify(`Saved ${r.asset_class} target (${val}%).`);
                                await refreshAll();
                              } catch (e) { notify(`${e}`); }
                            }}>Save</button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {portTab === 'watchlist' && (
              <div className="card">
                <h2>Watchlist &amp; Buy-Target Price Alerts</h2>
                <div style={{ display: 'flex', gap: 8, marginBottom: 14 }}>
                  <input placeholder="Ticker (e.g. VTI)" value={wlTicker} onChange={(e) => setWlTicker(e.target.value.toUpperCase())} />
                  <input placeholder="Target Price ($)" value={wlTarget} onChange={(e) => setWlTarget(e.target.value)} />
                  <input placeholder="Thesis / Note" value={wlNotes} onChange={(e) => setWlNotes(e.target.value)} style={{ flex: 1 }} />
                  <button className="btn btn-primary" onClick={async () => {
                    if (!wlTicker || !wlTarget) return;
                    notify(await api.addWatchlistItem(wlTicker, wlTarget, wlNotes));
                    setWlTicker(''); setWlTarget(''); setWlNotes(''); await refreshAll();
                  }}>Add Alert</button>
                </div>
                <table>
                  <thead><tr><th>Ticker</th><th className="right">Current</th><th className="right">Target Buy</th><th>Status</th><th>Notes</th><th className="right">Actions</th></tr></thead>
                  <tbody>
                    {watchlist.map((w) => (
                      <tr key={w.id}>
                        <td><b>{w.ticker}</b></td>
                        <td className="right tabular">{fmtUsd(w.current_price)}</td>
                        <td className="right tabular">{fmtUsd(w.target_buy_price)}</td>
                        <td><span className={`badge ${w.alert_triggered ? 'badge-strong' : 'badge-hold'}`}>{w.alert_triggered ? 'TRIGGERED' : 'Watching'}</span></td>
                        <td style={{ color: 'var(--muted)' }}>{w.notes}</td>
                        <td className="right">
                          <button className="btn btn-sm btn-danger" onClick={async () => {
                            if (!window.confirm(`Remove ${w.ticker} from watchlist?`)) return;
                            try {
                              await api.deleteWatchlistItem(w.id);
                              notify(`Removed ${w.ticker} from watchlist.`);
                              await refreshAll();
                            } catch (e) { notify(`${e}`); }
                          }}>Del</button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}

            {portTab === 'taxlots' && (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
                {analytics && (
                  <div className="kpi-grid">
                    <div className="kpi-card"><div className="kpi-label">Time-Weighted Return (TWR)</div><div className="kpi-value">{(analytics.twr_pct ?? analytics.total_return_pct).toFixed(1)}%</div></div>
                    <div className="kpi-card"><div className="kpi-label">Money-Weighted (MWR / IRR)</div><div className="kpi-value">{(analytics.mwr_irr_pct ?? analytics.total_return_pct).toFixed(1)}%</div></div>
                    <div className="kpi-card"><div className="kpi-label">Open Tax Lots</div><div className="kpi-value">{taxLots.length}</div></div>
                    <div className="kpi-card"><div className="kpi-label">Realized Disposals</div><div className="kpi-value">{lotDisposals.length}</div></div>
                  </div>
                )}
                <div className="grid-2">
                  <div className="card">
                    <h2>Add Tax Lot</h2>
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
                      <label><div className="kpi-label">Account</div>
                        <select value={lotAcctId} onChange={(e) => setLotAcctId(e.target.value)} style={{ width: '100%', marginTop: 4 }}>
                          <option value="">Select account...</option>
                          {tree.filter((n) => n.account.account_type === 'Asset' && !n.has_children).map((n) => (
                            <option key={n.account.id} value={n.account.id}>{n.account.name}</option>
                          ))}
                        </select>
                      </label>
                      <label><div className="kpi-label">Ticker</div><input value={lotTicker} onChange={(e) => setLotTicker(e.target.value.toUpperCase())} style={{ width: '100%', marginTop: 4 }} /></label>
                      <label><div className="kpi-label">Acquired Date</div><input type="date" value={lotDate} onChange={(e) => setLotDate(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                      <label><div className="kpi-label">Shares</div><input value={lotShares} onChange={(e) => setLotShares(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                      <label><div className="kpi-label">Cost Basis / Share ($)</div><input value={lotBasis} onChange={(e) => setLotBasis(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                    </div>
                    <button className="btn btn-primary" style={{ marginTop: 12 }} onClick={async () => {
                      if (!lotAcctId || !lotTicker.trim()) { notify('Select an account and ticker.'); return; }
                      try {
                        notify(await api.addTaxLot(lotAcctId, lotTicker, lotDate, lotShares, lotBasis));
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>+ Add Tax Lot</button>
                  </div>

                  <div className="card">
                    <h2>Record Sale / Lot Disposal</h2>
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
                      <label><div className="kpi-label">Account</div>
                        <select value={sellAcctId} onChange={(e) => setSellAcctId(e.target.value)} style={{ width: '100%', marginTop: 4 }}>
                          <option value="">Auto-match by ticker...</option>
                          {tree.filter((n) => n.account.account_type === 'Asset').map((n) => (
                            <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                          ))}
                        </select>
                      </label>
                      <label><div className="kpi-label">Ticker</div>
                        <input value={sellTicker} onChange={(e) => setSellTicker(e.target.value.toUpperCase())} placeholder="VTI" style={{ width: '100%', marginTop: 4 }} />
                      </label>
                      <label><div className="kpi-label">Method</div>
                        <select value={sellMethod} onChange={(e) => setSellMethod(e.target.value as 'fifo' | 'lifo' | 'hifo' | 'mintax' | 'specific_id')} style={{ width: '100%', marginTop: 4 }}>
                          <option value="fifo">FIFO (First-In, First-Out)</option>
                          <option value="lifo">LIFO (Last-In, First-Out)</option>
                          <option value="hifo">HIFO (Highest Cost Basis First)</option>
                          <option value="mintax">MinTax (Tax-Minimizing Lot Order)</option>
                          <option value="specific_id">Specific Lot ID</option>
                        </select>
                      </label>
                      <label><div className="kpi-label">Sale Date</div><input type="date" value={sellDate} onChange={(e) => setSellDate(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                      <label><div className="kpi-label">Shares to Sell</div><input value={sellShares} onChange={(e) => setSellShares(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                      <label><div className="kpi-label">Sale Price / Share ($)</div><input value={sellPrice} onChange={(e) => setSellPrice(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                      {sellMethod === 'specific_id' && (
                        <label style={{ gridColumn: '1 / -1' }}><div className="kpi-label">Specific Lot</div>
                          <select value={sellLotId} onChange={(e) => setSellLotId(e.target.value)} style={{ width: '100%', marginTop: 4 }}>
                            <option value="">Choose lot...</option>
                            {taxLots.map((l) => <option key={l.id} value={l.id}>{l.ticker} — {l.acquired_date} ({l.remaining_shares} sh @ ${l.cost_basis_per_share})</option>)}
                          </select>
                        </label>
                      )}
                    </div>
                    <button className="btn btn-primary" style={{ marginTop: 12 }} onClick={async () => {
                      const sym = sellTicker.trim().toUpperCase();
                      const chosenLot = sellMethod === 'specific_id' && sellLotId ? taxLots.find((l) => l.id === sellLotId) : undefined;
                      const acct = sellAcctId || chosenLot?.account_id || taxLots.find((l) => l.ticker.toUpperCase() === sym)?.account_id || '';
                      const targetTicker = chosenLot?.ticker || sym;
                      if (!acct || !targetTicker) { notify('Select an account and ticker with open lots.'); return; }
                      try {
                        const created = await api.disposeTaxLots(acct, targetTicker, sellDate, sellShares, sellPrice, sellMethod, sellMethod === 'specific_id' ? (sellLotId || null) : null);
                        notify(`Recorded ${created.length} lot disposal(s).`);
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>Record Disposal</button>
                  </div>
                </div>

                <div className="card">
                  <h2>Tax-Loss Harvesting (TLH) Radar — Taxable Accounts</h2>
                  {tlhCandidates.length === 0 ? (
                    <div style={{ fontSize: 13, color: 'var(--muted)' }}>No open taxable lots currently showing unrealized losses (&gt;$10).</div>
                  ) : (
                    <table>
                      <thead><tr><th>Ticker</th><th>Account</th><th>Acquired</th><th className="right">Loss</th><th className="right">Est. Tax Savings</th><th>30-Day Wash-Sale Status</th><th>Suggested Swap ETFs</th></tr></thead>
                      <tbody>
                        {tlhCandidates.map((c) => (
                          <tr key={c.lot_id}>
                            <td><b>{c.ticker}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>({c.is_long_term ? 'LT' : 'ST'})</span></td>
                            <td>{c.account_name}</td>
                            <td>{c.acquired_date}</td>
                            <td className="right tabular neg">{fmtUsd(c.unrealized_loss)}</td>
                            <td className="right tabular pos">{fmtUsd(c.est_tax_savings)}</td>
                            <td><span className={`badge ${c.wash_sale_conflict ? 'badge-sell' : 'badge-strong'}`}>{c.wash_sale_reason}</span></td>
                            <td style={{ fontSize: 12 }}>{c.replacement_etfs.length > 0 ? c.replacement_etfs.join(', ') : 'Non-identical sector ETF'}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  )}
                </div>

                {annualTax && (
                  <div className="card">
                    <h2>{annualTax.year} Annual Tax Summary (Realized Gains &amp; Yield)</h2>
                    <div className="kpi-grid">
                      <div className="kpi-card"><div className="kpi-label">Short-Term Realized</div><div className={`kpi-value tabular ${Number(annualTax.short_term_realized_gain) >= 0 ? 'pos' : 'neg'}`}>{fmtUsd(annualTax.short_term_realized_gain)}</div></div>
                      <div className="kpi-card"><div className="kpi-label">Long-Term Realized</div><div className={`kpi-value tabular ${Number(annualTax.long_term_realized_gain) >= 0 ? 'pos' : 'neg'}`}>{fmtUsd(annualTax.long_term_realized_gain)}</div></div>
                      <div className="kpi-card"><div className="kpi-label">Taxable Dividends</div><div className="kpi-value tabular">{fmtUsd(annualTax.dividend_income)}</div></div>
                      <div className="kpi-card"><div className="kpi-label">Interest Income</div><div className="kpi-value tabular">{fmtUsd(annualTax.interest_income)}</div></div>
                    </div>
                  </div>
                )}

                <div className="card">
                  <h2>Open Tax Lots</h2>
                  <table>
                    <thead><tr><th>Ticker</th><th>Account</th><th>Acquired</th><th>Term</th><th style={{ textAlign: 'right' }}>Rem. Shares</th><th style={{ textAlign: 'right' }}>Basis/Sh</th><th style={{ textAlign: 'right' }}>Unrealized</th><th></th></tr></thead>
                    <tbody>
                      {taxLots.map((l) => (
                        <tr key={l.id}>
                          <td><b>{l.ticker}</b></td>
                          <td>{l.account_name}</td>
                          <td>{l.acquired_date}</td>
                          <td><span className={`badge ${l.is_long_term ? 'badge-strong' : 'badge-watch'}`}>{l.is_long_term ? 'Long-Term' : 'Short-Term'} ({l.holding_days}d)</span></td>
                          <td style={{ textAlign: 'right' }}>{l.remaining_shares}</td>
                          <td style={{ textAlign: 'right' }}>{fmtUsd(l.cost_basis_per_share)}</td>
                          <td style={{ textAlign: 'right' }} className={Number(l.unrealized_gain) >= 0 ? 'pos' : 'neg'}>{fmtUsd(l.unrealized_gain)}</td>
                          <td><button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete tax lot for ${l.ticker}?`)) return; await api.deleteTaxLot(l.id); await refreshAll(); }}>Delete</button></td>
                        </tr>
                      ))}
                      {taxLots.length === 0 && <tr><td colSpan={8} style={{ color: 'var(--muted)' }}>No tax lots recorded yet.</td></tr>}
                    </tbody>
                  </table>
                </div>

                <div className="card">
                  <h2>Realized Capital Gains &amp; Disposals</h2>
                  <table>
                    <thead><tr><th>Date</th><th>Ticker</th><th>Account</th><th>Term</th><th style={{ textAlign: 'right' }}>Shares</th><th style={{ textAlign: 'right' }}>Proceeds</th><th style={{ textAlign: 'right' }}>Cost Basis</th><th style={{ textAlign: 'right' }}>Realized Gain</th></tr></thead>
                    <tbody>
                      {lotDisposals.map((d) => (
                        <tr key={d.id}>
                          <td>{d.disposed_date}</td>
                          <td><b>{d.ticker}</b></td>
                          <td>{d.account_name}</td>
                          <td><span className={`badge ${d.is_long_term ? 'badge-strong' : 'badge-watch'}`}>{d.is_long_term ? 'Long-Term' : 'Short-Term'}</span></td>
                          <td style={{ textAlign: 'right' }}>{d.shares}</td>
                          <td style={{ textAlign: 'right' }}>{fmtUsd(d.proceeds)}</td>
                          <td style={{ textAlign: 'right' }}>{fmtUsd(d.cost_basis)}</td>
                          <td style={{ textAlign: 'right' }} className={Number(d.realized_gain) >= 0 ? 'pos' : 'neg'}><b>{fmtUsd(d.realized_gain)}</b></td>
                        </tr>
                      ))}
                      {lotDisposals.length === 0 && <tr><td colSpan={8} style={{ color: 'var(--muted)' }}>No realized disposals yet.</td></tr>}
                    </tbody>
                  </table>
                </div>

                {analytics?.sector_breakdown && analytics.sector_breakdown.length > 0 && (
                  <div className="card">
                    <h2>Sector Allocation Breakdown</h2>
                    <table>
                      <thead><tr><th>Sector</th><th style={{ textAlign: 'right' }}>Market Value</th><th style={{ textAlign: 'right' }}>Weight</th></tr></thead>
                      <tbody>
                        {analytics.sector_breakdown.map((s) => (
                          <tr key={s.sector}><td><b>{s.sector}</b></td><td style={{ textAlign: 'right' }}>{fmtUsd(s.market_value)}</td><td style={{ textAlign: 'right' }}>{s.weight_pct.toFixed(1)}%</td></tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>
            )}

            {portTab === 'simulator' && (
              <div className="grid-2">
                <div className="card">
                  <h2>Pre-Trade Impact Simulator</h2>
                  <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 10 }}>
                    <label><div className="kpi-label">Account</div><select value={simAcct} onChange={(e) => setSimAcct(e.target.value)} style={{ width: '100%', marginTop: 4 }}>{tree.filter((n) => n.account.account_type === 'Asset' && !n.has_children).map((n) => <option key={n.account.id} value={n.account.id}>{n.account.name} ({n.account.tax_bucket})</option>)}</select></label>
                    <label><div className="kpi-label">Action</div><select value={simAction} onChange={(e) => setSimAction(e.target.value)} style={{ width: '100%', marginTop: 4 }}><option value="BUY">BUY</option><option value="SELL">SELL</option></select></label>
                    <label><div className="kpi-label">Ticker</div><input value={simTicker} onChange={(e) => setSimTicker(e.target.value.toUpperCase())} style={{ width: '100%', marginTop: 4 }} /></label>
                    <label><div className="kpi-label">Shares</div><input value={simShares} onChange={(e) => setSimShares(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                    <label><div className="kpi-label">Price ($)</div><input value={simPrice} onChange={(e) => setSimPrice(e.target.value)} style={{ width: '100%', marginTop: 4 }} /></label>
                    <label><div className="kpi-label">Est. 2026 MAGI ($)</div><input type="number" value={simMagi} onChange={(e) => setSimMagi(Number(e.target.value))} style={{ width: '100%', marginTop: 4 }} /></label>
                  </div>
                  <div style={{ display: 'flex', gap: 10, marginTop: 14 }}>
                    <button className="btn btn-primary" onClick={async () => setSimOut(await api.simulateTrade({ account_id: simAcct, ticker: simTicker, action: simAction, shares: simShares, price: simPrice, estimated_magi_before: simMagi }))}>Run Impact Check</button>
                    <button className="btn" onClick={async () => { notify(await api.commitTrade({ accountId: simAcct, ticker: simTicker, assetClass: 'US Equity', action: simAction, shares: simShares, price: simPrice })); await refreshAll(); }}>Commit Trade</button>
                  </div>
                </div>
                <div className="card">
                  <h2>Impact Check Output</h2>
                  {simOut ? (
                    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                      <div><b>Trade Value:</b> {fmtUsd(simOut.trade_value)} · Post Weight: <b>{simOut.post_trade_ticker_weight_pct}%</b></div>
                      <div><b>Tax Placement ({simOut.target_bucket}):</b> {simOut.tax_placement_advice}</div>
                      <div><b>Wash-Sale Guard:</b> <span className={simOut.wash_sale_risk ? 'neg' : 'pos'}>{simOut.wash_sale_note}</span></div>
                      <div><b>2026 IRMAA Headroom:</b> <span className={simOut.irmaa_breached ? 'neg' : 'pos'}>{fmtUsd(simOut.irmaa_headroom_after)}</span></div>
                    </div>
                  ) : <p style={{ color: 'var(--muted)' }}>Run check to inspect weight, wash-sale rules, and IRMAA cliff impact.</p>}
                </div>
              </div>
            )}
          </>
        )}

        {hub === 'goals' && (
          <>
            <h1>Goals &amp; Debt Payoff Lab</h1>
            <div className="grid-2">
              <div className="card">
                <h2>Savings &amp; Milestone Goals</h2>
                <div style={{ display: 'grid', gridTemplateColumns: '1.2fr 0.9fr 0.8fr 0.8fr', gap: 6, marginBottom: 8 }}>
                  <input placeholder="Goal name" value={goalName} onChange={(e) => setGoalName(e.target.value)} />
                  <input placeholder="Category" value={goalCat} onChange={(e) => setGoalCat(e.target.value)} />
                  <input type="number" step="0.01" placeholder="Target $" value={goalTarget} onChange={(e) => setGoalTarget(e.target.value)} />
                  <input type="number" step="0.01" placeholder="Current $" value={goalCurrent} onChange={(e) => setGoalCurrent(e.target.value)} disabled={!!goalLinkedAcct} title={goalLinkedAcct ? 'Auto-synced from linked account' : 'Current saved amount'} />
                </div>
                <div style={{ display: 'flex', gap: 6, alignItems: 'center', marginBottom: 14, flexWrap: 'wrap' }}>
                  <input type="date" value={goalDate} onChange={(e) => setGoalDate(e.target.value)} />
                  <input type="number" min={1} max={99} value={goalPriority} onChange={(e) => setGoalPriority(Number(e.target.value))} style={{ width: 64 }} title="Priority rank (1 = highest)" />
                  <select value={goalLinkedAcct} onChange={(e) => setGoalLinkedAcct(e.target.value)} style={{ flex: 1, minWidth: 150 }}>
                    <option value="">Manual balance (no linked account)</option>
                    {tree.filter((n) => n.account.account_type === 'Asset').map((n) => (
                      <option key={n.account.id} value={n.account.id}>Link: {n.full_path}</option>
                    ))}
                  </select>
                  <button className="btn btn-primary btn-sm" onClick={async () => {
                    if (!goalName.trim()) { notify('Enter a goal name.'); return; }
                    try {
                      await api.upsertGoal(goalEditId, goalName, goalCat, goalTarget, goalCurrent, goalDate, goalPriority, goalLinkedAcct || null);
                      setGoalEditId(null); setGoalName(''); setGoalTarget('10000'); setGoalCurrent('0'); setGoalLinkedAcct('');
                      notify('Savings goal saved.');
                      await refreshAll();
                    } catch (e) { notify(`${e}`); }
                  }}>{goalEditId ? 'Update Goal' : '+ Add Goal'}</button>
                  {goalEditId && <button className="btn btn-sm" onClick={() => { setGoalEditId(null); setGoalName(''); }}>Cancel</button>}
                </div>

                {goals.length === 0 && <div style={{ color: 'var(--muted)', fontSize: 13 }}>No savings goals yet. Add one above.</div>}
                {goals.map((g) => (
                  <div key={g.id} style={{ marginBottom: 14 }}>
                    <div className="header-row">
                      <span>
                        <span className="badge badge-strong" style={{ marginRight: 6 }}>P{g.priority}</span>
                        <b>{g.name}</b> <span className="badge badge-hold">{g.category}</span>
                        {g.linked_account_name && <span style={{ fontSize: 11, color: 'var(--sky)', marginLeft: 6 }}>⇄ {g.linked_account_name}</span>}
                      </span>
                      <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                        <span className="tabular">{fmtUsd(g.current_amount)} / {fmtUsd(g.target_amount)} ({g.progress_pct}%)</span>
                        <button className="btn btn-sm" onClick={() => {
                          setGoalEditId(g.id); setGoalName(g.name); setGoalCat(g.category);
                          setGoalTarget(g.target_amount); setGoalCurrent(g.current_amount);
                          setGoalDate(g.target_date); setGoalPriority(g.priority); setGoalLinkedAcct(g.linked_account_id ?? '');
                        }}>Edit</button>
                        <button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete goal "${g.name}"?`)) return; await api.deleteGoal(g.id); notify('Goal deleted.'); await refreshAll(); }}>Del</button>
                      </span>
                    </div>
                    <div className="gauge-bar"><div className="gauge-fill" style={{ width: `${g.progress_pct}%` }} /></div>
                    <div style={{ fontSize: 12, color: 'var(--muted)' }}>Target: {g.target_date} · Needed: {fmtUsd(g.monthly_needed)}/mo</div>
                  </div>
                ))}
              </div>

              <div className="card">
                <h2>Debt Payoff Modeler (Snowball vs. Avalanche)</h2>
                <div style={{ display: 'grid', gridTemplateColumns: '1.2fr 0.8fr 0.6fr 0.8fr', gap: 6, marginBottom: 8 }}>
                  <input placeholder="Debt name (e.g. Auto Loan)" value={debtName} onChange={(e) => setDebtName(e.target.value)} />
                  <input type="number" step="0.01" placeholder="Balance $" value={debtBal} onChange={(e) => setDebtBal(e.target.value)} />
                  <input type="number" step="0.01" placeholder="APR %" value={debtApr} onChange={(e) => setDebtApr(e.target.value)} />
                  <input type="number" step="0.01" placeholder="Min Pay $" value={debtMinPay} onChange={(e) => setDebtMinPay(e.target.value)} />
                </div>
                <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 12, flexWrap: 'wrap' }}>
                  <select value={debtLinkedAcct} onChange={(e) => setDebtLinkedAcct(e.target.value)} style={{ flex: 1, minWidth: 150 }}>
                    <option value="">Optional liability account link</option>
                    {tree.filter((n) => n.account.account_type === 'Liability').map((n) => (
                      <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
                    ))}
                  </select>
                  <button className="btn btn-primary btn-sm" onClick={async () => {
                    if (!debtName.trim()) { notify('Enter a debt name.'); return; }
                    try {
                      await api.upsertDebtItem(debtEditId, debtName, debtBal, parseFloat(debtApr) || 0, debtMinPay, debtLinkedAcct || null);
                      setDebtEditId(null); setDebtName(''); setDebtBal('5000'); setDebtApr('6.5'); setDebtMinPay('150'); setDebtLinkedAcct('');
                      notify('Debt item saved.');
                      await refreshAll();
                    } catch (e) { notify(`${e}`); }
                  }}>{debtEditId ? 'Update Debt' : '+ Add Debt'}</button>
                  {debtEditId && <button className="btn btn-sm" onClick={() => { setDebtEditId(null); setDebtName(''); }}>Cancel</button>}
                </div>

                {debtItems.length > 0 && (
                  <table style={{ marginBottom: 12 }}>
                    <thead><tr><th>Debt</th><th className="right">Balance</th><th className="right">APR</th><th className="right">Min/mo</th><th className="right">Actions</th></tr></thead>
                    <tbody>
                      {debtItems.map((d) => (
                        <tr key={d.id}>
                          <td><b>{d.name}</b></td>
                          <td className="right tabular">{fmtUsd(d.balance)}</td>
                          <td className="right tabular">{d.apr_pct}%</td>
                          <td className="right tabular">{fmtUsd(d.min_payment)}</td>
                          <td className="right">
                            <button className="btn btn-sm" onClick={() => {
                              setDebtEditId(d.id); setDebtName(d.name); setDebtBal(d.balance);
                              setDebtApr(String(d.apr_pct)); setDebtMinPay(d.min_payment); setDebtLinkedAcct(d.linked_account_id ?? '');
                            }}>Edit</button>{' '}
                            <button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete debt "${d.name}"?`)) return; await api.deleteDebtItem(d.id); notify('Debt deleted.'); await refreshAll(); }}>Del</button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}

                <div style={{ display: 'flex', gap: 10, alignItems: 'center', marginBottom: 12 }}>
                  <span>Extra Monthly Payment ($):</span>
                  <input type="number" value={extraDebtPay} onChange={(e) => setExtraDebtPay(Number(e.target.value))} style={{ width: 110 }} />
                  <button className="btn btn-primary btn-sm" onClick={refreshAll}>Recalculate</button>
                </div>
                {debtCmp ? (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                    <div><b>Snowball (Smallest Balance First):</b> {debtCmp.snowball_months} months · Total Interest: {fmtUsd(debtCmp.snowball_interest)}</div>
                    <div><b>Avalanche (Highest APR First):</b> {debtCmp.avalanche_months} months · Total Interest: {fmtUsd(debtCmp.avalanche_interest)}</div>
                    <div className="pos"><b>Interest Saved with Avalanche:</b> {fmtUsd(debtCmp.interest_saved_by_avalanche)}</div>
                  </div>
                ) : (
                  <div style={{ fontSize: 13, color: 'var(--muted)' }}>Add one or more debts above to compare Snowball vs. Avalanche payoff schedules.</div>
                )}
              </div>
            </div>
          </>
        )}

        {hub === 'retirement' && retOut && (
          <>
            <div className="header-row">
              <h1>Retirement, Life-Events &amp; 2026/2027 Tax Lab</h1>
              <div style={{ display: 'flex', gap: 8 }}>
                <button className="btn" onClick={async () => {
                  let taxable = 0, trad = 0, roth = 0;
                  for (const n of tree) {
                    if (n.has_children || n.account.account_type !== 'Asset') continue;
                    const bal = Number(n.direct_balance) || 0;
                    if (n.account.tax_bucket === 'Traditional') trad += bal;
                    else if (n.account.tax_bucket === 'Roth') roth += bal;
                    else if (n.account.asset_category === 'Investments' || n.account.tax_bucket === 'Taxable') taxable += bal;
                  }
                  const updated = { ...retInput, taxable_balance: Math.round(taxable), traditional_balance: Math.round(trad), roth_balance: Math.round(roth) };
                  setRetInput(updated);
                  setRetOut(await api.runRetirement(updated));
                  notify('Synced portfolio bucket balances from ledger.');
                }}>Sync Ledger Balances</button>
                <button className="btn btn-primary" onClick={async () => setRetOut(await api.runRetirement(retInput))}>Run Simulation</button>
              </div>
            </div>
            <div className="card" style={{ marginBottom: 14 }}>
              <h2>Monte Carlo Wealth Trajectory Cone (P10 / P50 / P90 — Bucket &amp; RMD-Aware)</h2>
              <MonteCarloConeChart projections={retOut.projections} fmtUsd={(v) => fmtUsd(v)} />
            </div>
            <div className="kpi-grid">
              <div className="card"><div className="kpi-label">Monte Carlo Success</div><div className="kpi-value tabular pos">{retOut.success_rate_pct}%</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>Est. MAGI: {fmtUsd(retOut.current_est_magi)}</div></div>
              <div className="card"><div className="kpi-label">2026 IRMAA / 22% Roth Headroom</div><div className="kpi-value tabular pos">{fmtUsd(retOut.irmaa_headroom)}</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>22% Bracket: {fmtUsd(retOut.roth_conversion_headroom_22pct)} · Rec. Conv: {fmtUsd(retOut.recommended_annual_roth_conversion ?? 0)}/yr</div></div>
              <div className="card"><div className="kpi-label">SECURE 2.0 RMD Start (Age {retOut.rmd_start_age ?? 75})</div><div className="kpi-value tabular" style={{ fontSize: 18 }}>Peak RMD: {fmtUsd(retOut.peak_est_rmd ?? 0)}</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>401(k) Limit: {fmtUsd(retOut.limits_2026.k401_base)} / {fmtUsd(retOut.limits_2027.k401_base)}</div></div>
              <div className="card"><div className="kpi-label">2026 / 2027 IRA &amp; HSA</div><div className="kpi-value tabular" style={{ fontSize: 18 }}>{fmtUsd(retOut.limits_2026.ira_base + retOut.limits_2026.ira_catchup_50)} IRA (50+)</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>{retOut.ss_claiming_notes || 'Family HSA: $8,750 / $9,000'}</div></div>
            </div>

            <div className="card">
              <h2>Dual-Spouse, Bucket &amp; Life-Event What-If Parameters</h2>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: 10 }}>
                <label><div className="kpi-label">Spouse A Age</div><input type="number" value={retInput.spouse_a_age} onChange={(e) => setRetInput({ ...retInput, spouse_a_age: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Spouse B Age</div><input type="number" value={retInput.spouse_b_age} onChange={(e) => setRetInput({ ...retInput, spouse_b_age: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Spouse A SS Age</div><input type="number" value={retInput.spouse_a_ss_age} onChange={(e) => setRetInput({ ...retInput, spouse_a_ss_age: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Spouse B SS Age</div><input type="number" value={retInput.spouse_b_ss_age} onChange={(e) => setRetInput({ ...retInput, spouse_b_ss_age: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Spouse A SS ($/yr)</div><input type="number" value={retInput.spouse_a_ss_annual} onChange={(e) => setRetInput({ ...retInput, spouse_a_ss_annual: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Spouse B SS ($/yr)</div><input type="number" value={retInput.spouse_b_ss_annual} onChange={(e) => setRetInput({ ...retInput, spouse_b_ss_annual: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Taxable Balance ($)</div><input type="number" value={retInput.taxable_balance} onChange={(e) => setRetInput({ ...retInput, taxable_balance: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Traditional IRA/401k ($)</div><input type="number" value={retInput.traditional_balance} onChange={(e) => setRetInput({ ...retInput, traditional_balance: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Roth Balance ($)</div><input type="number" value={retInput.roth_balance} onChange={(e) => setRetInput({ ...retInput, roth_balance: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Annual Spending ($)</div><input type="number" value={retInput.annual_spending} onChange={(e) => setRetInput({ ...retInput, annual_spending: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Pre-Medicare Bridge ($/yr)</div><input type="number" value={retInput.healthcare_bridge_annual} onChange={(e) => setRetInput({ ...retInput, healthcare_bridge_annual: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Part-Time Inc ($/yr)</div><input type="number" value={retInput.part_time_income_annual} onChange={(e) => setRetInput({ ...retInput, part_time_income_annual: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Part-Time Years</div><input type="number" value={retInput.part_time_years} onChange={(e) => setRetInput({ ...retInput, part_time_years: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Exp. Return (%)</div><input type="number" step="0.25" value={retInput.expected_return_pct} onChange={(e) => setRetInput({ ...retInput, expected_return_pct: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Inflation (%)</div><input type="number" step="0.25" value={retInput.inflation_pct} onChange={(e) => setRetInput({ ...retInput, inflation_pct: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Life Event Year (+Yrs)</div><input type="number" value={retInput.life_event_year_offset} onChange={(e) => setRetInput({ ...retInput, life_event_year_offset: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Life Event Delta (+/- $)</div><input type="number" value={retInput.life_event_delta} onChange={(e) => setRetInput({ ...retInput, life_event_delta: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
              </div>
            </div>

            <div className="card" style={{ marginTop: 14 }}>
              <div className="header-row" style={{ marginBottom: 10 }}>
                <div>
                  <h2 style={{ margin: 0 }}>Historical Cohort Backtesting (1928–2025) &amp; Plan A vs. Plan B</h2>
                  <div style={{ fontSize: 12, color: 'var(--muted)' }}>Tests your exact parameters across every historical 30-year rolling sequence with configurable withdrawal ordering and dynamic spending guardrails.</div>
                </div>
                <button className="btn btn-primary" onClick={async () => {
                  try {
                    const planB = { ...retInput, annual_spending: planBSpend };
                    const optsB: BacktestOptions = { ...btOpts, withdrawal_order: planBOrder, enable_guardrails: planBGuardrails };
                    setScenarioCmp(await api.compareRetirementScenarios('Plan A (Current)', retInput, btOpts, 'Plan B (Comparison)', planB, optsB));
                  } catch (e) { notify(`${e}`); }
                }}>Run Historical Backtest &amp; Compare</button>
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(175px, 1fr))', gap: 10, marginBottom: 12 }}>
                <label><div className="kpi-label">Plan A Withdrawal Order</div>
                  <select value={btOpts.withdrawal_order} onChange={(e) => setBtOpts({ ...btOpts, withdrawal_order: e.target.value as BacktestOptions['withdrawal_order'] })} style={{ width: '100%', marginTop: 4 }}>
                    <option value="taxable_first">Taxable → Trad → Roth</option>
                    <option value="pro_rata">Pro-Rata Blend</option>
                    <option value="traditional_first">Traditional → Taxable → Roth</option>
                  </select>
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, marginTop: 16 }}>
                  <input type="checkbox" checked={btOpts.enable_guardrails} onChange={(e) => setBtOpts({ ...btOpts, enable_guardrails: e.target.checked })} /> Plan A Dynamic Guardrails (-10% / +5%)
                </label>
                <label><div className="kpi-label">Plan B Annual Spending ($)</div>
                  <input type="number" value={planBSpend} onChange={(e) => setPlanBSpend(Number(e.target.value))} style={{ width: '100%', marginTop: 4 }} />
                </label>
                <label><div className="kpi-label">Plan B Withdrawal Order</div>
                  <select value={planBOrder} onChange={(e) => setPlanBOrder(e.target.value as BacktestOptions['withdrawal_order'])} style={{ width: '100%', marginTop: 4 }}>
                    <option value="taxable_first">Taxable → Trad → Roth</option>
                    <option value="pro_rata">Pro-Rata Blend</option>
                    <option value="traditional_first">Traditional → Taxable → Roth</option>
                  </select>
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, marginTop: 16 }}>
                  <input type="checkbox" checked={planBGuardrails} onChange={(e) => setPlanBGuardrails(e.target.checked)} /> Plan B Guardrails
                </label>
              </div>
              {scenarioCmp && (
                <table>
                  <thead>
                    <tr>
                      <th>Metric</th>
                      <th style={{ textAlign: 'right' }}>{scenarioCmp.plan_a_label}</th>
                      <th style={{ textAlign: 'right' }}>{scenarioCmp.plan_b_label}</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr><td>Monte Carlo Success Rate</td><td style={{ textAlign: 'right' }}><b>{scenarioCmp.plan_a_mc_success_pct.toFixed(1)}%</b></td><td style={{ textAlign: 'right' }}><b>{scenarioCmp.plan_b_mc_success_pct.toFixed(1)}%</b></td></tr>
                    <tr><td>Historical 30-Yr Cohort Success ({scenarioCmp.plan_a_backtest.total_cohorts} cohorts)</td><td style={{ textAlign: 'right' }}><b>{scenarioCmp.plan_a_hist_success_pct.toFixed(1)}%</b></td><td style={{ textAlign: 'right' }}><b>{scenarioCmp.plan_b_hist_success_pct.toFixed(1)}%</b></td></tr>
                    <tr><td>Historical Median Ending Balance</td><td style={{ textAlign: 'right' }}>{fmtUsd(scenarioCmp.plan_a_hist_median_end)}</td><td style={{ textAlign: 'right' }}>{fmtUsd(scenarioCmp.plan_b_hist_median_end)}</td></tr>
                    <tr><td>Worst Historical Cohort</td><td style={{ textAlign: 'right' }}>{scenarioCmp.plan_a_backtest.worst_cohort_year} ({fmtUsd(scenarioCmp.plan_a_backtest.worst_ending_balance)})</td><td style={{ textAlign: 'right' }}>{scenarioCmp.plan_b_backtest.worst_cohort_year} ({fmtUsd(scenarioCmp.plan_b_backtest.worst_ending_balance)})</td></tr>
                    <tr><td>Est. Lifetime Sequencing Tax Saved</td><td style={{ textAlign: 'right' }} className="pos">{fmtUsd(scenarioCmp.plan_a_backtest.est_lifetime_tax_saved)}</td><td style={{ textAlign: 'right' }} className="pos">{fmtUsd(scenarioCmp.plan_b_backtest.est_lifetime_tax_saved)}</td></tr>
                  </tbody>
                </table>
              )}
            </div>

            <div className="card" style={{ marginTop: 14 }}>
              <h2>Mortgage Refinance &amp; Rent-vs.-Buy Calculator</h2>
              <div className="grid-2">
                <div>
                  <h3 style={{ fontSize: 13, marginTop: 0 }}>Mortgage Refinance Break-Even</h3>
                  <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 10 }}>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Balance ($)<input type="number" value={refiIn.current_balance} onChange={(e) => setRefiIn({ ...refiIn, current_balance: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Current Rate (%)<input type="number" step="0.125" value={refiIn.current_rate_pct} onChange={(e) => setRefiIn({ ...refiIn, current_rate_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Remaining Months<input type="number" value={refiIn.remaining_months} onChange={(e) => setRefiIn({ ...refiIn, remaining_months: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>New Rate (%)<input type="number" step="0.125" value={refiIn.new_rate_pct} onChange={(e) => setRefiIn({ ...refiIn, new_rate_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>New Term (Months)<input type="number" value={refiIn.new_term_months} onChange={(e) => setRefiIn({ ...refiIn, new_term_months: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Closing Costs ($)<input type="number" value={refiIn.closing_costs} onChange={(e) => setRefiIn({ ...refiIn, closing_costs: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                  </div>
                  <button className="btn btn-primary" onClick={async () => setRefiOut(await api.calculateMortgageRefi(refiIn))}>Calculate Refinance</button>
                  {refiOut && (
                    <div style={{ marginTop: 10, fontSize: 12, lineHeight: 1.6 }}>
                      <div>Current P&amp;I: <b>{fmtUsd(refiOut.current_monthly_payment)}/mo</b> → New P&amp;I: <b>{fmtUsd(refiOut.new_monthly_payment)}/mo</b></div>
                      <div>Monthly Savings: <b className={refiOut.monthly_savings >= 0 ? 'pos' : 'neg'}>{fmtUsd(refiOut.monthly_savings)}/mo</b> | Break-Even: <b>{refiOut.break_even_months ? `${refiOut.break_even_months} mo` : 'Never'}</b></div>
                      <div>Net Lifetime Savings: <b className={refiOut.net_lifetime_savings >= 0 ? 'pos' : 'neg'}>{fmtUsd(refiOut.net_lifetime_savings)}</b></div>
                    </div>
                  )}
                </div>

                <div>
                  <h3 style={{ fontSize: 13, marginTop: 0 }}>Rent vs. Buy Wealth Impact</h3>
                  <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 10 }}>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Home Price ($)<input type="number" value={rvbIn.home_price} onChange={(e) => setRvbIn({ ...rvbIn, home_price: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Down Payment (%)<input type="number" value={rvbIn.down_payment_pct} onChange={(e) => setRvbIn({ ...rvbIn, down_payment_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Mortgage Rate (%)<input type="number" step="0.125" value={rvbIn.mortgage_rate_pct} onChange={(e) => setRvbIn({ ...rvbIn, mortgage_rate_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Term (Years)<input type="number" value={rvbIn.term_years} onChange={(e) => setRvbIn({ ...rvbIn, term_years: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Property Tax (%)<input type="number" step="0.1" value={rvbIn.property_tax_pct} onChange={(e) => setRvbIn({ ...rvbIn, property_tax_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Maintenance (%)<input type="number" step="0.1" value={rvbIn.maintenance_pct} onChange={(e) => setRvbIn({ ...rvbIn, maintenance_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Home Appreciation (%)<input type="number" step="0.25" value={rvbIn.home_appreciation_pct} onChange={(e) => setRvbIn({ ...rvbIn, home_appreciation_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Monthly Rent ($)<input type="number" value={rvbIn.monthly_rent} onChange={(e) => setRvbIn({ ...rvbIn, monthly_rent: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Rent Growth (%)<input type="number" step="0.25" value={rvbIn.rent_growth_pct} onChange={(e) => setRvbIn({ ...rvbIn, rent_growth_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Horizon (Years)<input type="number" value={rvbIn.horizon_years} onChange={(e) => setRvbIn({ ...rvbIn, horizon_years: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                    <label style={{ fontSize: 11, color: 'var(--muted)' }}>Invest Return (%)<input type="number" step="0.5" value={rvbIn.investment_return_pct} onChange={(e) => setRvbIn({ ...rvbIn, investment_return_pct: Number(e.target.value) })} style={{ width: '100%' }} /></label>
                  </div>
                  <button className="btn btn-primary" onClick={async () => setRvbOut(await api.calculateRentVsBuy(rvbIn))}>Compare Rent vs. Buy</button>
                  {rvbOut && (
                    <div style={{ marginTop: 10, fontSize: 12, lineHeight: 1.6 }}>
                      <div>Buy Net Wealth: <b>{fmtUsd(rvbOut.buy_net_wealth)}</b> | Rent + Invest Wealth: <b>{fmtUsd(rvbOut.rent_net_wealth)}</b></div>
                      <div>Buy Advantage: <b className={rvbOut.buy_advantage >= 0 ? 'pos' : 'neg'}>{fmtUsd(rvbOut.buy_advantage)}</b> | Break-Even Year: <b>{rvbOut.break_even_year ?? 'Beyond Horizon'}</b></div>
                    </div>
                  )}
                </div>
              </div>
            </div>

          </>
        )}

        {hub === 'vault' && (
          <>
            <h1>Vault, Connectivity &amp; Estate Hub</h1>
            <div style={{ display: 'flex', gap: 8, marginBottom: 14, flexWrap: 'wrap' }}>
              {([
                ['all', 'All Sections'],
                ['imports', 'Bank Sync & Imports'],
                ['backups', 'Backups, Encrypted .mwbak & Tax'],
                ['estate', 'Estate, ICE & Insurance'],
                ['system', 'System, AI, Alerts, FX & Categories'],
              ] as const).map(([key, label]) => (
                <button
                  key={key}
                  className={`btn btn-sm ${vaultSection === key ? 'btn-primary' : ''}`}
                  onClick={() => setVaultSection(key)}
                >
                  {label}
                </button>
              ))}
            </div>
            <div className={vaultSection === 'all' ? 'grid-2' : ''}>
              {(vaultSection === 'all' || vaultSection === 'imports') && (
              <div className="card">
                <h2>SimpleFIN Bridge (Local-First Bank Sync)</h2>
                <p style={{ fontSize: 12, color: 'var(--muted)', marginTop: 0 }}>
                  Paste a one-time Setup Token from <code>bridge.simplefin.org</code> (~$1.50/mo) to sync banks directly to local SQLite with zero cloud middleman.
                </p>
                <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
                  <input placeholder="Base64 SimpleFIN Setup Token" value={sfToken} onChange={(e) => setSfToken(e.target.value)} style={{ flex: 1 }} />
                  <button className="btn btn-primary" onClick={async () => {
                    if (!sfToken.trim()) return;
                    try { notify(await api.claimSimpleFin(sfToken)); setSfToken(''); } catch (e) { notify(`${e}`); }
                  }}>Claim Token</button>
                </div>
                <button className="btn" onClick={async () => {
                  try { const r = await api.syncSimpleFinNow(30); notify(r.message); await refreshAll(); } catch (e) { notify(`${e}`); }
                }}>Sync Last 30 Days Now</button>

                <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
                <h2>GnuCash Book Importer</h2>
                <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
                  <input placeholder="/path/to/finances.gnucash" value={gncPath} onChange={(e) => setGncPath(e.target.value)} style={{ flex: 1 }} />
                  <button className="btn" onClick={async () => { const p = await api.pickFile('Select GnuCash File'); if (p) setGncPath(p); }}>Browse...</button>
                </div>
                <div style={{ display: 'flex', gap: 16, marginBottom: 10 }}>
                  <label><input type="checkbox" checked={skipHidden} onChange={(e) => setSkipHidden(e.target.checked)} /> Skip hidden</label>
                  <label><input type="checkbox" checked={skipClosed} onChange={(e) => setSkipClosed(e.target.checked)} /> Skip closed</label>
                </div>
                <button className="btn btn-primary" onClick={async () => {
                  if (!gncPath.trim()) return;
                  try { const r = await api.importGnuCash(gncPath, skipHidden, skipClosed); notify(r.message); await refreshAll(); } catch (e) { notify(`${e}`); }
                }}>Import GnuCash</button>

                <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
                <h2>Guided Statement &amp; Book Import Wizard</h2>
                {(() => {
                  const flatAccts: { id: string; name: string; type: string }[] = [];
                  const walk = (nodes: any[]) => {
                    for (const n of nodes || []) {
                      if (n?.account?.id) {
                        flatAccts.push({
                          id: n.account.id,
                          name: n.account.name,
                          type: String(n.account.account_type || 'Account'),
                        });
                      }
                      if (n?.children?.length) walk(n.children);
                    }
                  };
                  walk(tree);

                  const activeTarget = stmtTargetAcct || (flatAccts.find((a) => /check|bank|card|asset|liab/i.test(a.type + ' ' + a.name))?.id ?? flatAccts[0]?.id ?? '');
                  const activeOffset = stmtOffsetAcct || (flatAccts.find((a) => /uncat|exp|inc/i.test(a.type + ' ' + a.name))?.id ?? flatAccts[flatAccts.length - 1]?.id ?? '');

                  return (
                    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
                      <div style={{ padding: 10, borderRadius: 6, border: '1px solid var(--border)', background: 'rgba(255,255,255,0.02)' }}>
                        <div style={{ fontWeight: 600, marginBottom: 4 }}>
                          Accounts ({flatAccts.length} in book)
                        </div>
                        <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 8 }}>
                          {flatAccts.length === 0
                            ? 'Your book is currently empty. Either import a .gnucash file above to bring your existing accounts in, or create starter accounts below to import a statement right away.'
                            : 'Accounts are ready. You can import additional .gnucash accounts above or proceed straight to statement mapping below.'}
                        </div>
                        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                          <button className="btn" onClick={async () => {
                            try {
                              notify(await api.createStarterAccounts());
                              await refreshAll();
                            } catch (e) { notify(`${e}`); }
                          }}>Create Starter Accounts</button>
                          <button className="btn" onClick={() => setHub('cash')}>Open Cash &amp; Flow Register</button>
                        </div>
                      </div>

                      <div style={{ padding: 10, borderRadius: 6, border: '1px solid var(--border)', background: 'rgba(255,255,255,0.02)' }}>
                        <div style={{ fontWeight: 600, marginBottom: 4 }}>
                          Select Statement (.QFX / .OFX / .QIF / .CSV / .PDF) &amp; Map Accounts
                        </div>
                        <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 8 }}>
                          <b>Target Account:</b> The bank checking or credit card account the statement came from.{' '}
                          <b>Default Offset:</b> The fallback expense, income, or clearing account used when a transaction has no matching Smart Rule.
                        </div>
                        <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
                          <input placeholder="/path/to/statement.qfx, .ofx, .qif, .csv, or .pdf" value={stmtPath} onChange={(e) => setStmtPath(e.target.value)} style={{ flex: 1 }} />
                          <button className="btn" onClick={async () => { const p = await api.pickFile('Select QFX, OFX, QIF, CSV, or PDF Statement'); if (p) { setStmtPath(p); await loadCsvPreview(p); api.inspectStatementMetadata(p).then((m) => { setStmtMeta(m); if (m.ledger_balance) setStmtEndingBal(m.ledger_balance); }).catch(() => setStmtMeta(null)); } }}>Browse...</button>
                          {stmtPath.toLowerCase().endsWith('.csv') && (
                            <button className="btn" onClick={() => loadCsvPreview(stmtPath)}>Preview CSV</button>
                          )}
                        </div>
                        {stmtPath.toLowerCase().endsWith('.csv') && csvPreview && (
                          <div style={{ padding: 10, marginBottom: 10, borderRadius: 6, border: '1px solid var(--sky)', background: 'rgba(56,189,248,0.06)' }}>
                            <div className="header-row" style={{ marginBottom: 8 }}>
                              <strong style={{ fontSize: 12 }}>CSV Column Mapping ({csvPreview.headers.length} columns detected)</strong>
                              <div style={{ display: 'flex', gap: 10, fontSize: 12 }}>
                                <label><input type="checkbox" checked={csvMap.has_header} onChange={(e) => setCsvMap({ ...csvMap, has_header: e.target.checked })} /> Header Row</label>
                                <label><input type="checkbox" checked={csvMap.negate_amount} onChange={(e) => setCsvMap({ ...csvMap, negate_amount: e.target.checked })} /> Flip Sign</label>
                                <label><input type="checkbox" checked={csvSplitCols} onChange={(e) => {
                                  const on = e.target.checked;
                                  setCsvSplitCols(on);
                                  setCsvMap({ ...csvMap, amount_col: on ? null : 2, debit_col: on ? 2 : null, credit_col: on ? Math.min(3, csvPreview.headers.length - 1) : null });
                                }} /> Separate Debit/Credit</label>
                              </div>
                            </div>
                            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(140px, 1fr))', gap: 8, marginBottom: 8 }}>
                              <label style={{ fontSize: 11, color: 'var(--muted)' }}>
                                Date Column
                                <select value={csvMap.date_col} onChange={(e) => setCsvMap({ ...csvMap, date_col: Number(e.target.value) })} style={{ width: '100%', marginTop: 3 }}>
                                  {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                                </select>
                              </label>
                              <label style={{ fontSize: 11, color: 'var(--muted)' }}>
                                Description Column
                                <select value={csvMap.desc_col} onChange={(e) => setCsvMap({ ...csvMap, desc_col: Number(e.target.value) })} style={{ width: '100%', marginTop: 3 }}>
                                  {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                                </select>
                              </label>
                              {!csvSplitCols ? (
                                <label style={{ fontSize: 11, color: 'var(--muted)' }}>
                                  Amount Column
                                  <select value={csvMap.amount_col ?? 0} onChange={(e) => setCsvMap({ ...csvMap, amount_col: Number(e.target.value) })} style={{ width: '100%', marginTop: 3 }}>
                                    {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                                  </select>
                                </label>
                              ) : (
                                <>
                                  <label style={{ fontSize: 11, color: 'var(--muted)' }}>
                                    Debit Column
                                    <select value={csvMap.debit_col ?? 0} onChange={(e) => setCsvMap({ ...csvMap, debit_col: Number(e.target.value) })} style={{ width: '100%', marginTop: 3 }}>
                                      {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                                    </select>
                                  </label>
                                  <label style={{ fontSize: 11, color: 'var(--muted)' }}>
                                    Credit Column
                                    <select value={csvMap.credit_col ?? 0} onChange={(e) => setCsvMap({ ...csvMap, credit_col: Number(e.target.value) })} style={{ width: '100%', marginTop: 3 }}>
                                      {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                                    </select>
                                  </label>
                                </>
                              )}
                              <label style={{ fontSize: 11, color: 'var(--muted)' }}>
                                Memo (Optional)
                                <select value={csvMap.memo_col ?? -1} onChange={(e) => { const v = Number(e.target.value); setCsvMap({ ...csvMap, memo_col: v < 0 ? null : v }); }} style={{ width: '100%', marginTop: 3 }}>
                                  <option value={-1}>(None)</option>
                                  {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                                </select>
                              </label>
                            </div>
                            {csvPreview.sample_rows.length > 0 && (
                              <div style={{ overflowX: 'auto', fontSize: 11 }}>
                                <table>
                                  <thead><tr>{csvPreview.headers.map((h, i) => <th key={i}>{h}</th>)}</tr></thead>
                                  <tbody>
                                    {csvPreview.sample_rows.slice(0, 3).map((r, ri) => (
                                      <tr key={ri}>{r.map((c, ci) => <td key={ci}>{c}</td>)}</tr>
                                    ))}
                                  </tbody>
                                </table>
                              </div>
                            )}
                          </div>
                        )}
                        {stmtMeta && (
                          <div style={{ padding: 10, marginBottom: 10, borderRadius: 6, border: '1px solid var(--sky)', background: 'rgba(56,189,248,0.06)' }}>
                            <div className="header-row" style={{ gap: 8, flexWrap: 'wrap' }}>
                              <div style={{ fontSize: 12 }}>
                                <b>Detected Account:</b> {stmtMeta.suggested_name} ({stmtMeta.account_type} / {stmtMeta.asset_category})
                                {stmtMeta.ledger_balance ? ` • Statement Balance: ${fmtUsd(stmtMeta.ledger_balance)}` : ' • No balance tag in file (enter current balance below)'}
                              </div>
                              <button className="btn btn-sm btn-primary" onClick={async () => {
                                try {
                                  const newId = `stmt_${Date.now()}`;
                                  await api.upsertAccount({
                                    id: newId,
                                    parent_id: null,
                                    name: stmtMeta.suggested_name,
                                    account_type: stmtMeta.account_type as Account['account_type'],
                                    tax_bucket: stmtMeta.asset_category === 'Investments' ? 'Taxable' : 'Exempt',
                                    currency: stmtMeta.currency || 'USD',
                                    owner: 'Joint',
                                    is_liquid: true,
                                    asset_category: stmtMeta.asset_category || 'Cash',
                                    linked_asset_id: null,
                                    hidden: false,
                                    closed: false,
                                    beneficiary: '',
                                  });
                                  setStmtTargetAcct(newId);
                                  await refreshAll();
                                  notify(`Created account "${stmtMeta.suggested_name}" and selected as Target.`);
                                } catch (e) { notify(`${e}`); }
                              }}>+ Create Account from Statement</button>
                            </div>
                            <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginTop: 8, flexWrap: 'wrap' }}>
                              <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                                <input type="checkbox" checked={stmtApplyBal} onChange={(e) => setStmtApplyBal(e.target.checked)} /> Set final balance after import:
                              </label>
                              <input
                                placeholder="Current / Ending Balance (e.g. 2450.75)"
                                value={stmtEndingBal}
                                onChange={(e) => setStmtEndingBal(e.target.value)}
                                style={{ width: 220 }}
                              />
                              <button className="btn btn-sm" disabled={!activeTarget || !stmtEndingBal.trim()} onClick={async () => {
                                try {
                                  await api.setAccountEndingBalance(activeTarget, stmtEndingBal.trim(), stmtMeta?.balance_as_of ?? null, Boolean(stmtMeta?.ledger_balance));
                                  await refreshAll();
                                  notify('Account ending balance aligned via Opening Balances.');
                                } catch (e) { notify(`${e}`); }
                              }}>Apply Balance Now</button>
                            </div>
                          </div>
                        )}
                        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 10 }}>
                          <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                            Target Account (Bank / Card)
                            <select value={activeTarget} onChange={(e) => setStmtTargetAcct(e.target.value)} style={{ width: '100%', marginTop: 4 }} disabled={flatAccts.length === 0}>
                              {flatAccts.length === 0 && <option value="">No accounts yet — create starter accounts above</option>}
                              {flatAccts.map((a) => <option key={a.id} value={a.id}>[{a.type}] {a.name}</option>)}
                            </select>
                          </label>
                          <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                            Default Offset / Category
                            <select value={activeOffset} onChange={(e) => setStmtOffsetAcct(e.target.value)} style={{ width: '100%', marginTop: 4 }} disabled={flatAccts.length === 0}>
                              {flatAccts.length === 0 && <option value="">No accounts yet — create starter accounts above</option>}
                              {flatAccts.map((a) => <option key={a.id} value={a.id}>[{a.type}] {a.name}</option>)}
                            </select>
                          </label>
                        </div>
                        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', alignItems: 'center', marginBottom: 10, padding: '8px 10px', borderRadius: 8, background: 'rgba(148, 163, 184, 0.08)' }}>
                          <span style={{ fontSize: 12, color: 'var(--muted)', marginRight: 4 }}>Import Date Filter:</span>
                          {(['all', '3m', '6m', '9m', 'custom'] as const).map((p) => (
                            <button
                              key={p}
                              className={`btn btn-sm ${stmtDatePreset === p ? 'btn-primary' : ''}`}
                              onClick={() => applyStmtDatePreset(p)}
                            >
                              {p === 'all' ? 'All Dates' : p === '3m' ? 'Last 3M' : p === '6m' ? 'Last 6M' : p === '9m' ? 'Last 9M' : 'Custom'}
                            </button>
                          ))}
                          <input
                            type="date"
                            value={stmtDateFrom}
                            onChange={(e) => { setStmtDatePreset('custom'); setStmtDateFrom(e.target.value); }}
                            style={{ width: 138 }}
                            title="Import From Date"
                          />
                          <span style={{ fontSize: 12, color: 'var(--muted)' }}>to</span>
                          <input
                            type="date"
                            value={stmtDateTo}
                            onChange={(e) => { setStmtDatePreset('custom'); setStmtDateTo(e.target.value); }}
                            style={{ width: 138 }}
                            title="Import To Date"
                          />
                          {(stmtDateFrom || stmtDateTo) && (
                            <button className="btn btn-sm" onClick={() => applyStmtDatePreset('all')}>Clear</button>
                          )}
                        </div>
                        <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                          <button className="btn btn-primary" disabled={flatAccts.length === 0 || stmtImportBusy} onClick={async () => {
                            if (!stmtPath.trim() || !activeTarget || !activeOffset) {
                              notify('Ensure accounts exist and select a .qfx, .ofx, .qif, or .csv statement file.');
                              return;
                            }
                            setStmtImportBusy(true);
                            try {
                              const isCsv = stmtPath.toLowerCase().endsWith('.csv');
                              const preview = await api.previewStatementImport(
                                stmtPath,
                                activeTarget,
                                isCsv ? csvMap : null,
                                stmtDateFrom || null,
                                stmtDateTo || null,
                              );
                              if (preview.total_rows === 0) {
                                const filtNote = preview.filtered_out_count ? ` (${preview.filtered_out_count} excluded by date filter)` : '';
                                notify(`No transactions found in ${preview.file_name}${filtNote}.`);
                              } else {
                                const initActions: Record<number, 'import' | 'match' | 'skip'> = {};
                                preview.candidates.forEach((c) => {
                                  initActions[c.row_index] = (c.default_action === 'match' || c.default_action === 'skip') ? c.default_action : 'import';
                                });
                                setStmtImportActions(initActions);
                                setStmtAiSuggestions({});
                                setStmtRowOverrides({});
                                setStmtAiProgress(null);
                                setStmtQuickAcct(null);
                                setStmtImportNote(null);
                                setStmtImportPreview(preview);
                              }
                            } catch (e) { notify(`${e}`); }
                            finally { setStmtImportBusy(false); }
                          }}>{stmtImportBusy ? 'Scanning Statement...' : 'Review & Import Statement'}</button>
                        </div>

                        {stmtImportPreview && (
                          <div style={{
                            position: 'fixed', inset: 0, background: 'rgba(2, 6, 23, 0.78)', zIndex: 1200,
                            display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 20,
                          }}>
                            <div className="card" style={{ width: 'min(1040px, 95vw)', maxHeight: '88vh', display: 'flex', flexDirection: 'column', gap: 12, margin: 0 }}>
                              <div className="header-row">
                                <div>
                                  <h2 style={{ margin: 0 }}>Review Statement Matches — {stmtImportPreview.file_name} ({stmtImportPreview.format})</h2>
                                  <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 4 }}>
                                    Found <b>{stmtImportPreview.total_rows}</b> rows: <span className="badge badge-strong">{stmtImportPreview.new_count} New</span>{' '}
                                    <span className="badge badge-watch">{stmtImportPreview.matched_count} Potential Matches</span>{' '}
                                    <span className="badge">{stmtImportPreview.duplicate_count} Exact Duplicates</span>
                                  </div>
                                </div>
                                <button className="btn" onClick={() => setStmtImportPreview(null)}>Close</button>
                              </div>

                              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', alignItems: 'center', fontSize: 12 }}>
                                <span style={{ color: 'var(--muted)' }}>Set Row Actions:</span>
                                <button className="btn" onClick={() => {
                                  const next: Record<number, 'import' | 'match' | 'skip'> = {};
                                  stmtImportPreview.candidates.forEach((c) => {
                                    next[c.row_index] = (c.default_action === 'match' || c.default_action === 'skip') ? c.default_action : 'import';
                                  });
                                  setStmtImportActions(next);
                                  setStmtImportNote('Row actions reset to recommended defaults. Click "Confirm & Apply" below to save.');
                                }}>Recommended</button>
                                <button className="btn" onClick={() => {
                                  const next: Record<number, 'import' | 'match' | 'skip'> = {};
                                  stmtImportPreview.candidates.forEach((c) => {
                                    next[c.row_index] = c.match_status === 'new' ? 'import' : 'skip';
                                  });
                                  setStmtImportActions(next);
                                  setStmtImportNote('Set new rows to Import and all matches/duplicates to Skip. Click "Confirm & Apply" to run.');
                                }}>New Only (Skip Matches)</button>
                                <button className="btn" onClick={() => {
                                  const next: Record<number, 'import' | 'match' | 'skip'> = {};
                                  stmtImportPreview.candidates.forEach((c) => { next[c.row_index] = 'import'; });
                                  setStmtImportActions(next);
                                  setStmtImportNote(`Set all ${stmtImportPreview.candidates.length} rows to Import as New. Click "Confirm & Apply" to run.`);
                                }}>Mark All as New</button>
                                <button className="btn" onClick={() => {
                                  const next: Record<number, 'import' | 'match' | 'skip'> = {};
                                  stmtImportPreview.candidates.forEach((c) => { next[c.row_index] = 'skip'; });
                                  setStmtImportActions(next);
                                  setStmtImportNote('All rows set to Skip.');
                                }}>Skip All</button>
                                {(() => {
                                  const runCategorize = async (forceOffline: boolean) => {
                                    const toCategorize = stmtImportPreview.candidates.filter(
                                      (c) => (stmtImportActions[c.row_index] ?? 'import') === 'import' && !c.matched_tx_id && !stmtManualMatches[c.row_index]
                                    );
                                    if (toCategorize.length === 0) {
                                      setStmtImportNote('No rows marked "Import as New" to categorize.');
                                      return;
                                    }
                                    stmtAiCancelRef.current = false;
                                    setStmtAiBusy(true);
                                    const modeLabel = forceOffline ? 'Offline' : 'AI';
                                    setStmtAiProgress({ done: 0, total: toCategorize.length, label: modeLabel });
                                    setStmtImportNote(`${modeLabel} categorizing ${toCategorize.length} row(s)...`);
                                    let offlineFallback = forceOffline;
                                    let doneCount = 0;
                                    const chunkSize = 15;
                                    try {
                                      for (let i = 0; i < toCategorize.length; i += chunkSize) {
                                        if (stmtAiCancelRef.current) {
                                          setStmtImportNote(`Categorization cancelled after ${doneCount}/${toCategorize.length} row(s).`);
                                          break;
                                        }
                                        const slice = toCategorize.slice(i, i + chunkSize);
                                        const inputs = slice.map((c) => ({
                                          item_id: String(c.row_index),
                                          date: c.date,
                                          description: c.description,
                                          memo: c.memo,
                                          amount: String(c.amount),
                                        }));
                                        const suggs = await api.suggestAiCategories(inputs, true, offlineFallback);
                                        if (!offlineFallback && suggs.some((s) => s.source.includes('AI fallback'))) {
                                          offlineFallback = true;
                                        }
                                        setStmtAiSuggestions((prev) => {
                                          const next = { ...prev };
                                          suggs.forEach((s) => { next[Number(s.item_id)] = s; });
                                          return next;
                                        });
                                        doneCount += slice.length;
                                        setStmtAiProgress({
                                          done: doneCount,
                                          total: toCategorize.length,
                                          label: offlineFallback ? 'Offline Fallback' : modeLabel,
                                        });
                                      }
                                      if (!stmtAiCancelRef.current) {
                                        setStmtImportNote(
                                          `Categorized ${doneCount} row(s) (${offlineFallback ? 'Offline Heuristics' : 'AI'}). Review or adjust per-row categories below, then click "Confirm & Apply".`
                                        );
                                      }
                                    } catch (e) {
                                      setStmtImportNote(`Categorization error: ${e}`);
                                    } finally {
                                      setStmtAiBusy(false);
                                      setStmtAiProgress(null);
                                    }
                                  };
                                  return (
                                    <>
                                      <button
                                        className="btn btn-primary"
                                        disabled={stmtAiBusy || stmtImportBusy}
                                        onClick={() => runCategorize(false)}
                                      >
                                        {stmtAiBusy ? 'Categorizing...' : 'AI Suggest Categories'}
                                      </button>
                                      <button
                                        className="btn"
                                        disabled={stmtAiBusy || stmtImportBusy}
                                        onClick={() => runCategorize(true)}
                                      >
                                        Offline Categorize
                                      </button>
                                      {stmtAiBusy && (
                                        <button
                                          className="btn"
                                          onClick={() => { stmtAiCancelRef.current = true; }}
                                        >
                                          Cancel
                                        </button>
                                      )}
                                    </>
                                  );
                                })()}
                              </div>
                              {stmtAiProgress && (
                                <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
                                  <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12 }}>
                                    <span><b>{stmtAiProgress.label}:</b> {stmtAiProgress.done} / {stmtAiProgress.total} rows processed</span>
                                    <span>{Math.round((stmtAiProgress.done / Math.max(1, stmtAiProgress.total)) * 100)}%</span>
                                  </div>
                                  <div style={{ height: 8, background: 'rgba(148,163,184,0.2)', borderRadius: 4, overflow: 'hidden' }}>
                                    <div style={{
                                      width: `${Math.round((stmtAiProgress.done / Math.max(1, stmtAiProgress.total)) * 100)}%`,
                                      height: '100%',
                                      background: 'var(--sky)',
                                      transition: 'width 150ms ease',
                                    }} />
                                  </div>
                                </div>
                              )}
                              {stmtQuickAcct && (
                                <div style={{ padding: 10, borderRadius: 6, border: '1px solid var(--sky)', background: 'rgba(56,189,248,0.08)', display: 'flex', gap: 8, flexWrap: 'wrap', alignItems: 'center', fontSize: 12 }}>
                                  <strong>New Account / Transfer Target:</strong>
                                  <input
                                    placeholder="Account name (e.g. Savings, Roth IRA, Travel Card)"
                                    value={stmtQuickAcct.name}
                                    onChange={(e) => setStmtQuickAcct({ ...stmtQuickAcct, name: e.target.value })}
                                    style={{ minWidth: 220 }}
                                  />
                                  <select
                                    value={stmtQuickAcct.accountType}
                                    onChange={(e) => setStmtQuickAcct({ ...stmtQuickAcct, accountType: e.target.value })}
                                  >
                                    <option value="Asset">Asset (Bank / Transfer)</option>
                                    <option value="Investment">Investment (Brokerage / IRA)</option>
                                    <option value="Liability">Liability (Credit Card / Loan)</option>
                                    <option value="Expense">Expense Category</option>
                                    <option value="Income">Income Category</option>
                                  </select>
                                  <button className="btn btn-sm btn-primary" onClick={async () => {
                                    const clean = stmtQuickAcct.name.trim();
                                    if (!clean) { notify('Enter an account name.'); return; }
                                    setStmtRowOverrides((prev) => ({
                                      ...prev,
                                      [stmtQuickAcct.rowIndex]: {
                                        offsetAccountId: '',
                                        createName: clean,
                                        createType: stmtQuickAcct.accountType,
                                      },
                                    }));
                                    setStmtImportNote(`Will auto-create ${stmtQuickAcct.accountType} account "${clean}" under its parent bucket on Apply.`);
                                    setStmtQuickAcct(null);
                                  }}>Assign to Row</button>
                                  <button className="btn btn-sm" onClick={() => setStmtQuickAcct(null)}>Cancel</button>
                                </div>
                              )}
                              {stmtImportNote && (
                                <div style={{ fontSize: 12, padding: '6px 10px', borderRadius: 6, background: 'rgba(56,189,248,0.12)', border: '1px solid var(--sky)' }}>
                                  {stmtImportNote}
                                </div>
                              )}

                              <div style={{ overflowY: 'auto', flex: 1, border: '1px solid var(--border)', borderRadius: 6 }}>
                                <table>
                                  <thead>
                                    <tr>
                                      <th>Date</th>
                                      <th>Statement Entry</th>
                                      <th style={{ textAlign: 'right' }}>Amount</th>
                                      <th>Category / Transfer Account</th>
                                      <th>Existing Ledger Match</th>
                                      <th>Action</th>
                                    </tr>
                                  </thead>
                                  <tbody>
                                    {stmtImportPreview.candidates.map((c) => {
                                      const act = stmtImportActions[c.row_index] ?? 'import';
                                      const ov = stmtRowOverrides[c.row_index];
                                      const sugg = stmtAiSuggestions[c.row_index];
                                      const selectedVal = ov
                                        ? (ov.offsetAccountId ? `acct:${ov.offsetAccountId}` : `new:${ov.createType}:${ov.createName}`)
                                        : sugg?.matched_account_id
                                          ? `acct:${sugg.matched_account_id}`
                                          : sugg?.proposed_new_account_name
                                            ? `new:${sugg.proposed_account_type}:${sugg.proposed_new_account_name}`
                                            : '';
                                      const catNodes = tree.filter((n) => n.account.account_type === 'Expense' || n.account.account_type === 'Income');
                                      const xferNodes = tree.filter((n) => (n.account.account_type === 'Asset' || n.account.account_type === 'Liability') && n.account.id !== activeTarget);
                                      return (
                                        <tr key={c.row_index}>
                                          <td style={{ whiteSpace: 'nowrap' }}>{c.date}</td>
                                          <td>
                                            <div><b>{c.description}</b></div>
                                            {c.memo && <div style={{ fontSize: 11, color: 'var(--muted)' }}>{c.memo}</div>}
                                            {sugg && (
                                              <div style={{ fontSize: 10, color: 'var(--muted)', marginTop: 2 }}>
                                                {sugg.source} · {Math.round(sugg.confidence * 100)}%
                                              </div>
                                            )}
                                          </td>
                                          <td style={{ textAlign: 'right', whiteSpace: 'nowrap', fontFamily: 'monospace' }}>{c.amount}</td>
                                          <td style={{ minWidth: 210 }}>
                                            {act === 'import' ? (
                                              <select
                                                style={{ width: '100%', fontSize: 12 }}
                                                value={selectedVal}
                                                onChange={(e) => {
                                                  const v = e.target.value;
                                                  if (v === '__create__') {
                                                    setStmtQuickAcct({
                                                      rowIndex: c.row_index,
                                                      name: '',
                                                      accountType: Number(c.amount) > 0 ? 'Income' : 'Asset',
                                                      assetCategory: 'Cash',
                                                    });
                                                    return;
                                                  }
                                                  if (!v) {
                                                    setStmtRowOverrides((prev) => {
                                                      const next = { ...prev };
                                                      delete next[c.row_index];
                                                      return next;
                                                    });
                                                  } else if (v.startsWith('acct:')) {
                                                    setStmtRowOverrides((prev) => ({
                                                      ...prev,
                                                      [c.row_index]: { offsetAccountId: v.slice(5), createName: '', createType: '' },
                                                    }));
                                                  } else if (v.startsWith('new:')) {
                                                    const parts = v.split(':');
                                                    setStmtRowOverrides((prev) => ({
                                                      ...prev,
                                                      [c.row_index]: {
                                                        offsetAccountId: '',
                                                        createType: parts[1] || 'Expense',
                                                        createName: parts.slice(2).join(':'),
                                                      },
                                                    }));
                                                  }
                                                }}
                                              >
                                                <option value="">Default Offset Account</option>
                                                {selectedVal.startsWith('new:') &&
                                                  !standardCategories.some(([n, t]) => `new:${t}:${n}` === selectedVal) && (
                                                    <option value={selectedVal}>
                                                      + New ({selectedVal.split(':')[1]}): {selectedVal.split(':').slice(2).join(':')}
                                                    </option>
                                                  )}
                                                <option value="__create__">+ Create New Account / Transfer...</option>
                                                <optgroup label="Existing Categories (Expense / Income)">
                                                  {catNodes.map((n) => (
                                                    <option key={n.account.id} value={`acct:${n.account.id}`}>{n.full_path}</option>
                                                  ))}
                                                </optgroup>
                                                <optgroup label="Transfer to Account (Asset / Liability)">
                                                  {xferNodes.map((n) => (
                                                    <option key={n.account.id} value={`acct:${n.account.id}`}>[Transfer] {n.full_path}</option>
                                                  ))}
                                                </optgroup>
                                                <optgroup label="Standard Categories (+ Auto-Create)">
                                                  {standardCategories.map(([name, kind]) => (
                                                    <option key={`${kind}:${name}`} value={`new:${kind}:${name}`}>
                                                      + {name} ({kind})
                                                    </option>
                                                  ))}
                                                </optgroup>
                                              </select>
                                            ) : (
                                              <span style={{ fontSize: 11, color: 'var(--muted)' }}>—</span>
                                            )}
                                          </td>
                                          <td>
                                            {c.match_status === 'exact_fitid' && (
                                              <div>
                                                <span className="badge">Exact Duplicate (FITID)</span>
                                                <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 2 }}>
                                                  {c.matched_date} — {c.matched_description} ({c.matched_amount}, {c.matched_reconcile_state})
                                                </div>
                                              </div>
                                            )}
                                            {c.match_status === 'potential_match' && (
                                              <div>
                                                <span className="badge badge-watch">Existing Entry Match</span>
                                                <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 2 }}>
                                                  {c.matched_date} — {c.matched_description} ({c.matched_amount}, {c.matched_reconcile_state})
                                                </div>
                                              </div>
                                            )}
                                            {c.match_status === 'new' && (
                                              <span className="badge badge-strong">New Entry</span>
                                            )}
                                          </td>
                                          <td>
                                            <select
                                              value={act}
                                              onChange={(e) => {
                                                const v = e.target.value as 'import' | 'match' | 'skip';
                                                setStmtImportActions({ ...stmtImportActions, [c.row_index]: v });
                                                if (v === 'match' && stmtMatchCandidates.length === 0 && stmtTargetAcct) {
                                                  api.listAccountMatchCandidates(stmtTargetAcct, 150).then(setStmtMatchCandidates).catch(() => {});
                                                }
                                              }}
                                            >
                                              <option value="import">Import as New</option>
                                              <option value="match">{c.matched_tx_id ? 'Accept Match & Clear (C)' : 'Manual Match & Clear (C)'}</option>
                                              <option value="skip">Skip</option>
                                            </select>
                                            {act === 'match' && !c.matched_tx_id && (
                                              <select
                                                style={{ marginTop: 4, width: '100%', fontSize: 11 }}
                                                value={stmtManualMatches[c.row_index] ?? ''}
                                                onChange={(e) => setStmtManualMatches({ ...stmtManualMatches, [c.row_index]: e.target.value })}
                                              >
                                                <option value="">-- Pick Ledger Entry --</option>
                                                {stmtMatchCandidates.map((mc) => (
                                                  <option key={mc.tx_id} value={mc.tx_id}>
                                                    {mc.date} | {mc.description.slice(0, 28)} | ${mc.amount}
                                                  </option>
                                                ))}
                                              </select>
                                            )}
                                          </td>
                                        </tr>
                                      );
                                    })}
                                  </tbody>
                                </table>
                              </div>

                              <div className="header-row">
                                <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                                  Will import <b>{stmtImportPreview.candidates.filter((c) => (stmtImportActions[c.row_index] ?? 'import') === 'import').length}</b>,{' '}
                                  match &amp; clear <b>{stmtImportPreview.candidates.filter((c) => stmtImportActions[c.row_index] === 'match').length}</b>,{' '}
                                  skip <b>{stmtImportPreview.candidates.filter((c) => stmtImportActions[c.row_index] === 'skip').length}</b>.
                                </div>
                                <div style={{ display: 'flex', gap: 8 }}>
                                  <button className="btn" onClick={() => setStmtImportPreview(null)}>Cancel</button>
                                  <button className="btn btn-primary" disabled={stmtImportBusy || stmtAiBusy} onClick={async () => {
                                    setStmtImportBusy(true);
                                    setStmtImportNote(`Applying ${stmtImportPreview.candidates.length} statement row(s)...`);
                                    try {
                                      const decisions: StatementImportDecision[] = stmtImportPreview.candidates.map((c) => {
                                        const ov = stmtRowOverrides[c.row_index];
                                        const sugg = stmtAiSuggestions[c.row_index];
                                        const offsetId = ov
                                          ? (ov.offsetAccountId || null)
                                          : (sugg?.matched_account_id ?? null);
                                        const createName = ov
                                          ? (ov.offsetAccountId ? null : (ov.createName || null))
                                          : (sugg?.matched_account_id ? null : (sugg?.proposed_new_account_name ?? null));
                                        const createType = ov
                                          ? (ov.createType || null)
                                          : (sugg?.proposed_account_type ?? null);
                                        return {
                                          date: c.date,
                                          description: c.description,
                                          amount: c.amount,
                                          memo: c.memo,
                                          fitid: c.fitid,
                                          action: stmtImportActions[c.row_index] ?? 'import',
                                          matched_tx_id: stmtManualMatches[c.row_index] || c.matched_tx_id,
                                          offset_account_id: offsetId,
                                          create_account_name: createName,
                                          create_account_type: createType,
                                          normalized_payee: sugg?.normalized_payee ?? null,
                                        };
                                      });
                                      const res = await api.commitStatementImport(activeTarget, activeOffset, decisions);
                                      if (stmtApplyBal && stmtEndingBal.trim()) { await api.setAccountEndingBalance(activeTarget, stmtEndingBal.trim(), stmtMeta?.balance_as_of ?? null, Boolean(stmtMeta?.ledger_balance)); }
                                      if ((res.failed ?? 0) > 0 && res.imported === 0 && res.matched === 0) {
                                        setStmtImportNote(`Import failed (${res.failed} error(s)): ${res.first_error ?? 'Unknown SQLite error'}`);
                                      } else {
                                        const failPart = (res.failed ?? 0) > 0 ? `, ${res.failed} failed (${res.first_error ?? ''})` : '';
                                        notify(`Statement import complete: ${res.imported} imported, ${res.matched} matched & cleared, ${res.skipped} skipped${failPart}.`);
                                        setStmtImportNote(null);
                                        setStmtImportPreview(null);
                                        await refreshAll();
                                      }
                                    } catch (e) {
                                      setStmtImportNote(`Import error: ${e}`);
                                      notify(`${e}`);
                                    }
                                    finally { setStmtImportBusy(false); }
                                  }}>{stmtAiBusy ? 'Categorizing...' : stmtImportBusy ? 'Importing...' : 'Confirm & Apply'}</button>
                                </div>
                              </div>
                            </div>
                          </div>
                        )}
                      </div>
                    </div>
                  );
                })()}

                <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
                <h2>Book Management</h2>
                {!confirmClearDb ? (
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    <button className="btn" onClick={() => setConfirmClearDb(true)}>Start Empty Book (Clear All Data)</button>
                    <button className="btn" onClick={async () => {
                      try { notify(await api.loadDemoData()); await refreshAll(); } catch (e) { notify(`${e}`); }
                    }}>Load Demo Book</button>
                  </div>
                ) : (
                  <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                    <button className="btn btn-primary" onClick={async () => {
                      try {
                        notify(await api.clearDatabase());
                        setConfirmClearDb(false);
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>Confirm Clear Database</button>
                    <button className="btn" onClick={() => setConfirmClearDb(false)}>Cancel</button>
                  </div>
                )}
              </div>
              )}

              {(vaultSection === 'all' || vaultSection === 'estate' || vaultSection === 'backups') && (
              <div className="card">
                {(vaultSection === 'all' || vaultSection === 'estate') && (
                  <>
                <h2>Estate &amp; Insurance Checklist + ICE Binder</h2>
                <div style={{ display: 'grid', gridTemplateColumns: '1fr 0.8fr 1fr auto auto', gap: 6, marginBottom: 10, alignItems: 'center' }}>
                  <input placeholder="Document title (e.g. Revocable Living Trust)" value={estateForm.title} onChange={(e) => setEstateForm({ ...estateForm, title: e.target.value })} />
                  <input placeholder="Category" value={estateForm.category} onChange={(e) => setEstateForm({ ...estateForm, category: e.target.value })} />
                  <input placeholder="Physical / Digital Location" value={estateForm.location} onChange={(e) => setEstateForm({ ...estateForm, location: e.target.value })} />
                  <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 12 }}>
                    <input type="checkbox" checked={estateForm.verified} onChange={(e) => setEstateForm({ ...estateForm, verified: e.target.checked })} /> Verified
                  </label>
                  <button className="btn btn-sm btn-primary" onClick={async () => {
                    if (!estateForm.title.trim()) { notify('Document title required.'); return; }
                    try {
                      await api.upsertEstateDoc(estateForm.id || null, estateForm.title, estateForm.category, estateForm.location, estateForm.notes, estateForm.verified);
                      setEstateForm({ id: '', title: '', category: 'Will / Trust', location: '', notes: '', verified: false });
                      notify('Estate document saved.');
                      await refreshAll();
                    } catch (e) { notify(`${e}`); }
                  }}>{estateForm.id ? 'Update' : '+ Doc'}</button>
                </div>
                <table>
                  <thead><tr><th>Document / Policy</th><th>Category</th><th>Status</th><th></th></tr></thead>
                  <tbody>
                    {estateDocs.map((d) => (
                      <tr key={d.id}>
                        <td><b>{d.title}</b><div style={{ fontSize: 11, color: 'var(--muted)' }}>{d.location}</div></td>
                        <td>{d.category}</td>
                        <td>
                          <button
                            className={`badge ${d.verified ? 'badge-strong' : 'badge-watch'}`}
                            style={{ border: 0, cursor: 'pointer' }}
                            onClick={async () => {
                              try {
                                await api.upsertEstateDoc(d.id, d.title, d.category, d.location, d.notes, !d.verified);
                                await refreshAll();
                              } catch (e) { notify(`${e}`); }
                            }}
                          >
                            {d.verified ? 'Verified' : 'Review'}
                          </button>
                        </td>
                        <td className="right" style={{ whiteSpace: 'nowrap' }}>
                          <button className="btn btn-sm" onClick={() => setEstateForm(d)}>Edit</button>{' '}
                          <button className="btn btn-sm" onClick={async () => {
                            if (!window.confirm(`Delete estate document "${d.title}"?`)) return;
                            try { await api.deleteEstateDoc(d.id); await refreshAll(); } catch (e) { notify(`${e}`); }
                          }}>Del</button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <div style={{ display: 'flex', gap: 8, marginTop: 14, flexWrap: 'wrap' }}>
                  <button className="btn btn-primary" onClick={async () => {
                    const p = await api.saveFile('Export Read-Only Advisor Snapshot', 'MimirWell_Advisor_Snapshot.html');
                    if (p) notify(await api.exportAdvisorHtmlSnapshot(p));
                  }}>Advisor Snapshot (.html)</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export Bills Calendar (.ics)', 'MimirWell_Bills.ics');
                    if (p) notify(await api.exportBillsIcs(p));
                  }}>Export Bills (.ics)</button>
                  <button className="btn btn-primary" onClick={async () => {
                    const p = await api.saveFile('Export ICE Estate Binder', 'MimirWell_ICE_Binder.md');
                    if (p) notify(await api.exportIceBinder(p));
                  }}>Export ICE Binder (.md)</button>
                </div>
                  </>
                )}

                {(vaultSection === 'all' || vaultSection === 'backups') && (
                  <>
                {vaultSection === 'all' && <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />}
                <h2>Backups, Snapshots &amp; CSV Export</h2>
                <div style={{ display: 'flex', gap: 8, marginTop: 10, flexWrap: 'wrap' }}>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export CSV', 'mimirwell_export.csv');
                    if (p) notify(await api.exportCsv(p));
                  }}>Export CSV</button>
                  <button className="btn" onClick={async () => {
                    const d = await api.pickFolder('Select Backup Folder');
                    if (d) notify(await api.runBackup(d));
                  }}>Backup Now</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.pickFile('Restore SQLite Backup (.db)');
                    if (!p) return;
                    if (!window.confirm(`Restore database from "${p}"? Current unsaved data will be replaced.`)) return;
                    try {
                      notify(await api.restoreBackup(p));
                      await refreshAll();
                    } catch (e) { notify(`${e}`); }
                  }}>Restore Backup...</button>
                  <button className="btn" onClick={async () => {
                    try { notify(await api.recordDailyNetWorthSnapshot()); await refreshAll(); } catch (e) { notify(`${e}`); }
                  }}>Record Daily Snapshot</button>
                </div>
                <div style={{ marginTop: 12, padding: 10, borderRadius: 8, border: '1px solid var(--border)', background: 'rgba(148, 163, 184, 0.06)' }}>
                  <strong style={{ fontSize: 13 }}>Authenticated Encrypted Backup (.mwbak — DB + Receipts)</strong>
                  <div style={{ display: 'flex', gap: 8, marginTop: 8, flexWrap: 'wrap' }}>
                    <input
                      type="password"
                      placeholder="Backup encryption passphrase (min 4 chars)"
                      value={encBackupPass}
                      onChange={(e) => setEncBackupPass(e.target.value)}
                      style={{ flex: 1, minWidth: 200 }}
                    />
                    <button className="btn btn-sm btn-primary" onClick={async () => {
                      if (encBackupPass.length < 4) { notify('Enter an encryption passphrase (min 4 chars).'); return; }
                      const p = await api.saveFile('Export Encrypted Backup (.mwbak)', 'mimirwell_backup.mwbak');
                      if (!p) return;
                      try {
                        notify(await api.exportEncryptedBackup(p, encBackupPass));
                        setEncBackupPass('');
                      } catch (e) { notify(`${e}`); }
                    }}>Export Encrypted (.mwbak)</button>
                  </div>
                  <div style={{ display: 'flex', gap: 8, marginTop: 8, flexWrap: 'wrap' }}>
                    <input
                      type="password"
                      placeholder="Restore decryption passphrase"
                      value={encRestorePass}
                      onChange={(e) => setEncRestorePass(e.target.value)}
                      style={{ flex: 1, minWidth: 200 }}
                    />
                    <button className="btn btn-sm btn-danger" onClick={async () => {
                      if (encRestorePass.length < 4) { notify('Enter the backup decryption passphrase.'); return; }
                      const p = await api.pickFile('Select Encrypted Backup (.mwbak)');
                      if (!p) return;
                      if (!window.confirm(`Decrypt and restore "${p}"? Current database and receipts will be replaced.`)) return;
                      try {
                        notify(await api.restoreEncryptedBackup(p, encRestorePass));
                        setEncRestorePass('');
                        await refreshAll();
                      } catch (e) { notify(`${e}`); }
                    }}>Restore Encrypted (.mwbak)...</button>
                  </div>
                </div>

                <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
                <h2>Tax &amp; Financial Statements Exporter</h2>
                <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 10, flexWrap: 'wrap' }}>
                  <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                    Tax Year:{' '}
                    <input type="number" value={reportYear} onChange={(e) => setReportYear(Number(e.target.value))} style={{ width: 84, marginLeft: 4 }} />
                  </label>
                </div>
                <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export Net Worth Statement (HTML)', 'MimirWell_NetWorth.html');
                    if (p) notify(await api.exportFinancialReport('net_worth', 'html', reportYear, p));
                  }}>Net Worth (HTML)</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export Net Worth Statement (CSV)', 'MimirWell_NetWorth.csv');
                    if (p) notify(await api.exportFinancialReport('net_worth', 'csv', reportYear, p));
                  }}>Net Worth (CSV)</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export Income & Expense P&L (HTML)', 'MimirWell_PnL.html');
                    if (p) notify(await api.exportFinancialReport('pnl', 'html', reportYear, p));
                  }}>P&amp;L (HTML)</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export Income & Expense P&L (CSV)', 'MimirWell_PnL.csv');
                    if (p) notify(await api.exportFinancialReport('pnl', 'csv', reportYear, p));
                  }}>P&amp;L (CSV)</button>
                  <button className="btn btn-primary" onClick={async () => {
                    const p = await api.saveFile(`Export ${reportYear} Tax Summary (HTML)`, `MimirWell_Tax_${reportYear}.html`);
                    if (p) notify(await api.exportFinancialReport('tax', 'html', reportYear, p));
                  }}>Tax Summary (HTML)</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile(`Export ${reportYear} Tax Summary (CSV)`, `MimirWell_Tax_${reportYear}.csv`);
                    if (p) notify(await api.exportFinancialReport('tax', 'csv', reportYear, p));
                  }}>Tax Summary (CSV)</button>
                </div>
                  </>
                )}
              </div>
              )}
            </div>

            <div className={vaultSection === 'all' ? 'grid-2' : ''} style={{ marginTop: 14 }}>
              {(vaultSection === 'all' || vaultSection === 'imports') && (
              <div className="card">
                <h2>SimpleFIN Account Mapping</h2>
                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr 1fr 1fr auto', gap: 6, marginBottom: 10 }}>
                  <input placeholder="External ID" value={sfNewExtId} onChange={(e) => setSfNewExtId(e.target.value)} />
                  <input placeholder="External Name" value={sfNewExtName} onChange={(e) => setSfNewExtName(e.target.value)} />
                  <input placeholder="Bank / Org" value={sfNewExtOrg} onChange={(e) => setSfNewExtOrg(e.target.value)} />
                  <select value={sfNewLocalId} onChange={(e) => setSfNewLocalId(e.target.value)}>
                    <option value="">(Auto-create)</option>
                    {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                  </select>
                  <button className="btn btn-sm btn-primary" onClick={async () => {
                    if (!sfNewExtId.trim() || !sfNewExtName.trim()) return;
                    await api.upsertSimpleFinMapping(sfNewExtId.trim(), sfNewExtName.trim(), sfNewExtOrg.trim(), sfNewLocalId || null);
                    setSfNewExtId(''); setSfNewExtName(''); setSfNewExtOrg('');
                    api.listSimpleFinMappings().then(setSfMappings).catch(() => {});
                    notify('SimpleFIN mapping saved.');
                  }}>Save</button>
                </div>
                <table>
                  <thead><tr><th>External Account</th><th>Org</th><th>Mapped Local Account</th><th></th></tr></thead>
                  <tbody>
                    {sfMappings.map((m) => (
                      <tr key={m.external_id}>
                        <td><b>{m.external_name}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>({m.external_id})</span></td>
                        <td>{m.external_org || '—'}</td>
                        <td>
                          <select value={m.local_account_id ?? ''} onChange={async (e) => {
                            await api.upsertSimpleFinMapping(m.external_id, m.external_name, m.external_org, e.target.value || null);
                            api.listSimpleFinMappings().then(setSfMappings).catch(() => {});
                          }}>
                            <option value="">(Auto-create sf_*)</option>
                            {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                          </select>
                        </td>
                        <td><button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete SimpleFIN mapping "${m.external_name}"?`)) return; await api.deleteSimpleFinMapping(m.external_id); api.listSimpleFinMappings().then(setSfMappings).catch(() => {}); }}>Del</button></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              )}

              {(vaultSection === 'all' || vaultSection === 'system') && (
              <div className="card">
                <AiSettingsPanel notify={notify} />
                <h2>Vault Passphrase Lock, Alerts &amp; FX Rates</h2>
                <div style={{ display: 'flex', gap: 8, marginBottom: 12 }}>
                  <input type="password" placeholder="Set startup passphrase (min 4 chars)" value={newVaultPass} onChange={(e) => setNewVaultPass(e.target.value)} style={{ flex: 1 }} />
                  <button className="btn btn-primary" onClick={async () => {
                    try { await api.setVaultPassphrase(newVaultPass); setNewVaultPass(''); notify('Vault passphrase lock enabled.'); } catch (e) { notify(`${e}`); }
                  }}>Set Lock</button>
                  <button className="btn" onClick={async () => {
                    try {
                      if (await api.lockVault()) {
                        setVaultLocked(true);
                        notify('Vault locked.');
                      } else {
                        notify('Set a passphrase before locking.');
                      }
                    } catch (e) { notify(`${e}`); }
                  }}>Lock Now</button>
                  <button className="btn" onClick={async () => {
                    try { await api.clearVaultPassphrase(); notify('Vault passphrase lock removed.'); } catch (e) { notify(`${e}`); }
                  }}>Remove Lock</button>
                </div>
                <div style={{ display: 'flex', gap: 6, marginBottom: 8, flexWrap: 'wrap' }}>
                  <select value={alertType} onChange={(e) => setAlertType(e.target.value)}>
                    <option value="low_checking">Low Cash Below ($)</option>
                    <option value="bill_due_days">Bill Due Within (Days)</option>
                    <option value="spending_spike">MoM Spend Spike (%)</option>
                  </select>
                  <input value={alertThresh} onChange={(e) => setAlertThresh(e.target.value)} style={{ width: 90 }} />
                  <input placeholder="Label" value={alertLabel} onChange={(e) => setAlertLabel(e.target.value)} style={{ flex: 1 }} />
                  <button className="btn btn-sm btn-primary" onClick={async () => {
                    try {
                      await api.upsertAlertRule(null, alertType, alertThresh, true, alertLabel);
                      setAlertLabel('');
                      await refreshAll();
                      notify('Alert rule added.');
                    } catch (e) { notify(`${e}`); }
                  }}>+ Alert</button>
                </div>
                {alertRules.length > 0 && (
                  <div style={{ fontSize: 12, marginBottom: 10 }}>
                    {alertRules.map((r) => (
                      <div key={r.id} style={{ display: 'flex', justifyContent: 'space-between', padding: '3px 0' }}>
                        <span><b>{r.rule_type}</b> ({r.threshold}) {r.label}</span>
                        <button className="btn btn-sm" onClick={async () => { if (!window.confirm(`Delete alert rule "${r.label || r.rule_type}"?`)) return; await api.deleteAlertRule(r.id); await refreshAll(); }}>Del</button>
                      </div>
                    ))}
                  </div>
                )}
                <div className="header-row" style={{ marginTop: 8 }}>
                  <strong style={{ fontSize: 12 }}>FX Rates ({fxRates.map((f) => `${f.currency}:${f.usd_rate}`).join(' • ')})</strong>
                  <button className="btn btn-sm" onClick={async () => {
                    try { const n = await api.refreshFxRates(); api.listFxRates().then(setFxRates).catch(() => {}); notify(`Updated ${n} live FX rate(s).`); } catch (e) { notify(`${e}`); }
                  }}>Refresh Live FX</button>
                </div>
              </div>
              )}
            </div>

            {(vaultSection === 'all' || vaultSection === 'system') && (
              <div className="card" style={{ marginTop: 14 }}>
                <h2>Custom Asset &amp; Liability Categories</h2>
                <div style={{ display: 'flex', gap: 8, marginBottom: 10, flexWrap: 'wrap' }}>
                  <input
                    placeholder="Category name (e.g., Precious Metals, HELOC)"
                    value={newCatName}
                    onChange={(e) => setNewCatName(e.target.value)}
                    style={{ flex: 1, minWidth: 200 }}
                  />
                  <select value={newCatKind} onChange={(e) => setNewCatKind(e.target.value as 'Asset' | 'Liability')}>
                    <option value="Asset">Asset</option>
                    <option value="Liability">Liability</option>
                  </select>
                  <button className="btn btn-primary" onClick={async () => {
                    if (!newCatName.trim()) return;
                    try {
                      await api.upsertCustomCategory(newCatName.trim(), newCatKind);
                      setNewCatName('');
                      api.listCustomCategories().then(setCustomCategories).catch(() => {});
                      notify('Custom category saved.');
                    } catch (e) { notify(`${e}`); }
                  }}>+ Add Category</button>
                </div>
                {customCategories.length === 0 ? (
                  <p style={{ fontSize: 12, color: 'var(--muted)', margin: 0 }}>No custom categories added yet.</p>
                ) : (
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    {customCategories.map((c) => (
                      <span key={c.id} className="badge badge-hold" style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                        <b>{c.name}</b> ({c.kind})
                        <button
                          style={{ background: 'none', border: 0, color: 'inherit', cursor: 'pointer', padding: 0 }}
                          onClick={async () => {
                            if (!window.confirm(`Delete custom category "${c.name}"?`)) return;
                            try {
                              await api.deleteCustomCategory(c.id);
                              api.listCustomCategories().then(setCustomCategories).catch(() => {});
                            } catch (e) { notify(`${e}`); }
                          }}
                        >×</button>
                      </span>
                    ))}
                  </div>
                )}
              </div>
            )}

            {(vaultSection === 'all' || vaultSection === 'estate') && (
            <div className="card" style={{ marginTop: 14 }}>
              <h2>Insurance Policy &amp; Coverage Gap Tracker</h2>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(130px, 1fr))', gap: 8, marginBottom: 10 }}>
                <select value={polForm.policy_type} onChange={(e) => setPolForm({ ...polForm, policy_type: e.target.value })}>
                  {['Homeowners', 'Auto', 'Umbrella', 'Term Life', 'Long-Term Care', 'Health'].map((t) => <option key={t} value={t}>{t}</option>)}
                </select>
                <input placeholder="Provider" value={polForm.provider} onChange={(e) => setPolForm({ ...polForm, provider: e.target.value })} />
                <input placeholder="Policy #" value={polForm.policy_number} onChange={(e) => setPolForm({ ...polForm, policy_number: e.target.value })} />
                <input placeholder="Coverage ($)" value={polForm.coverage_amount} onChange={(e) => setPolForm({ ...polForm, coverage_amount: e.target.value })} />
                <input placeholder="Annual Premium ($)" value={polForm.annual_premium} onChange={(e) => setPolForm({ ...polForm, annual_premium: e.target.value })} />
                <input type="date" value={polForm.renewal_date} onChange={(e) => setPolForm({ ...polForm, renewal_date: e.target.value })} />
                <button className="btn btn-primary" onClick={async () => {
                  if (!polForm.provider.trim()) { notify('Enter an insurance provider.'); return; }
                  await api.upsertInsurancePolicy({ ...polForm, id: '' });
                  setPolForm({ ...polForm, provider: '', policy_number: '' });
                  api.listInsurancePolicies().then(setPolicies).catch(() => {});
                  api.checkInsuranceCoverageGaps().then(setCoverageGaps).catch(() => {});
                  notify('Insurance policy saved.');
                }}>+ Add Policy</button>
              </div>
              {coverageGaps.length > 0 && (
                <div style={{ marginBottom: 10, fontSize: 12 }}>
                  {coverageGaps.map((g, i) => (
                    <div key={i} className="warn" style={{ padding: '2px 0' }}>• [{g.category}] {g.message}</div>
                  ))}
                </div>
              )}
              <table>
                <thead><tr><th>Type</th><th>Provider</th><th>Policy #</th><th className="right">Coverage</th><th className="right">Premium/yr</th><th>Renewal</th><th></th></tr></thead>
                <tbody>
                  {policies.map((pol) => (
                    <tr key={pol.id}>
                      <td><b>{pol.policy_type}</b></td>
                      <td>{pol.provider}</td>
                      <td>{pol.policy_number || '—'}</td>
                      <td className="right tabular">{fmtUsd(pol.coverage_amount)}</td>
                      <td className="right tabular">{fmtUsd(pol.annual_premium)}</td>
                      <td>{pol.renewal_date || '—'}</td>
                      <td><button className="btn btn-sm" onClick={async () => {
                        if (!window.confirm(`Delete ${pol.policy_type} policy with ${pol.provider}?`)) return;
                        await api.deleteInsurancePolicy(pol.id);
                        api.listInsurancePolicies().then(setPolicies).catch(() => {});
                        api.checkInsuranceCoverageGaps().then(setCoverageGaps).catch(() => {});
                      }}>Del</button></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            )}
          </>
        )}
      </main>
    </div>
  );
}
