import { ExecutiveWealthMemoPanel } from '../V23BacklogPanels';
import React, { useEffect, useState } from 'react';
import {
  AccountTreeNode,
  actionAlertKey,
  ActionItem,
  api,
  CommandCenterSummary,
  fmtUsd,
  MonthlyCashflowBar,
  NetWorthAttribution,
  RecurringBill,
  SpendingWatchlistStatus,
} from '../../api';
import { DonutChart, MonthlyCashflowBarChart } from '../Charts';
import { CustomDashboardPanel } from '../CustomDashboardPanel';
import { NetWorthWaterfallPanel } from '../NetWorthWaterfallPanel';

export type Hub = 'command' | 'cash' | 'portfolio' | 'goals' | 'retirement' | 'property' | 'business' | 'vault';

export function CommandCenterHub({
  ownerFilter,
  summary,
  tree,
  collapsedIds,
  toggleCollapse,
  spendingWatchlists,
  recurringBills,
  openAccountInCashFlow,
  setShowAccountOrganizer,
  setHub,
  setCashTab,
  setPortTab,
  setSelectedAcctId,
  setSearch,
  notify,
  onRefresh,
  privacyVersion,
}: {
  ownerFilter: string;
  summary: CommandCenterSummary | null;
  tree: AccountTreeNode[];
  collapsedIds: Record<string, boolean>;
  toggleCollapse: (id: string, e: React.MouseEvent) => void;
  spendingWatchlists: SpendingWatchlistStatus[];
  recurringBills: RecurringBill[];
  openAccountInCashFlow: (accountId: string) => void;
  setShowAccountOrganizer: (v: boolean) => void;
  setHub: (h: Hub) => void;
  setCashTab: (t: 'register' | 'rules' | 'budgets' | 'watchlists' | 'forecast' | 'sankey' | 'receipts' | 'insights') => void;
  setPortTab: (t: 'screener' | 'holdings' | 'ledger' | 'tickers' | 'allocation' | 'taxlots' | 'watchlist' | 'simulator') => void;
  setSelectedAcctId: (id: string | null) => void;
  setSearch: (q: string) => void;
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
  privacyVersion: number;
}) {
  const [aiQuestion, setAiQuestion] = useState('');
  const [aiMessages, setAiMessages] = useState<{ role: 'user' | 'assistant'; text: string }[]>([]);
  const [aiBusy, setAiBusy] = useState(false);
  const [attribution, setAttribution] = useState<NetWorthAttribution | null>(null);
  const [cashflowBars, setCashflowBars] = useState<MonthlyCashflowBar[]>([]);
  const [extraAnomalies, setExtraAnomalies] = useState<ActionItem[]>([]);
  const [scanBusy, setScanBusy] = useState(false);
  const [dismissedKeys, setDismissedKeys] = useState<Record<string, boolean>>({});
  const [dismissedCount, setDismissedCount] = useState(0);
  const [drillCategory, setDrillCategory] = useState<string | null>(null);
  const [drillTxns, setDrillTxns] = useState<any[]>([]);
  const [drillLoading, setDrillLoading] = useState(false);

  const drillIntoCategory = async (category: string) => {
    if (drillCategory === category) {
      setDrillCategory(null);
      setDrillTxns([]);
      return;
    }
    setDrillCategory(category);
    setDrillLoading(true);
    try {
      const acctNode = tree.find((n) => n.account.account_type === 'Expense' && n.account.name === category);
      const txns = await api.listTransactions(acctNode ? acctNode.account.id : null, true, acctNode ? '' : category);
      setDrillTxns(txns.slice(0, 15));
    } catch {
      setDrillTxns([]);
    } finally {
      setDrillLoading(false);
    }
  };

  useEffect(() => {
    api.getNetWorthAttribution().then(setAttribution).catch(() => {});
    api.getMonthlyCashflowBars(12).then(setCashflowBars).catch(() => {});
    api.listDismissedActionAlerts().then((keys) => {
      setDismissedCount(keys.length);
      const map: Record<string, boolean> = {};
      for (const k of keys) map[k] = true;
      setDismissedKeys(map);
    }).catch(() => {});
  }, [summary, ownerFilter, privacyVersion]);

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

  const askCfo = async () => {
    if (!aiQuestion.trim() || aiBusy) return;
    const q = aiQuestion.trim();
    setAiQuestion('');
    const hist = aiMessages
      .slice(-6)
      .map((m) => `${m.role === 'user' ? 'User' : 'Assistant'}: ${m.text}`)
      .join('\n');
    setAiMessages((prev) => [...prev, { role: 'user', text: q }]);
    setAiBusy(true);
    try {
      const ans = await api.askAi(q, hist || null);
      setAiMessages((prev) => [...prev, { role: 'assistant', text: ans }]);
    } catch (err) {
      notify(`${err}`);
    } finally {
      setAiBusy(false);
    }
  };

  if (!summary) {
    return (
      <div className="card">
        <div className="empty-state">
          <h4>Loading Executive Summary…</h4>
          <p>Calculating net worth, double-entry ledger balances, and liquidity telemetry.</p>
        </div>
      </div>
    );
  }

  return (
    <>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 14 }}>
        <div>
          <h1 style={{ margin: 0, fontSize: 22, color: 'var(--text-strong)' }}>Household Command Center</h1>
          <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>
            Double-Entry Net Worth · Owner View: <strong>{ownerFilter}</strong>
          </div>
        </div>
        <div className="row">
          <button
            className="btn"
            onClick={async () => {
              notify(await api.recordDailyNetWorthSnapshot());
              await onRefresh();
            }}
          >
            Record Net Worth Snapshot
          </button>
          <button className="btn btn-primary" onClick={() => setHub('vault')}>
            Import Bank / GnuCash
          </button>
        </div>
      </div>

      {tree.length === 0 && (
        <div className="card" style={{ borderColor: 'var(--emerald)', background: 'var(--emerald-soft)' }}>
          <h2 style={{ marginTop: 0 }}>Welcome to MimirWell — Setup Checklist</h2>
          <p style={{ fontSize: 13, margin: '0 0 12px', color: 'var(--text)' }}>
            Your double-entry book is clean and ready. Choose how you want to begin:
          </p>
          <div className="row">
            <button
              className="btn btn-primary"
              onClick={async () => {
                notify(await api.createStarterAccounts());
                await onRefresh();
              }}
            >
              1. Create Starter Accounts
            </button>
            <button className="btn" onClick={() => setHub('vault')}>
              2. Import GnuCash XML / QFX / OFX / CSV
            </button>
            <button
              className="btn"
              onClick={async () => {
                notify(await api.loadDemoData());
                await onRefresh();
              }}
            >
              3. Load Demo Wealth Book
            </button>
          </div>
        </div>
      )}

      <div className="kpi-grid">
        <div className="kpi">
          <div className="label">Total Net Worth</div>
          <div className="val">{fmtUsd(summary.net_worth)}</div>
          <div className="sub">
            Assets {fmtUsd(summary.total_assets)} · Liabilities {fmtUsd(summary.total_liabilities)}
          </div>
        </div>
        <div className="kpi">
          <div className="label">Liquid Net Worth</div>
          <div className="val pos">{fmtUsd(summary.liquid_net_worth)}</div>
          <div className="sub">
            Cash {fmtUsd(summary.liquid_cash)} · {summary.emergency_runway_months} mo runway
          </div>
        </div>
        <div className="kpi">
          <div className="label">Invested Portfolio</div>
          <div className="val">{fmtUsd(summary.invested_assets)}</div>
          <div className="sub">
            Savings Rate: {summary.savings_rate_pct}% · Debt/Asset: {summary.debt_to_asset_pct}%
          </div>
        </div>
        <div className="kpi">
          <div className="label">YTD Realized Gains</div>
          <div className="val">{fmtUsd(Number(summary.ytd_realized_st) + Number(summary.ytd_realized_lt))}</div>
          <div className="sub">
            ST {fmtUsd(summary.ytd_realized_st)} · LT {fmtUsd(summary.ytd_realized_lt)}
          </div>
        </div>
      </div>

      {tree.length > 0 && (
        <CustomDashboardPanel
          summary={summary}
          recurringBills={recurringBills}
          spendingWatchlists={spendingWatchlists}
          notify={notify}
          onNavigateHub={(hub, tab) => {
            setHub(hub as Hub);
            if (hub === 'cash' && tab) setCashTab(tab as any);
            if (hub === 'portfolio' && tab) setPortTab(tab as any);
          }}
        />
      )}

      {tree.length > 0 && (
        <div className="card">
          <div className="grid-eq" style={{ alignItems: 'start' }}>
            <div>
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
                <h2 style={{ margin: 0 }}>12-Month Income vs Expense Flow</h2>
                <button className="btn" onClick={() => { setHub('cash'); setCashTab('sankey'); }}>
                  Open Sankey
                </button>
              </div>
              <MonthlyCashflowBarChart bars={cashflowBars} fmtUsd={fmtUsd} />
            </div>
            <div>
              <h2 style={{ marginTop: 0 }}>Net Worth Bridge &amp; Attribution</h2>
              {attribution ? (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                  <div className="surface-tint" style={{ padding: 12 }}>
                    <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                      Period: {attribution.start_date} → {attribution.end_date}
                    </div>
                    <div className="row" style={{ justifyContent: 'space-between', marginTop: 6 }}>
                      <span className={`tabular ${Number(attribution.total_change) >= 0 ? 'pos' : 'neg'}`} style={{ fontSize: 20, fontWeight: 800 }}>
                        {Number(attribution.total_change) >= 0 ? '+' : ''}
                        {fmtUsd(attribution.total_change)}
                      </span>
                      <span className={`badge ${attribution.pct_change >= 0 ? 'badge-strong' : 'badge-sell'}`}>
                        {attribution.pct_change >= 0 ? '+' : ''}
                        {attribution.pct_change.toFixed(1)}%
                      </span>
                    </div>
                  </div>
                  <div className="grid-3" style={{ gap: 8 }}>
                    <div className="surface-tint" style={{ padding: 10 }}>
                      <div style={{ fontSize: 10.5, color: 'var(--muted)', textTransform: 'uppercase' }}>Market Gain Est</div>
                      <div className={`tabular ${Number(attribution.market_gain_est) >= 0 ? 'pos' : 'neg'}`} style={{ fontWeight: 700, fontSize: 14, marginTop: 2 }}>
                        {fmtUsd(attribution.market_gain_est)}
                      </div>
                    </div>
                    <div className="surface-tint" style={{ padding: 10 }}>
                      <div style={{ fontSize: 10.5, color: 'var(--muted)', textTransform: 'uppercase' }}>Cash Savings</div>
                      <div className={`tabular ${Number(attribution.cash_savings_est) >= 0 ? 'pos' : 'neg'}`} style={{ fontWeight: 700, fontSize: 14, marginTop: 2 }}>
                        {fmtUsd(attribution.cash_savings_est)}
                      </div>
                    </div>
                    <div className="surface-tint" style={{ padding: 10 }}>
                      <div style={{ fontSize: 10.5, color: 'var(--muted)', textTransform: 'uppercase' }}>Debt Paydown</div>
                      <div className="tabular pos" style={{ fontWeight: 700, fontSize: 14, marginTop: 2 }}>
                        {fmtUsd(attribution.debt_paydown_est)}
                      </div>
                    </div>
                  </div>
                </div>
              ) : (
                <div className="empty-state"><p style={{ margin: 0 }}>Click "Record Net Worth Snapshot" to start attribution tracking.</p></div>
              )}
            </div>
          </div>
        </div>
      )}

      <div className="grid-2">
        <div className="card">
          <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
            <h2 style={{ margin: 0 }}>Balance Sheet Accounts</h2>
            <button className="btn" onClick={() => setShowAccountOrganizer(true)}>Account Organizer</button>
          </div>
          {tree.length === 0 ? (
            <div className="empty-state">
              <p style={{ margin: 0 }}>No accounts yet. Use the Setup Checklist above to initialize your chart of accounts.</p>
            </div>
          ) : (
            <div style={{ maxHeight: 480, overflowY: 'auto' }}>
              {visibleTreeRows(summary.balance_sheet_tree).map((n) => (
                <div
                  key={n.account.id}
                  className="tree-row"
                  style={{ paddingLeft: 8 + n.depth * 14 }}
                  onClick={() => openAccountInCashFlow(n.account.id)}
                >
                  <span style={{ display: 'flex', alignItems: 'center', gap: 5, minWidth: 0 }}>
                    {n.has_children ? (
                      <span
                        onClick={(e) => toggleCollapse(n.account.id, e)}
                        style={{ cursor: 'pointer', color: 'var(--muted)', fontSize: 11, width: 14, textAlign: 'center' }}
                      >
                        {collapsedIds[n.account.id] ? '▸' : '▾'}
                      </span>
                    ) : (
                      <span style={{ width: 14 }} />
                    )}
                    <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                      {n.account.name}
                    </span>
                  </span>
                  <span className="badge badge-hold" style={{ justifySelf: 'start' }}>
                    {n.account.account_type}
                  </span>
                  <span className={`num ${Number(n.rolled_up_balance) < 0 ? 'neg' : ''}`}>
                    {fmtUsd(n.rolled_up_balance)}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>

        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          {spendingWatchlists.some((w) => w.pinned) && (
            <div className="card" style={{ marginBottom: 0 }}>
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
                <h2 style={{ margin: 0 }}>Pinned Spending Watchlists</h2>
                <button className="btn" onClick={() => { setHub('cash'); setCashTab('watchlists'); }}>Manage</button>
              </div>
              <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                {spendingWatchlists
                  .filter((w) => w.pinned)
                  .map((w) => (
                    <div
                      key={w.id}
                      style={{
                        padding: 10,
                        borderRadius: 8,
                        background: 'var(--surface-2)',
                        border: '1px solid var(--border)',
                        cursor: 'pointer',
                      }}
                      onClick={() => {
                        setSelectedAcctId(w.account_id);
                        setSearch(w.tag_filter ? `#${w.tag_filter}` : w.payee_pattern);
                        setCashTab('register');
                        setHub('cash');
                      }}
                    >
                      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 4 }}>
                        <span>
                          <strong>{w.name}</strong>{' '}
                          {w.tag_filter && <span className="badge badge-buy">#{w.tag_filter}</span>}
                        </span>
                        <span className="tabular" style={{ fontSize: 12 }}>
                          {fmtUsd(w.spent_this_month)} / {fmtUsd(w.monthly_cap)} ({w.pct_used}%)
                        </span>
                      </div>
                      <div className="gauge-bar">
                        <div
                          className="gauge-fill"
                          style={{
                            width: `${Math.min(100, w.pct_used)}%`,
                            background: w.pct_used > 100 ? 'var(--crimson)' : 'var(--emerald)',
                          }}
                        />
                      </div>
                      <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 4 }}>
                        {w.tx_count} tx · All-time: {fmtUsd(w.spent_all_time)}
                      </div>
                    </div>
                  ))}
              </div>
            </div>
          )}

          <div className="card" style={{ marginBottom: 0 }}>
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
              <h2 style={{ margin: 0 }}>Action Inbox &amp; Alerts</h2>
              <div className="row" style={{ gap: 6 }}>
                {dismissedCount > 0 && (
                  <button
                    className="btn btn-sm"
                    onClick={async () => {
                      try {
                        const restored = await api.clearDismissedActionAlerts();
                        setDismissedKeys({});
                        setDismissedCount(0);
                        await onRefresh();
                        notify(`Restored ${restored} dismissed alert(s).`);
                      } catch (e) {
                        notify(`${e}`);
                      }
                    }}
                  >
                    Restore Dismissed ({dismissedCount})
                  </button>
                )}
                <button
                  className="btn"
                  disabled={scanBusy}
                  onClick={async () => {
                    setScanBusy(true);
                    try {
                      const found = await api.detectAnomalies();
                      setExtraAnomalies(found);
                      notify(found.length > 0 ? `Detected ${found.length} spend spike/duplicate anomaly item(s).` : 'No unusual spend spikes or duplicate charges found.');
                    } catch (e) {
                      notify(`${e}`);
                    } finally {
                      setScanBusy(false);
                    }
                  }}
                >
                  {scanBusy ? 'Scanning...' : 'Scan Spikes & Duplicates'}
                </button>
              </div>
            </div>
            {(() => {
              const seen = new Set<string>();
              const allItems: ActionItem[] = [];
              for (const item of [...extraAnomalies, ...summary.action_inbox]) {
                const k = actionAlertKey(item);
                if (dismissedKeys[k] || seen.has(k)) continue;
                seen.add(k);
                allItems.push(item);
              }
              return allItems.length === 0 ? (
                <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>All checks clean — no urgent alerts.</div>
              ) : (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  {allItems.map((item, idx) => (
                  <div
                    key={idx}
                    style={{
                      padding: 10,
                      borderRadius: 8,
                      background: 'var(--surface-2)',
                      border: '1px solid var(--border)',
                      cursor: 'pointer',
                    }}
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
                    }}
                  >
                    <div className="row" style={{ justifyContent: 'space-between', marginBottom: 4 }}>
                      <span className="badge badge-strong">{item.category}</span>
                      <div className="row" style={{ gap: 8 }}>
                        <span style={{ fontSize: 11, color: 'var(--sky)' }}>Open →</span>
                        <button
                          type="button"
                          className="btn btn-sm"
                          style={{ padding: '1px 7px', fontSize: 11 }}
                          title="Dismiss alert"
                          onClick={async (e) => {
                            e.stopPropagation();
                            const k = actionAlertKey(item);
                            try {
                              await api.dismissActionAlert(k);
                              setDismissedKeys((prev) => ({ ...prev, [k]: true }));
                              setDismissedCount((c) => c + 1);
                              setExtraAnomalies((prev) => prev.filter((x) => actionAlertKey(x) !== k));
                              await onRefresh();
                              notify('Alert dismissed.');
                            } catch (err) {
                              notify(`${err}`);
                            }
                          }}
                        >
                          Dismiss
                        </button>
                      </div>
                    </div>
                    <div style={{ fontWeight: 600 }}>{item.title}</div>
                    <div style={{ fontSize: 12, color: 'var(--muted)' }}>{item.detail}</div>
                  </div>
                  ))}
                </div>
              );
            })()}
          </div>

          {summary.category_breakdown.length > 0 && (
            <div className="card" style={{ marginBottom: 0 }}>
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 6 }}>
                <h2 style={{ margin: 0 }}>Spending Breakdown (Current Period)</h2>
                {drillCategory && (
                  <button className="btn" style={{ padding: '2px 8px', fontSize: 11 }} onClick={() => { setDrillCategory(null); setDrillTxns([]); }}>
                    ← All Categories
                  </button>
                )}
              </div>
              <DonutChart
                slices={summary.category_breakdown.map((c) => ({ label: c.category, value: Number(c.amount) || 0 }))}
                centerLabel="Total Spend"
                centerValue={fmtUsd(summary.category_breakdown.reduce((acc, c) => acc + (Number(c.amount) || 0), 0))}
                fmtUsd={(v) => fmtUsd(v)}
                onSliceClick={(s) => void drillIntoCategory(s.label)}
              />
              {drillCategory && (
                <div style={{ marginTop: 10, paddingTop: 8, borderTop: '1px solid var(--border)' }}>
                  <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 6 }}>
                    {drillCategory} — Recent Transactions {drillLoading ? '(Loading…)' : `(${drillTxns.length})`}
                  </div>
                  {!drillLoading && drillTxns.length === 0 && (
                    <div style={{ fontSize: 11.5, color: 'var(--muted)' }}>No transactions found for this category.</div>
                  )}
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 4, maxHeight: 180, overflowY: 'auto' }}>
                    {drillTxns.map((t) => (
                      <div key={t.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5, padding: '3px 6px', borderRadius: 4, background: 'var(--surface-2)' }}>
                        <span>{t.date} · {t.payee || t.memo || 'Transaction'}</span>
                        <span className="tabular" style={{ fontWeight: 600 }}>
                          {fmtUsd(Math.abs(Number(t.splits?.[0]?.amount ?? 0)))}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          <div className="card" style={{ marginBottom: 0 }}>
            <div className="row" style={{ alignItems: 'flex-start', justifyContent: 'space-between', flexWrap: 'wrap', marginBottom: 8 }}>
              <h2 style={{ margin: 0, lineHeight: 1.2 }}>Mimir CFO Wealth Assistant</h2>
              {aiMessages.length > 0 && (
                <button className="btn" onClick={() => setAiMessages([])}>Clear</button>
              )}
            </div>
            <div style={{ fontSize: 11.5, color: 'var(--muted)', marginBottom: 8 }}>
              Live SQLite tool-calling CFO (net worth, category spend, cashflow, lots, quotes).
            </div>
            {aiMessages.length > 0 && (
              <div className="chat-box">
                {aiMessages.map((m, i) => (
                  <div key={i} className={`chat-msg ${m.role === 'user' ? 'chat-user' : 'chat-ai'}`}>
                    <b>{m.role === 'user' ? 'You:' : 'Mimir CFO:'}</b> {m.text}
                  </div>
                ))}
              </div>
            )}
            <div className="row">
              <input
                aria-label="Ask Mimir CFO Wealth Assistant"
                placeholder="Ask about spending, budgets, tax lots…"
                value={aiQuestion}
                onChange={(e) => setAiQuestion(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') void askCfo();
                }}
                style={{ flex: 1 }}
              />
              <button className="btn btn-primary" disabled={aiBusy} onClick={() => void askCfo()}>
                {aiBusy ? 'Thinking…' : 'Ask'}
              </button>
            </div>
          </div>
        </div>
      </div>
      <NetWorthWaterfallPanel />
      <ExecutiveWealthMemoPanel />
    </>
  );
}
