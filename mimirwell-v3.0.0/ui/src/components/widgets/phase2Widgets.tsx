import React, { useEffect, useMemo, useState } from 'react';
import {
  api,
  type BudgetStatus,
  type Holding,
  type PortfolioAnalytics,
  type Transaction,
} from '../../api';
import {
  BulletPaceBar,
  CalendarHeatmapChart,
  DivergingBarChart,
  StackedBarChart,
  TreemapChart,
  type CalendarHeatmapDay,
  type DivergingBarItem,
  type StackedBarPoint,
  type TreemapTile,
} from '../Charts';
import type { WidgetRenderProps, WidgetSpec } from './types';

function fmtUsd(n: number | string): string {
  const num = Number(n) || 0;
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: Math.abs(num) >= 1000 ? 0 : 2,
  }).format(num);
}

// ---------------------------------------------------------------------------
// 1. Holdings Treemap (holdings_treemap)
// ---------------------------------------------------------------------------
function HoldingsTreemapWidget({ config, refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [holdings, setHoldings] = useState<Holding[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [metric, setMetric] = useState<'market_value' | 'cost_basis'>(
    config.metric === 'cost_basis' ? 'cost_basis' : 'market_value',
  );

  useEffect(() => {
    setMetric(config.metric === 'cost_basis' ? 'cost_basis' : 'market_value');
  }, [config.metric]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .listHoldings()
      .then((rows) => {
        if (!cancelled) setHoldings(rows ?? []);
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

  const tiles = useMemo<TreemapTile[]>(() => {
    return holdings
      .map((h) => {
        const mv = Number(h.market_value) || 0;
        const cb = Number(h.cost_basis) || 0;
        const val = metric === 'cost_basis' ? cb : mv;
        const deltaPct = cb > 0 ? ((mv - cb) / cb) * 100 : undefined;
        return {
          id: h.id || `${h.account_id}-${h.ticker}`,
          label: h.ticker,
          group: `${h.account_name || 'Portfolio'} · ${h.asset_class || 'Other'}`,
          value: val,
          deltaPct,
          subtitle: `${h.account_name} · ${h.asset_class}`,
        };
      })
      .filter((t) => t.value > 0);
  }, [holdings, metric]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading holdings treemap...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
        <div style={{ display: 'inline-flex', gap: 4 }}>
          {(['market_value', 'cost_basis'] as const).map((m) => (
            <button
              key={m}
              type="button"
              className={`btn btn-sm ${metric === m ? 'btn-primary' : 'btn-ghost'}`}
              onClick={() => setMetric(m)}
            >
              {m === 'market_value' ? 'Market Value' : 'Cost Basis'}
            </button>
          ))}
        </div>
        <span style={{ fontSize: 11, color: 'var(--muted)' }}>{tiles.length} positions</span>
      </div>
      <TreemapChart
        tiles={tiles}
        fmtUsd={fmtUsd}
        height={220}
        onTileClick={() => onNavigateHub?.('portfolio', 'holdings')}
      />
    </div>
  );
}

// ---------------------------------------------------------------------------
// 2. Spending Calendar Heatmap (spending_heatmap)
// ---------------------------------------------------------------------------
function SpendingHeatmapWidget({ config, refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [txs, setTxs] = useState<Transaction[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedDate, setSelectedDate] = useState<string | null>(null);
  const range: '3M' | '12M' = config.range === '12M' ? '12M' : '3M';

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .listTransactions(null, true, '')
      .then((rows) => {
        if (!cancelled) setTxs(rows ?? []);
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

  const { days, txByDate } = useMemo(() => {
    const map = new Map<string, { amount: number; count: number }>();
    const txMap = new Map<string, Transaction[]>();
    for (const tx of txs) {
      const date = (tx.date || '').slice(0, 10);
      if (!date) continue;
      const amt = (tx.splits || [])
        .filter((s) => Number(s.amount) > 0 && /expense|spend|food|dining|retail|util|travel|shop|gas|bill/i.test(s.account_name || ''))
        .reduce((acc, s) => acc + Number(s.amount), 0);
      const fallbackAmt = amt > 0 ? amt : Math.max(0, (tx.splits || []).filter((s) => Number(s.amount) < 0).reduce((acc, s) => acc + Math.abs(Number(s.amount)), 0));
      if (fallbackAmt <= 0) continue;
      const cur = map.get(date) ?? { amount: 0, count: 0 };
      cur.amount += fallbackAmt;
      cur.count += 1;
      map.set(date, cur);
      const list = txMap.get(date) ?? [];
      list.push(tx);
      txMap.set(date, list);
    }
    const dayArr: CalendarHeatmapDay[] = Array.from(map.entries()).map(([date, v]) => ({
      date,
      amount: v.amount,
      count: v.count,
    }));
    return { days: dayArr, txByDate: txMap };
  }, [txs]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading spending heatmap...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  const selectedTxs = selectedDate ? txByDate.get(selectedDate) ?? [] : [];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <CalendarHeatmapChart
        days={days}
        range={range}
        fmtUsd={fmtUsd}
        onDayClick={(d) => setSelectedDate((prev) => (prev === d.date ? null : d.date))}
      />
      {selectedDate && (
        <div style={{ borderTop: '1px solid var(--border)', paddingTop: 8, fontSize: 11.5 }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 4 }}>
            <strong style={{ color: 'var(--text-strong)' }}>{selectedDate} ({selectedTxs.length} transactions)</strong>
            <div style={{ display: 'flex', gap: 6 }}>
              {onNavigateHub && (
                <button type="button" className="btn btn-sm btn-ghost" onClick={() => onNavigateHub('cashflow', 'register')}>
                  Open Register
                </button>
              )}
              <button type="button" className="btn btn-sm btn-ghost" onClick={() => setSelectedDate(null)}>
                Close
              </button>
            </div>
          </div>
          {selectedTxs.length === 0 ? (
            <div style={{ color: 'var(--muted)' }}>No transactions recorded on {selectedDate}.</div>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 3, maxHeight: 110, overflowY: 'auto' }}>
              {selectedTxs.slice(0, 8).map((tx) => (
                <div key={tx.id} style={{ display: 'flex', justifyContent: 'space-between', gap: 8 }}>
                  <span style={{ color: 'var(--text-strong)' }}>{tx.description}</span>
                  <span className="tabular" style={{ color: 'var(--muted)' }}>
                    {fmtUsd((tx.splits || []).filter((s) => Number(s.amount) > 0).reduce((a, s) => a + Number(s.amount), 0))}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// 3. Allocation Drift Diverging Bar (allocation_drift)
// ---------------------------------------------------------------------------
function AllocationDriftWidget({ refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [analytics, setAnalytics] = useState<PortfolioAnalytics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .getPortfolioAnalytics()
      .then((res) => {
        if (!cancelled) setAnalytics(res);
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

  const items = useMemo<DivergingBarItem[]>(() => {
    if (!analytics) return [];
    const totalMv = Number(analytics.total_market_value) || 0;
    return (analytics.drift_rows || []).map((row) => {
      const targetVal = (row.target_pct / 100) * totalMv;
      const actualVal = Number(row.actual_value) || 0;
      const rebalanceUsd = targetVal - actualVal; // positive = Buy, negative = Sell
      return {
        label: row.asset_class,
        driftPct: row.drift_pct,
        rebalanceUsd,
        actualPct: row.actual_pct,
        targetPct: row.target_pct,
      };
    });
  }, [analytics]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading allocation drift...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  return (
    <DivergingBarChart
      items={items}
      fmtUsd={fmtUsd}
      onBarClick={() => onNavigateHub?.('portfolio', 'rebalance')}
    />
  );
}

// ---------------------------------------------------------------------------
// 4. Budget Pace Burndown (budget_pace_burndown)
// ---------------------------------------------------------------------------
function BudgetPaceBurndownWidget({ config, refreshToken }: WidgetRenderProps) {
  const [budgets, setBudgets] = useState<BudgetStatus[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const maxItems = Math.max(1, Number(config.limit) || 6);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .listBudgets()
      .then((rows) => {
        if (!cancelled) setBudgets(rows ?? []);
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

  const now = new Date();
  const daysInMonth = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
  const paceFraction = Math.max(0.05, Math.min(1, now.getDate() / daysInMonth));

  const sorted = useMemo(() => {
    return [...budgets]
      .filter((b) => Number(b.monthly_limit) > 0)
      .sort((a, b) => {
        const ra = (Number(a.actual_spent) || 0) / Math.max(1, Number(a.monthly_limit) || 1);
        const rb = (Number(b.actual_spent) || 0) / Math.max(1, Number(b.monthly_limit) || 1);
        return rb - ra;
      })
      .slice(0, maxItems);
  }, [budgets, maxItems]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading budget pace...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;
  if (sorted.length === 0) {
    return <div style={{ color: 'var(--muted)', fontSize: 12 }}>No active monthly budgets yet.</div>;
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: 'var(--muted)' }}>
        <span>Sorted by highest pace first</span>
        <span>Day {now.getDate()} of {daysInMonth} ({Math.round(paceFraction * 100)}%)</span>
      </div>
      {sorted.map((b) => (
        <BulletPaceBar
          key={b.id}
          label={b.account_name}
          actual={Number(b.actual_spent) || 0}
          limit={Number(b.monthly_limit) || 0}
          paceFraction={paceFraction}
          fmtUsd={fmtUsd}
        />
      ))}
    </div>
  );
}

// ---------------------------------------------------------------------------
// 5. Dividend Calendar (dividend_calendar)
// ---------------------------------------------------------------------------
function DividendCalendarWidget({ refreshToken }: WidgetRenderProps) {
  const [analytics, setAnalytics] = useState<PortfolioAnalytics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .getPortfolioAnalytics()
      .then((res) => {
        if (!cancelled) setAnalytics(res);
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

  const { data, upcoming } = useMemo(() => {
    const cal = analytics?.dividend_calendar ?? [];
    const currentMonthIdx = new Date().getMonth() + 1;
    const points: StackedBarPoint[] = cal.map((m) => {
      const total = Number(m.total_payout) || 0;
      const isReceived = m.month_index <= currentMonthIdx;
      return {
        label: m.month_label,
        values: {
          received: isReceived ? total : 0,
          projected: isReceived ? 0 : total,
        },
      };
    });
    const nextMonths = cal.filter((m) => m.month_index >= currentMonthIdx).slice(0, 3);
    const payouts = nextMonths.flatMap((m) =>
      (m.payouts || []).map((p) => ({
        month: m.month_label,
        ticker: p.ticker,
        amount: Number(p.amount) || 0,
        cadence: p.cadence,
      })),
    );
    return { data: points, upcoming: payouts.slice(0, 6) };
  }, [analytics]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading dividend calendar...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <StackedBarChart
        data={data}
        series={[
          { key: 'received', label: 'Received', color: '#10b981' },
          { key: 'projected', label: 'Projected', color: '#38bdf8' },
        ]}
        fmtUsd={fmtUsd}
        height={185}
      />
      {upcoming.length > 0 && (
        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', borderTop: '1px solid var(--border)', paddingTop: 8 }}>
          {upcoming.map((p, i) => (
            <span
              key={`${p.month}-${p.ticker}-${i}`}
              className="tabular"
              style={{
                fontSize: 11,
                padding: '3px 8px',
                borderRadius: 6,
                background: 'var(--surface-2)',
                border: '1px solid var(--border)',
                color: 'var(--text-strong)',
              }}
            >
              {p.month} · <strong>{p.ticker}</strong> {fmtUsd(p.amount)}
            </span>
          ))}
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// Exported Widget Specs
// ---------------------------------------------------------------------------
export const PHASE2_WIDGET_SPECS: WidgetSpec[] = [
  {
    type: 'holdings_treemap',
    label: 'Holdings Treemap',
    description: 'Squarified treemap grouped by Account & Asset Class with gain/loss coloring.',
    category: 'portfolio',
    defaultSpan: 2,
    defaultConfig: { metric: 'market_value' },
    configSchema: [
      {
        key: 'metric',
        label: 'Size By',
        type: 'select',
        options: [
          { value: 'market_value', label: 'Market Value' },
          { value: 'cost_basis', label: 'Cost Basis' },
        ],
      },
    ],
    hubTarget: { hub: 'portfolio', tab: 'holdings', label: 'Open Portfolio' },
    render: HoldingsTreemapWidget,
  },
  {
    type: 'spending_heatmap',
    label: 'Spending Heatmap',
    description: 'GitHub-style daily spend intensity calendar with inline day transaction drill-down.',
    category: 'cashflow',
    defaultSpan: 2,
    defaultConfig: { range: '3M' },
    configSchema: [
      {
        key: 'range',
        label: 'Date Range',
        type: 'select',
        options: [
          { value: '3M', label: '3 Months' },
          { value: '12M', label: '12 Months' },
        ],
      },
    ],
    hubTarget: { hub: 'cashflow', tab: 'register', label: 'Open Register' },
    render: SpendingHeatmapWidget,
  },
  {
    type: 'allocation_drift',
    label: 'Allocation Drift',
    description: 'Diverging bars comparing actual portfolio weights vs. target allocation with buy/sell hints.',
    category: 'portfolio',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'portfolio', tab: 'rebalance', label: 'Open Rebalance' },
    render: AllocationDriftWidget,
  },
  {
    type: 'budget_pace_burndown',
    label: 'Budget Pace Burndown',
    description: 'Bullet pace bars per active budget sorted by highest over-pace spend first.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: { limit: 6 },
    configSchema: [
      { key: 'limit', label: 'Max Categories', type: 'number', min: 2, max: 20, step: 1 },
    ],
    hubTarget: { hub: 'cashflow', tab: 'budgets', label: 'Open Budgets' },
    render: BudgetPaceBurndownWidget,
  },
  {
    type: 'dividend_calendar',
    label: 'Dividend Calendar',
    description: '12-month stacked received vs. projected dividend payouts with upcoming strip.',
    category: 'portfolio',
    defaultSpan: 2,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'portfolio', tab: 'dividends', label: 'Open Dividends' },
    render: DividendCalendarWidget,
  },
];
