import React, { useEffect, useState } from 'react';
import {
  actionAlertKey,
  api,
  fmtUsd,
  AccountInvestmentRollup,
  CashflowForecastPoint,
  CommandCenterSummary,
  DashboardRecord,
  DashboardWidgetRecord,
  RecurringBill,
  SpendingWatchlistStatus,
} from '../api';

const WIDGET_CATALOG: { type: string; label: string; defaultSpan: number; defaultConfig: string }[] = [
  { type: 'net_worth_trend', label: 'Net Worth Trend (Line Chart)', defaultSpan: 2, defaultConfig: '{}' },
  { type: 'account_mix', label: 'Asset & Liability Mix (Bar Chart)', defaultSpan: 1, defaultConfig: '{}' },
  { type: 'cashflow_forecast', label: 'Cash Flow Forecast (Line Chart)', defaultSpan: 1, defaultConfig: '{"days":90}' },
  { type: 'monthly_income_expense', label: 'Key Wealth Ratios (KPI Table)', defaultSpan: 1, defaultConfig: '{}' },
  { type: 'top_spending_categories', label: 'Top Spending Categories (Bars & Table)', defaultSpan: 1, defaultConfig: '{"limit":8}' },
  { type: 'pinned_watchlists', label: 'Pinned Spending Watchlists (Progress)', defaultSpan: 1, defaultConfig: '{}' },
  { type: 'upcoming_bills', label: 'Upcoming Recurring Bills (Table)', defaultSpan: 1, defaultConfig: '{"days":30}' },
  { type: 'holdings_rollup', label: 'Portfolio Holdings Rollup (Table)', defaultSpan: 2, defaultConfig: '{}' },
  { type: 'action_inbox', label: 'Action Inbox & Alerts (List)', defaultSpan: 1, defaultConfig: '{}' },
  { type: 'custom_notes', label: 'Custom Note / Metric Card', defaultSpan: 1, defaultConfig: '{"text":"Add your custom dashboard note or target here."}' },
];

interface Props {
  summary: CommandCenterSummary;
  recurringBills: RecurringBill[];
  spendingWatchlists: SpendingWatchlistStatus[];
  notify: (msg: string) => void;
}

export const CustomDashboardPanel: React.FC<Props> = ({
  summary,
  recurringBills,
  spendingWatchlists,
  notify,
}) => {
  const [dashboards, setDashboards] = useState<DashboardRecord[]>([]);
  const [activeDashId, setActiveDashId] = useState<string>('');
  const [editMode, setEditMode] = useState(false);
  const [newDashName, setNewDashName] = useState('');
  const [addWidgetType, setAddWidgetType] = useState(WIDGET_CATALOG[0].type);
  const [addWidgetTitle, setAddWidgetTitle] = useState('');
  const [addWidgetSpan, setAddWidgetSpan] = useState(1);
  const [forecastPts, setForecastPts] = useState<CashflowForecastPoint[]>([]);
  const [rollups, setRollups] = useState<AccountInvestmentRollup[]>([]);
  const [editingWidgetId, setEditingWidgetId] = useState<string | null>(null);
  const [editTitle, setEditTitle] = useState('');
  const [editConfig, setEditConfig] = useState('{}');
  const [dismissedMap, setDismissedMap] = useState<Record<string, boolean>>({});

  const loadDashboards = async (preferredId?: string) => {
    try {
      const list = await api.listDashboards();
      setDashboards(list);
      if (preferredId && list.some((d) => d.id === preferredId)) {
        setActiveDashId(preferredId);
      } else if (!activeDashId || !list.some((d) => d.id === activeDashId)) {
        setActiveDashId(list[0]?.id ?? '');
      }
    } catch (e) {
      notify(`Failed to load dashboards: ${e}`);
    }
  };

  useEffect(() => {
    loadDashboards();
    api.forecastCashflow(90).then(setForecastPts).catch(() => {});
    api.getInvestmentRollups().then(setRollups).catch(() => {});
  }, []);

  const activeDash = dashboards.find((d) => d.id === activeDashId) ?? dashboards[0];

  const handleCreateDashboard = async () => {
    const clean = newDashName.trim();
    if (!clean) return;
    try {
      const id = await api.upsertDashboard(null, clean, false);
      setNewDashName('');
      await loadDashboards(id);
      setEditMode(true);
      notify(`Created dashboard "${clean}".`);
    } catch (e) {
      notify(`Create dashboard failed: ${e}`);
    }
  };

  const handleDeleteDashboard = async () => {
    if (!activeDash || dashboards.length <= 1) return;
    try {
      await api.deleteDashboard(activeDash.id);
      await loadDashboards();
      notify(`Deleted dashboard "${activeDash.name}".`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleAddWidget = async () => {
    if (!activeDash) return;
    const spec = WIDGET_CATALOG.find((w) => w.type === addWidgetType) ?? WIDGET_CATALOG[0];
    try {
      await api.upsertDashboardWidget({
        id: '',
        dashboard_id: activeDash.id,
        widget_type: spec.type,
        title: addWidgetTitle.trim() || spec.label,
        col_span: addWidgetSpan,
        sort_order: activeDash.widgets.length,
        config_json: spec.defaultConfig,
      });
      setAddWidgetTitle('');
      await loadDashboards(activeDash.id);
      notify('Widget added.');
    } catch (e) {
      notify(`Add widget failed: ${e}`);
    }
  };

  const handleMoveWidget = async (idx: number, dir: -1 | 1) => {
    if (!activeDash) return;
    const swapIdx = idx + dir;
    if (swapIdx < 0 || swapIdx >= activeDash.widgets.length) return;
    const a = activeDash.widgets[idx];
    const b = activeDash.widgets[swapIdx];
    try {
      await api.upsertDashboardWidget({ ...a, sort_order: swapIdx });
      await api.upsertDashboardWidget({ ...b, sort_order: idx });
      await loadDashboards(activeDash.id);
    } catch (e) {
      notify(`Reorder failed: ${e}`);
    }
  };

  const handleToggleSpan = async (w: DashboardWidgetRecord) => {
    try {
      await api.upsertDashboardWidget({ ...w, col_span: w.col_span === 2 ? 1 : 2 });
      await loadDashboards(w.dashboard_id);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleDeleteWidget = async (w: DashboardWidgetRecord) => {
    try {
      await api.deleteDashboardWidget(w.id);
      await loadDashboards(w.dashboard_id);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleResetWidgets = async () => {
    if (!activeDash) return;
    try {
      await api.resetDashboardWidgets(activeDash.id);
      await loadDashboards(activeDash.id);
      notify('Dashboard reset to 8 default widgets.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  const saveWidgetEdit = async (w: DashboardWidgetRecord) => {
    try {
      await api.upsertDashboardWidget({ ...w, title: editTitle.trim() || w.title, config_json: editConfig });
      setEditingWidgetId(null);
      await loadDashboards(w.dashboard_id);
      notify('Widget updated.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  const renderWidgetBody = (w: DashboardWidgetRecord) => {
    let cfg: Record<string, any> = {};
    try {
      cfg = JSON.parse(w.config_json || '{}');
    } catch {
      cfg = {};
    }

    switch (w.widget_type) {
      case 'net_worth_trend': {
        const pts = summary.net_worth_history;
        if (!pts || pts.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No net worth snapshots recorded yet.</div>;
        }
        const vals = pts.flatMap((p) => [parseFloat(p.net_worth) || 0, parseFloat(p.liquid_net_worth) || 0]);
        const minV = Math.min(...vals);
        const maxV = Math.max(...vals);
        const span = Math.max(1, maxV - minV);
        const W = 720, H = 155, padL = 62, padR = 14, padT = 12, padB = 22;
        const xAt = (i: number) =>
          pts.length === 1 ? padL + (W - padL - padR) / 2 : padL + (i / (pts.length - 1)) * (W - padL - padR);
        const yAt = (v: number) => padT + (1 - (v - minV) / span) * (H - padT - padB);
        const nwPoly = pts.map((p, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(p.net_worth) || 0).toFixed(1)}`).join(' ');
        const liqPoly = pts.map((p, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(p.liquid_net_worth) || 0).toFixed(1)}`).join(' ');
        return (
          <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 155, display: 'block' }}>
            <polyline fill="none" stroke="var(--emerald)" strokeWidth="2.5" points={nwPoly} />
            <polyline fill="none" stroke="var(--sky)" strokeWidth="2" strokeDasharray="4 3" points={liqPoly} />
            <text x={padL - 6} y={padT + 8} textAnchor="end" fontSize="10" fill="var(--muted)">{fmtUsd(maxV)}</text>
            <text x={padL - 6} y={H - padB} textAnchor="end" fontSize="10" fill="var(--muted)">{fmtUsd(minV)}</text>
            <text x={padL} y={H - 6} fontSize="10" fill="var(--muted)">{pts[0].date}</text>
            <text x={W - padR} y={H - 6} textAnchor="end" fontSize="10" fill="var(--muted)">{pts[pts.length - 1].date}</text>
          </svg>
        );
      }

      case 'account_mix': {
        const rows = [
          { label: 'Liquid Cash', val: parseFloat(summary.liquid_cash) || 0, color: 'var(--sky)' },
          { label: 'Invested Portfolio', val: parseFloat(summary.invested_assets) || 0, color: 'var(--emerald)' },
          { label: 'Illiquid Assets', val: Math.max(0, parseFloat(summary.illiquid_net_worth) || 0), color: 'var(--violet)' },
          { label: 'Total Liabilities', val: Math.abs(parseFloat(summary.total_liabilities) || 0), color: 'var(--rose)' },
        ];
        const maxVal = Math.max(1, ...rows.map((r) => r.val));
        return (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
            {rows.map((r) => (
              <div key={r.label}>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, marginBottom: 3 }}>
                  <span>{r.label}</span>
                  <span className="tabular">{fmtUsd(r.val)}</span>
                </div>
                <div className="gauge-bar" style={{ height: 8 }}>
                  <div style={{ width: `${Math.min(100, (r.val / maxVal) * 100)}%`, height: '100%', background: r.color }} />
                </div>
              </div>
            ))}
          </div>
        );
      }

      case 'cashflow_forecast': {
        const pts = forecastPts.slice(0, Number(cfg.days) || 90);
        if (pts.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No cash flow forecast data yet.</div>;
        }
        const vals = pts.map((p) => parseFloat(p.projected_balance) || 0);
        const minV = Math.min(...vals);
        const maxV = Math.max(...vals);
        const span = Math.max(1, maxV - minV);
        const W = 420, H = 135, padL = 56, padR = 10, padT = 10, padB = 20;
        const xAt = (i: number) => padL + (i / Math.max(1, pts.length - 1)) * (W - padL - padR);
        const yAt = (v: number) => padT + (1 - (v - minV) / span) * (H - padT - padB);
        const poly = pts.map((p, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(p.projected_balance) || 0).toFixed(1)}`).join(' ');
        return (
          <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 135, display: 'block' }}>
            <polyline fill="none" stroke="var(--sky)" strokeWidth="2.2" points={poly} />
            <text x={padL - 4} y={padT + 8} textAnchor="end" fontSize="9" fill="var(--muted)">{fmtUsd(maxV)}</text>
            <text x={padL - 4} y={H - padB} textAnchor="end" fontSize="9" fill="var(--muted)">{fmtUsd(minV)}</text>
            <text x={padL} y={H - 5} fontSize="9" fill="var(--muted)">{pts[0].date}</text>
            <text x={W - padR} y={H - 5} textAnchor="end" fontSize="9" fill="var(--muted)">{pts[pts.length - 1].date}</text>
          </svg>
        );
      }

      case 'monthly_income_expense':
        return (
          <table>
            <tbody>
              <tr><td>Savings Rate</td><td style={{ textAlign: 'right' }} className="tabular">{summary.savings_rate_pct}%</td></tr>
              <tr><td>Emergency Runway</td><td style={{ textAlign: 'right' }} className="tabular">{summary.emergency_runway_months} mo</td></tr>
              <tr><td>Debt-to-Asset Ratio</td><td style={{ textAlign: 'right' }} className="tabular">{summary.debt_to_asset_pct}%</td></tr>
              <tr><td>YTD Realized ST Gains</td><td style={{ textAlign: 'right' }} className="tabular">{fmtUsd(summary.ytd_realized_st)}</td></tr>
              <tr><td>YTD Realized LT Gains</td><td style={{ textAlign: 'right' }} className="tabular">{fmtUsd(summary.ytd_realized_lt)}</td></tr>
            </tbody>
          </table>
        );

      case 'top_spending_categories': {
        const limit = Number(cfg.limit) || 8;
        const cats = (summary.category_breakdown || []).slice(0, limit);
        if (cats.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No category breakdown data yet.</div>;
        }
        return (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            {cats.map((c) => (
              <div key={c.category}>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12 }}>
                  <span>{c.category}</span>
                  <span className="tabular">{fmtUsd(c.amount)} ({c.pct.toFixed(1)}%)</span>
                </div>
                <div className="gauge-bar" style={{ height: 6 }}>
                  <div style={{ width: `${Math.min(100, c.pct)}%`, height: '100%', background: 'var(--amber)', borderRadius: 3 }} />
                </div>
              </div>
            ))}
          </div>
        );
      }

      case 'pinned_watchlists': {
        const pinned = spendingWatchlists.filter((x) => x.pinned);
        const list = pinned.length > 0 ? pinned : spendingWatchlists.slice(0, 5);
        if (list.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No spending watchlists configured yet.</div>;
        }
        return (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
            {list.map((wl) => {
              const spent = parseFloat(wl.spent_this_month) || 0;
              const limit = Math.max(1, parseFloat(wl.monthly_cap) || 1);
              const pct = Math.min(100, (spent / limit) * 100);
              return (
                <div key={wl.id}>
                  <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12 }}>
                    <span>{wl.name}</span>
                    <span className="tabular">{fmtUsd(spent)} / {fmtUsd(limit)}</span>
                  </div>
                  <div className="gauge-bar" style={{ height: 7 }}>
                    <div style={{ width: `${pct}%`, height: '100%', background: pct > 95 ? 'var(--rose)' : 'var(--emerald)', borderRadius: 4 }} />
                  </div>
                </div>
              );
            })}
          </div>
        );
      }

      case 'upcoming_bills': {
        const list = recurringBills.slice(0, 8);
        if (list.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No recurring bills scheduled yet.</div>;
        }
        return (
          <table>
            <thead>
              <tr><th>Bill</th><th>Next Due</th><th style={{ textAlign: 'right' }}>Amount</th></tr>
            </thead>
            <tbody>
              {list.map((b) => (
                <tr key={b.id}>
                  <td>{b.description}</td>
                  <td>{b.next_due_date}</td>
                  <td style={{ textAlign: 'right' }} className="tabular">{fmtUsd(b.amount)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        );
      }

      case 'holdings_rollup': {
        if (rollups.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No investment account rollups yet.</div>;
        }
        return (
          <table>
            <thead>
              <tr>
                <th>Account</th>
                <th style={{ textAlign: 'right' }}>Holdings</th>
                <th style={{ textAlign: 'right' }}>Market Value</th>
                <th style={{ textAlign: 'right' }}>Cost Basis</th>
                <th style={{ textAlign: 'right' }}>Unrealized Gain</th>
              </tr>
            </thead>
            <tbody>
              {rollups.slice(0, 10).map((r) => (
                <tr key={r.account_id}>
                  <td>{r.full_path}</td>
                  <td style={{ textAlign: 'right' }}>{r.holding_count}</td>
                  <td style={{ textAlign: 'right' }} className="tabular">{fmtUsd(r.market_value)}</td>
                  <td style={{ textAlign: 'right' }} className="tabular">{fmtUsd(r.cost_basis)}</td>
                  <td style={{ textAlign: 'right' }} className="tabular">{fmtUsd(r.unrealized_gain)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        );
      }

      case 'action_inbox': {
        const items = (summary.action_inbox || []).filter((a) => !dismissedMap[actionAlertKey(a)]).slice(0, 6);
        if (items.length === 0) {
          return <div style={{ fontSize: 12, color: 'var(--muted)' }}>All clear — no pending alerts.</div>;
        }
        return (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            {items.map((a, i) => (
              <div key={i} style={{ fontSize: 12, padding: '6px 8px', borderRadius: 6, border: '1px solid var(--border)' }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6 }}>
                  <b>{a.title}</b>
                  <button
                    type="button"
                    className="btn btn-sm"
                    style={{ padding: '1px 6px', fontSize: 10.5 }}
                    onClick={async () => {
                      const k = actionAlertKey(a);
                      await api.dismissActionAlert(k);
                      setDismissedMap((prev) => ({ ...prev, [k]: true }));
                      notify('Alert dismissed.');
                    }}
                  >
                    Dismiss
                  </button>
                </div>
                <div style={{ color: 'var(--muted)', fontSize: 11 }}>{a.detail}</div>
              </div>
            ))}
          </div>
        );
      }

      case 'custom_notes':
      default:
        return (
          <div style={{ fontSize: 13, whiteSpace: 'pre-wrap', color: 'var(--text)' }}>
            {cfg.text ?? 'Custom widget ready. Click Edit in Customize Layout mode to change text.'}
          </div>
        );
    }
  };

  return (
    <div style={{ marginBottom: 18 }}>
      <div className="card" style={{ marginBottom: 12, padding: '10px 14px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', alignItems: 'center' }}>
            {dashboards.map((d) => (
              <button
                key={d.id}
                className={`btn btn-sm ${activeDash?.id === d.id ? 'btn-primary' : ''}`}
                onClick={() => setActiveDashId(d.id)}
              >
                {d.name}
              </button>
            ))}
          </div>
          <div style={{ display: 'flex', gap: 6, alignItems: 'center', flexWrap: 'wrap' }}>
            <input
              value={newDashName}
              onChange={(e) => setNewDashName(e.target.value)}
              placeholder="New dashboard name..."
              style={{ width: 170, fontSize: 12 }}
            />
            <button className="btn btn-sm" onClick={handleCreateDashboard}>+ Dashboard</button>
            <button
              className={`btn btn-sm ${editMode ? 'btn-primary' : ''}`}
              onClick={() => setEditMode((v) => !v)}
            >
              {editMode ? 'Done Customizing' : 'Customize Layout'}
            </button>
          </div>
        </div>

        {editMode && activeDash && (
          <div
            style={{
              marginTop: 10,
              paddingTop: 10,
              borderTop: '1px solid var(--border)',
              display: 'flex',
              gap: 8,
              flexWrap: 'wrap',
              alignItems: 'center',
              fontSize: 12,
            }}
          >
            <select value={addWidgetType} onChange={(e) => setAddWidgetType(e.target.value)}>
              {WIDGET_CATALOG.map((w) => (
                <option key={w.type} value={w.type}>{w.label}</option>
              ))}
            </select>
            <input
              value={addWidgetTitle}
              onChange={(e) => setAddWidgetTitle(e.target.value)}
              placeholder="Custom title (optional)"
              style={{ width: 180 }}
            />
            <select value={addWidgetSpan} onChange={(e) => setAddWidgetSpan(Number(e.target.value))}>
              <option value={1}>Half Width (1-col)</option>
              <option value={2}>Full Width (2-col)</option>
            </select>
            <button className="btn btn-sm btn-primary" onClick={handleAddWidget}>+ Add Widget</button>
            <button className="btn btn-sm" onClick={handleResetWidgets}>Reset 8 Defaults</button>
            {dashboards.length > 1 && (
              <button className="btn btn-sm" onClick={handleDeleteDashboard}>Delete Dashboard</button>
            )}
          </div>
        )}
      </div>

      {activeDash && (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
            gap: 12,
          }}
        >
          {activeDash.widgets.map((w, idx) => (
            <div
              key={w.id}
              className="card"
              style={{
                gridColumn: w.col_span === 2 ? 'span 2' : 'span 1',
                margin: 0,
                minWidth: 0,
              }}
            >
              <div className="header-row" style={{ marginBottom: 8 }}>
                <h3 style={{ margin: 0, fontSize: 14 }}>{w.title}</h3>
                {editMode && (
                  <div style={{ display: 'flex', gap: 4 }}>
                    <button className="btn btn-sm" onClick={() => handleMoveWidget(idx, -1)} title="Move up">↑</button>
                    <button className="btn btn-sm" onClick={() => handleMoveWidget(idx, 1)} title="Move down">↓</button>
                    <button className="btn btn-sm" onClick={() => handleToggleSpan(w)} title="Toggle width">
                      {w.col_span === 2 ? '1-col' : '2-col'}
                    </button>
                    <button
                      className="btn btn-sm"
                      onClick={() => {
                        setEditingWidgetId(editingWidgetId === w.id ? null : w.id);
                        setEditTitle(w.title);
                        setEditConfig(w.config_json || '{}');
                      }}
                    >
                      Edit
                    </button>
                    <button className="btn btn-sm" onClick={() => handleDeleteWidget(w)}>✕</button>
                  </div>
                )}
              </div>

              {editingWidgetId === w.id && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 6, marginBottom: 10, padding: 8, border: '1px solid var(--border)', borderRadius: 6 }}>
                  <input value={editTitle} onChange={(e) => setEditTitle(e.target.value)} placeholder="Widget title" />
                  <textarea
                    rows={2}
                    value={editConfig}
                    onChange={(e) => setEditConfig(e.target.value)}
                    style={{ fontFamily: 'monospace', fontSize: 11 }}
                  />
                  <div style={{ display: 'flex', gap: 6 }}>
                    <button className="btn btn-sm btn-primary" onClick={() => saveWidgetEdit(w)}>Save</button>
                    <button className="btn btn-sm" onClick={() => setEditingWidgetId(null)}>Cancel</button>
                  </div>
                </div>
              )}

              {renderWidgetBody(w)}
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
