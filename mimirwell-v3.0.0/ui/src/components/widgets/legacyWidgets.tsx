import React, { useState } from 'react';
import { actionAlertKey, api, fmtUsd } from '../../api';
import type { WidgetRenderProps, WidgetSpec } from './types';

const NetWorthTrendWidget: React.FC<WidgetRenderProps> = ({ summary }) => {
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
};

const AccountMixWidget: React.FC<WidgetRenderProps> = ({ summary }) => {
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
};

const CashflowForecastWidget: React.FC<WidgetRenderProps> = ({ forecastPts, config }) => {
  const days = Number(config.days) || 90;
  const pts = forecastPts.slice(0, days);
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
};

const KeyWealthRatiosWidget: React.FC<WidgetRenderProps> = ({ summary }) => (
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

const TopSpendingCategoriesWidget: React.FC<WidgetRenderProps> = ({ summary, config }) => {
  const limit = Number(config.limit) || 8;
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
};

const PinnedWatchlistsWidget: React.FC<WidgetRenderProps> = ({ spendingWatchlists }) => {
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
};

const UpcomingBillsWidget: React.FC<WidgetRenderProps> = ({ recurringBills, config }) => {
  const days = Math.max(1, Number(config.days) || 30);
  const now = new Date();
  now.setHours(0, 0, 0, 0);
  const cutoff = new Date(now.getTime() + days * 86_400_000);
  const list = recurringBills
    .filter((b) => {
      const due = new Date(`${b.next_due_date}T00:00:00`);
      if (Number.isNaN(due.getTime())) return true;
      return due <= cutoff;
    })
    .slice(0, 8);
  if (list.length === 0) {
    return (
      <div style={{ fontSize: 12, color: 'var(--muted)' }}>
        No recurring bills due within the next {days} days.
      </div>
    );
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
};

const HoldingsRollupWidget: React.FC<WidgetRenderProps> = ({ rollups }) => {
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
};

const ActionInboxWidget: React.FC<WidgetRenderProps> = ({ summary, notify }) => {
  const [dismissedMap, setDismissedMap] = useState<Record<string, boolean>>({});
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
};

const CustomNotesWidget: React.FC<WidgetRenderProps> = ({ config }) => (
  <div style={{ fontSize: 13, whiteSpace: 'pre-wrap', color: 'var(--text)' }}>
    {config.text ?? 'Custom widget ready. Click Edit in Customize Layout mode to change text.'}
  </div>
);

export const LEGACY_WIDGET_SPECS: WidgetSpec[] = [
  {
    type: 'net_worth_trend',
    label: 'Net Worth Trend (Line Chart)',
    description: 'Historical net worth and liquid net worth line chart.',
    category: 'cashflow',
    defaultSpan: 2,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'command', label: 'Command Center' },
    render: NetWorthTrendWidget,
  },
  {
    type: 'account_mix',
    label: 'Asset & Liability Mix (Bar Chart)',
    description: 'Breakdown of cash, investments, illiquid assets, and liabilities.',
    category: 'portfolio',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    render: AccountMixWidget,
  },
  {
    type: 'cashflow_forecast',
    label: 'Cash Flow Forecast (Line Chart)',
    description: 'Projected checking/cash balance over the next 30–90 days.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: { days: 90 },
    configSchema: [
      { key: 'days', label: 'Forecast Days', type: 'number', min: 14, max: 90, step: 7 },
    ],
    hubTarget: { hub: 'cash', tab: 'forecast', label: 'Open Forecast' },
    render: CashflowForecastWidget,
  },
  {
    type: 'monthly_income_expense',
    label: 'Key Wealth Ratios (KPI Table)',
    description: 'Savings rate, runway, debt-to-asset ratio, and YTD realized gains.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    render: KeyWealthRatiosWidget,
  },
  {
    type: 'top_spending_categories',
    label: 'Top Spending Categories (Bars & Table)',
    description: 'Top expense categories with share percentages.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: { limit: 8 },
    configSchema: [
      { key: 'limit', label: 'Max Categories', type: 'number', min: 3, max: 20, step: 1 },
    ],
    hubTarget: { hub: 'cash', tab: 'insights', label: 'Spending Insights' },
    render: TopSpendingCategoriesWidget,
  },
  {
    type: 'pinned_watchlists',
    label: 'Pinned Spending Watchlists (Progress)',
    description: 'Monthly cap progress bars for pinned spending watchlists.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'cash', tab: 'watchlists', label: 'Watchlists' },
    render: PinnedWatchlistsWidget,
  },
  {
    type: 'upcoming_bills',
    label: 'Upcoming Recurring Bills (Table)',
    description: 'Scheduled recurring bills filtered by days ahead.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: { days: 30 },
    configSchema: [
      { key: 'days', label: 'Days Ahead', type: 'number', min: 7, max: 365, step: 7 },
    ],
    hubTarget: { hub: 'cash', tab: 'forecast', label: 'Bills & Forecast' },
    render: UpcomingBillsWidget,
  },
  {
    type: 'holdings_rollup',
    label: 'Portfolio Holdings Rollup (Table)',
    description: 'Account-level market value, cost basis, and unrealized gain.',
    category: 'portfolio',
    defaultSpan: 2,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'portfolio', tab: 'holdings', label: 'Holdings' },
    render: HoldingsRollupWidget,
  },
  {
    type: 'action_inbox',
    label: 'Action Inbox & Alerts (List)',
    description: 'Pending alerts with inline dismiss actions.',
    category: 'ops_notes',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    render: ActionInboxWidget,
  },
  {
    type: 'custom_notes',
    label: 'Custom Note / Metric Card',
    description: 'Freeform note, target, or reminder card.',
    category: 'ops_notes',
    defaultSpan: 1,
    defaultConfig: { text: 'Add your custom dashboard note or target here.' },
    configSchema: [
      { key: 'text', label: 'Note Text', type: 'text', placeholder: 'Add your note...' },
    ],
    render: CustomNotesWidget,
  },
];
