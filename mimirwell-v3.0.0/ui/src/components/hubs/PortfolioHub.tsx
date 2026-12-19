import { AssetLocationAndAltsPanel } from '../V23BacklogPanels';
import React, { useEffect, useState } from 'react';
import {
  AccountInvestmentRollup,
  AccountTreeNode,
  AiThesisCard,
  AnnualTaxSummary,
  api,
  DividendProjectionRow,
  fmtUsd,
  Holding,
  LotDisposalRecord,
  PortfolioAnalytics,
  PreTradeSimulation,
  RegisterRow,
  ScreenerResult,
  TaxLot,
  TlhCandidate,
  WatchlistItem,
} from '../../api';
import { DonutChart, PortfolioBenchmarkChart } from '../Charts';
import { ConfirmDialog, ConfirmDialogState } from '../ConfirmDialog';
import { HoldingsManagerPanel } from '../HoldingsManagerPanel';
import { ScreenerDossierPanel } from '../ScreenerDossierPanel';
import { SearchableAccountCombobox } from '../SearchableAccountCombobox';
import { TickerQuotesPanel } from '../TickerQuotesPanel';
import { PortfolioRiskPanel } from '../PortfolioRiskPanel';
import { AdvancedAnalyticsPanel } from '../AdvancedAnalyticsPanel';
import { QsbsWashSalePanel } from '../QsbsWashSalePanel';
import { SpecIdAnd1099bPanel, RebalanceBasketPanel } from '../V25EnginesPanel';
import { PredictiveModelingPanel } from '../PredictiveModelingPanel';
import { EquityCompPanel } from '../EquityCompPanel';
import { PortfolioXRayPanel } from '../PortfolioXRayPanel';
import { TlhPairsAndCashSweepPanel } from '../TlhPairsAndCashSweepPanel';
import { BenchmarkAndDividendPanel } from '../BenchmarkAndDividendPanel';
import { buildEditTxState, TransactionEditorPanel, TxEditorState } from '../TransactionEditorPanel';
import { Hub } from './CommandCenterHub';

export type PortTab = 'screener' | 'holdings' | 'ledger' | 'tickers' | 'allocation' | 'taxlots' | 'watchlist' | 'simulator';

export function PortfolioHub({
  portTab,
  setPortTab,
  tree,
  holdings,
  analytics,
  screener,
  setScreener,
  watchlist,
  taxLots,
  lotDisposals,
  annualTax,
  investmentRollups,
  reportYear,
  setHub,
  setSelectedAcctId,
  notify,
  onRefresh,
  privacyVersion,
}: {
  portTab: PortTab;
  setPortTab: (t: PortTab) => void;
  tree: AccountTreeNode[];
  holdings: Holding[];
  analytics: PortfolioAnalytics | null;
  screener: ScreenerResult[];
  setScreener: (rows: ScreenerResult[]) => void;
  watchlist: WatchlistItem[];
  taxLots: TaxLot[];
  lotDisposals: LotDisposalRecord[];
  annualTax: AnnualTaxSummary | null;
  investmentRollups: AccountInvestmentRollup[];
  reportYear: number;
  setHub: (h: Hub) => void;
  setSelectedAcctId: (id: string | null) => void;
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
  privacyVersion: number;
}) {
  const [selectedThesis, setSelectedThesis] = useState<AiThesisCard | null>(null);
  const [divProjections, setDivProjections] = useState<DividendProjectionRow[]>([]);
  const [tlhCandidates, setTlhCandidates] = useState<TlhCandidate[]>([]);
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);

  const [portLedgerAcctId, setPortLedgerAcctId] = useState('');
  const [portLedgerRows, setPortLedgerRows] = useState<RegisterRow[]>([]);
  const [portLedgerLoading, setPortLedgerLoading] = useState(false);
  const [ledgerTxEditor, setLedgerTxEditor] = useState<TxEditorState | null>(null);

  const [tradeAction, setTradeAction] = useState<'BUY' | 'SELL' | 'DIVIDEND' | 'REINVEST' | 'FEE'>('BUY');
  const [tradeTicker, setTradeTicker] = useState('VTI');
  const [tradeShares, setTradeShares] = useState('1');
  const [tradePrice, setTradePrice] = useState('290.00');
  const [tradeFee, setTradeFee] = useState('0');
  const [tradeDate, setTradeDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [tradeOffsetAcct, setTradeOffsetAcct] = useState('');
  const [tradeMemo, setTradeMemo] = useState('');
  const [tradeBusy, setTradeBusy] = useState(false);

  const [allocDrafts, setAllocDrafts] = useState<Record<string, string>>({});
  const [newAllocClass, setNewAllocClass] = useState('');
  const [newAllocPct, setNewAllocPct] = useState('10');

  const [wlTicker, setWlTicker] = useState('');
  const [wlTarget, setWlTarget] = useState('');
  const [wlNotes, setWlNotes] = useState('');

  const [lotAcctId, setLotAcctId] = useState('');
  const [lotTicker, setLotTicker] = useState('VTI');
  const [lotDate, setLotDate] = useState('2025-01-15');
  const [lotShares, setLotShares] = useState('10');
  const [lotBasis, setLotBasis] = useState('250.00');
  const [sellAcctId, setSellAcctId] = useState('');
  const [sellTicker, setSellTicker] = useState('VTI');
  const [sellDate, setSellDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [sellShares, setSellShares] = useState('5');
  const [sellPrice, setSellPrice] = useState('290.00');
  const [sellMethod, setSellMethod] = useState<'fifo' | 'lifo' | 'hifo' | 'mintax' | 'avgcost' | 'specific_id'>('fifo');
  const [sellLotId, setSellLotId] = useState('');

  const [simAcct, setSimAcct] = useState('');
  const [simTicker, setSimTicker] = useState('SCHD');
  const [simAction, setSimAction] = useState('BUY');
  const [simShares, setSimShares] = useState('100');
  const [simPrice, setSimPrice] = useState('84.20');
  const [simMagi, setSimMagi] = useState(145000);
  const [simMethod, setSimMethod] = useState<'fifo' | 'lifo' | 'hifo' | 'mintax' | 'avgcost'>('fifo');
  const [simOut, setSimOut] = useState<PreTradeSimulation | null>(null);

  useEffect(() => {
    api.projectDividends().then(setDivProjections).catch(() => { });
    api.findTlhOpportunities().then(setTlhCandidates).catch(() => { });
  }, [holdings, taxLots, lotDisposals, privacyVersion]);

  useEffect(() => {
    if (investmentRollups.length === 0) {
      if (portLedgerAcctId) setPortLedgerAcctId('');
      setPortLedgerRows([]);
      return;
    }
    if (!portLedgerAcctId || !investmentRollups.some((r) => r.account_id === portLedgerAcctId)) {
      setPortLedgerAcctId(investmentRollups[0].account_id);
    }
    if (!simAcct || !tree.some((n) => n.account.id === simAcct)) {
      setSimAcct(
        investmentRollups[0]?.account_id ??
        tree.find((n) => n.account.account_type === 'Asset')?.account.id ??
        '',
      );
    }
  }, [investmentRollups, portLedgerAcctId, simAcct, tree]);

  useEffect(() => {
    if (portTab !== 'ledger' || !portLedgerAcctId) return;
    setPortLedgerLoading(true);
    api
      .getAccountRegister(portLedgerAcctId, true, '')
      .then(setPortLedgerRows)
      .catch((e) => notify(`${e}`))
      .finally(() => setPortLedgerLoading(false));
  }, [portTab, portLedgerAcctId]);

  const reloadPortLedger = async (acctId = portLedgerAcctId) => {
    if (!acctId) return;
    setPortLedgerLoading(true);
    try {
      setPortLedgerRows(await api.getAccountRegister(acctId, true, ''));
    } catch (e) {
      notify(`${e}`);
    } finally {
      setPortLedgerLoading(false);
    }
  };

  const saveLedgerTxEditor = async () => {
    if (!ledgerTxEditor) return;
    try {
      const msg =
        ledgerTxEditor.mode === 'create'
          ? await api.createTransaction(ledgerTxEditor.date, ledgerTxEditor.description, ledgerTxEditor.splits)
          : await api.updateTransaction(
            ledgerTxEditor.id!,
            ledgerTxEditor.date,
            ledgerTxEditor.description,
            ledgerTxEditor.fitid ?? null,
            ledgerTxEditor.splits,
          );
      notify(msg);
      setLedgerTxEditor(null);
      await reloadPortLedger();
      await onRefresh();
    } catch (e) {
      notify(`${e}`);
    }
  };

  const signalBadge = (sig: string) => {
    if (sig === 'Strong Buy') return 'badge badge-strong';
    if (sig === 'Buy') return 'badge badge-buy';
    if (sig === 'Watch') return 'badge badge-watch';
    if (sig === 'Trim') return 'badge badge-trim';
    return 'badge badge-hold';
  };

  return (
    <>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 14 }}>
        <div>
          <h1 style={{ margin: 0, fontSize: 22, color: 'var(--text-strong)' }}>Investment Portfolio &amp; Tax Engine</h1>
          <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>
            Quantitative Screening · Tax-Lot Engine (FIFO / LIFO / HIFO / MinTax / AvgCost) · Form 8949
          </div>
        </div>
        <div className="row">
          <button
            className="btn"
            onClick={() =>
              api
                .updateQuotes('auto')
                .then((m) => {
                  notify(m);
                  void onRefresh();
                })
                .catch((e) => notify(`${e}`))
            }
          >
            Sync Live Quotes
          </button>
          <button
            className="btn btn-primary"
            onClick={async () => {
              setScreener(await api.runScreener());
              notify('Screener refreshed.');
            }}
          >
            Run Screener
          </button>
        </div>
      </div>

      {analytics && (
        <div className="kpi-grid">
          <div className="kpi">
            <div className="label">Portfolio Value</div>
            <div className="val">{fmtUsd(analytics.total_market_value)}</div>
            <div className="sub">Cost Basis: {fmtUsd(analytics.total_cost_basis)}</div>
          </div>
          <div className="kpi">
            <div className="label">Total Return vs SPY</div>
            <div className={`val ${analytics.total_return_pct >= 0 ? 'pos' : 'neg'}`}>
              {analytics.total_return_pct >= 0 ? '+' : ''}
              {analytics.total_return_pct.toFixed(1)}%
            </div>
            <div className="sub">
              {analytics.benchmark_has_live_data
                ? `SPY: ${analytics.benchmark_spy_ytd_pct >= 0 ? '+' : ''}${analytics.benchmark_spy_ytd_pct.toFixed(1)}%`
                : 'No live SPY quotes fetched yet'}
            </div>
          </div>
          <div className="kpi">
            <div className="label">Est. Annual Dividends</div>
            <div className="val pos">{fmtUsd(analytics.est_annual_dividends)}</div>
            <div className="sub">Yield: {analytics.portfolio_yield_pct.toFixed(2)}%</div>
          </div>
          <div className="kpi">
            <div className="label">Risk &amp; Expense Ratio</div>
            <div className="val">{analytics.weighted_expense_ratio_pct.toFixed(2)}%</div>
            <div className="sub">
              Fee: {fmtUsd(analytics.est_annual_fee_drag)}/yr · Beta {(analytics.beta_vs_spy ?? 1).toFixed(2)}
            </div>
          </div>
        </div>
      )}

      <div className="subtabs" role="tablist" aria-label="Portfolio sections">
        {([
          ['screener', 'Screener & AI Dossier'],
          ['holdings', 'Holdings & Dividends'],
          ['ledger', 'Ledger'],
          ['tickers', 'Ticker DB & Quotes'],
          ['allocation', 'Allocation & Benchmark'],
          ['taxlots', `Tax Lots & Form 8949 (${taxLots.length})`],
          ['watchlist', 'Watchlist & Alerts'],
          ['simulator', 'Pre-Trade Simulator'],
        ] as [PortTab, string][]).map(([k, lbl]) => (
          <button
            key={k}
            role="tab"
            aria-selected={portTab === k}
            className={`subtab ${portTab === k ? 'active' : ''}`}
            onClick={() => setPortTab(k)}
          >
            {lbl}
          </button>
        ))}
      </div>

      {portTab === 'screener' && (
        <ScreenerDossierPanel
          screener={screener}
          setScreener={setScreener}
          selectedThesis={selectedThesis}
          setSelectedThesis={setSelectedThesis}
          ollamaUrl=""
          ollamaModel=""
          fmtUsd={fmtUsd}
          signalBadge={signalBadge}
          notify={notify}
          onSimulate={(t, p) => {
            setSimTicker(t);
            setSimPrice(p);
            setSimAction('BUY');
            setPortTab('simulator');
          }}
        />
      )}

      {portTab === 'holdings' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <HoldingsManagerPanel
            onImportStatement={() => setHub('vault')}
            accounts={tree}
            holdings={holdings}
            investmentRollups={investmentRollups}
            fmtUsd={fmtUsd}
            notify={notify}
            onRefresh={onRefresh}
          />
          <div className="card">
            <h2 style={{ marginTop: 0 }}>Forward 12-Month Dividend Income Schedule</h2>
            {divProjections.length === 0 ? (
              <div className="empty-state">
                <p style={{ margin: 0 }}>Add dividend-yielding holdings above to forecast monthly passive income and qualified yield.</p>
              </div>
            ) : (
              <table>
                <thead>
                  <tr>
                    <th>Ticker</th>
                    <th>Account</th>
                    <th>Bucket</th>
                    <th className="num">Yield</th>
                    <th>Cadence</th>
                    <th className="num">Monthly Est.</th>
                    <th className="num">Annual Gross</th>
                    <th className="num">Est. Qualified</th>
                  </tr>
                </thead>
                <tbody>
                  {divProjections.map((d, i) => (
                    <tr key={`${d.ticker}-${i}`}>
                      <td><strong>{d.ticker}</strong></td>
                      <td>{d.account_name}</td>
                      <td><span className="badge badge-hold">{d.tax_bucket}</span></td>
                      <td className="num">{d.yield_pct.toFixed(2)}%</td>
                      <td>{d.cadence}</td>
                      <td className="num pos">{fmtUsd(d.est_monthly_dividend)}</td>
                      <td className="num pos">{fmtUsd(d.annual_dividend)}</td>
                      <td className="num">{fmtUsd(d.est_annual_qualified)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
          {analytics?.dividend_calendar && analytics.dividend_calendar.length > 0 && (
            <div className="card">
              <h2 style={{ marginTop: 0 }}>12-Month Dividend Payout Calendar</h2>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: 10 }}>
                {analytics.dividend_calendar.map((mo) => (
                  <div key={mo.month_index} className="surface-tint" style={{ padding: 10 }}>
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 6 }}>
                      <strong>{mo.month_label}</strong>
                      <span className={Number(mo.total_payout) > 0 ? 'pos tabular' : 'tabular'} style={{ fontWeight: 700 }}>
                        {fmtUsd(mo.total_payout)}
                      </span>
                    </div>
                    {mo.payouts.length === 0 ? (
                      <div style={{ fontSize: 11, color: 'var(--muted)' }}>No payouts</div>
                    ) : (
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 2, fontSize: 11 }}>
                        {mo.payouts.slice(0, 4).map((p, idx) => (
                          <div key={idx} style={{ display: 'flex', justifyContent: 'space-between' }}>
                            <span>{p.ticker} <span style={{ color: 'var(--muted)' }}>({p.cadence[0]})</span></span>
                            <span className="tabular">{fmtUsd(p.amount)}</span>
                          </div>
                        ))}
                        {mo.payouts.length > 4 && (
                          <div style={{ color: 'var(--muted)', fontSize: 10 }}>+{mo.payouts.length - 4} more</div>
                        )}
                      </div>
                    )}
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {portTab === 'ledger' && (
        <div className="card">
          <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
            <h2 style={{ margin: 0 }}>Investment Account Ledger</h2>
            <div className="row">
              <select value={portLedgerAcctId} onChange={(e) => { setPortLedgerAcctId(e.target.value); setLedgerTxEditor(null); }} style={{ minWidth: 260 }}>
                {investmentRollups.length === 0 && <option value="">No investment accounts</option>}
                {investmentRollups.map((r) => (
                  <option key={r.account_id} value={r.account_id}>
                    {r.depth > 0 ? `${'\u00A0\u00A0\u00A0'.repeat(r.depth)}↳ ` : ''}
                    {r.account_name} ({fmtUsd(r.market_value)})
                  </option>
                ))}
              </select>
              <button
                className="btn"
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
                  className="btn"
                  onClick={() => {
                    setSelectedAcctId(portLedgerAcctId);
                    setHub('cash');
                  }}
                >
                  Open Full Register
                </button>
              )}
              {portLedgerAcctId && (
                <button
                  className="btn btn-primary"
                  onClick={async () => {
                    try {
                      const diff = await api.syncAccountLedgerToHoldings(portLedgerAcctId);
                      setPortLedgerRows(await api.getAccountRegister(portLedgerAcctId, true, ''));
                      await onRefresh();
                      notify(Number(diff) === 0 ? 'Ledger already matches Holdings Market Value.' : `Synced Ledger to Holdings (${fmtUsd(diff)} adjustment posted).`);
                    } catch (e) {
                      notify(`${e}`);
                    }
                  }}
                >
                  Sync Ledger to Holdings
                </button>
              )}
              <button
                className="btn"
                title="Retroactively re-point historical self-canceling Security Purchase / Security Sale splits to Investment Funding & Equity (SUM(splits) == 0)"
                onClick={async () => {
                  try {
                    const fixed = await api.repairSelfCancelingBrokerageSplits();
                    if (portLedgerAcctId) {
                      setPortLedgerRows(await api.getAccountRegister(portLedgerAcctId, true, ''));
                    }
                    await onRefresh();
                    notify(
                      fixed === 0
                        ? 'No $0.00 self-canceling brokerage splits found.'
                        : `Repaired ${fixed} self-canceling brokerage split(s) to Investment Funding & Equity.`
                    );
                  } catch (e) {
                    notify(`${e}`);
                  }
                }}
              >
                Repair $0.00 Brokerage Splits
              </button>
              {portLedgerRows.some((r) => r.needs_review) && (
                <button
                  className="btn btn-primary"
                  onClick={async () => {
                    try {
                      const ids = portLedgerRows.filter((r) => r.needs_review).map((r) => r.id);
                      notify(await api.bulkSetNeedsReview(ids, false));
                      await reloadPortLedger();
                      await onRefresh();
                    } catch (e) {
                      notify(`${e}`);
                    }
                  }}
                >
                  Mark All Reviewed ({portLedgerRows.filter((r) => r.needs_review).length})
                </button>
              )}
            </div>
          </div>

          {portLedgerAcctId && (
            <div className="row" style={{ gap: 12, marginBottom: 10, fontSize: 12, color: 'var(--muted)' }}>
              {(() => {
                const rollup = investmentRollups.find((r) => r.account_id === portLedgerAcctId);
                const ledgerBal = portLedgerRows.length > 0 ? portLedgerRows[0].running_balance : '0';
                return (
                  <>
                    <span>Holdings Market Value: <strong style={{ color: 'var(--text)' }}>{fmtUsd(rollup?.market_value ?? 0)}</strong></span>
                    <span>•</span>
                    <span>Ledger Flow Balance: <strong style={{ color: 'var(--text)' }}>{fmtUsd(ledgerBal)}</strong></span>
                    <span>•</span>
                    <span>Trades update Holdings, Tax Lots &amp; Ticker DB automatically.</span>
                  </>
                );
              })()}
            </div>
          )}

          {portLedgerAcctId && (
            <div className="surface-tint" style={{ padding: 12, marginBottom: 12 }}>
              <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 8 }}>
                Record Investment Trade / Dividend (Syncs Ledger, Holdings &amp; Tax Lots Atomically)
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: '0.7fr 0.7fr 0.7fr 0.7fr 0.6fr 0.9fr 1.4fr auto', gap: 6, alignItems: 'center' }}>
                <select value={tradeAction} onChange={(e) => setTradeAction(e.target.value as 'BUY' | 'SELL' | 'DIVIDEND' | 'REINVEST' | 'FEE')}>
                  <option value="BUY">Buy</option>
                  <option value="SELL">Sell</option>
                  <option value="DIVIDEND">Dividend</option>
                  <option value="REINVEST">DRIP</option>
                  <option value="FEE">Fee</option>
                </select>
                <input placeholder="Ticker" value={tradeTicker} onChange={(e) => setTradeTicker(e.target.value.toUpperCase())} />
                <input type="number" step="0.0001" placeholder="Shares" value={tradeShares} onChange={(e) => setTradeShares(e.target.value)} disabled={tradeAction === 'FEE' || tradeAction === 'DIVIDEND'} />
                <input type="number" step="0.01" placeholder={tradeAction === 'DIVIDEND' || tradeAction === 'FEE' ? 'Amount $' : 'Price $'} value={tradePrice} onChange={(e) => setTradePrice(e.target.value)} />
                <input type="number" step="0.01" placeholder="Fee $" value={tradeFee} onChange={(e) => setTradeFee(e.target.value)} />
                <input type="date" value={tradeDate} onChange={(e) => setTradeDate(e.target.value)} />
                <SearchableAccountCombobox
                  nodes={tree.filter((n) => n.account.id !== portLedgerAcctId)}
                  value={tradeOffsetAcct}
                  onChange={setTradeOffsetAcct}
                  allowEmpty
                  emptyLabel="Auto Cash/Category Offset"
                  ariaLabel="Trade offset account"
                />
                <button
                  className="btn btn-primary"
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
                        shares: tradeAction === 'DIVIDEND' || tradeAction === 'FEE' ? '0' : tradeShares || '0',
                        price: tradePrice || '0',
                        fee: tradeFee || '0',
                        lot_method: 'fifo',
                        specific_lot_id: null,
                        memo: tradeMemo,
                      });
                      notify(res.message);
                      setTradeMemo('');
                      setPortLedgerRows(await api.getAccountRegister(portLedgerAcctId, true, ''));
                      await onRefresh();
                    } catch (e) {
                      notify(`${e}`);
                    } finally {
                      setTradeBusy(false);
                    }
                  }}
                >
                  {tradeBusy ? 'Saving…' : 'Post Trade'}
                </button>
              </div>
            </div>
          )}

          {ledgerTxEditor && (
            <TransactionEditorPanel
              txEditor={ledgerTxEditor}
              setTxEditor={setLedgerTxEditor}
              tree={tree}
              onSave={saveLedgerTxEditor}
            />
          )}

          {!portLedgerAcctId ? (
            <div className="empty-state"><p style={{ margin: 0 }}>No investment accounts found.</p></div>
          ) : portLedgerRows.length === 0 ? (
            <div className="empty-state"><p style={{ margin: 0 }}>{portLedgerLoading ? 'Loading transactions…' : 'No transactions recorded yet.'}</p></div>
          ) : (
            <table>
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Description</th>
                  <th>Counter-Account / Transfer</th>
                  <th>Status</th>
                  <th className="num">Amount</th>
                  <th className="num">Running Balance</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {portLedgerRows.map((row) => (
                  <tr key={row.id}>
                    <td className="tabular">{row.date}</td>
                    <td>
                      {row.description}
                      {row.needs_review && (
                        <span
                          className="badge badge-warn"
                          style={{ marginLeft: 6, cursor: 'pointer' }}
                          title="Click to mark reviewed"
                          onClick={async () => {
                            try {
                              notify(await api.bulkSetNeedsReview([row.id], false));
                              await reloadPortLedger();
                              await onRefresh();
                            } catch (e) {
                              notify(`${e}`);
                            }
                          }}
                        >
                          Review
                        </span>
                      )}
                    </td>
                    <td style={{ color: 'var(--muted)', fontSize: 12 }}>{row.transfer_summary}</td>
                    <td><span className="badge badge-hold">{row.reconcile_state}</span></td>
                    <td className={`num ${parseFloat(row.account_amount) < 0 ? 'neg' : 'pos'}`}>
                      {fmtUsd(row.account_amount)}
                    </td>
                    <td className="num">{row.running_balance !== null ? fmtUsd(row.running_balance) : '—'}</td>
                    <td>
                      <div style={{ display: 'flex', gap: 4 }}>
                        {row.needs_review && (
                          <button
                            className="btn btn-sm btn-primary"
                            title="Mark transaction reviewed"
                            onClick={async () => {
                              try {
                                notify(await api.bulkSetNeedsReview([row.id], false));
                                await reloadPortLedger();
                                await onRefresh();
                              } catch (e) {
                                notify(`${e}`);
                              }
                            }}
                          >
                            Reviewed ✓
                          </button>
                        )}
                        {row.reconcile_state === 'R' && (
                          <button
                            className="btn btn-sm"
                            onClick={async () => {
                              try {
                                notify(await api.unreconcileTransaction(row.id));
                                await reloadPortLedger();
                                await onRefresh();
                              } catch (e) {
                                notify(`${e}`);
                              }
                            }}
                          >
                            Unlock
                          </button>
                        )}
                        <button className="btn btn-sm" onClick={() => setLedgerTxEditor(buildEditTxState(row))}>
                          Edit
                        </button>
                        <button
                          className="btn btn-sm btn-danger"
                          onClick={() =>
                            setConfirmDlg({
                              title: 'Delete Transaction',
                              message: `Delete "${row.description || '(no description)'}" on ${row.date}?`,
                              confirmLabel: 'Delete',
                              danger: true,
                              onConfirm: async () => {
                                try {
                                  notify(await api.deleteTransaction(row.id));
                                  setConfirmDlg(null);
                                  if (ledgerTxEditor?.id === row.id) setLedgerTxEditor(null);
                                  await reloadPortLedger();
                                  await onRefresh();
                                } catch (e) {
                                  notify(`${e}`);
                                }
                              },
                            })
                          }
                        >
                          Del
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}

      {portTab === 'tickers' && (
        <TickerQuotesPanel notify={notify} onPricesUpdated={() => { void onRefresh(); }} />
      )}

      {portTab === 'allocation' && analytics && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <div className="card">
            <h2 style={{ marginTop: 0 }}>Portfolio Performance vs SPY Benchmark &amp; Risk Metrics</h2>
            <div className="kpi-grid">
              <div className="kpi">
                <div className="label">Annualized Volatility</div>
                <div className="val">{(analytics.volatility_pct ?? 0).toFixed(1)}%</div>
              </div>
              <div className="kpi">
                <div className="label">Sharpe Ratio (rf 4%)</div>
                <div className="val">{(analytics.sharpe_ratio ?? 0).toFixed(2)}</div>
              </div>
              <div className="kpi">
                <div className="label">Max Historical Drawdown</div>
                <div className="val neg">-{(analytics.max_drawdown_pct ?? 0).toFixed(1)}%</div>
              </div>
              <div className="kpi">
                <div className="label">Concentration (Top 1 / Top 3 / HHI)</div>
                <div className="val">{(analytics.top1_weight_pct ?? 0).toFixed(1)}% / {(analytics.top3_weight_pct ?? 0).toFixed(1)}%</div>
                <div className="sub">HHI: {Math.round(analytics.hhi_score ?? 0).toLocaleString()}</div>
              </div>
            </div>
            {(analytics.concentration_warnings ?? []).length > 0 && (
              <div className="row" style={{ marginBottom: 10 }}>
                {analytics.concentration_warnings?.map((w, i) => (
                  <span key={i} className="badge badge-warn">⚠ {w}</span>
                ))}
              </div>
            )}
            <PortfolioBenchmarkChart series={analytics.benchmark_series ?? []} />
          </div>

          <div className="grid-2">
            <div className="card">
              <h2>Asset Mix</h2>
              <DonutChart
                slices={analytics.drift_rows.map((r) => ({ label: r.asset_class, value: Number(r.actual_value) || 0 }))}
                centerLabel="Portfolio MV"
                centerValue={fmtUsd(analytics.total_market_value)}
                fmtUsd={(v) => fmtUsd(v)}
              />
            </div>
            <div className="card">
              <h2>Target Asset Allocation &amp; Rebalance Drift</h2>
              <div className="row" style={{ marginBottom: 12 }}>
                <input placeholder="Asset class (e.g. Bonds, REIT)" value={newAllocClass} onChange={(e) => setNewAllocClass(e.target.value)} style={{ flex: 1 }} />
                <input type="number" step="0.5" placeholder="Target %" value={newAllocPct} onChange={(e) => setNewAllocPct(e.target.value)} style={{ width: 90 }} />
                <button
                  className="btn btn-primary"
                  onClick={async () => {
                    if (!newAllocClass.trim()) return;
                    await api.upsertAllocationTarget(newAllocClass.trim(), parseFloat(newAllocPct) || 0);
                    setNewAllocClass('');
                    notify(`Saved target allocation for ${newAllocClass}.`);
                    await onRefresh();
                  }}
                >
                  Save Target
                </button>
              </div>
              <table>
                <thead>
                  <tr>
                    <th>Asset Class</th>
                    <th className="num">Actual</th>
                    <th className="num">Target %</th>
                    <th className="num">Drift</th>
                    <th>Action</th>
                    <th className="num">Remove</th>
                  </tr>
                </thead>
                <tbody>
                  {analytics.drift_rows.map((r) => (
                    <tr key={r.asset_class}>
                      <td><b>{r.asset_class}</b></td>
                      <td className="num">{fmtUsd(r.actual_value)} ({r.actual_pct.toFixed(1)}%)</td>
                      <td className="num">
                        <div style={{ display: 'inline-flex', gap: 4, alignItems: 'center' }}>
                          <input
                            type="number"
                            step="0.5"
                            value={allocDrafts[r.asset_class] ?? String(r.target_pct)}
                            onChange={(e) => setAllocDrafts({ ...allocDrafts, [r.asset_class]: e.target.value })}
                            style={{ width: 64, textAlign: 'right' }}
                          />
                          <button
                            className="btn"
                            onClick={async () => {
                              const pct = parseFloat(allocDrafts[r.asset_class] ?? String(r.target_pct)) || 0;
                              await api.upsertAllocationTarget(r.asset_class, pct);
                              notify(`Updated ${r.asset_class} target to ${pct}%.`);
                              await onRefresh();
                            }}
                          >
                            Set
                          </button>
                        </div>
                      </td>
                      <td className={`num ${Math.abs(r.drift_pct) >= 2 ? 'warn' : 'pos'}`}>
                        {r.drift_pct > 0 ? '+' : ''}
                        {r.drift_pct.toFixed(1)}%
                      </td>
                      <td>
                        <span className={`badge ${r.rebalance_action === 'On Target' ? 'badge-strong' : 'badge-watch'}`}>
                          {r.rebalance_action}
                        </span>
                      </td>
                      <td className="num">
                        <button
                          className="btn btn-danger"
                          title="Delete target"
                          onClick={() =>
                            setConfirmDlg({
                              title: 'Remove Allocation Target',
                              message: `Delete target % for "${r.asset_class}"? Actual holdings remain untouched.`,
                              confirmLabel: 'Remove',
                              danger: true,
                              onConfirm: async () => {
                                await api.deleteAllocationTarget(r.asset_class);
                                setConfirmDlg(null);
                                notify(`Removed allocation target for ${r.asset_class}.`);
                                await onRefresh();
                              },
                            })
                          }
                        >
                          Del
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      )}

      {portTab === 'watchlist' && (
        <div className="card">
          <h2>Watchlist &amp; Target Price Alerts</h2>
          <div className="row" style={{ marginBottom: 12 }}>
            <input placeholder="Ticker (e.g. SCHD)" value={wlTicker} onChange={(e) => setWlTicker(e.target.value.toUpperCase())} style={{ width: 120 }} />
            <input placeholder="Target Buy $" value={wlTarget} onChange={(e) => setWlTarget(e.target.value)} style={{ width: 120 }} />
            <input placeholder="Thesis / Note" value={wlNotes} onChange={(e) => setWlNotes(e.target.value)} style={{ flex: 1 }} />
            <button
              className="btn btn-primary"
              onClick={async () => {
                if (!wlTicker || !wlTarget) return;
                notify(await api.addWatchlistItem(wlTicker, wlTarget, wlNotes));
                setWlTicker('');
                setWlTarget('');
                setWlNotes('');
                await onRefresh();
              }}
            >
              Add Alert
            </button>
          </div>
          {watchlist.length === 0 ? (
            <div className="empty-state"><p style={{ margin: 0 }}>No price alerts added yet.</p></div>
          ) : (
            <table>
              <thead>
                <tr>
                  <th>Ticker</th>
                  <th className="num">Current</th>
                  <th className="num">Target Buy</th>
                  <th>Status</th>
                  <th>Notes</th>
                  <th className="num">Actions</th>
                </tr>
              </thead>
              <tbody>
                {watchlist.map((w) => (
                  <tr key={w.id}>
                    <td><b>{w.ticker}</b></td>
                    <td className="num">{fmtUsd(w.current_price)}</td>
                    <td className="num">{fmtUsd(w.target_buy_price)}</td>
                    <td>
                      <span className={`badge ${w.alert_triggered ? 'badge-strong' : 'badge-hold'}`}>
                        {w.alert_triggered ? 'TRIGGERED' : 'Watching'}
                      </span>
                    </td>
                    <td style={{ color: 'var(--muted)' }}>{w.notes}</td>
                    <td className="num">
                      <button
                        className="btn btn-danger"
                        onClick={() =>
                          setConfirmDlg({
                            title: 'Remove Watchlist Alert',
                            message: `Remove ${w.ticker} target alert from watchlist?`,
                            confirmLabel: 'Remove',
                            danger: true,
                            onConfirm: async () => {
                              await api.deleteWatchlistItem(w.id);
                              setConfirmDlg(null);
                              notify(`Removed ${w.ticker} from watchlist.`);
                              await onRefresh();
                            },
                          })
                        }
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}

      {portTab === 'taxlots' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          {analytics && (
            <div className="kpi-grid">
              <div className="kpi">
                <div className="label">Time-Weighted Return (TWR)</div>
                <div className="val">{(analytics.twr_pct ?? analytics.total_return_pct).toFixed(1)}%</div>
              </div>
              <div className="kpi">
                <div className="label">Money-Weighted (IRR)</div>
                <div className="val">{(analytics.mwr_irr_pct ?? analytics.total_return_pct).toFixed(1)}%</div>
              </div>
              <div className="kpi">
                <div className="label">Open Tax Lots</div>
                <div className="val">{taxLots.length}</div>
              </div>
              <div className="kpi">
                <div className="label">Realized Disposals</div>
                <div className="val">{lotDisposals.length}</div>
              </div>
              {(() => {
                const unrealSt = taxLots.filter((l) => !l.is_long_term).reduce((a, l) => a + Number(l.unrealized_gain || 0), 0);
                const unrealLt = taxLots.filter((l) => l.is_long_term).reduce((a, l) => a + Number(l.unrealized_gain || 0), 0);
                const realSt = lotDisposals.filter((d) => !d.is_long_term).reduce((a, d) => a + Number(d.realized_gain || 0), 0);
                const realLt = lotDisposals.filter((d) => d.is_long_term).reduce((a, d) => a + Number(d.realized_gain || 0), 0);
                return (
                  <>
                    <div className="kpi">
                      <div className="label">Unrealized (ST / LT)</div>
                      <div className={`val tabular ${(unrealSt + unrealLt) >= 0 ? 'pos' : 'neg'}`} style={{ fontSize: 15 }}>
                        {fmtUsd(unrealSt + unrealLt)}
                      </div>
                      <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                        ST {fmtUsd(unrealSt)} · LT {fmtUsd(unrealLt)}
                      </div>
                    </div>
                    <div className="kpi">
                      <div className="label">Realized (ST / LT)</div>
                      <div className={`val tabular ${(realSt + realLt) >= 0 ? 'pos' : 'neg'}`} style={{ fontSize: 15 }}>
                        {fmtUsd(realSt + realLt)}
                      </div>
                      <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                        ST {fmtUsd(realSt)} · LT {fmtUsd(realLt)}
                      </div>
                    </div>
                  </>
                );
              })()}
            </div>
          )}

          {annualTax && (
            <div className="card">
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
                <h2 style={{ margin: 0 }}>{annualTax.year} Tax Summary, Loss Carryforward &amp; Form 8949</h2>
                <div className="row">
                  <button
                    className="btn"
                    onClick={async () => {
                      const p = await api.saveFile(`Export Form 8949 (${annualTax.year}) CSV`, `MimirWell_Form8949_${annualTax.year}.csv`);
                      if (p) notify(await api.exportForm8949(annualTax.year, 'csv', p));
                    }}
                  >
                    Export Form 8949 (.csv)
                  </button>
                  <button
                    className="btn btn-primary"
                    onClick={async () => {
                      const p = await api.saveFile(`Export Form 8949 (${annualTax.year}) HTML`, `MimirWell_Form8949_${annualTax.year}.html`);
                      if (p) notify(await api.exportForm8949(annualTax.year, 'html', p));
                    }}
                  >
                    Export Form 8949 (.html)
                  </button>
                </div>
              </div>
              <div className="kpi-grid">
                <div className="kpi">
                  <div className="label">ST / LT Realized</div>
                  <div className="val">{fmtUsd(annualTax.total_realized_gain)}</div>
                  <div className="sub">ST {fmtUsd(annualTax.short_term_realized_gain)} · LT {fmtUsd(annualTax.long_term_realized_gain)}</div>
                </div>
                <div className="kpi">
                  <div className="label">Prior Carryforward Applied</div>
                  <div className="val pos">{fmtUsd(annualTax.loss_carryforward_applied ?? '0')}</div>
                  <div className="sub">$3k Ordinary Offset: {fmtUsd(annualTax.ordinary_income_offset ?? '0')}</div>
                </div>
                <div className="kpi">
                  <div className="label">Next-Yr Loss Carryforward</div>
                  <div className="val">{fmtUsd(annualTax.next_year_loss_carryforward ?? '0')}</div>
                  <div className="sub">Net Taxable Gain: {fmtUsd(annualTax.net_taxable_gain_loss ?? annualTax.total_realized_gain)}</div>
                </div>
                <div className="kpi">
                  <div className="label">Est. 3.8% NIIT + Div/Int</div>
                  <div className="val warn">{fmtUsd(annualTax.niit_38_est ?? '0')}</div>
                  <div className="sub">Div {fmtUsd(annualTax.dividend_income)} · Int {fmtUsd(annualTax.interest_income)}</div>
                </div>
              </div>
            </div>
          )}

          <div className="card">
            <h2>Tax-Loss Harvesting (TLH) Radar — Taxable Accounts</h2>
            {tlhCandidates.length === 0 ? (
              <div className="empty-state">
                <p style={{ margin: 0 }}>No open taxable lots currently showing unrealized losses (&gt;$10).</p>
              </div>
            ) : (
              <table>
                <thead>
                  <tr>
                    <th>Ticker</th>
                    <th>Account</th>
                    <th>Acquired</th>
                    <th className="num">Loss</th>
                    <th className="num">Est. Tax Savings</th>
                    <th>30-Day Wash-Sale Status</th>
                    <th>Suggested Swap ETFs</th>
                  </tr>
                </thead>
                <tbody>
                  {tlhCandidates.map((c) => (
                    <tr key={c.lot_id}>
                      <td><b>{c.ticker}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>({c.is_long_term ? 'LT' : 'ST'})</span></td>
                      <td>{c.account_name}</td>
                      <td className="tabular">{c.acquired_date}</td>
                      <td className="num neg">{fmtUsd(c.unrealized_loss)}</td>
                      <td className="num pos">{fmtUsd(c.est_tax_savings)}</td>
                      <td>
                        <span className={`badge ${c.wash_sale_conflict ? 'badge-sell' : 'badge-strong'}`}>
                          {c.wash_sale_reason}
                        </span>
                      </td>
                      <td style={{ fontSize: 12 }}>
                        {c.replacement_etfs.length > 0 ? c.replacement_etfs.join(', ') : 'Non-identical sector ETF'}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>

          <div className="grid-eq">
            <div className="card">
              <h2>Add Tax Lot</h2>
              <div className="form-grid">
                <label>
                  Account
                  <SearchableAccountCombobox
                    nodes={tree.filter((n) => n.account.account_type === 'Asset')}
                    value={lotAcctId}
                    onChange={setLotAcctId}
                    ariaLabel="Tax lot account"
                  />
                </label>
                <label>
                  Ticker
                  <input value={lotTicker} onChange={(e) => setLotTicker(e.target.value.toUpperCase())} />
                </label>
                <label>
                  Acquired Date
                  <input type="date" value={lotDate} onChange={(e) => setLotDate(e.target.value)} />
                </label>
                <label>
                  Shares
                  <input value={lotShares} onChange={(e) => setLotShares(e.target.value)} />
                </label>
                <label>
                  Cost Basis / Share ($)
                  <input value={lotBasis} onChange={(e) => setLotBasis(e.target.value)} />
                </label>
              </div>
              <button
                className="btn btn-primary"
                onClick={async () => {
                  if (!lotAcctId || !lotTicker.trim()) {
                    notify('Select an account and ticker.');
                    return;
                  }
                  try {
                    notify(await api.addTaxLot(lotAcctId, lotTicker, lotDate, lotShares, lotBasis));
                    await onRefresh();
                  } catch (e) {
                    notify(`${e}`);
                  }
                }}
              >
                + Add Tax Lot
              </button>
            </div>

            <div className="card">
              <h2>Record Sale / Lot Disposal</h2>
              <div className="form-grid">
                <label>
                  Account
                  <SearchableAccountCombobox
                    nodes={tree.filter((n) => n.account.account_type === 'Asset')}
                    value={sellAcctId}
                    onChange={setSellAcctId}
                    allowEmpty
                    emptyLabel="Auto-match by ticker"
                    ariaLabel="Disposal account"
                  />
                </label>
                <label>
                  Ticker
                  <input value={sellTicker} onChange={(e) => setSellTicker(e.target.value.toUpperCase())} />
                </label>
                <label>
                  Lot Disposal Method
                  <select value={sellMethod} onChange={(e) => setSellMethod(e.target.value as typeof sellMethod)}>
                    <option value="fifo">FIFO (First-In, First-Out)</option>
                    <option value="lifo">LIFO (Last-In, First-Out)</option>
                    <option value="hifo">HIFO (Highest Cost Basis First)</option>
                    <option value="mintax">MinTax (Tax-Minimizing Order)</option>
                    <option value="avgcost">AvgCost (Average Cost Basis)</option>
                    <option value="specific_id">Specific Lot ID</option>
                  </select>
                </label>
                <label>
                  Sale Date
                  <input type="date" value={sellDate} onChange={(e) => setSellDate(e.target.value)} />
                </label>
                <label>
                  Shares to Sell
                  <input value={sellShares} onChange={(e) => setSellShares(e.target.value)} />
                </label>
                <label>
                  Sale Price / Share ($)
                  <input value={sellPrice} onChange={(e) => setSellPrice(e.target.value)} />
                </label>
                {sellMethod === 'specific_id' && (
                  <label style={{ gridColumn: '1 / -1' }}>
                    Specific Lot
                    <select value={sellLotId} onChange={(e) => setSellLotId(e.target.value)}>
                      <option value="">Choose lot...</option>
                      {taxLots.map((l) => (
                        <option key={l.id} value={l.id}>
                          {l.ticker} — {l.acquired_date} ({l.remaining_shares} sh @ ${l.cost_basis_per_share})
                        </option>
                      ))}
                    </select>
                  </label>
                )}
              </div>
              <button
                className="btn btn-primary"
                onClick={async () => {
                  const sym = sellTicker.trim().toUpperCase();
                  const chosenLot = sellMethod === 'specific_id' && sellLotId ? taxLots.find((l) => l.id === sellLotId) : undefined;
                  const acct = sellAcctId || chosenLot?.account_id || taxLots.find((l) => l.ticker.toUpperCase() === sym)?.account_id || '';
                  const targetTicker = chosenLot?.ticker || sym;
                  if (!acct || !targetTicker) {
                    notify('Select an account and ticker with open lots.');
                    return;
                  }
                  try {
                    const created = await api.disposeTaxLots(
                      acct,
                      targetTicker,
                      sellDate,
                      sellShares,
                      sellPrice,
                      sellMethod,
                      sellMethod === 'specific_id' ? sellLotId || null : null,
                    );
                    notify(`Recorded ${created.length} lot disposal(s).`);
                    await onRefresh();
                  } catch (e) {
                    notify(`${e}`);
                  }
                }}
              >
                Record Sale &amp; Calculate Gain
              </button>
            </div>
          </div>

          <div className="card">
            <h2>Open Tax Lots ({taxLots.length})</h2>
            {taxLots.length === 0 ? (
              <div className="empty-state"><p style={{ margin: 0 }}>No open tax lots recorded.</p></div>
            ) : (
              <table>
                <thead>
                  <tr>
                    <th>Ticker</th>
                    <th>Account</th>
                    <th>Acquired</th>
                    <th>Term</th>
                    <th className="num">Remaining</th>
                    <th className="num">Cost / Sh</th>
                    <th className="num">Market Value</th>
                    <th className="num">Unrealized</th>
                    <th className="num"></th>
                  </tr>
                </thead>
                <tbody>
                  {taxLots.map((l) => (
                    <tr key={l.id}>
                      <td><strong>{l.ticker}</strong></td>
                      <td>{l.account_name}</td>
                      <td className="tabular">{l.acquired_date} ({l.holding_days}d)</td>
                      <td><span className={`badge ${l.is_long_term ? 'badge-strong' : 'badge-watch'}`}>{l.is_long_term ? 'Long-Term' : 'Short-Term'}</span></td>
                      <td className="num">{l.remaining_shares}</td>
                      <td className="num">{fmtUsd(l.cost_basis_per_share)}</td>
                      <td className="num">{fmtUsd(l.market_value)}</td>
                      <td className={`num ${Number(l.unrealized_gain) >= 0 ? 'pos' : 'neg'}`}>{fmtUsd(l.unrealized_gain)}</td>
                      <td className="num">
                        <button
                          className="btn btn-danger"
                          onClick={() =>
                            setConfirmDlg({
                              title: 'Delete Tax Lot',
                              message: `Delete ${l.ticker} lot acquired ${l.acquired_date}?`,
                              confirmLabel: 'Delete Lot',
                              danger: true,
                              onConfirm: async () => {
                                await api.deleteTaxLot(l.id);
                                setConfirmDlg(null);
                                await onRefresh();
                              },
                            })
                          }
                        >
                          Del
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>

          {lotDisposals.length > 0 && (
            <div className="card">
              <h2>Form 8949 Disposals History ({lotDisposals.length})</h2>
              <table>
                <thead>
                  <tr>
                    <th>Ticker</th>
                    <th>Box</th>
                    <th>Acquired</th>
                    <th>Disposed</th>
                    <th>Term</th>
                    <th className="num">Shares</th>
                    <th className="num">Proceeds</th>
                    <th className="num">Basis</th>
                    <th className="num">Wash Adj</th>
                    <th className="num">Gain / Loss</th>
                  </tr>
                </thead>
                <tbody>
                  {lotDisposals.slice(0, 50).map((d) => (
                    <tr key={d.id}>
                      <td><strong>{d.ticker}</strong></td>
                      <td><span className="badge badge-hold">{d.form_8949_box ?? (d.is_long_term ? 'D' : 'A')}</span></td>
                      <td className="tabular">{d.acquired_date || 'Various'}</td>
                      <td className="tabular">{d.disposed_date}</td>
                      <td><span className={`badge ${d.is_long_term ? 'badge-strong' : 'badge-watch'}`}>{d.is_long_term ? 'LT' : 'ST'}</span></td>
                      <td className="num">{d.shares}</td>
                      <td className="num">{fmtUsd(d.proceeds)}</td>
                      <td className="num">{fmtUsd(d.cost_basis)}</td>
                      <td className="num warn">{Number(d.wash_sale_disallowed ?? 0) > 0 ? fmtUsd(d.wash_sale_disallowed) : '—'}</td>
                      <td className={`num ${Number(d.realized_gain) >= 0 ? 'pos' : 'neg'}`}>{fmtUsd(d.realized_gain)}</td>
                    </tr>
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
            <h2>Pre-Trade Tax, Lot &amp; IRMAA Simulator</h2>
            <div className="form-grid">
              <label>
                Account
                <SearchableAccountCombobox
                  nodes={tree.filter((n) => n.account.account_type === 'Asset')}
                  value={simAcct}
                  onChange={setSimAcct}
                  ariaLabel="Simulator account"
                />
              </label>
              <label>Ticker <input value={simTicker} onChange={(e) => setSimTicker(e.target.value.toUpperCase())} /></label>
              <label>
                Action
                <select value={simAction} onChange={(e) => setSimAction(e.target.value)}>
                  <option value="BUY">BUY</option>
                  <option value="SELL">SELL</option>
                </select>
              </label>
              <label>
                Lot Method (for SELL)
                <select value={simMethod} onChange={(e) => setSimMethod(e.target.value as typeof simMethod)}>
                  <option value="fifo">FIFO</option>
                  <option value="lifo">LIFO</option>
                  <option value="hifo">HIFO</option>
                  <option value="mintax">MinTax</option>
                  <option value="avgcost">AvgCost</option>
                </select>
              </label>
              <label>Shares <input value={simShares} onChange={(e) => setSimShares(e.target.value)} /></label>
              <label>Price <input value={simPrice} onChange={(e) => setSimPrice(e.target.value)} /></label>
              <label>Current MAGI ($) <input type="number" value={simMagi} onChange={(e) => setSimMagi(Number(e.target.value))} /></label>
            </div>
            <div className="row">
              <button
                className="btn"
                onClick={async () => {
                  try {
                    setSimOut(
                      await api.simulateTrade({
                        account_id: simAcct,
                        ticker: simTicker,
                        action: simAction,
                        shares: simShares,
                        price: simPrice,
                        estimated_magi_before: simMagi,
                        lot_method: simMethod,
                      }),
                    );
                  } catch (e) {
                    notify(`${e}`);
                  }
                }}
              >
                Preview Tax &amp; Wash-Sale Impact
              </button>
              <button
                className="btn btn-primary"
                onClick={async () => {
                  if (!simAcct) {
                    notify('Select an asset account first.');
                    return;
                  }
                  try {
                    notify(
                      await api.commitTrade({
                        accountId: simAcct,
                        ticker: simTicker,
                        assetClass: 'US Equity',
                        action: simAction,
                        shares: simShares,
                        price: simPrice,
                      }),
                    );
                    await onRefresh();
                  } catch (e) {
                    notify(`${e}`);
                  }
                }}
              >
                Commit Trade to Ledger
              </button>
            </div>
          </div>

          <div className="card">
            <h2>Impact Preview</h2>
            {!simOut ? (
              <div className="empty-state">
                <p style={{ margin: 0 }}>Click Preview to check wash-sale 30-day windows, realized ST/LT gain, and IRMAA cliff headroom.</p>
              </div>
            ) : (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
                <div className="kpi-grid">
                  <div className="kpi">
                    <div className="label">Est. Realized Gain</div>
                    <div className="val">{fmtUsd(simOut.estimated_realized_gain)}</div>
                    <div className="sub">Trade Value: {fmtUsd(simOut.trade_value)} ({simOut.target_bucket})</div>
                  </div>
                  <div className="kpi">
                    <div className="label">Projected MAGI After Trade</div>
                    <div className="val">{fmtUsd(simOut.projected_magi)}</div>
                    <div className="sub">IRMAA Headroom: {fmtUsd(simOut.irmaa_headroom_after)}</div>
                  </div>
                </div>
                <div className="row">
                  <span className={`badge ${simOut.wash_sale_risk ? 'badge-sell' : 'badge-strong'}`}>
                    {simOut.wash_sale_risk ? 'WASH SALE RISK (30d Window)' : 'Clean — No Wash Sale Flag'}
                  </span>
                  <span className={`badge ${simOut.irmaa_breached ? 'badge-warn' : 'badge-buy'}`}>
                    {simOut.irmaa_breached ? 'IRMAA Tier Cliff Breached' : `Post-Trade Weight: ${simOut.post_trade_ticker_weight_pct.toFixed(1)}%`}
                  </span>
                </div>
                <div style={{ fontSize: 12.5, color: 'var(--text)' }}>{simOut.tax_placement_advice}</div>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>{simOut.wash_sale_note}</div>
              </div>
            )}
          </div>
        </div>
      )}

      {portTab === 'allocation' && <PortfolioRiskPanel notify={notify} />}
      {portTab === 'allocation' && <AdvancedAnalyticsPanel />}
      {portTab === 'holdings' && <EquityCompPanel notify={notify} />}
      {portTab === 'screener' && <PortfolioXRayPanel />}
      {portTab === 'screener' && <BenchmarkAndDividendPanel />}
      {portTab === 'screener' && <PredictiveModelingPanel />}
      {portTab === 'taxlots' && <AssetLocationAndAltsPanel />}
      {portTab === 'taxlots' && (
        <>
          <QsbsWashSalePanel />
          <SpecIdAnd1099bPanel />
          <TlhPairsAndCashSweepPanel />
        </>
      )}
      {portTab === 'allocation' && <RebalanceBasketPanel />}

      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
    </>
  );
}
