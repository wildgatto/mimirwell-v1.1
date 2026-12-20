import React, { Suspense, useEffect, useRef, useState } from 'react';
import {
  AccountInvestmentRollup,
  AccountTreeNode,
  AlertRule,
  AnnualTaxSummary,
  api,
  BackendStatus,
  BudgetStatus,
  CashflowForecastPoint,
  CashFlowSankey,
  CommandCenterSummary,
  CoverageGapWarning,
  CustomCategory,
  DebtItem,
  DebtPayoffComparison,
  EnvelopeBudgetSummary,
  EstateDocument,
  FxRateRow,
  getBackendStatus,
  Holding,
  InsurancePolicy,
  LotDisposalRecord,
  PeriodComparisonReport,
  PortfolioAnalytics,
  ReceiptAttachment,
  RecurringBill,
  RetirementInput,
  RetirementResult,
  SavingsGoal,
  ScreenerResult,
  setPrivacyModeEnabled,
  SimpleFinMapping,
  SmartRule,
  SpendingWatchlistStatus,
  TagSummary,
  TaxLot,
  WatchlistItem,
} from './api';
import { AccountOrganizerModal } from './components/AccountOrganizerModal';
import { BackendStatusBadge } from './components/BackendStatusBadge';
import { DatabaseSetupWizard } from './components/DatabaseSetupWizard';
import { DensityId, THEME_PRESETS, ThemeId, ThemeStudioModal } from './components/ThemeStudioModal';
import { CommandCenterHub, Hub } from './components/hubs/CommandCenterHub';
import type { CashTab } from './components/hubs/CashFlowHub';
import type { PortTab } from './components/hubs/PortfolioHub';

const BusinessHub = React.lazy(() => import('./components/hubs/BusinessHub').then((m) => ({ default: m.BusinessHub })));
const CashFlowHub = React.lazy(() => import('./components/hubs/CashFlowHub').then((m) => ({ default: m.CashFlowHub })));
const GoalsDebtHub = React.lazy(() => import('./components/hubs/GoalsDebtHub').then((m) => ({ default: m.GoalsDebtHub })));
const PortfolioHub = React.lazy(() => import('./components/hubs/PortfolioHub').then((m) => ({ default: m.PortfolioHub })));
const PropertyHub = React.lazy(() => import('./components/hubs/PropertyHub').then((m) => ({ default: m.PropertyHub })));
const RetirementTaxHub = React.lazy(() => import('./components/hubs/RetirementTaxHub').then((m) => ({ default: m.RetirementTaxHub })));
const VaultHub = React.lazy(() => import('./components/hubs/VaultHub').then((m) => ({ default: m.VaultHub })));

const NAV_ITEMS: { id: Hub; label: string; short: string; iconPath: string }[] = [
  { id: 'command', label: 'Command Center', short: 'Home', iconPath: 'M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1v-9.5z' },
  { id: 'cash', label: 'Cash & Flow', short: 'Cash', iconPath: 'M3 7h18v10H3V7zm4 5a2 2 0 1 0 4 0 2 2 0 1 0-4 0z' },
  { id: 'portfolio', label: 'Portfolio', short: 'Port', iconPath: 'M4 18l5-5 4 3 7-8M16 8h4v4' },
  { id: 'goals', label: 'Goals & Debt', short: 'Goals', iconPath: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zm0-5a4 4 0 1 0 0-8 4 4 0 0 0 0 8z' },
  { id: 'retirement', label: 'Retirement & Tax', short: 'Tax', iconPath: 'M4 20V8m6 12V4m6 16v-8m4 8H2' },
  { id: 'property', label: 'Property & Assets', short: 'Prop', iconPath: 'M3 21h18M5 21V9l7-5 7 5v12M9 21v-6h6v6' },
  { id: 'business', label: 'Business & CRM', short: 'Biz', iconPath: 'M3 7h18v13H3V7zm5-3h8v3H8V4z' },
  { id: 'vault', label: 'Vault & Estate', short: 'Vault', iconPath: 'M12 3l8 4v5c0 5-3.5 8.5-8 9-4.5-.5-8-4-8-9V7l8-4z' },
];

export default function App() {
  const [hub, setHub] = useState<Hub>('command');
  const [cashTab, setCashTab] = useState<CashTab>('register');
  const [portTab, setPortTab] = useState<PortTab>('screener');

  const [theme, setTheme] = useState<ThemeId>(() => {
    const saved = localStorage.getItem('mimirwell_theme');
    if (saved === 'light') return 'ivory-editorial';
    if (saved && THEME_PRESETS.some((p) => p.id === saved)) return saved as ThemeId;
    return 'obsidian';
  });
  const [density, setDensity] = useState<DensityId>(() =>
    localStorage.getItem('mimirwell_density') === 'compact' ? 'compact' : 'cozy',
  );
  const [sidebarCollapsed, setSidebarCollapsed] = useState(() => localStorage.getItem('mimirwell_sidebar_collapsed') === '1');
  const [privacyMode, setPrivacyMode] = useState(() => localStorage.getItem('mimirwell_privacy') === '1');
  const [privacyVersion, setPrivacyVersion] = useState(0);
  const [themeStudioOpen, setThemeStudioOpen] = useState(false);
  const [backendStatus, setBackendStatus] = useState<BackendStatus | null>(null);
  const [dbWizardOpen, setDbWizardOpen] = useState(false);
  const lastReconnectCountRef = useRef<number>(0);
  const lastFocusRefreshAtRef = useRef<number>(0);

  useEffect(() => {
    getBackendStatus()
      .then((status) => {
        setBackendStatus(status);
        lastReconnectCountRef.current = status.reconnect_count ?? 0;
        if (
          status.is_first_run ||
          (status.engine === 'postgres' && (!status.connected || status.needs_reconnect))
        ) {
          setDbWizardOpen(true);
        }
      })
      .catch(() => {
        // Offline/mock mode without backend IPC command registered.
      });
  }, []);

  const [toast, setToast] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const retHydratedRef = useRef(false);
  const [ownerFilter, setOwnerFilter] = useState('All');
  const [cmdPaletteOpen, setCmdPaletteOpen] = useState(false);
  const [cmdQuery, setCmdQuery] = useState('');
  const [cmdActiveIdx, setCmdActiveIdx] = useState(0);
  const [showAccountOrganizer, setShowAccountOrganizer] = useState(false);

  const [appVersion, setAppVersion] = useState('1.8.0');
  const [vaultChecked, setVaultChecked] = useState(false);
  const [vaultLocked, setVaultLocked] = useState(false);
  const [vaultPassInput, setVaultPassInput] = useState('');

  const [summary, setSummary] = useState<CommandCenterSummary | null>(null);
  const [tree, setTree] = useState<AccountTreeNode[]>([]);
  const [includeHiddenAccts, setIncludeHiddenAccts] = useState(false);
  const [selectedAcctId, setSelectedAcctId] = useState<string | null>(null);
  const [search, setSearch] = useState('');
  const [collapsedIds, setCollapsedIds] = useState<Record<string, boolean>>({});
  const [standardCategories, setStandardCategories] = useState<[string, string][]>([]);

  const [smartRules, setSmartRules] = useState<SmartRule[]>([]);
  const [budgets, setBudgets] = useState<BudgetStatus[]>([]);
  const [recurringBills, setRecurringBills] = useState<RecurringBill[]>([]);
  const [tags, setTags] = useState<TagSummary[]>([]);
  const [spendingWatchlists, setSpendingWatchlists] = useState<SpendingWatchlistStatus[]>([]);
  const [forecast, setForecast] = useState<CashflowForecastPoint[]>([]);
  const [forecastDays, setForecastDays] = useState(90);
  const [receipts, setReceipts] = useState<ReceiptAttachment[]>([]);
  const [sankeyMonths, setSankeyMonths] = useState(3);
  const [sankeyData, setSankeyData] = useState<CashFlowSankey | null>(null);
  const [compareMode, setCompareMode] = useState<'mom' | 'yoy'>('mom');
  const [compareData, setCompareData] = useState<PeriodComparisonReport | null>(null);
  const [envSummary, setEnvSummary] = useState<EnvelopeBudgetSummary | null>(null);

  const [holdings, setHoldings] = useState<Holding[]>([]);
  const [analytics, setAnalytics] = useState<PortfolioAnalytics | null>(null);
  const [screener, setScreener] = useState<ScreenerResult[]>([]);
  const [watchlist, setWatchlist] = useState<WatchlistItem[]>([]);
  const [taxLots, setTaxLots] = useState<TaxLot[]>([]);
  const [lotDisposals, setLotDisposals] = useState<LotDisposalRecord[]>([]);
  const [annualTax, setAnnualTax] = useState<AnnualTaxSummary | null>(null);
  const [investmentRollups, setInvestmentRollups] = useState<AccountInvestmentRollup[]>([]);
  const [reportYear, setReportYear] = useState(2026);

  const [goals, setGoals] = useState<SavingsGoal[]>([]);
  const [debtItems, setDebtItems] = useState<DebtItem[]>([]);
  const [extraDebtPay, setExtraDebtPay] = useState(500);
  const [debtCmp, setDebtCmp] = useState<DebtPayoffComparison | null>(null);

  const [retInput, setRetInput] = useState<RetirementInput>({
    spouse_a_age: 57,
    spouse_b_age: 55,
    spouse_a_ss_age: 67,
    spouse_b_ss_age: 67,
    spouse_a_ss_annual: 34000,
    spouse_b_ss_annual: 26000,
    taxable_balance: 335000,
    traditional_balance: 685000,
    roth_balance: 195000,
    annual_spending: 88000,
    healthcare_bridge_annual: 16000,
    part_time_income_annual: 24000,
    part_time_years: 4,
    expected_return_pct: 6.5,
    inflation_pct: 2.5,
    life_event_year_offset: 2,
    life_event_delta: -25000,
    state_code: 'TX',
    filing_status: 'MFJ',
    enable_roth_ladder: true,
    target_roth_bracket_pct: 22,
    enable_guardrails: true,
  });
  const [retOut, setRetOut] = useState<RetirementResult | null>(null);

  const [estateDocs, setEstateDocs] = useState<EstateDocument[]>([]);
  const [customCategories, setCustomCategories] = useState<CustomCategory[]>([]);
  const [sfMappings, setSfMappings] = useState<SimpleFinMapping[]>([]);
  const [policies, setPolicies] = useState<InsurancePolicy[]>([]);
  const [coverageGaps, setCoverageGaps] = useState<CoverageGapWarning[]>([]);
  const [alertRules, setAlertRules] = useState<AlertRule[]>([]);
  const [fxRates, setFxRates] = useState<FxRateRow[]>([]);

  const notify = (msg: string) => {
    setToast(msg);
    if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => {
      setToast(null);
      toastTimerRef.current = null;
    }, 5000);
  };

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('mimirwell_theme', theme);
  }, [theme]);

  useEffect(() => {
    document.documentElement.setAttribute('data-density', density);
    localStorage.setItem('mimirwell_density', density);
  }, [density]);

  useEffect(() => {
    localStorage.setItem('mimirwell_sidebar_collapsed', sidebarCollapsed ? '1' : '0');
  }, [sidebarCollapsed]);

  useEffect(() => {
    if (backendStatus?.engine !== 'postgres') return;
    const anyModalOpen = dbWizardOpen || themeStudioOpen || cmdPaletteOpen || showAccountOrganizer;
    if (anyModalOpen) return;

    const handleFocusRefresh = () => {
      if (document.visibilityState === 'hidden') return;
      const now = Date.now();
      if (now - lastFocusRefreshAtRef.current < 15_000) return;
      lastFocusRefreshAtRef.current = now;

      getBackendStatus()
        .then((status) => {
          setBackendStatus(status);
          const nextCount = status.reconnect_count ?? 0;
          if (nextCount > lastReconnectCountRef.current) {
            lastReconnectCountRef.current = nextCount;
            notify('Database connection recovered — view refreshed.');
          }
          if (status.engine === 'postgres' && status.connected && !status.needs_reconnect) {
            void refreshAll();
          }
        })
        .catch(() => {
          // Ignore transient focus-check errors.
        });
    };

    window.addEventListener('focus', handleFocusRefresh);
    document.addEventListener('visibilitychange', handleFocusRefresh);
    return () => {
      window.removeEventListener('focus', handleFocusRefresh);
      document.removeEventListener('visibilitychange', handleFocusRefresh);
    };
  }, [backendStatus?.engine, dbWizardOpen, themeStudioOpen, cmdPaletteOpen, showAccountOrganizer]);

  useEffect(() => {
    setPrivacyModeEnabled(privacyMode);
    localStorage.setItem('mimirwell_privacy', privacyMode ? '1' : '0');
    setPrivacyVersion((v) => v + 1);
  }, [privacyMode]);

  const refreshAll = async () => {
    try {
      const [s, t, h, an, sc, wl, gl, bd, fc, ed] = await Promise.all([
        api.getCommandCenter(ownerFilter),
        api.getAccountTree(includeHiddenAccts, ownerFilter),
        api.listHoldings(),
        api.getPortfolioAnalytics(),
        api.listScreenerResults(),
        api.listWatchlist(),
        api.listGoals(),
        api.listBudgets(),
        api.forecastCashflow(forecastDays),
        api.listEstateDocs(),
      ]);
      setSummary(s);
      setTree(t);
      setHoldings(h);
      setAnalytics(an);
      setScreener(sc);
      setWatchlist(wl);
      setGoals(gl);
      setBudgets(bd);
      setForecast(fc);
      setEstateDocs(ed);
      api.listSmartRules().then(setSmartRules).catch(() => {});
      api.listRecurringBills().then(setRecurringBills).catch(() => {});
      api.listTags().then(setTags).catch(() => {});
      api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
      api.listTaxLots().then(setTaxLots).catch(() => {});
      api.listLotDisposals(null).then(setLotDisposals).catch(() => {});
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
      let effectiveRetInput = retInput;
      if (!retHydratedRef.current) {
        const bars = await api.getMonthlyCashflowBars(12).catch(() => []);
        let taxable = 0;
        let traditional = 0;
        let roth = 0;
        for (const hold of h) {
          const mv = Math.max(0, Number(hold.market_value) || 0);
          const b = (hold.tax_bucket || '').toLowerCase();
          if (b === 'traditional') traditional += mv;
          else if (b === 'roth' || b === 'hsa') roth += mv;
          else if (b === 'taxable') taxable += mv;
        }
        for (const node of t) {
          if (node.has_children || node.account.account_type !== 'Asset' || !node.account.is_liquid) continue;
          if ((node.account.asset_category || '').toLowerCase() === 'investments') continue;
          const bal = Math.max(0, Number(node.direct_balance) || 0);
          if (bal <= 0) continue;
          const b = (node.account.tax_bucket || '').toLowerCase();
          if (b === 'traditional') traditional += bal;
          else if (b === 'roth' || b === 'hsa') roth += bal;
          else taxable += bal;
        }
        const activeExp = bars.filter((m) => Number(m.expense) > 0);
        const annSpend =
          activeExp.length > 0
            ? Math.round((activeExp.reduce((acc, m) => acc + Number(m.expense), 0) / activeExp.length) * 12)
            : 0;
        if (taxable > 0 || traditional > 0 || roth > 0 || annSpend > 0) {
          effectiveRetInput = {
            ...retInput,
            ...(taxable + traditional + roth > 0
              ? {
                  taxable_balance: Math.round(taxable),
                  traditional_balance: Math.round(traditional),
                  roth_balance: Math.round(roth),
                }
              : {}),
            ...(annSpend > 0 ? { annual_spending: annSpend } : {}),
          };
          setRetInput(effectiveRetInput);
          retHydratedRef.current = true;
        }
      }
      setRetOut(await api.runRetirement(effectiveRetInput));
      if (dbDebts.length > 0) {
        setDebtCmp(
          await api.compareDebts(
            dbDebts.map((d) => ({
              name: d.name,
              balance: parseFloat(d.balance) || 0,
              apr_pct: d.apr_pct,
              min_payment: parseFloat(d.min_payment) || 0,
            })),
            extraDebtPay,
          ),
        );
      } else {
        setDebtCmp(null);
      }
    } catch (e) {
      if (String(e).includes('Vault is locked')) {
        setVaultLocked(true);
        return;
      }
      if (String(e).includes('PostgreSQL password required')) {
        setDbWizardOpen(true);
        return;
      }
      notify(`Load error: ${e}`);
    }
  };

  useEffect(() => {
    api.listStandardCategories().then(setStandardCategories).catch(() => {});
    api.isVaultLocked()
      .then((locked) => setVaultLocked(locked))
      .catch(() => {})
      .finally(() => setVaultChecked(true));
  }, []);

  useEffect(() => {
    if (!vaultChecked || vaultLocked) return;
    void refreshAll();
  }, [vaultChecked, vaultLocked, ownerFilter, includeHiddenAccts]);

  const cmdActions = [
    { label: 'Go to Command Center', hint: 'Hub', run: () => setHub('command') },
    { label: 'Go to Cash & Register', hint: 'Hub', run: () => { setHub('cash'); setCashTab('register'); } },
    { label: 'Go to Smart Rules', hint: 'Cash', run: () => { setHub('cash'); setCashTab('rules'); } },
    { label: 'Go to Budgets & Bills', hint: 'Cash', run: () => { setHub('cash'); setCashTab('budgets'); } },
    { label: 'Go to Safe-to-Spend & Insights', hint: 'Cash', run: () => { setHub('cash'); setCashTab('insights'); } },
    { label: 'Go to Cash Flow Sankey', hint: 'Cash', run: () => { setHub('cash'); setCashTab('sankey'); } },
    { label: 'Go to Portfolio Screener', hint: 'Port', run: () => { setHub('portfolio'); setPortTab('screener'); } },
    { label: 'Go to Tax Lots & Form 8949', hint: 'Port', run: () => { setHub('portfolio'); setPortTab('taxlots'); } },
    { label: 'Go to Goals & Debt', hint: 'Hub', run: () => setHub('goals') },
    { label: 'Go to Retirement & Tax', hint: 'Hub', run: () => setHub('retirement') },
    { label: 'Go to Property & Assets', hint: 'Hub', run: () => setHub('property') },
    { label: 'Go to Business & CRM', hint: 'Hub', run: () => setHub('business') },
    { label: 'Go to Vault & Estate', hint: 'Hub', run: () => setHub('vault') },
    { label: 'Open Theme Studio', hint: 'UI', run: () => setThemeStudioOpen(true) },
    { label: 'Database Setup / Migrate Backend', hint: 'DB', run: () => setDbWizardOpen(true) },
    { label: privacyMode ? 'Disable Privacy Mode' : 'Enable Privacy Mode', hint: 'UI', run: () => setPrivacyMode((v) => !v) },
    { label: 'Open Smart Account Organizer', hint: 'Tools', run: () => setShowAccountOrganizer(true) },
    { label: 'Print Current View', hint: 'Print', run: () => window.print() },
  ].filter((a) => !cmdQuery.trim() || a.label.toLowerCase().includes(cmdQuery.toLowerCase()));

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setCmdPaletteOpen((v) => !v);
        setCmdQuery('');
        setCmdActiveIdx(0);
      } else if (e.key === 'Escape') {
        setCmdPaletteOpen(false);
        setThemeStudioOpen(false);
        setShowAccountOrganizer(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  if (vaultLocked) {
    return (
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', minHeight: '100vh', padding: 20 }}>
        <div className="card" style={{ width: 'min(420px, 92vw)', padding: 24 }}>
          <h2 style={{ marginTop: 0 }}>Unlock MimirWell Vault</h2>
          <p style={{ fontSize: 12.5, color: 'var(--muted)' }}>
            Enter your local vault passphrase to open MimirWell v{appVersion}.
          </p>
          <input
            type="password"
            placeholder="Vault passphrase"
            value={vaultPassInput}
            onChange={(e) => setVaultPassInput(e.target.value)}
            onKeyDown={async (e) => {
              if (e.key === 'Enter') {
                const ok = await api.verifyVaultPassphrase(vaultPassInput);
                if (ok) {
                  setVaultLocked(false);
                  setVaultPassInput('');
                  void refreshAll();
                } else {
                  notify('Incorrect passphrase.');
                }
              }
            }}
            style={{ width: '100%', marginBottom: 12 }}
          />
          <button
            className="btn btn-primary"
            style={{ width: '100%', justifyContent: 'center' }}
            onClick={async () => {
              const ok = await api.verifyVaultPassphrase(vaultPassInput);
              if (ok) {
                setVaultLocked(false);
                setVaultPassInput('');
                void refreshAll();
              } else {
                notify('Incorrect passphrase.');
              }
            }}
          >
            Unlock Vault
          </button>
        </div>
      </div>
    );
  }

  const activeNav = NAV_ITEMS.find((n) => n.id === hub)!;
  const activePreset = THEME_PRESETS.find((p) => p.id === theme) ?? THEME_PRESETS[0];

  return (
    <div className={`app-shell ${sidebarCollapsed ? 'sidebar-collapsed' : ''}`}>
      <aside className="sidebar" aria-label="Primary navigation">
        <div className="brand">
          <div className="brand-mark">
            <span className="brand-gem" aria-hidden="true">M</span>
            <div className="brand-text">
              <h1>
                MimirWell <span>v{appVersion}</span>
              </h1>
              <div className="brand-sub">Offline Sovereign Wealth OS</div>
            </div>
          </div>
          {!sidebarCollapsed && (
            <button
              className="btn btn-ghost"
              title="Collapse sidebar"
              aria-label="Collapse sidebar"
              onClick={() => setSidebarCollapsed(true)}
              style={{ padding: '4px 7px' }}
            >
              ‹
            </button>
          )}
        </div>

        <nav aria-label="Wealth hubs" style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
          {NAV_ITEMS.map((item) => (
            <button
              key={item.id}
              data-testid={`nav-${item.id}`}
              className={`nav-btn ${hub === item.id ? 'active' : ''}`}
              title={item.label}
              aria-current={hub === item.id ? 'page' : undefined}
              onClick={() => setHub(item.id)}
            >
              <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" style={{ flexShrink: 0 }} aria-hidden="true">
                <path d={item.iconPath} />
              </svg>
              <span className="nav-label">{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="sidebar-footer">
          {sidebarCollapsed && (
            <button
              className="nav-btn"
              title="Expand sidebar"
              aria-label="Expand sidebar"
              onClick={() => setSidebarCollapsed(false)}
            >
              <span>›</span>
            </button>
          )}
          <button className="nav-btn" title="Theme Studio & Density" onClick={() => setThemeStudioOpen(true)}>
            <span
              style={{
                width: 14,
                height: 14,
                borderRadius: '50%',
                background: 'linear-gradient(135deg, var(--emerald), var(--sky))',
                flexShrink: 0,
              }}
            />
            <span className="nav-label">{activePreset.name}</span>
          </button>
          <button
            className="nav-btn"
            title={privacyMode ? 'Privacy Mask Enabled' : 'Toggle Privacy Mode'}
            onClick={() => setPrivacyMode((v) => !v)}
          >
            <span style={{ flexShrink: 0 }}>{privacyMode ? '🙈' : '👁'}</span>
            <span className="nav-label">{privacyMode ? 'Privacy: Masked' : 'Privacy: Visible'}</span>
          </button>
        </div>
      </aside>

      <div className="main-wrap">
        <header className="topbar no-print" aria-label="Workspace controls">
          <div className="topbar-left">
            <span className="topbar-title">{activeNav.label}</span>
            <button
              className="btn"
              onClick={() => {
                setCmdPaletteOpen(true);
                setCmdQuery('');
                setCmdActiveIdx(0);
              }}
            >
              Search / Jump <span style={{ color: 'var(--muted)', fontSize: 11 }}>(Ctrl+K)</span>
            </button>
          </div>
          <div className="topbar-right">
            <select
              aria-label="Household owner scope"
              value={ownerFilter}
              onChange={(e) => setOwnerFilter(e.target.value)}
            >
              {['All', 'Primary', 'Spouse', 'Joint'].map((o) => (
                <option key={o} value={o}>Owner: {o}</option>
              ))}
            </select>
            <button
              className={`btn ${density === 'compact' ? 'btn-primary' : ''}`}
              title="Toggle Cozy / Compact density"
              onClick={() => setDensity((d) => (d === 'cozy' ? 'compact' : 'cozy'))}
            >
              {density === 'compact' ? 'Compact' : 'Cozy'}
            </button>
            <button
              className={`btn ${privacyMode ? 'btn-primary' : ''}`}
              aria-pressed={privacyMode}
              onClick={() => setPrivacyMode((v) => !v)}
            >
              {privacyMode ? 'Unmask $' : 'Mask $'}
            </button>
            <BackendStatusBadge
              status={backendStatus}
              onClick={() => setDbWizardOpen(true)}
            />
            <button className="btn" onClick={() => setThemeStudioOpen(true)}>
              Theme Studio
            </button>
          </div>
        </header>

        <main className="main">
          <Suspense fallback={<div className="card" style={{ padding: 16, color: 'var(--muted)' }}>Loading module...</div>}>
          {hub === 'command' && (
            <CommandCenterHub
              ownerFilter={ownerFilter}
              summary={summary}
              tree={tree}
              collapsedIds={collapsedIds}
              toggleCollapse={(id, e) => {
                e.stopPropagation();
                setCollapsedIds((prev) => ({ ...prev, [id]: !prev[id] }));
              }}
              spendingWatchlists={spendingWatchlists}
              recurringBills={recurringBills}
              openAccountInCashFlow={(accountId) => {
                setSelectedAcctId(accountId);
                setCashTab('register');
                setHub('cash');
              }}
              setShowAccountOrganizer={setShowAccountOrganizer}
              setHub={setHub}
              setCashTab={setCashTab}
              setPortTab={setPortTab}
              setSelectedAcctId={setSelectedAcctId}
              setSearch={setSearch}
              notify={notify}
              onRefresh={refreshAll}
              privacyVersion={privacyVersion}
            />
          )}

          {hub === 'cash' && (
            <CashFlowHub
              cashTab={cashTab}
              setCashTab={setCashTab}
              tree={tree}
              includeHiddenAccts={includeHiddenAccts}
              setIncludeHiddenAccts={setIncludeHiddenAccts}
              selectedAcctId={selectedAcctId}
              setSelectedAcctId={setSelectedAcctId}
              search={search}
              setSearch={setSearch}
              smartRules={smartRules}
              budgets={budgets}
              recurringBills={recurringBills}
              tags={tags}
              setTags={setTags}
              spendingWatchlists={spendingWatchlists}
              setSpendingWatchlists={setSpendingWatchlists}
              forecast={forecast}
              setForecast={setForecast}
              forecastDays={forecastDays}
              setForecastDays={setForecastDays}
              receipts={receipts}
              setReceipts={setReceipts}
              sankeyMonths={sankeyMonths}
              setSankeyMonths={setSankeyMonths}
              sankeyData={sankeyData}
              setSankeyData={setSankeyData}
              compareMode={compareMode}
              setCompareMode={setCompareMode}
              compareData={compareData}
              setCompareData={setCompareData}
              envSummary={envSummary}
              setEnvSummary={setEnvSummary}
              setShowAccountOrganizer={setShowAccountOrganizer}
              setHub={setHub}
              notify={notify}
              onRefresh={refreshAll}
            />
          )}

          {hub === 'portfolio' && (
            <PortfolioHub
              portTab={portTab}
              setPortTab={setPortTab}
              tree={tree}
              holdings={holdings}
              analytics={analytics}
              screener={screener}
              setScreener={setScreener}
              watchlist={watchlist}
              taxLots={taxLots}
              lotDisposals={lotDisposals}
              annualTax={annualTax}
              investmentRollups={investmentRollups}
              reportYear={reportYear}
              setHub={setHub}
              setSelectedAcctId={setSelectedAcctId}
              notify={notify}
              onRefresh={refreshAll}
              privacyVersion={privacyVersion}
            />
          )}

          {hub === 'goals' && (
            <GoalsDebtHub
              tree={tree}
              goals={goals}
              debtItems={debtItems}
              debtCmp={debtCmp}
              extraDebtPay={extraDebtPay}
              setExtraDebtPay={setExtraDebtPay}
              setDebtCmp={setDebtCmp}
              notify={notify}
              onRefresh={refreshAll}
            />
          )}

          {hub === 'retirement' && (
            <RetirementTaxHub
              retInput={retInput}
              setRetInput={setRetInput}
              retOut={retOut}
              setRetOut={setRetOut}
              notify={notify}
            />
          )}

          {hub === 'property' && (
            <PropertyHub
              tree={tree}
              notify={notify}
              onRefresh={refreshAll}
            />
          )}

          {hub === 'business' && (
            <BusinessHub
              tree={tree}
              notify={notify}
              onRefresh={refreshAll}
            />
          )}

          {hub === 'vault' && (
            <VaultHub
              tree={tree}
              standardCategories={standardCategories}
              estateDocs={estateDocs}
              customCategories={customCategories}
              setCustomCategories={setCustomCategories}
              sfMappings={sfMappings}
              setSfMappings={setSfMappings}
              policies={policies}
              setPolicies={setPolicies}
              coverageGaps={coverageGaps}
              setCoverageGaps={setCoverageGaps}
              alertRules={alertRules}
              fxRates={fxRates}
              setFxRates={setFxRates}
              reportYear={reportYear}
              setReportYear={setReportYear}
              setVaultLocked={setVaultLocked}
              setHub={setHub}
              notify={notify}
              onRefresh={refreshAll}
            />
          )}
          </Suspense>
        </main>
      </div>

      {cmdPaletteOpen && (
        <div className="cmd-backdrop" role="dialog" aria-modal="true" aria-label="Quick command palette" onClick={() => setCmdPaletteOpen(false)}>
          <div className="cmd-modal" onClick={(e) => e.stopPropagation()}>
            <input
              autoFocus
              className="cmd-input"
              placeholder="Type a destination, tool, or action..."
              value={cmdQuery}
              onChange={(e) => {
                setCmdQuery(e.target.value);
                setCmdActiveIdx(0);
              }}
              onKeyDown={(e) => {
                if (e.key === 'ArrowDown') {
                  e.preventDefault();
                  setCmdActiveIdx((i) => Math.min(Math.max(0, cmdActions.length - 1), i + 1));
                } else if (e.key === 'ArrowUp') {
                  e.preventDefault();
                  setCmdActiveIdx((i) => Math.max(0, i - 1));
                } else if (e.key === 'Enter' && cmdActions[cmdActiveIdx]) {
                  cmdActions[cmdActiveIdx].run();
                  setCmdPaletteOpen(false);
                }
              }}
            />
            <div style={{ maxHeight: 330, overflowY: 'auto' }}>
              {cmdActions.map((a, idx) => (
                <button
                  key={a.label}
                  className={`cmd-item ${idx === cmdActiveIdx ? 'active' : ''}`}
                  onClick={() => {
                    a.run();
                    setCmdPaletteOpen(false);
                  }}
                >
                  <span>{a.label}</span>
                  <span className="badge badge-hold">{a.hint}</span>
                </button>
              ))}
              {cmdActions.length === 0 && (
                <div style={{ padding: 14, color: 'var(--muted)', fontSize: 12.5 }}>No matching commands.</div>
              )}
            </div>
          </div>
        </div>
      )}

      <ThemeStudioModal
        open={themeStudioOpen}
        theme={theme}
        density={density}
        sidebarCollapsed={sidebarCollapsed}
        privacyMode={privacyMode}
        onSelectTheme={setTheme}
        onSelectDensity={setDensity}
        onToggleSidebarCollapsed={() => setSidebarCollapsed((v) => !v)}
        onTogglePrivacyMode={() => setPrivacyMode((v) => !v)}
        onClose={() => setThemeStudioOpen(false)}
      />

      {dbWizardOpen && (
        <div
          className="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-label="Database Setup Wizard"
          style={{ position: 'fixed', inset: 0, zIndex: 1200, display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 16, background: 'rgba(0,0,0,0.65)' }}
        >
          <DatabaseSetupWizard
            initialReconnect={Boolean(
              backendStatus &&
                backendStatus.engine === 'postgres' &&
                (!backendStatus.connected || backendStatus.needs_reconnect),
            )}
            onComplete={async (status) => {
              setBackendStatus(status);
              setDbWizardOpen(false);
              notify(`Database backend active: ${status.display_label}`);
              try {
                const locked = await api.isVaultLocked();
                setVaultLocked(locked);
                if (locked) return;
              } catch {
                // proceed to refreshAll which handles lock errors
              }
              void refreshAll();
            }}
            onCancel={() => setDbWizardOpen(false)}
          />
        </div>
      )}

      {showAccountOrganizer && (
        <AccountOrganizerModal
          accounts={tree}
          onClose={() => setShowAccountOrganizer(false)}
          notify={notify}
          onRefresh={refreshAll}
        />
      )}

      {toast && (
        <div className="toast" role="status" aria-live="polite">
          <span>{toast}</span>
          <button
            className="btn btn-ghost"
            style={{ padding: '2px 6px', color: 'inherit' }}
            onClick={() => setToast(null)}
            aria-label="Dismiss notification"
          >
            ×
          </button>
        </div>
      )}
    </div>
  );
}
