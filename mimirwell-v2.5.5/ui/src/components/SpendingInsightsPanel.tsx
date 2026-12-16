import React, { useEffect, useState } from 'react';
import {
  BudgetHealthAudit,
  CalendarDay,
  DetectedSubscription,
  HouseholdSummary,
  MerchantAnalytics,
  PartnerSettlementResult,
  SafeToSpendSummary,
  SinkingFund,
  SpendExplorerSummary,
  SubscriptionTracker,
  api,
  fmtUsd,
} from '../api';
import { MiniTrendSparkline, RadialScoreGauge } from './Charts';
import { ConfirmDialog, ConfirmDialogState } from './ConfirmDialog';
import { SubscriptionPriceHikePanel } from './V25EnginesPanel';

interface Props {
  onFilterMerchant: (merchant: string) => void;
  onToast: (msg: string) => void;
}

const fmt = fmtUsd;

export const SpendingInsightsPanel: React.FC<Props> = ({ onFilterMerchant, onToast }) => {
  const now = new Date();
  const [subTab, setSubTab] = useState<'safe' | 'calendar' | 'subs' | 'sinking' | 'merchants' | 'household'>('safe');

  const [safeToSpend, setSafeToSpend] = useState<SafeToSpendSummary | null>(null);
  const [audit, setAudit] = useState<BudgetHealthAudit | null>(null);
  const [auditBusy, setAuditBusy] = useState(false);

  const [calYear, setCalYear] = useState(now.getFullYear());
  const [calMonth, setCalMonth] = useState(now.getMonth() + 1);
  const [calDays, setCalDays] = useState<CalendarDay[]>([]);
  const [selectedCalDay, setSelectedCalDay] = useState<CalendarDay | null>(null);
  const [billFormOpen, setBillFormOpen] = useState(false);
  const [billDesc, setBillDesc] = useState('');
  const [billAmt, setBillAmt] = useState('');
  const [billCadence, setBillCadence] = useState(30);
  const [billDate, setBillDate] = useState(now.toISOString().slice(0, 10));
  const [billCategory, setBillCategory] = useState('Bills & Utilities');
  const [billIsIncome, setBillIsIncome] = useState(false);
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);

  const [detectedSubs, setDetectedSubs] = useState<DetectedSubscription[]>([]);
  const [trackers, setTrackers] = useState<SubscriptionTracker[]>([]);
  const [subName, setSubName] = useState('');
  const [subAmt, setSubAmt] = useState('');
  const [subDate, setSubDate] = useState(now.toISOString().slice(0, 10));
  const [subStatus, setSubStatus] = useState('Active');
  const [subUrl, setSubUrl] = useState('');

  const [funds, setFunds] = useState<SinkingFund[]>([]);
  const [sfName, setSfName] = useState('');
  const [sfTarget, setSfTarget] = useState('');
  const [sfSaved, setSfSaved] = useState('0');
  const [sfDate, setSfDate] = useState(`${now.getFullYear() + 1}-06-01`);
  const [sfCat, setSfCat] = useState('Taxes / Insurance');

  const [merchants, setMerchants] = useState<MerchantAnalytics[]>([]);
  const [household, setHousehold] = useState<HouseholdSummary | null>(null);
  const [explorerMode, setExplorerMode] = useState<'mom' | 'yoy'>('mom');
  const [excludeOneOffs, setExcludeOneOffs] = useState(true);
  const [excludeTagsInput, setExcludeTagsInput] = useState('one-off, non-recurring');
  const [spendExplorer, setSpendExplorer] = useState<SpendExplorerSummary | null>(null);

  const [partnerA, setPartnerA] = useState('Primary');
  const [partnerB, setPartnerB] = useState('Spouse');
  const [partnerASharePct, setPartnerASharePct] = useState('50');
  const [settlementMonth, setSettlementMonth] = useState(now.toISOString().slice(0, 7));
  const [sharedTag, setSharedTag] = useState('joint');
  const [settlement, setSettlement] = useState<PartnerSettlementResult | null>(null);

  const parsedExcludeTags = () =>
    excludeOneOffs
      ? excludeTagsInput.split(',').map((s) => s.trim()).filter(Boolean)
      : [];

  const loadSpendExplorer = async (mode = explorerMode) => {
    api.getSpendExplorerSummary(mode, parsedExcludeTags()).then(setSpendExplorer).catch(() => {});
  };

  const loadSettlement = async () => {
    api
      .computeHouseholdSettlement(partnerA, partnerB, partnerASharePct || '50', settlementMonth || 'all', sharedTag)
      .then(setSettlement)
      .catch(() => {});
  };

  const loadAll = async () => {
    api.getSafeToSpend().then(setSafeToSpend).catch(() => {});
    api.getCashFlowCalendar(calYear, calMonth).then(setCalDays).catch(() => {});
    api.detectSubscriptions().then(setDetectedSubs).catch(() => {});
    api.listSubscriptionTrackers().then(setTrackers).catch(() => {});
    api.listSinkingFunds().then(setFunds).catch(() => {});
    api.getMerchantAnalytics(12).then(setMerchants).catch(() => {});
    api.getHouseholdSummary().then(setHousehold).catch(() => {});
    loadSpendExplorer(explorerMode);
    loadSettlement();
  };

  useEffect(() => {
    loadAll();
  }, []);

  useEffect(() => {
    loadSpendExplorer(explorerMode);
  }, [explorerMode, excludeOneOffs, excludeTagsInput]);

  useEffect(() => {
    api.getCashFlowCalendar(calYear, calMonth).then(setCalDays).catch(() => {});
  }, [calYear, calMonth]);

  const runAudit = async () => {
    setAuditBusy(true);
    try {
      const res = await api.runBudgetHealthAudit();
      setAudit(res);
      onToast(res.used_ai ? 'AI Budget Health Audit complete.' : 'Offline Budget Health Audit complete.');
    } catch (e) {
      onToast(`Audit failed: ${String(e)}`);
    } finally {
      setAuditBusy(false);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <div className="subtabs" style={{ border: 0, padding: 0 }}>
        <button className={`btn btn-sm ${subTab === 'safe' ? 'btn-primary' : ''}`} onClick={() => setSubTab('safe')}>Safe-to-Spend &amp; Audit</button>
        <button className={`btn btn-sm ${subTab === 'calendar' ? 'btn-primary' : ''}`} onClick={() => setSubTab('calendar')}>Bill Calendar</button>
        <button className={`btn btn-sm ${subTab === 'subs' ? 'btn-primary' : ''}`} onClick={() => setSubTab('subs')}>Subscriptions &amp; Hikes</button>
        <button className={`btn btn-sm ${subTab === 'sinking' ? 'btn-primary' : ''}`} onClick={() => setSubTab('sinking')}>Sinking Funds</button>
        <button className={`btn btn-sm ${subTab === 'merchants' ? 'btn-primary' : ''}`} onClick={() => setSubTab('merchants')}>Merchants &amp; Spend Explorer</button>
        <button className={`btn btn-sm ${subTab === 'household' ? 'btn-primary' : ''}`} onClick={() => setSubTab('household')}>Household &amp; Settlement</button>
      </div>

      {subTab === 'safe' && safeToSpend && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <div className="grid-4" style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: 12 }}>
            <div className="card">
              <div className="kpi-label">Safe-to-Spend (Month)</div>
              <div className="kpi-value tabular" style={{ color: 'var(--emerald)' }}>{fmt(safeToSpend.safe_to_spend_monthly)}</div>
              <div style={{ fontSize: 12, color: 'var(--muted)' }}>{fmt(safeToSpend.safe_to_spend_daily)} / day ({safeToSpend.days_remaining_in_month}d left)</div>
            </div>
            <div className="card">
              <div className="kpi-label">Liquid Cash (USD)</div>
              <div className="kpi-value tabular">{fmt(safeToSpend.liquid_cash)}</div>
              <div style={{ fontSize: 12, color: 'var(--muted)' }}>Runway: {safeToSpend.cash_runway_months} mo</div>
            </div>
            <div className="card">
              <div className="kpi-label">Age of Money</div>
              <div className="kpi-value tabular">{safeToSpend.age_of_money_days} days</div>
              <div style={{ fontSize: 12, color: 'var(--muted)' }}>Target: 30+ days</div>
            </div>
            <div className="card">
              <div className="kpi-label">Upcoming 30d Bills + Sinking</div>
              <div className="kpi-value tabular">{fmt(Number(safeToSpend.upcoming_bills_30d) + Number(safeToSpend.sinking_fund_monthly))}</div>
              <div style={{ fontSize: 12, color: 'var(--muted)' }}>Bills {fmt(safeToSpend.upcoming_bills_30d)} · Funds {fmt(safeToSpend.sinking_fund_monthly)}</div>
            </div>
          </div>

          <div className="card">
            <div className="header-row" style={{ marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>Monthly Budget Health Audit</h2>
              <button className="btn btn-primary btn-sm" disabled={auditBusy} onClick={runAudit}>
                {auditBusy ? 'Running Audit...' : 'Run 1-Click Budget Health Audit'}
              </button>
            </div>
            {!audit ? (
              <p style={{ color: 'var(--muted)', fontSize: 13 }}>Run an instant local audit (enhanced with AI if configured in Vault &amp; Data Hub).</p>
            ) : (
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: 16, marginBottom: 12, flexWrap: 'wrap' }}>
                  <RadialScoreGauge score={audit.score} label="Health" size={92} />
                  <div>
                    <div style={{ fontSize: 15, fontWeight: 700 }}>{audit.headline}</div>
                    <span className="badge badge-buy" style={{ marginTop: 4 }}>{audit.used_ai ? 'AI Enhanced' : 'Offline Heuristic'}</span>
                  </div>
                </div>
                {audit.strengths.length > 0 && (
                  <div style={{ marginBottom: 8 }}>
                    <strong style={{ color: 'var(--emerald)' }}>Strengths:</strong>
                    <ul>{audit.strengths.map((s, i) => <li key={i}>{s}</li>)}</ul>
                  </div>
                )}
                {audit.warnings.length > 0 && (
                  <div style={{ marginBottom: 8 }}>
                    <strong style={{ color: 'var(--amber)' }}>Watch Items:</strong>
                    <ul>{audit.warnings.map((w, i) => <li key={i}>{w}</li>)}</ul>
                  </div>
                )}
                <div>
                  <strong>Recommendations:</strong>
                  <ul>{audit.recommendations.map((r, i) => <li key={i}>{r}</li>)}</ul>
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      {subTab === 'calendar' && (
        <div className="card">
          <div className="header-row" style={{ marginBottom: 12 }}>
            <h2 style={{ margin: 0 }}>Visual Bill &amp; Cash-Flow Calendar</h2>
            <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
              <button
                className="btn btn-primary btn-sm"
                onClick={() => {
                  const defaultDate = selectedCalDay?.date || `${calYear}-${String(calMonth).padStart(2, '0')}-01`;
                  setBillDate(defaultDate);
                  setBillFormOpen(true);
                }}
              >
                + Add Bill
              </button>
              <button className="btn btn-sm" onClick={() => {
                if (calMonth === 1) { setCalYear(calYear - 1); setCalMonth(12); } else { setCalMonth(calMonth - 1); }
              }}>◀</button>
              <span className="tabular" style={{ minWidth: 90, textAlign: 'center' }}>{calYear}-{String(calMonth).padStart(2, '0')}</span>
              <button className="btn btn-sm" onClick={() => {
                if (calMonth === 12) { setCalYear(calYear + 1); setCalMonth(1); } else { setCalMonth(calMonth + 1); }
              }}>▶</button>
            </div>
          </div>
          {billFormOpen && (
            <div className="surface-tint" style={{ marginBottom: 12, padding: 12, borderRadius: 8, border: '1px solid var(--sky)' }}>
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
                <strong>Schedule Recurring Bill / Income on Calendar</strong>
                <button className="btn btn-sm" onClick={() => setBillFormOpen(false)}>Cancel</button>
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: '1.4fr 110px 130px 110px 1.1fr auto', gap: 8, alignItems: 'center' }}>
                <input placeholder="Payee / Bill Name" value={billDesc} onChange={(e) => setBillDesc(e.target.value)} />
                <input className="tabular" placeholder="Amount ($)" value={billAmt} onChange={(e) => setBillAmt(e.target.value)} />
                <input type="date" value={billDate} onChange={(e) => setBillDate(e.target.value)} />
                <select value={billCadence} onChange={(e) => setBillCadence(Number(e.target.value))}>
                  <option value={7}>Weekly (7d)</option>
                  <option value={14}>Biweekly (14d)</option>
                  <option value={30}>Monthly (30d)</option>
                  <option value={90}>Quarterly (90d)</option>
                  <option value={365}>Annual (365d)</option>
                </select>
                <input placeholder="Category" value={billCategory} onChange={(e) => setBillCategory(e.target.value)} />
                <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 12 }}>
                  <input type="checkbox" checked={billIsIncome} onChange={(e) => setBillIsIncome(e.target.checked)} />
                  Income
                </label>
              </div>
              <div className="row" style={{ justifyContent: 'flex-end', marginTop: 8 }}>
                <button
                  className="btn btn-primary btn-sm"
                  disabled={!billDesc.trim() || !billAmt.trim() || !billDate}
                  onClick={async () => {
                    try {
                      await api.upsertRecurringBillFull(
                        null,
                        billDesc.trim(),
                        billAmt.trim(),
                        billCadence,
                        billDate,
                        billCategory.trim() || 'Bills & Utilities',
                        billIsIncome
                      );
                      setBillDesc('');
                      setBillAmt('');
                      setBillFormOpen(false);
                      const updated = await api.getCashFlowCalendar(calYear, calMonth);
                      setCalDays(updated);
                      if (selectedCalDay) {
                        const refreshed = updated.find((d) => d.date === selectedCalDay.date) ?? null;
                        setSelectedCalDay(refreshed);
                      }
                      onToast('Recurring bill added to calendar.');
                    } catch (e) {
                      onToast(`Failed to add bill: ${String(e)}`);
                    }
                  }}
                >
                  Save Bill
                </button>
              </div>
            </div>
          )}
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(7, minmax(0, 1fr))', gap: 6 }}>
            {['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'].map((wd) => (
              <div key={wd} style={{ fontSize: 11, fontWeight: 600, color: 'var(--muted)', textAlign: 'center', paddingBottom: 4 }}>
                {wd}
              </div>
            ))}
            {Array.from({ length: new Date(calYear, calMonth - 1, 1).getDay() }).map((_, idx) => (
              <div key={`pad-${idx}`} style={{ minHeight: 74, borderRadius: 6, background: 'var(--surface-tint)' }} />
            ))}
            {calDays.map((d) => (
              <button
                key={d.date}
                type="button"
                onClick={() => setSelectedCalDay(d)}
                style={{
                  textAlign: 'left',
                  background: selectedCalDay?.date === d.date ? 'var(--sky-soft)' : 'var(--surface)',
                  color: 'var(--text)',
                  border: selectedCalDay?.date === d.date ? '1px solid var(--sky)' : '1px solid var(--border)',
                  borderRadius: 6,
                  padding: 6,
                  minHeight: 74,
                  fontSize: 11,
                  cursor: 'pointer',
                  display: 'flex',
                  flexDirection: 'column',
                  justifyContent: 'flex-start',
                }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', width: '100%', marginBottom: 4 }}>
                  <strong>{d.day}</strong>
                  <span className="tabular" style={{ color: 'var(--muted)' }}>{fmt(d.projected_balance)}</span>
                </div>
                {d.events.slice(0, 3).map((ev, i) => (
                  <div key={i} style={{ color: ev.is_income ? 'var(--emerald)' : 'var(--rose)', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis', width: '100%' }}>
                    {ev.is_income ? '+' : '-'}{fmt(ev.amount)} {ev.title}
                  </div>
                ))}
                {d.events.length > 3 && <div style={{ color: 'var(--muted)', fontSize: 10 }}>+{d.events.length - 3} more</div>}
              </button>
            ))}
          </div>
          {selectedCalDay && (
            <div className="surface-tint" style={{ marginTop: 12, padding: 12 }}>
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 6 }}>
                <strong>Scheduled Events for {selectedCalDay.date} — Projected Balance: {fmt(selectedCalDay.projected_balance)}</strong>
                <div className="row" style={{ gap: 6 }}>
                  <button
                    className="btn btn-primary btn-sm"
                    onClick={() => {
                      setBillDate(selectedCalDay.date);
                      setBillFormOpen(true);
                    }}
                  >
                    + Add Bill on {selectedCalDay.date}
                  </button>
                  <button className="btn btn-sm" onClick={() => setSelectedCalDay(null)}>Close</button>
                </div>
              </div>
              {selectedCalDay.events.length === 0 ? (
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>No scheduled bills or income on this date.</div>
              ) : (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
                  {selectedCalDay.events.map((ev, i) => (
                    <div key={i} className="row" style={{ justifyContent: 'space-between', fontSize: 12.5 }}>
                      <span>{ev.title} <span className="badge badge-hold">{ev.category}</span></span>
                      <strong className={ev.is_income ? 'pos tabular' : 'neg tabular'}>
                        {ev.is_income ? '+' : '-'}{fmt(ev.amount)}
                      </strong>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      )}

      {subTab === 'subs' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <SubscriptionPriceHikePanel />
          <div className="card">
            <h2 style={{ marginTop: 0 }}>Detected Subscriptions &amp; Price Hikes ({detectedSubs.length})</h2>
            <table className="table">
              <thead>
                <tr><th>Payee</th><th>Amount</th><th>Cadence</th><th>Price Change</th><th>Next Due</th><th></th></tr>
              </thead>
              <tbody>
                {detectedSubs.map((s, i) => (
                  <tr key={i}>
                    <td>{s.description}</td>
                    <td className="tabular">{fmt(s.estimated_amount)}</td>
                    <td>{s.cadence_days}d</td>
                    <td className="tabular" style={{ color: s.price_hike_detected ? 'var(--rose)' : 'var(--muted)' }}>
                      {s.price_hike_detected ? `▲ +${s.price_change_pct}% (was ${fmt(s.previous_amount || 0)})` : 'Stable'}
                    </td>
                    <td className="tabular">{s.next_due_date}</td>
                    <td>
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          try {
                            await api.upsertRecurringBillFull(
                              null,
                              s.description,
                              String(s.estimated_amount),
                              s.cadence_days,
                              s.next_due_date,
                              'Subscriptions',
                              false
                            );
                            const updated = await api.getCashFlowCalendar(calYear, calMonth);
                            setCalDays(updated);
                            onToast(`Added "${s.description}" as a recurring bill.`);
                          } catch (e) {
                            onToast(`Failed to add bill: ${String(e)}`);
                          }
                        }}
                      >
                        + Add Bill
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="card">
            <h2 style={{ marginTop: 0 }}>Subscription Cancellation Tracker ({trackers.length})</h2>
            <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 10 }}>
              <input placeholder="Service name" value={subName} onChange={(e) => setSubName(e.target.value)} />
              <input placeholder="Amount" value={subAmt} onChange={(e) => setSubAmt(e.target.value)} style={{ width: 90 }} />
              <input type="date" value={subDate} onChange={(e) => setSubDate(e.target.value)} />
              <select value={subStatus} onChange={(e) => setSubStatus(e.target.value)}>
                <option value="Active">Active</option>
                <option value="To Cancel">To Cancel</option>
                <option value="Canceled">Canceled</option>
              </select>
              <input placeholder="Cancel URL" value={subUrl} onChange={(e) => setSubUrl(e.target.value)} />
              <button className="btn btn-primary btn-sm" onClick={async () => {
                if (!subName.trim() || !subAmt.trim()) return;
                await api.upsertSubscriptionTracker(null, subName, subAmt, 30, subDate, subStatus, subUrl, '', null);
                setSubName(''); setSubAmt(''); setSubUrl('');
                loadAll();
                onToast('Subscription tracker saved.');
              }}>+ Add</button>
            </div>
            <table className="table">
              <thead><tr><th>Service</th><th>Amount</th><th>Renewal</th><th>Status</th><th>Cancel URL</th><th></th></tr></thead>
              <tbody>
                {trackers.map((t) => (
                  <tr key={t.id}>
                    <td>{t.name}</td>
                    <td className="tabular">{fmt(t.amount)}</td>
                    <td className="tabular">{t.next_renewal_date}</td>
                    <td>{t.status}</td>
                    <td style={{ fontSize: 12 }}>{t.cancel_url || '—'}</td>
                    <td>
                      <button className="btn btn-sm btn-danger" onClick={() => setConfirmDlg({
                        title: 'Delete Subscription Tracker',
                        message: `Remove "${t.name}" tracker?`,
                        confirmLabel: 'Delete',
                        danger: true,
                        onConfirm: async () => { await api.deleteSubscriptionTracker(t.id); setConfirmDlg(null); loadAll(); },
                      })}>Delete</button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {subTab === 'sinking' && (
        <div className="card">
          <h2 style={{ marginTop: 0 }}>Target-Date Sinking Funds ({funds.length})</h2>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 10 }}>
            <input placeholder="Fund name (e.g., Property Tax)" value={sfName} onChange={(e) => setSfName(e.target.value)} />
            <input placeholder="Target $" value={sfTarget} onChange={(e) => setSfTarget(e.target.value)} style={{ width: 100 }} />
            <input placeholder="Saved $" value={sfSaved} onChange={(e) => setSfSaved(e.target.value)} style={{ width: 90 }} />
            <input type="date" value={sfDate} onChange={(e) => setSfDate(e.target.value)} />
            <input placeholder="Category" value={sfCat} onChange={(e) => setSfCat(e.target.value)} />
            <button className="btn btn-primary btn-sm" onClick={async () => {
              if (!sfName.trim() || !sfTarget.trim()) return;
              await api.upsertSinkingFund(null, sfName, sfTarget, sfSaved || '0', sfDate, sfCat, null);
              setSfName(''); setSfTarget(''); setSfSaved('0');
              loadAll();
              onToast('Sinking fund saved.');
            }}>+ Add Fund</button>
          </div>
          <table className="table">
            <thead><tr><th>Fund</th><th>Saved / Target</th><th>Target Date</th><th>Monthly Set-Aside</th><th></th></tr></thead>
            <tbody>
              {funds.map((f) => (
                <tr key={f.id}>
                  <td>{f.name}</td>
                  <td className="tabular">{fmt(f.current_saved)} / {fmt(f.target_amount)}</td>
                  <td className="tabular">{f.target_date} ({f.months_remaining}m)</td>
                  <td className="tabular" style={{ color: 'var(--sky)' }}>{fmt(f.monthly_set_aside)}/mo</td>
                  <td><button className="btn btn-sm btn-danger" onClick={() => setConfirmDlg({
                    title: 'Delete Sinking Fund',
                    message: `Remove sinking fund "${f.name}"?`,
                    confirmLabel: 'Delete',
                    danger: true,
                    onConfirm: async () => { await api.deleteSinkingFund(f.id); setConfirmDlg(null); loadAll(); },
                  })}>Delete</button></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {subTab === 'merchants' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <div className="card">
            <div className="header-row" style={{ marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
              <div>
                <h2 style={{ margin: 0 }}>Period-over-Period Spend Explorer &amp; Category Velocity</h2>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                  6-month velocity sparklines with optional one-off tag exclusion.
                  {spendExplorer && spendExplorer.excluded_tx_count > 0 && (
                    <span className="badge badge-hold" style={{ marginLeft: 8 }}>
                      Excluded {spendExplorer.excluded_tx_count} one-off txns ({fmt(spendExplorer.excluded_total)})
                    </span>
                  )}
                </div>
              </div>
              <div className="row" style={{ gap: 8, flexWrap: 'wrap' }}>
                <label className="row" style={{ gap: 5, fontSize: 12 }}>
                  <input type="checkbox" checked={excludeOneOffs} onChange={(e) => setExcludeOneOffs(e.target.checked)} />
                  Exclude tags:
                </label>
                <input
                  value={excludeTagsInput}
                  onChange={(e) => setExcludeTagsInput(e.target.value)}
                  disabled={!excludeOneOffs}
                  placeholder="one-off, non-recurring"
                  style={{ width: 165 }}
                />
                <button className={`btn btn-sm ${explorerMode === 'mom' ? 'btn-primary' : ''}`} onClick={() => setExplorerMode('mom')}>MoM</button>
                <button className={`btn btn-sm ${explorerMode === 'yoy' ? 'btn-primary' : ''}`} onClick={() => setExplorerMode('yoy')}>YoY</button>
              </div>
            </div>
            {spendExplorer && spendExplorer.categories.length > 0 ? (
              <table className="table">
                <thead>
                  <tr>
                    <th>Category</th>
                    <th>6M Velocity</th>
                    <th className="num">{spendExplorer.current_label}</th>
                    <th className="num">{spendExplorer.prior_label}</th>
                    <th className="num">Variance ($)</th>
                    <th className="num">Variance (%)</th>
                  </tr>
                </thead>
                <tbody>
                  {spendExplorer.categories.slice(0, 20).map((c) => (
                    <tr key={c.account_id}>
                      <td><strong>{c.category}</strong></td>
                      <td><MiniTrendSparkline values={c.monthly_sparkline.map(([, v]) => Number(v) || 0)} /></td>
                      <td className="num tabular">{fmt(c.current_amount)}</td>
                      <td className="num tabular">{fmt(c.prior_amount)}</td>
                      <td className={`num tabular ${Number(c.delta_amount) > 0 ? 'neg' : 'pos'}`}>
                        {Number(c.delta_amount) > 0 ? '+' : ''}{fmt(c.delta_amount)}
                      </td>
                      <td className={`num tabular ${c.delta_pct > 0 ? 'neg' : 'pos'}`}>
                        {c.delta_pct > 0 ? '+' : ''}{c.delta_pct.toFixed(1)}%
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <div className="empty-state"><p style={{ margin: 0 }}>No category spend data available for this period.</p></div>
            )}
          </div>

          <div className="card">
            <h2 style={{ marginTop: 0 }}>Merchant-Level YTD Rollups &amp; Velocity</h2>
            {(spendExplorer?.merchants.length ?? 0) === 0 && merchants.length === 0 ? (
              <div className="empty-state"><p style={{ margin: 0 }}>No expense merchant history in the last 12 months yet.</p></div>
            ) : (
              <table className="table">
                <thead>
                  <tr>
                    <th>Merchant</th>
                    <th className="num">YTD Spend</th>
                    <th className="num">12M Spend</th>
                    <th className="num">Visits</th>
                    <th className="num">Avg Ticket</th>
                    <th className="num">Velocity (vs 3M)</th>
                    <th>12M Trend</th>
                    <th>Top Category</th>
                    <th>Last Seen</th>
                    <th></th>
                  </tr>
                </thead>
                <tbody>
                  {(spendExplorer?.merchants ?? []).map((m, i) => (
                    <tr key={i}>
                      <td>
                        <div className="row" style={{ gap: 7 }}>
                          <span className="avatar-chip">{m.merchant.slice(0, 2).toUpperCase()}</span>
                          <strong>{m.merchant}</strong>
                        </div>
                      </td>
                      <td className="num tabular" style={{ fontWeight: 600 }}>{fmt(m.ytd_spent)}</td>
                      <td className="num tabular">{fmt(m.total_12m_spent)}</td>
                      <td className="num tabular">{m.visit_count}</td>
                      <td className="num tabular">{fmt(m.avg_ticket)}</td>
                      <td className={`num tabular ${m.velocity_pct > 15 ? 'neg' : m.velocity_pct < -10 ? 'pos' : ''}`}>
                        {m.velocity_pct > 0 ? '+' : ''}{m.velocity_pct.toFixed(1)}%
                      </td>
                      <td><MiniTrendSparkline values={(m.monthly_trend || []).map(([, val]) => Number(val) || 0)} /></td>
                      <td><span className="badge badge-hold">{m.top_category}</span></td>
                      <td className="tabular">{m.last_date}</td>
                      <td>
                        <button className="btn btn-sm" onClick={() => onFilterMerchant(m.merchant)}>Filter Register</button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </div>
      )}

      {subTab === 'household' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          {household && (
            <div className="card">
              <h2 style={{ marginTop: 0 }}>Household Summary — Total Net Worth: {fmt(household.total_net_worth)}</h2>
              <table className="table">
                <thead><tr><th>Owner</th><th className="num">Accounts</th><th className="num">Assets</th><th className="num">Liabilities</th><th className="num">Net Worth</th><th className="num">Month Income</th><th className="num">Month Spend</th></tr></thead>
                <tbody>
                  {household.owners.map((o) => (
                    <tr key={o.owner}>
                      <td><strong>{o.owner}</strong></td>
                      <td className="num tabular">{o.account_count}</td>
                      <td className="num tabular">{fmt(o.assets)}</td>
                      <td className="num tabular">{fmt(o.liabilities)}</td>
                      <td className="num tabular" style={{ fontWeight: 600 }}>{fmt(o.net_worth)}</td>
                      <td className="num tabular pos">{fmt(o.monthly_income)}</td>
                      <td className="num tabular neg">{fmt(o.monthly_spend)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          <div className="card">
            <div className="header-row" style={{ marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
              <div>
                <h2 style={{ margin: 0 }}>Joint / Personal Split Settlement Calculator</h2>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                  Reconciles shared expenses paid from personal accounts (tagged e.g. <code>joint</code>) vs. Joint accounts.
                </div>
              </div>
              <div className="row" style={{ gap: 6 }}>
                <button className="btn btn-sm" onClick={() => { setPartnerASharePct('50'); }}>50 / 50</button>
                <button className="btn btn-sm" onClick={() => { setPartnerASharePct('60'); }}>60 / 40</button>
                {household && household.owners.length >= 2 && (
                  <button
                    className="btn btn-sm"
                    onClick={() => {
                      const incA = Number(household.owners.find((o) => o.owner.toLowerCase() === partnerA.toLowerCase())?.monthly_income ?? 0);
                      const incB = Number(household.owners.find((o) => o.owner.toLowerCase() === partnerB.toLowerCase())?.monthly_income ?? 0);
                      const tot = incA + incB;
                      if (tot > 0) setPartnerASharePct(((incA / tot) * 100).toFixed(1));
                    }}
                  >
                    Proportional to Income
                  </button>
                )}
              </div>
            </div>

            <div className="row" style={{ gap: 8, flexWrap: 'wrap', marginBottom: 12 }}>
              <label style={{ fontSize: 12 }}>
                Partner A: <input value={partnerA} onChange={(e) => setPartnerA(e.target.value)} style={{ width: 100 }} />
              </label>
              <label style={{ fontSize: 12 }}>
                Partner B: <input value={partnerB} onChange={(e) => setPartnerB(e.target.value)} style={{ width: 100 }} />
              </label>
              <label style={{ fontSize: 12 }}>
                Partner A Share (%): <input value={partnerASharePct} onChange={(e) => setPartnerASharePct(e.target.value)} style={{ width: 65 }} />
              </label>
              <label style={{ fontSize: 12 }}>
                Month (YYYY-MM or all): <input value={settlementMonth} onChange={(e) => setSettlementMonth(e.target.value)} style={{ width: 100 }} />
              </label>
              <label style={{ fontSize: 12 }}>
                Shared Tag: <input value={sharedTag} onChange={(e) => setSharedTag(e.target.value)} style={{ width: 90 }} />
              </label>
              <button className="btn btn-primary btn-sm" onClick={() => { void loadSettlement(); }}>
                Calculate Settlement
              </button>
            </div>

            {settlement && (
              <>
                <div className="grid-4" style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 10, marginBottom: 12 }}>
                  <div className="card">
                    <div className="kpi-label">{settlement.partner_a_label} Paid (Shared)</div>
                    <div className="kpi-value tabular">{fmt(settlement.partner_a_paid_joint)}</div>
                    <div style={{ fontSize: 11, color: 'var(--muted)' }}>Fair share: {fmt(settlement.partner_a_fair_share)} ({settlement.partner_a_share_pct}%)</div>
                  </div>
                  <div className="card">
                    <div className="kpi-label">{settlement.partner_b_label} Paid (Shared)</div>
                    <div className="kpi-value tabular">{fmt(settlement.partner_b_paid_joint)}</div>
                    <div style={{ fontSize: 11, color: 'var(--muted)' }}>Fair share: {fmt(settlement.partner_b_fair_share)}</div>
                  </div>
                  <div className="card">
                    <div className="kpi-label">Joint Account Paid</div>
                    <div className="kpi-value tabular">{fmt(settlement.joint_account_paid)}</div>
                    <div style={{ fontSize: 11, color: 'var(--muted)' }}>{settlement.tagged_shared_count} shared transactions</div>
                  </div>
                  <div className="card">
                    <div className="kpi-label">Settlement Balance</div>
                    <div className="kpi-value tabular" style={{ color: Number(settlement.settlement_amount) > 0 ? 'var(--amber)' : 'var(--emerald)' }}>
                      {fmt(settlement.settlement_amount)}
                    </div>
                    <div style={{ fontSize: 12, fontWeight: 600 }}>{settlement.settlement_direction}</div>
                  </div>
                </div>
              </>
            )}
          </div>
        </div>
      )}
      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
    </div>
  );
};
