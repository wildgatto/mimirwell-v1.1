import React, { useEffect, useMemo, useState } from 'react';
import {
  api,
  getBackendStatus,
  type AccountTreeNode,
  type BackendStatus,
  type BizInvoice,
  type CashflowForecastPoint,
  type LedgerAuditEntry,
  type PropertyAsset,
  type PropertyMaintenanceLog,
  type PropertySummary,
} from '../../api';
import { StackedBarChart, type StackedBarPoint } from '../Charts';
import type { WidgetRenderProps, WidgetSpec } from './types';

function fmtUsd(n: number | string): string {
  const num = Number(n) || 0;
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: Math.abs(num) >= 1000 ? 0 : 2,
  }).format(num);
}

function todayIso(): string {
  return new Date().toISOString().slice(0, 10);
}

function daysBetween(fromIso: string, toIso: string): number {
  const a = new Date(`${fromIso.slice(0, 10)}T00:00:00Z`).getTime();
  const b = new Date(`${toIso.slice(0, 10)}T00:00:00Z`).getTime();
  if (!Number.isFinite(a) || !Number.isFinite(b)) return 0;
  return Math.round((b - a) / 86400000);
}

// ---------------------------------------------------------------------------
// 1. Cash Runway Curve (cash_runway_curve)
// ---------------------------------------------------------------------------
function CashRunwayCurveWidget({
  config,
  forecastPts,
  refreshToken,
  onNavigateHub,
}: WidgetRenderProps) {
  const days = Math.max(30, Math.min(90, Number(config.days) || 90));
  const threshold = Number(config.dangerThreshold ?? 2500);
  const [pts, setPts] = useState<CashflowForecastPoint[]>(forecastPts ?? []);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    api
      .forecastCashflow(days)
      .then((res) => {
        if (!cancelled && Array.isArray(res)) setPts(res);
      })
      .catch(() => {
        if (!cancelled) setPts(forecastPts ?? []);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [days, refreshToken, forecastPts]);

  const series = useMemo(() => {
    const sliced = pts.slice(0, Math.max(pts.length, 0));
    const vals = sliced.map((p) => Number(p.projected_balance) || 0);
    const minVal = vals.length > 0 ? Math.min(...vals, threshold) : 0;
    const maxVal = vals.length > 0 ? Math.max(...vals, threshold) : 1;
    const minIdx = vals.length > 0 ? vals.indexOf(Math.min(...vals)) : -1;
    const minPoint = minIdx >= 0 ? sliced[minIdx] : null;
    const minBalance = minIdx >= 0 ? vals[minIdx] : 0;
    return { sliced, vals, minVal, maxVal, minPoint, minBalance };
  }, [pts, threshold]);

  if (loading && series.sliced.length === 0) {
    return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Projecting {days}-day runway...</div>;
  }
  if (series.sliced.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No cashflow forecast data available yet.
      </div>
    );
  }

  const W = 560;
  const H = 170;
  const padL = 52;
  const padR = 14;
  const padT = 14;
  const padB = 26;
  const span = Math.max(1, series.maxVal - series.minVal);
  const xOf = (i: number) =>
    padL + (series.sliced.length <= 1 ? 0 : (i / (series.sliced.length - 1)) * (W - padL - padR));
  const yOf = (v: number) => padT + ((series.maxVal - v) / span) * (H - padT - padB);

  const linePath = series.sliced
    .map((p, i) => `${i === 0 ? 'M' : 'L'} ${xOf(i).toFixed(1)} ${yOf(Number(p.projected_balance) || 0).toFixed(1)}`)
    .join(' ');
  const areaPath = `${linePath} L ${xOf(series.sliced.length - 1).toFixed(1)} ${(H - padB).toFixed(1)} L ${padL} ${(H - padB).toFixed(1)} Z`;
  const threshY = yOf(threshold);
  const belowThreshold = series.minBalance < threshold;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
        <div style={{ fontSize: 12 }}>
          Min projected:{' '}
          <strong style={{ color: belowThreshold ? 'var(--crimson)' : 'var(--emerald)' }}>
            {fmtUsd(series.minBalance)}
          </strong>
          {series.minPoint ? (
            <span style={{ color: 'var(--muted)', marginLeft: 6 }}>({series.minPoint.date})</span>
          ) : null}
        </div>
        <button
          type="button"
          className="btn btn-sm btn-ghost"
          onClick={() => onNavigateHub?.('cashflow', 'forecast')}
        >
          Open {days}d Forecast →
        </button>
      </div>

      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 170, display: 'block' }}>
        <path d={areaPath} fill={belowThreshold ? 'rgba(239,68,68,0.14)' : 'rgba(16,185,129,0.14)'} />
        <path d={linePath} fill="none" stroke={belowThreshold ? '#ef4444' : '#10b981'} strokeWidth={2.2} />
        <line
          x1={padL}
          x2={W - padR}
          y1={threshY}
          y2={threshY}
          stroke="#f59e0b"
          strokeWidth={1.2}
          strokeDasharray="4 4"
        />
        <text x={padL - 6} y={threshY + 4} textAnchor="end" fontSize={10} fill="#f59e0b">
          {fmtUsd(threshold)}
        </text>
        {series.sliced.map((p, i) => {
          const delta = Number(p.delta) || 0;
          if (Math.abs(delta) < 100 || !p.note) return null;
          return (
            <circle
              key={`${p.date}-${i}`}
              cx={xOf(i)}
              cy={yOf(Number(p.projected_balance) || 0)}
              r={3}
              fill={delta >= 0 ? '#10b981' : '#ef4444'}
            >
              <title>
                {p.date}: {p.note} ({fmtUsd(delta)})
              </title>
            </circle>
          );
        })}
        <text x={padL} y={H - 6} fontSize={10} fill="var(--muted)">
          {series.sliced[0]?.date}
        </text>
        <text x={W - padR} y={H - 6} textAnchor="end" fontSize={10} fill="var(--muted)">
          {series.sliced[series.sliced.length - 1]?.date}
        </text>
      </svg>
    </div>
  );
}

// ---------------------------------------------------------------------------
// 2. Property Equity & Maintenance Pulse (property_equity_pulse)
// ---------------------------------------------------------------------------
function PropertyEquityPulseWidget({ refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [assets, setAssets] = useState<PropertyAsset[]>([]);
  const [accounts, setAccounts] = useState<AccountTreeNode[]>([]);
  const [maint, setMaint] = useState<PropertyMaintenanceLog[]>([]);
  const [summary, setSummary] = useState<PropertySummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    Promise.all([
      api.listPropertyAssets().catch(() => [] as PropertyAsset[]),
      api.getAccountTree().catch(() => [] as AccountTreeNode[]),
      api.listPropertyMaintenance(null).catch(() => [] as PropertyMaintenanceLog[]),
      api.getPropertySummary().catch(() => null),
    ])
      .then(([a, accts, m, s]) => {
        if (!cancelled) {
          setAssets(a ?? []);
          setAccounts(accts ?? []);
          setMaint(m ?? []);
          setSummary(s);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  const data = useMemo<StackedBarPoint[]>(() => {
    const acctMap = new Map(accounts.map((a) => [a.account.id, a]));
    return assets.slice(0, 6).map((p) => {
      const value = Number(p.current_value) || 0;
      const loan = p.loan_account_id ? Math.abs(Number(acctMap.get(p.loan_account_id)?.direct_balance) || 0) : 0;
      const equity = Math.max(0, value - loan);
      return {
        label: p.name.length > 14 ? `${p.name.slice(0, 13)}…` : p.name,
        values: { equity, debt: loan },
      };
    });
  }, [assets, accounts]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading property portfolio...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;
  if (assets.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No property assets tracked yet.
      </div>
    );
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      {summary && (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8 }}>
          <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '6px 8px' }}>
            <div style={{ fontSize: 10, color: 'var(--muted)' }}>Gross Value</div>
            <div style={{ fontSize: 13, fontWeight: 700 }}>{fmtUsd(summary.total_gross_value)}</div>
          </div>
          <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '6px 8px' }}>
            <div style={{ fontSize: 10, color: 'var(--muted)' }}>Net Equity</div>
            <div style={{ fontSize: 13, fontWeight: 700, color: 'var(--emerald)' }}>
              {fmtUsd(summary.total_net_equity)}
            </div>
          </div>
          <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '6px 8px' }}>
            <div style={{ fontSize: 10, color: 'var(--muted)' }}>Annual Tax/Carry</div>
            <div style={{ fontSize: 13, fontWeight: 700 }}>{fmtUsd(summary.total_annual_carrying_cost)}</div>
          </div>
        </div>
      )}

      <StackedBarChart
        data={data}
        series={[
          { key: 'equity', label: 'Equity', color: '#10b981' },
          { key: 'debt', label: 'Mortgage Debt', color: '#ef4444' },
        ]}
        orientation="horizontal"
        fmtUsd={fmtUsd}
        height={130}
      />

      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 11, color: 'var(--muted)' }}>
        <span>{maint.length} maintenance log{maint.length === 1 ? '' : 's'} tracked</span>
        <button type="button" className="btn btn-sm btn-ghost" onClick={() => onNavigateHub?.('property')}>
          Open Property Hub →
        </button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// 3. Business P&L & AR/AP Aging (business_pnl_aging)
// ---------------------------------------------------------------------------
function BusinessPnlAgingWidget({ refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [invoices, setInvoices] = useState<BizInvoice[]>([]);
  const [bills, setBills] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    Promise.all([
      api.listBizInvoices().catch(() => [] as BizInvoice[]),
      api.listBizBills().catch(() => [] as any[]),
    ])
      .then(([inv, b]) => {
        if (!cancelled) {
          setInvoices(inv ?? []);
          setBills(b ?? []);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  const aging = useMemo(() => {
    const today = todayIso();
    const bucket = (items: any[], dateKey: string, amtKey: string, paidKey: string) => {
      const out = { current: 0, d30: 0, d60: 0, d90: 0 };
      for (const item of items) {
        const status = String(item.status || '').toLowerCase();
        if (status === 'paid' || status === 'void') continue;
        const due = String(item[dateKey] || today);
        const amt = Math.max(0, (Number(item[amtKey]) || 0) - (Number(item[paidKey]) || 0));
        const overdue = daysBetween(due, today);
        if (overdue <= 0) out.current += amt;
        else if (overdue <= 30) out.d30 += amt;
        else if (overdue <= 60) out.d60 += amt;
        else out.d90 += amt;
      }
      return out;
    };
    return {
      ar: bucket(invoices, 'due_date', 'total', 'amount_paid'),
      ap: bucket(bills, 'due_date', 'amount', 'amount_paid'),
    };
  }, [invoices, bills]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading business aging...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;
  if (invoices.length === 0 && bills.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No business invoices or AP bills found. Add a business entity in Business Hub to track AR/AP aging.
      </div>
    );
  }

  const rows = [
    { label: 'Current', ar: aging.ar.current, ap: aging.ap.current },
    { label: '1–30d', ar: aging.ar.d30, ap: aging.ap.d30 },
    { label: '31–60d', ar: aging.ar.d60, ap: aging.ap.d60 },
    { label: '90+d', ar: aging.ar.d90, ap: aging.ap.d90 },
  ];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 6 }}>
        {rows.map((r) => (
          <button
            key={r.label}
            type="button"
            onClick={() => onNavigateHub?.('business', 'invoices')}
            style={{
              padding: '8px 6px',
              borderRadius: 6,
              border: '1px solid var(--border)',
              background: 'var(--surface-2)',
              color: 'inherit',
              cursor: 'pointer',
              textAlign: 'center',
            }}
          >
            <div style={{ fontSize: 10, color: 'var(--muted)' }}>{r.label}</div>
            <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--emerald)' }}>AR {fmtUsd(r.ar)}</div>
            <div style={{ fontSize: 11, color: 'var(--crimson)' }}>AP {fmtUsd(r.ap)}</div>
          </button>
        ))}
      </div>
      <div style={{ fontSize: 11, color: 'var(--muted)', display: 'flex', justifyContent: 'space-between' }}>
        <span>{invoices.length} invoice{invoices.length === 1 ? '' : 's'} · {bills.length} bill{bills.length === 1 ? '' : 's'}</span>
        <button type="button" className="btn btn-sm btn-ghost" onClick={() => onNavigateHub?.('business')}>
          Open Business Hub →
        </button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// 4. Wealth Ops & Freshness (wealth_ops_freshness)
// ---------------------------------------------------------------------------
function WealthOpsFreshnessWidget({ summary, refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [backend, setBackend] = useState<BackendStatus | null>(null);
  const [auditEntries, setAuditEntries] = useState<LedgerAuditEntry[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    Promise.all([
      getBackendStatus().catch(() => null),
      (api as any).listLedgerAuditLog
        ? (api as any).listLedgerAuditLog(50).catch(() => [] as LedgerAuditEntry[])
        : Promise.resolve([] as LedgerAuditEntry[]),
    ])
      .then(([b, logs]) => {
        if (!cancelled) {
          setBackend(b);
          setAuditEntries(Array.isArray(logs) ? logs : []);
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Checking system health...</div>;

  const engineLabel = backend?.display_label || backend?.engine || 'SQLite';
  const isConnected = backend ? backend.connected : true;
  const unrecCount = Number((summary as any)?.unreconciled_count ?? 0);
  const uncatCount = Number((summary as any)?.uncategorized_count ?? 0);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
        <span
          style={{
            fontSize: 11,
            padding: '4px 8px',
            borderRadius: 999,
            background: isConnected ? 'rgba(16,185,129,0.16)' : 'rgba(239,68,68,0.16)',
            color: isConnected ? 'var(--emerald)' : 'var(--crimson)',
            fontWeight: 600,
          }}
        >
          DB: {engineLabel} {isConnected ? '●' : '○'}
        </span>
        <span
          style={{
            fontSize: 11,
            padding: '4px 8px',
            borderRadius: 999,
            background: 'var(--surface-2)',
            color: unrecCount > 0 ? 'var(--amber)' : 'var(--emerald)',
          }}
        >
          Unreconciled: {unrecCount}
        </span>
        <span
          style={{
            fontSize: 11,
            padding: '4px 8px',
            borderRadius: 999,
            background: 'var(--surface-2)',
            color: uncatCount > 0 ? 'var(--amber)' : 'var(--emerald)',
          }}
        >
          Uncategorized: {uncatCount}
        </span>
        <span style={{ fontSize: 11, padding: '4px 8px', borderRadius: 999, background: 'var(--surface-2)', color: 'var(--muted)' }}>
          Audit entries: {auditEntries.length}
        </span>
      </div>
      {backend?.warning && (
        <div style={{ fontSize: 11, color: 'var(--amber)' }}>{backend.warning}</div>
      )}
      <div style={{ display: 'flex', justifyContent: 'flex-end' }}>
        <button type="button" className="btn btn-sm btn-ghost" onClick={() => onNavigateHub?.('vault', 'diagnostics')}>
          Open Vault Diagnostics →
        </button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Exported Phase 4 Widget Specs
// ---------------------------------------------------------------------------
export const PHASE4_WIDGET_SPECS: WidgetSpec[] = [
  {
    type: 'cash_runway_curve',
    label: 'Cash Runway Curve',
    description: 'Interactive 30/60/90-day projected cash runway with low-balance danger threshold and bill markers.',
    category: 'cashflow',
    defaultSpan: 2,
    defaultConfig: { days: 90, dangerThreshold: 2500 },
    configSchema: [
      {
        key: 'days',
        label: 'Horizon (Days)',
        type: 'select',
        options: [
          { value: 30, label: '30 Days' },
          { value: 60, label: '60 Days' },
          { value: 90, label: '90 Days' },
        ],
      },
      { key: 'dangerThreshold', label: 'Low-Balance Alert ($)', type: 'number', min: 0, step: 500 },
    ],
    hubTarget: { hub: 'cashflow', tab: 'forecast', label: 'Open Forecast' },
    render: CashRunwayCurveWidget,
  },
  {
    type: 'property_equity_pulse',
    label: 'Property Equity Pulse',
    description: 'Equity vs. mortgage debt per property asset with carrying cost and maintenance log status.',
    category: 'property_biz',
    defaultSpan: 2,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'property', label: 'Open Property Hub' },
    render: PropertyEquityPulseWidget,
  },
  {
    type: 'business_pnl_aging',
    label: 'Business P&L & AR/AP Aging',
    description: 'Current / 30 / 60 / 90+ day AR invoice and AP bill aging buckets for solo businesses.',
    category: 'property_biz',
    defaultSpan: 2,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'business', tab: 'invoices', label: 'Open Business Hub' },
    render: BusinessPnlAgingWidget,
  },
  {
    type: 'wealth_ops_freshness',
    label: 'Wealth Ops & Freshness',
    description: 'Live database backend status, unreconciled/uncategorized counts, and ledger audit activity.',
    category: 'ops_notes',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'vault', tab: 'diagnostics', label: 'Open Diagnostics' },
    render: WealthOpsFreshnessWidget,
  },
];
