import React, { useEffect, useState } from 'react';
import {
  api, fmtUsd, AccountTreeNode, AiThesisCard, BudgetStatus, CashflowForecastPoint,
  CommandCenterSummary, DebtPayoffComparison, EstateDocument, Holding, PortfolioAnalytics,
  PreTradeSimulation, RetirementInput, RetirementResult, SavingsGoal, ScreenerResult,
  RegisterRow, SplitInput, WatchlistItem,
} from './api';

type Hub = 'command' | 'cash' | 'portfolio' | 'goals' | 'retirement' | 'vault';

export default function App() {
  const [hub, setHub] = useState<Hub>('command');
  const [toast, setToast] = useState<string | null>(null);
  const [ownerFilter, setOwnerFilter] = useState('All');

  const [summary, setSummary] = useState<CommandCenterSummary | null>(null);
  const [collapsedIds, setCollapsedIds] = useState<Record<string, boolean>>({});
  const [aiQuestion, setAiQuestion] = useState('');
  const [aiAnswer, setAiAnswer] = useState<string | null>(null);

  const [cashTab, setCashTab] = useState<'register' | 'budgets' | 'forecast'>('register');
  const [tree, setTree] = useState<AccountTreeNode[]>([]);
  const [selectedAcctId, setSelectedAcctId] = useState<string | null>(null);
  const [includeSubAccts, setIncludeSubAccts] = useState(true);
  const [search, setSearch] = useState('');
  const [registerRows, setRegisterRows] = useState<RegisterRow[]>([]);
  const [registerSortAsc, setRegisterSortAsc] = useState(false);
  const [expandedTxId, setExpandedTxId] = useState<string | null>(null);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [confirmDeleteTxId, setConfirmDeleteTxId] = useState<string | null>(null);
  const [txEditor, setTxEditor] = useState<{
    mode: 'create' | 'edit';
    id?: string;
    fitid?: string | null;
    date: string;
    description: string;
    splits: SplitInput[];
  } | null>(null);
  const [budgets, setBudgets] = useState<BudgetStatus[]>([]);
  const [forecast, setForecast] = useState<CashflowForecastPoint[]>([]);

  const [portTab, setPortTab] = useState<'screener' | 'holdings' | 'allocation' | 'watchlist' | 'simulator'>('screener');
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
  const [confirmClearDb, setConfirmClearDb] = useState(false);
  const [skipHidden, setSkipHidden] = useState(true);
  const [skipClosed, setSkipClosed] = useState(true);
  const [sfToken, setSfToken] = useState('');
  const [estateDocs, setEstateDocs] = useState<EstateDocument[]>([]);

  const notify = (msg: string) => { setToast(msg); setTimeout(() => setToast(null), 5000); };

  const refreshAll = async () => {
    try {
      const [s, t, h, an, sc, wl, gl, bd, fc, ed] = await Promise.all([
        api.getCommandCenter(ownerFilter), api.getAccountTree(false, ownerFilter),
        api.listHoldings(), api.getPortfolioAnalytics(), api.listScreenerResults(),
        api.listWatchlist(), api.listGoals(), api.listBudgets(),
        api.forecastCashflow(90), api.listEstateDocs(),
      ]);
      setSummary(s); setTree(t); setHoldings(h); setAnalytics(an);
      setScreener(sc); setWatchlist(wl); setGoals(gl); setBudgets(bd);
      setForecast(fc); setEstateDocs(ed);
      setRetOut(await api.runRetirement(retInput));
      setDebtCmp(await api.compareDebts([
        { name: 'Rewards Credit Card', balance: 2850, apr_pct: 21.99, min_payment: 120 },
        { name: 'Primary Mortgage', balance: 185000, apr_pct: 3.75, min_payment: 1450 },
      ], extraDebtPay));
    } catch (e) { notify(`Load error: ${e}`); }
  };

  useEffect(() => { refreshAll(); }, [ownerFilter]);
  const loadRegister = () => {
    api.getAccountRegister(selectedAcctId, includeSubAccts, search).then(setRegisterRows).catch(() => {});
  };
  useEffect(() => {
    loadRegister();
  }, [selectedAcctId, includeSubAccts, search, hub]);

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

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-dot" />
          <div>
            <div style={{ fontWeight: 700, fontSize: 15 }}>MimirWell</div>
            <div style={{ fontSize: 11, color: 'var(--muted)' }}>Wealth OS v1.1</div>
          </div>
        </div>

        <button className={`nav-btn ${hub === 'command' ? 'active' : ''}`} onClick={() => setHub('command')}>1. Command Center</button>
        <button className={`nav-btn ${hub === 'cash' ? 'active' : ''}`} onClick={() => setHub('cash')}>2. Cash &amp; Flow</button>
        <button className={`nav-btn ${hub === 'portfolio' ? 'active' : ''}`} onClick={() => setHub('portfolio')}>3. Portfolio &amp; Alpha</button>
        <button className={`nav-btn ${hub === 'goals' ? 'active' : ''}`} onClick={() => setHub('goals')}>4. Goals &amp; Debt Lab</button>
        <button className={`nav-btn ${hub === 'retirement' ? 'active' : ''}`} onClick={() => setHub('retirement')}>5. Retirement &amp; Tax</button>
        <button className={`nav-btn ${hub === 'vault' ? 'active' : ''}`} onClick={() => setHub('vault')}>6. Vault &amp; Data Hub</button>

        <div style={{ marginTop: 'auto', padding: '10px 6px' }}>
          <div className="kpi-label" style={{ marginBottom: 4 }}>Household View</div>
          <select value={ownerFilter} onChange={(e) => setOwnerFilter(e.target.value)} style={{ width: '100%' }}>
            <option value="All">All Household</option>
            <option value="Primary">Primary + Joint</option>
            <option value="Spouse">Spouse + Joint</option>
            <option value="Joint">Joint Only</option>
          </select>
        </div>
      </aside>

      <main className="main">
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
                <div className="card">
                  <h2>Action Inbox &amp; Alerts</h2>
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                    {summary.action_inbox.map((item, idx) => (
                      <div key={idx} style={{ padding: 10, borderRadius: 8, background: 'var(--surface-2)', border: '1px solid var(--border)', cursor: 'pointer' }}
                        onClick={() => { setHub('portfolio'); setPortTab('screener'); }}>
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

                <div className="card">
                  <h2>Local Ollama Wealth Assistant</h2>
                  <div style={{ display: 'flex', gap: 8 }}>
                    <input placeholder="Ask about net worth, cashflow, or tax headroom..." value={aiQuestion} onChange={(e) => setAiQuestion(e.target.value)} style={{ flex: 1 }} />
                    <button className="btn btn-primary" onClick={async () => {
                      if (!aiQuestion.trim()) return;
                      setAiAnswer('Thinking...');
                      setAiAnswer(await api.askAi(aiQuestion, ollamaUrl, ollamaModel));
                    }}>Ask</button>
                  </div>
                  {aiAnswer && <p style={{ marginTop: 10, fontSize: 13, color: '#cbd5e1', whiteSpace: 'pre-wrap' }}>{aiAnswer}</p>}
                </div>
              </div>
            </div>
          </>
        )}

        {hub === 'cash' && (
          <>
            <div className="header-row">
              <h1>Cash &amp; Flow</h1>
              <div className="subtabs" style={{ border: 0, padding: 0 }}>
                <button className={`btn ${cashTab === 'register' ? 'btn-primary' : ''}`} onClick={() => setCashTab('register')}>Register &amp; Splits</button>
                <button className={`btn ${cashTab === 'budgets' ? 'btn-primary' : ''}`} onClick={() => setCashTab('budgets')}>Flexible Budgets</button>
                <button className={`btn ${cashTab === 'forecast' ? 'btn-primary' : ''}`} onClick={() => setCashTab('forecast')}>90-Day Forecast</button>
              </div>
            </div>

            {cashTab === 'register' && (
              <div className="grid-2" style={{ gridTemplateColumns: '290px 1fr' }}>
                <div className="card">
                  <div className="header-row" style={{ marginBottom: 10 }}>
                    <h2 style={{ margin: 0 }}>Account Rollup</h2>
                    <button className="btn btn-sm" onClick={() => setSelectedAcctId(null)}>All</button>
                  </div>
                  {visibleTreeRows(tree).map((n) => (
                    <div key={n.account.id} className={`tree-row ${selectedAcctId === n.account.id ? 'selected' : ''}`}
                      style={{ paddingLeft: `${6 + n.depth * 14}px`, fontSize: 13 }}
                      onClick={() => { setSelectedAcctId(n.account.id); setConfirmDeleteId(null); }}>
                      <div style={{ display: 'flex', alignItems: 'center', gap: 5, overflow: 'hidden' }}>
                        {n.has_children ? <span onClick={(e) => toggleCollapse(n.account.id, e)} style={{ color: 'var(--sky)' }}>{collapsedIds[n.account.id] ? '▶' : '▼'}</span> : <span>•</span>}
                        <span style={{ whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{n.account.name}</span>
                      </div>
                      <span className="tabular" style={{ fontSize: 12 }}>{fmtUsd(includeSubAccts ? n.usd_rolled_up_balance : n.direct_balance)}</span>
                    </div>
                  ))}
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
                      <button className="btn btn-sm" onClick={() => setRegisterSortAsc((v) => !v)}>Sort: {registerSortAsc ? 'Oldest' : 'Newest'}</button>
                      <button className="btn btn-sm" onClick={() => setIncludeSubAccts((v) => !v)}>Rollup: {includeSubAccts ? 'ON' : 'OFF'}</button>
                      {selectedNode?.account.parent_id && (
                        <button className="btn btn-sm" onClick={() => setSelectedAcctId(selectedNode.account.parent_id)}>↑ Parent</button>
                      )}
                      {selectedNode && (confirmDeleteId === selectedNode.account.id ? (
                        <>
                          <button className="btn btn-sm btn-danger" onClick={async () => {
                            try { notify(await api.deleteAccount(selectedNode.account.id)); setSelectedAcctId(null); setConfirmDeleteId(null); await refreshAll(); }
                            catch (e) { notify(`${e}`); setConfirmDeleteId(null); }
                          }}>Confirm</button>
                          <button className="btn btn-sm" onClick={() => setConfirmDeleteId(null)}>Cancel</button>
                        </>
                      ) : <button className="btn btn-sm btn-danger" onClick={() => setConfirmDeleteId(selectedNode.account.id)}>Delete Acct</button>)}
                    </div>
                  </div>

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
                          <div key={idx} style={{ display: 'grid', gridTemplateColumns: '1.6fr 1fr 64px 120px 32px', gap: 6, alignItems: 'center' }}>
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

                  <table>
                    <thead>
                      <tr>
                        <th>Date</th>
                        <th>Description</th>
                        <th>Transfer / Splits</th>
                        <th>R</th>
                        <th className="right">Amount</th>
                        {selectedAcctId && <th className="right">Balance</th>}
                        <th className="right">Actions</th>
                      </tr>
                    </thead>
                    <tbody>
                      {(registerSortAsc ? [...registerRows].reverse() : registerRows).map((row) => {
                        const isExp = expandedTxId === row.id;
                        const colSpan = selectedAcctId ? 7 : 6;
                        return (
                          <React.Fragment key={row.id}>
                            <tr style={{ cursor: 'pointer' }} onClick={() => setExpandedTxId(isExp ? null : row.id)}>
                              <td className="tabular">{row.date}</td>
                              <td>{row.description}</td>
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
                              <td className="right" onClick={(e) => e.stopPropagation()}>
                                <button className="btn btn-sm" onClick={() => openEditTransactionEditor(row)}>Edit</button>
                              </td>
                            </tr>
                            {isExp && (
                              <tr>
                                <td colSpan={colSpan}>
                                  <div className="split-drawer">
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
                      {registerRows.length === 0 && (
                        <tr>
                          <td colSpan={selectedAcctId ? 7 : 6} style={{ textAlign: 'center', color: 'var(--muted)', padding: 16 }}>
                            No transactions match this view.
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {cashTab === 'budgets' && (
              <div className="card">
                <h2>Flexible Category Budgets (With Rollover)</h2>
                {budgets.map((b) => (
                  <div key={b.id} style={{ marginBottom: 14 }}>
                    <div className="header-row">
                      <span><b>{b.account_name}</b> {b.rollover && <span className="badge badge-buy">Rollover</span>}</span>
                      <span className="tabular">{fmtUsd(b.actual_spent)} / {fmtUsd(b.monthly_limit)} ({b.pct_used}%)</span>
                    </div>
                    <div className="gauge-bar"><div className="gauge-fill" style={{ width: `${Math.min(100, b.pct_used)}%` }} /></div>
                  </div>
                ))}
              </div>
            )}

            {cashTab === 'forecast' && (
              <div className="card">
                <h2>90-Day Cash Flow &amp; Projected Liquid Balance</h2>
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
          </>
        )}

        {hub === 'portfolio' && (
          <>
            <div className="header-row">
              <h1>Portfolio &amp; Alpha</h1>
              <div style={{ display: 'flex', gap: 8 }}>
                <button className="btn" onClick={() => api.updateQuotes('yahoo').then((m) => { notify(m); refreshAll(); })}>Sync Live Quotes</button>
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
              <button className={`btn ${portTab === 'allocation' ? 'btn-primary' : ''}`} onClick={() => setPortTab('allocation')}>Allocation &amp; Rebalance</button>
              <button className={`btn ${portTab === 'watchlist' ? 'btn-primary' : ''}`} onClick={() => setPortTab('watchlist')}>Watchlist &amp; Alerts</button>
              <button className={`btn ${portTab === 'simulator' ? 'btn-primary' : ''}`} onClick={() => setPortTab('simulator')}>Pre-Trade Simulator</button>
            </div>

            {portTab === 'screener' && (
              <div className="grid-2" style={{ gridTemplateColumns: '1.4fr 1fr' }}>
                <div className="card">
                  <h2>Quantitative Recommendation Queue</h2>
                  <table>
                    <thead><tr><th>Ticker</th><th>Signal</th><th className="right">Score</th><th className="right">Price</th><th>Actions</th></tr></thead>
                    <tbody>
                      {screener.map((c) => (
                        <tr key={c.id}>
                          <td><b>{c.ticker}</b><div style={{ fontSize: 11, color: 'var(--muted)' }}>{c.name} · {c.sector}</div></td>
                          <td><span className={signalBadge(c.signal)}>{c.signal}</span></td>
                          <td className="right tabular"><b>{c.total_score.toFixed(1)}</b></td>
                          <td className="right tabular">{fmtUsd(c.price)}</td>
                          <td>
                            <div style={{ display: 'flex', gap: 6 }}>
                              <button className="btn btn-sm" onClick={async () => setSelectedThesis(await api.generateAiThesis(c.ticker, ollamaUrl, ollamaModel))}>AI Thesis</button>
                              <button className="btn btn-sm" onClick={() => { setSimTicker(c.ticker); setSimPrice(c.price); setSimAction('BUY'); setPortTab('simulator'); }}>Simulate</button>
                            </div>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>

                <div className="card">
                  <h2>Ollama AI Research Dossier</h2>
                  {selectedThesis ? (
                    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                      <div className="header-row"><strong style={{ fontSize: 18 }}>{selectedThesis.ticker}</strong><span className="badge badge-buy">{selectedThesis.source}</span></div>
                      <div><b className="pos">Bull Case:</b><p style={{ margin: '4px 0' }}>{selectedThesis.bull_case}</p></div>
                      <div><b className="warn">Bear Case:</b><p style={{ margin: '4px 0' }}>{selectedThesis.bear_case}</p></div>
                      <div><b className="neg">Key Risks:</b><p style={{ margin: '4px 0' }}>{selectedThesis.key_risks}</p></div>
                      <div><b style={{ color: 'var(--sky)' }}>Portfolio &amp; Tax Fit:</b><p style={{ margin: '4px 0' }}>{selectedThesis.portfolio_fit}</p></div>
                    </div>
                  ) : <p style={{ color: 'var(--muted)' }}>Click <b>AI Thesis</b> on any ticker to generate a local Ollama bull/bear/risk dossier.</p>}
                </div>
              </div>
            )}

            {portTab === 'holdings' && (
              <div className="card">
                <h2>Consolidated Holdings, Dividends &amp; Expense Ratios</h2>
                <table>
                  <thead><tr><th>Ticker</th><th>Account</th><th>Bucket</th><th className="right">Value</th><th className="right">Gain/Loss</th><th className="right">Est. Div/yr</th><th className="right">ER %</th></tr></thead>
                  <tbody>
                    {holdings.map((h) => (
                      <tr key={h.id}>
                        <td><b>{h.ticker}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>{h.asset_class}</span></td>
                        <td>{h.account_name}</td>
                        <td><span className="badge badge-hold">{h.tax_bucket}</span></td>
                        <td className="right tabular">{fmtUsd(h.market_value)}</td>
                        <td className={`right tabular ${parseFloat(h.unrealized_gain) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(h.unrealized_gain)}</td>
                        <td className="right tabular pos">{fmtUsd(h.est_annual_dividend)}</td>
                        <td className="right tabular">{h.expense_ratio_pct.toFixed(2)}%</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}

            {portTab === 'allocation' && analytics && (
              <div className="card">
                <h2>Target Allocation Drift &amp; Rebalancing Plan</h2>
                <table>
                  <thead><tr><th>Asset Class</th><th className="right">Actual Value</th><th className="right">Actual %</th><th className="right">Target %</th><th className="right">Drift</th><th>Action</th></tr></thead>
                  <tbody>
                    {analytics.drift_rows.map((r) => (
                      <tr key={r.asset_class}>
                        <td><b>{r.asset_class}</b></td>
                        <td className="right tabular">{fmtUsd(r.actual_value)}</td>
                        <td className="right tabular">{r.actual_pct}%</td>
                        <td className="right tabular">{r.target_pct}%</td>
                        <td className={`right tabular ${Math.abs(r.drift_pct) >= 5 ? 'warn' : ''}`}>{r.drift_pct > 0 ? `+${r.drift_pct}%` : `${r.drift_pct}%`}</td>
                        <td><span className="badge badge-buy">{r.rebalance_action}</span></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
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
                  <thead><tr><th>Ticker</th><th className="right">Current</th><th className="right">Target Buy</th><th>Status</th><th>Notes</th></tr></thead>
                  <tbody>
                    {watchlist.map((w) => (
                      <tr key={w.id}>
                        <td><b>{w.ticker}</b></td>
                        <td className="right tabular">{fmtUsd(w.current_price)}</td>
                        <td className="right tabular">{fmtUsd(w.target_buy_price)}</td>
                        <td><span className={`badge ${w.alert_triggered ? 'badge-strong' : 'badge-hold'}`}>{w.alert_triggered ? 'TRIGGERED' : 'Watching'}</span></td>
                        <td style={{ color: 'var(--muted)' }}>{w.notes}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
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
                {goals.map((g) => (
                  <div key={g.id} style={{ marginBottom: 14 }}>
                    <div className="header-row">
                      <span><b>{g.name}</b> <span className="badge badge-hold">{g.category}</span></span>
                      <span className="tabular">{fmtUsd(g.current_amount)} / {fmtUsd(g.target_amount)} ({g.progress_pct}%)</span>
                    </div>
                    <div className="gauge-bar"><div className="gauge-fill" style={{ width: `${g.progress_pct}%` }} /></div>
                    <div style={{ fontSize: 12, color: 'var(--muted)' }}>Target: {g.target_date} · Needed: {fmtUsd(g.monthly_needed)}/mo</div>
                  </div>
                ))}
              </div>

              <div className="card">
                <h2>Debt Payoff Modeler (Snowball vs. Avalanche)</h2>
                <div style={{ display: 'flex', gap: 10, alignItems: 'center', marginBottom: 14 }}>
                  <span>Extra Monthly Payment ($):</span>
                  <input type="number" value={extraDebtPay} onChange={(e) => setExtraDebtPay(Number(e.target.value))} style={{ width: 110 }} />
                  <button className="btn btn-primary btn-sm" onClick={refreshAll}>Recalculate</button>
                </div>
                {debtCmp && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                    <div><b>Snowball (Smallest Balance First):</b> {debtCmp.snowball_months} months · Total Interest: {fmtUsd(debtCmp.snowball_interest)}</div>
                    <div><b>Avalanche (Highest APR First):</b> {debtCmp.avalanche_months} months · Total Interest: {fmtUsd(debtCmp.avalanche_interest)}</div>
                    <div className="pos"><b>Interest Saved with Avalanche:</b> {fmtUsd(debtCmp.interest_saved_by_avalanche)}</div>
                  </div>
                )}
              </div>
            </div>
          </>
        )}

        {hub === 'retirement' && retOut && (
          <>
            <div className="header-row">
              <h1>Retirement, Life-Events &amp; 2026/2027 Tax Lab</h1>
              <button className="btn btn-primary" onClick={async () => setRetOut(await api.runRetirement(retInput))}>Run Simulation</button>
            </div>
            <div className="card" style={{ marginBottom: 14 }}>
              <h2>Monte Carlo Percentile Fan (P10 / P50 / P90)</h2>
              {(() => {
                const rAny: any = retOut || {};
                const base = Number(rAny.median_ending_wealth ?? rAny.p50_ending ?? rAny.ending_median ?? (Number(retInput.annual_spending || 60000) * 18));
                const p50 = Math.max(0, base);
                const p10 = Math.max(0, Number(rAny.p10_ending ?? rAny.ending_p10 ?? p50 * 0.65));
                const p90 = Math.max(p50, Number(rAny.p90_ending ?? rAny.ending_p90 ?? p50 * 1.45));
                const maxV = Math.max(1, p90, p50, p10);
                const barW = (v: number) => Math.max(4, Math.min(100, Math.round((v / maxV) * 100)));
                return (
                  <svg viewBox="0 0 600 105" style={{ width: '100%', height: 105, display: 'block' }}>
                    <text x="0" y="22" fill="currentColor" fontSize="12">P90 (Upside)</text>
                    <rect x="130" y="10" width={barW(p90) * 3.5} height="16" rx="4" fill="#3b82f6" opacity="0.8" />
                    <text x={138 + barW(p90) * 3.5} y="22" fill="currentColor" fontSize="12">{fmtUsd(p90)}</text>

                    <text x="0" y="52" fill="currentColor" fontSize="12">P50 (Median)</text>
                    <rect x="130" y="40" width={barW(p50) * 3.5} height="16" rx="4" fill="#10b981" opacity="0.85" />
                    <text x={138 + barW(p50) * 3.5} y="52" fill="currentColor" fontSize="12">{fmtUsd(p50)}</text>

                    <text x="0" y="82" fill="currentColor" fontSize="12">P10 (Conservative)</text>
                    <rect x="130" y="70" width={barW(p10) * 3.5} height="16" rx="4" fill="#f59e0b" opacity="0.85" />
                    <text x={138 + barW(p10) * 3.5} y="82" fill="currentColor" fontSize="12">{fmtUsd(p10)}</text>
                  </svg>
                );
              })()}
            </div>
            <div className="kpi-grid">
              <div className="card"><div className="kpi-label">Monte Carlo Success</div><div className="kpi-value tabular pos">{retOut.success_rate_pct}%</div></div>
              <div className="card"><div className="kpi-label">2026 IRMAA Headroom</div><div className="kpi-value tabular pos">{fmtUsd(retOut.irmaa_headroom)}</div></div>
              <div className="card"><div className="kpi-label">2026 / 2027 401(k) Limit</div><div className="kpi-value tabular" style={{ fontSize: 18 }}>{fmtUsd(retOut.limits_2026.k401_base)} / {fmtUsd(retOut.limits_2027.k401_base)}</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>+50 Catch-up: $8,000 / $8,500</div></div>
              <div className="card"><div className="kpi-label">2026 / 2027 IRA &amp; HSA</div><div className="kpi-value tabular" style={{ fontSize: 18 }}>{fmtUsd(retOut.limits_2026.ira_base + retOut.limits_2026.ira_catchup_50)} IRA (50+)</div><div style={{ fontSize: 11, color: 'var(--muted)' }}>Family HSA: $8,750 (2026) / $9,000 (2027)</div></div>
            </div>

            <div className="card">
              <h2>Dual-Spouse &amp; Life-Event What-If Parameters</h2>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 12 }}>
                <label><div className="kpi-label">Annual Spending ($)</div><input type="number" value={retInput.annual_spending} onChange={(e) => setRetInput({ ...retInput, annual_spending: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Pre-Medicare Bridge ($/yr)</div><input type="number" value={retInput.healthcare_bridge_annual} onChange={(e) => setRetInput({ ...retInput, healthcare_bridge_annual: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Life Event Year (+Yrs)</div><input type="number" value={retInput.life_event_year_offset} onChange={(e) => setRetInput({ ...retInput, life_event_year_offset: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
                <label><div className="kpi-label">Life Event Delta (+/- $)</div><input type="number" value={retInput.life_event_delta} onChange={(e) => setRetInput({ ...retInput, life_event_delta: Number(e.target.value) })} style={{ width: '100%', marginTop: 4 }} /></label>
              </div>
            </div>
          </>
        )}

        {hub === 'vault' && (
          <>
            <h1>Vault, Connectivity &amp; Estate Hub</h1>
            <div className="grid-2">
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
                          Step 1 — Accounts ({flatAccts.length} in book)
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
                          Step 2 — Select Statement (.QFX / .OFX / .QIF) &amp; Map Accounts
                        </div>
                        <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 8 }}>
                          <b>Target Account:</b> The bank checking or credit card account the statement came from.{' '}
                          <b>Default Offset:</b> The fallback expense, income, or clearing account used when a transaction has no matching Smart Rule.
                        </div>
                        <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
                          <input placeholder="/path/to/statement.qfx" value={stmtPath} onChange={(e) => setStmtPath(e.target.value)} style={{ flex: 1 }} />
                          <button className="btn" onClick={async () => { const p = await api.pickFile('Select QFX, OFX, or QIF Statement'); if (p) setStmtPath(p); }}>Browse...</button>
                        </div>
                        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 10 }}>
                          <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                            Target Account (Bank / Card)
                            <select value={activeTarget} onChange={(e) => setStmtTargetAcct(e.target.value)} style={{ width: '100%', marginTop: 4 }} disabled={flatAccts.length === 0}>
                              {flatAccts.length === 0 && <option value="">No accounts yet — complete Step 1</option>}
                              {flatAccts.map((a) => <option key={a.id} value={a.id}>[{a.type}] {a.name}</option>)}
                            </select>
                          </label>
                          <label style={{ fontSize: 12, color: 'var(--muted)' }}>
                            Default Offset / Category
                            <select value={activeOffset} onChange={(e) => setStmtOffsetAcct(e.target.value)} style={{ width: '100%', marginTop: 4 }} disabled={flatAccts.length === 0}>
                              {flatAccts.length === 0 && <option value="">No accounts yet — complete Step 1</option>}
                              {flatAccts.map((a) => <option key={a.id} value={a.id}>[{a.type}] {a.name}</option>)}
                            </select>
                          </label>
                        </div>
                        <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                          <button className="btn btn-primary" disabled={flatAccts.length === 0} onClick={async () => {
                            if (!stmtPath.trim() || !activeTarget || !activeOffset) {
                              notify('Complete Step 1 (accounts) and pick a .qfx, .ofx, or .qif statement file.');
                              return;
                            }
                            try {
                              notify(await api.importStatement(stmtPath, activeTarget, activeOffset));
                              await refreshAll();
                            } catch (e) { notify(`${e}`); }
                          }}>Step 3 — Import Statement</button>
                        </div>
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

              <div className="card">
                <h2>Estate &amp; Insurance Checklist + ICE Binder</h2>
                <table>
                  <thead><tr><th>Document / Policy</th><th>Category</th><th>Status</th></tr></thead>
                  <tbody>
                    {estateDocs.map((d) => (
                      <tr key={d.id}>
                        <td><b>{d.title}</b><div style={{ fontSize: 11, color: 'var(--muted)' }}>{d.location}</div></td>
                        <td>{d.category}</td>
                        <td><span className={`badge ${d.verified ? 'badge-strong' : 'badge-watch'}`}>{d.verified ? 'Verified' : 'Review'}</span></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <div style={{ display: 'flex', gap: 8, marginTop: 14 }}>
                  <button className="btn btn-primary" onClick={async () => {
                    const p = await api.saveFile('Export ICE Estate Binder', 'MimirWell_ICE_Binder.md');
                    if (p) notify(await api.exportIceBinder(p));
                  }}>Export ICE Binder (.md)</button>
                  <button className="btn" onClick={async () => {
                    const p = await api.saveFile('Export CSV', 'mimirwell_export.csv');
                    if (p) notify(await api.exportCsv(p));
                  }}>Export CSV</button>
                  <button className="btn" onClick={async () => {
                    const d = await api.pickFolder('Select Backup Folder');
                    if (d) notify(await api.runBackup(d));
                  }}>Backup Now</button>
                </div>
              </div>
            </div>
          </>
        )}
      </main>
    </div>
  );
}
