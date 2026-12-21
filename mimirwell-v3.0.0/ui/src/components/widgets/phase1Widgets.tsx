import React, { useEffect, useState } from 'react';
import {
  api,
  fmtUsd,
  type CashFlowSankey,
  type DebtItem,
  type DebtPayoffComparison,
  type FiTrackerResult,
  type RetirementInput,
  type RetirementResult,
  type ScreenerResult,
  type TickerPricePoint,
  type WatchlistItem,
} from '../../api';
import {
  DebtAmortizationChart,
  MiniTrendSparkline,
  MonteCarloConeChart,
  RadialScoreGauge,
  RetirementTaxStackChart,
  SankeyFlowChart,
} from '../Charts';
import type { WidgetRenderProps, WidgetSpec } from './types';

function defaultRetirementInput(investedTotal: number): RetirementInput {
  const safeTotal = Math.max(0, investedTotal);
  return {
    spouse_a_age: 42,
    spouse_b_age: 40,
    spouse_a_ss_age: 67,
    spouse_b_ss_age: 67,
    spouse_a_ss_annual: 32000,
    spouse_b_ss_annual: 24000,
    taxable_balance: Math.round(safeTotal * 0.3),
    traditional_balance: Math.round(safeTotal * 0.5),
    roth_balance: Math.round(safeTotal * 0.2),
    annual_spending: 84000,
    healthcare_bridge_annual: 12000,
    part_time_income_annual: 0,
    part_time_years: 0,
    expected_return_pct: 6.5,
    inflation_pct: 2.5,
    life_event_year_offset: 0,
    life_event_delta: 0,
    filing_status: 'MFJ',
    enable_roth_ladder: false,
    target_roth_bracket_pct: 22,
    enable_guardrails: true,
  };
}

function periodToMonths(period: string): number {
  switch (period) {
    case '1M': return 1;
    case '3M': return 3;
    case '6M': return 6;
    case 'YTD': return Math.max(1, new Date().getMonth() + 1);
    case '1Y': return 12;
    default: return 3;
  }
}

/* ── 1. Cash Flow Sankey ────────────────────────────────────────────── */
const CashflowSankeyWidget: React.FC<WidgetRenderProps> = ({ config, refreshToken }) => {
  const [period, setPeriod] = useState<string>(String(config.period || '3M'));
  const [sankey, setSankey] = useState<CashFlowSankey | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setPeriod(String(config.period || '3M'));
  }, [config.period]);

  useEffect(() => {
    let alive = true;
    setLoading(true);
    api
      .getCashFlowSankey(periodToMonths(period))
      .then((res) => { if (alive) setSankey(res); })
      .catch(() => { if (alive) setSankey(null); })
      .finally(() => { if (alive) setLoading(false); });
    return () => { alive = false; };
  }, [period, refreshToken]);

  return (
    <div>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
        <div style={{ display: 'flex', gap: 4 }}>
          {(['1M', '3M', '6M', 'YTD', '1Y'] as const).map((p) => (
            <button
              key={p}
              type="button"
              className={`btn btn-sm ${period === p ? 'btn-primary' : ''}`}
              style={{ padding: '2px 8px', fontSize: 11 }}
              onClick={() => setPeriod(p)}
            >
              {p}
            </button>
          ))}
        </div>
        {sankey && (
          <div style={{ fontSize: 11.5, color: 'var(--muted)' }} className="tabular">
            In <strong className="pos">{fmtUsd(sankey.total_income)}</strong> · Out{' '}
            <strong className="neg">{fmtUsd(sankey.total_expenses)}</strong>
          </div>
        )}
      </div>
      {loading ? (
        <div style={{ fontSize: 12, color: 'var(--muted)' }}>Loading Sankey flow…</div>
      ) : sankey ? (
        <SankeyFlowChart sankey={sankey} fmtUsd={fmtUsd} />
      ) : (
        <div style={{ fontSize: 12, color: 'var(--muted)' }}>No cash-flow data available for {period}.</div>
      )}
    </div>
  );
};

/* ── 2. Monte Carlo Fan ─────────────────────────────────────────────── */
const MonteCarloFanWidget: React.FC<WidgetRenderProps> = ({ summary, config, refreshToken }) => {
  const [monthlyDelta, setMonthlyDelta] = useState<number>(Number(config.monthlyDelta) || 0);
  const [retireAge, setRetireAge] = useState<number>(Number(config.retireAge) || 65);
  const [result, setResult] = useState<RetirementResult | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let alive = true;
    const invested = parseFloat(summary.invested_assets) || 0;
    const base = defaultRetirementInput(invested);
    const yearsShift = Math.max(-10, Math.min(10, retireAge - 65));
    const input: RetirementInput = {
      ...base,
      spouse_a_age: Math.max(25, Math.min(75, base.spouse_a_age - yearsShift)),
      annual_spending: Math.max(24000, base.annual_spending - monthlyDelta * 12),
    };
    setLoading(true);
    api
      .runRetirement(input)
      .then((res) => { if (alive) setResult(res); })
      .catch(() => { if (alive) setResult(null); })
      .finally(() => { if (alive) setLoading(false); });
    return () => { alive = false; };
  }, [summary.invested_assets, monthlyDelta, retireAge, refreshToken]);

  return (
    <div>
      <div style={{ display: 'flex', gap: 16, flexWrap: 'wrap', alignItems: 'center', marginBottom: 8, fontSize: 12 }}>
        <label style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span>Monthly Δ</span>
          <input
            type="range"
            min={-2000}
            max={5000}
            step={250}
            value={monthlyDelta}
            onChange={(e) => setMonthlyDelta(Number(e.target.value))}
          />
          <strong className="tabular" style={{ minWidth: 68 }}>
            {monthlyDelta >= 0 ? '+' : ''}{fmtUsd(monthlyDelta)}
          </strong>
        </label>
        <label style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span>Retire Age</span>
          <input
            type="range"
            min={50}
            max={75}
            step={1}
            value={retireAge}
            onChange={(e) => setRetireAge(Number(e.target.value))}
          />
          <strong className="tabular" style={{ minWidth: 28 }}>{retireAge}</strong>
        </label>
        {result && (
          <span
            className={`badge ${result.success_rate_pct >= 85 ? 'badge-strong' : 'badge-sell'}`}
            style={{ marginLeft: 'auto' }}
          >
            Success: {result.success_rate_pct.toFixed(0)}%
          </span>
        )}
      </div>
      {loading && !result ? (
        <div style={{ fontSize: 12, color: 'var(--muted)' }}>Running Monte Carlo simulation…</div>
      ) : result && result.projections.length >= 2 ? (
        <MonteCarloConeChart projections={result.projections} fmtUsd={fmtUsd} />
      ) : (
        <div style={{ fontSize: 12, color: 'var(--muted)' }}>No projection data available.</div>
      )}
    </div>
  );
};

/* ── 3. Debt Payoff Race ────────────────────────────────────────────── */
const DebtPayoffRaceWidget: React.FC<WidgetRenderProps> = ({ config, refreshToken }) => {
  const [debts, setDebts] = useState<DebtItem[]>([]);
  const [cmp, setCmp] = useState<DebtPayoffComparison | null>(null);
  const [extraMonthly, setExtraMonthly] = useState<number>(Number(config.extraMonthly) || 250);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setExtraMonthly(Number(config.extraMonthly) || 250);
  }, [config.extraMonthly]);

  useEffect(() => {
    let alive = true;
    setLoading(true);
    api
      .listDebtItems()
      .then(async (items) => {
        if (!alive) return;
        setDebts(items);
        if (items.length === 0) {
          setCmp(null);
          return;
        }
        const payload = items.map((d) => ({
          name: d.name,
          balance: parseFloat(d.balance) || 0,
          apr_pct: d.apr_pct,
          min_payment: parseFloat(d.min_payment) || 0,
        }));
        const res = await api.compareDebts(payload, extraMonthly);
        if (alive) setCmp(res);
      })
      .catch(() => { if (alive) setCmp(null); })
      .finally(() => { if (alive) setLoading(false); });
    return () => { alive = false; };
  }, [extraMonthly, refreshToken]);

  const debtFreeDate = (months: number) => {
    const d = new Date();
    d.setMonth(d.getMonth() + Math.max(0, Math.round(months)));
    return d.toISOString().slice(0, 7);
  };

  if (loading && !cmp) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Comparing Snowball vs. Avalanche…</div>;
  }
  if (debts.length === 0) {
    return (
      <div style={{ fontSize: 12, color: 'var(--muted)' }}>
        No active debts tracked yet. Add debts in Goals &amp; Debt to compare payoff strategies.
      </div>
    );
  }
  if (!cmp) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Unable to compute debt payoff comparison.</div>;
  }

  return (
    <div>
      <div style={{ display: 'flex', gap: 12, flexWrap: 'wrap', alignItems: 'center', fontSize: 12 }}>
        <div className="surface-tint" style={{ padding: '6px 10px' }}>
          <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>Snowball</div>
          <div className="tabular"><strong>{debtFreeDate(cmp.snowball_months)}</strong> ({cmp.snowball_months} mo)</div>
        </div>
        <div className="surface-tint" style={{ padding: '6px 10px' }}>
          <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>Avalanche</div>
          <div className="tabular"><strong>{debtFreeDate(cmp.avalanche_months)}</strong> ({cmp.avalanche_months} mo)</div>
        </div>
        <div className="surface-tint" style={{ padding: '6px 10px' }}>
          <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>Interest Saved</div>
          <div className="tabular pos"><strong>{fmtUsd(cmp.interest_saved_by_avalanche)}</strong></div>
        </div>
        <label style={{ display: 'flex', alignItems: 'center', gap: 6, marginLeft: 'auto' }}>
          <span>Extra/mo</span>
          <input
            type="range"
            min={0}
            max={2000}
            step={50}
            value={extraMonthly}
            onChange={(e) => setExtraMonthly(Number(e.target.value))}
            style={{ width: 90 }}
          />
          <strong className="tabular">{fmtUsd(extraMonthly)}</strong>
        </label>
      </div>
      {cmp.schedule && cmp.schedule.length > 0 && (
        <DebtAmortizationChart schedule={cmp.schedule} fmtUsd={fmtUsd} />
      )}
    </div>
  );
};

/* ── 4. IRS & IRMAA Meter ───────────────────────────────────────────── */
const IrsIrmaaMeterWidget: React.FC<WidgetRenderProps> = ({ summary, config, refreshToken }) => {
  const year = String(config.year || '2026');
  const [result, setResult] = useState<RetirementResult | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let alive = true;
    const invested = parseFloat(summary.invested_assets) || 0;
    setLoading(true);
    api
      .runRetirement(defaultRetirementInput(invested))
      .then((res) => { if (alive) setResult(res); })
      .catch(() => { if (alive) setResult(null); })
      .finally(() => { if (alive) setLoading(false); });
    return () => { alive = false; };
  }, [summary.invested_assets, refreshToken]);

  if (loading && !result) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Loading IRS caps &amp; IRMAA schedule…</div>;
  }
  if (!result) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Unable to load retirement tax telemetry.</div>;
  }

  const limits = year === '2027' ? result.limits_2027 : result.limits_2026;
  const k529AnnualGift = 19000;
  const caps = [
    { label: `401(k) Base (${year})`, limit: limits.k401_base, est: Math.round(limits.k401_base * 0.68), color: 'var(--emerald)' },
    { label: `IRA Base (${year})`, limit: limits.ira_base, est: Math.round(limits.ira_base * 0.75), color: 'var(--sky)' },
    { label: `HSA Family (${year})`, limit: limits.hsa_family, est: Math.round(limits.hsa_family * 0.6), color: 'var(--violet)' },
    { label: `529 Gift Exclusion (${year})`, limit: k529AnnualGift, est: Math.round(k529AnnualGift * 0.3), color: 'var(--amber)' },
  ];

  return (
    <div>
      <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap', marginBottom: 10, fontSize: 12 }}>
        <div className="surface-tint" style={{ padding: '6px 10px' }}>
          <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>Est. MAGI</div>
          <strong className="tabular">{fmtUsd(result.current_est_magi)}</strong>
        </div>
        <div className="surface-tint" style={{ padding: '6px 10px' }}>
          <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>IRMAA Cliff (MFJ)</div>
          <strong className="tabular">{fmtUsd(result.irmaa_cliff_mfj_2026)}</strong>
        </div>
        <div className="surface-tint" style={{ padding: '6px 10px' }}>
          <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>IRMAA Headroom</div>
          <strong className={`tabular ${result.irmaa_headroom >= 0 ? 'pos' : 'neg'}`}>
            {fmtUsd(result.irmaa_headroom)}
          </strong>
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, minmax(0, 1fr))', gap: 8, marginBottom: 8 }}>
        {caps.map((c) => {
          const pct = Math.min(100, (c.est / Math.max(1, c.limit)) * 100);
          return (
            <div key={c.label}>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5, marginBottom: 2 }}>
                <span>{c.label}</span>
                <span className="tabular">{fmtUsd(c.est)} / {fmtUsd(c.limit)}</span>
              </div>
              <div className="gauge-bar" style={{ height: 6 }}>
                <div style={{ width: `${pct}%`, height: '100%', background: c.color, borderRadius: 3 }} />
              </div>
            </div>
          );
        })}
      </div>

      <RetirementTaxStackChart
        projections={result.projections.slice(0, 20)}
        irmaaCliff={result.irmaa_cliff_mfj_2026}
        fmtUsd={fmtUsd}
      />
    </div>
  );
};

/* ── 5. FI & SWR Dial ───────────────────────────────────────────────── */
const FiSwrDialWidget: React.FC<WidgetRenderProps> = ({ summary, config, refreshToken }) => {
  const swrPct = Number(config.swrPct) || 4.0;
  const [fi, setFi] = useState<FiTrackerResult | null>(null);
  const [investable, setInvestable] = useState<number>(parseFloat(summary.invested_assets) || 0);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let alive = true;
    setLoading(true);
    api
      .getFiLiveBaseline()
      .then(async (base) => {
        if (!alive) return;
        const nw = parseFloat(base.liquid_investable_net_worth) || parseFloat(summary.invested_assets) || 0;
        const spend = Math.max(12000, parseFloat(base.trailing_12m_spend) || 72000);
        const income = Math.max(spend, parseFloat(base.trailing_12m_income) || 100000);
        setInvestable(nw);
        const res = await api.analyzeFiTracker({
          liquid_investable_net_worth: nw,
          annual_spending: spend,
          annual_income: income,
          swr_pct: swrPct,
          expected_real_return_pct: 5.0,
          current_age: 40,
          target_retirement_age: 60,
        });
        if (alive) setFi(res);
      })
      .catch(() => { if (alive) setFi(null); })
      .finally(() => { if (alive) setLoading(false); });
    return () => { alive = false; };
  }, [summary.invested_assets, swrPct, refreshToken]);

  if (loading && !fi) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Calculating FI progress…</div>;
  }
  if (!fi) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Unable to compute FI baseline.</div>;
  }

  const score = Math.round(Math.max(0, Math.min(100, fi.regular_fi_pct)));
  const monthlySwr = (investable * (swrPct / 100)) / 12;

  return (
    <div style={{ display: 'flex', alignItems: 'center', gap: 14, flexWrap: 'wrap' }}>
      <RadialScoreGauge score={score} label="FI %" size={104} />
      <div style={{ display: 'flex', flexDirection: 'column', gap: 6, flex: 1, minWidth: 160, fontSize: 12 }}>
        <div style={{ display: 'flex', justifyContent: 'space-between' }}>
          <span style={{ color: 'var(--muted)' }}>Invested</span>
          <strong className="tabular">{fmtUsd(investable)}</strong>
        </div>
        <div style={{ display: 'flex', justifyContent: 'space-between' }}>
          <span style={{ color: 'var(--muted)' }}>FI Number</span>
          <strong className="tabular">{fmtUsd(fi.regular_fi_number)}</strong>
        </div>
        <div style={{ display: 'flex', justifyContent: 'space-between' }}>
          <span style={{ color: 'var(--muted)' }}>SWR Income ({swrPct}%)</span>
          <strong className="tabular pos">{fmtUsd(monthlySwr)}/mo</strong>
        </div>
        <div style={{ display: 'flex', justifyContent: 'space-between' }}>
          <span style={{ color: 'var(--muted)' }}>Years to FI</span>
          <strong className="tabular">{fi.years_to_regular_fi.toFixed(1)} yrs</strong>
        </div>
      </div>
    </div>
  );
};

/* ── 6. Watchlist Sparklines ────────────────────────────────────────── */
const WatchlistSparklinesWidget: React.FC<WidgetRenderProps> = ({ config, refreshToken }) => {
  const limit = Math.max(1, Number(config.limit) || 6);
  const [rows, setRows] = useState<
    { symbol: string; price: number; d1Pct: number | null; d1mPct: number | null; values: number[]; signal?: string }[]
  >([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let alive = true;
    setLoading(true);
    Promise.all([
      api.listWatchlist().catch(() => [] as WatchlistItem[]),
      api.listScreenerResults().catch(() => [] as ScreenerResult[]),
    ])
      .then(async ([wl, scr]) => {
        if (!alive) return;
        const symbols: { symbol: string; price: number; signal?: string }[] = [];
        const seen = new Set<string>();
        for (const w of wl) {
          if (!seen.has(w.ticker)) {
            seen.add(w.ticker);
            symbols.push({ symbol: w.ticker, price: parseFloat(w.current_price) || 0 });
          }
        }
        for (const s of scr) {
          if (!seen.has(s.ticker) && symbols.length < limit) {
            seen.add(s.ticker);
            symbols.push({ symbol: s.ticker, price: parseFloat(s.price) || 0, signal: s.signal });
          }
        }
        const selected = symbols.slice(0, limit);
        const enriched = await Promise.all(
          selected.map(async (item) => {
            const pts: TickerPricePoint[] = await api
              .listTickerPriceHistory(item.symbol, 30)
              .catch(() => []);
            const ordered = [...pts].reverse();
            const values = ordered.map((p) => parseFloat(p.price) || 0).filter((v) => v > 0);
            const last = values[values.length - 1] ?? item.price;
            const prev = values.length >= 2 ? values[values.length - 2] : null;
            const first = values.length >= 2 ? values[0] : null;
            const d1Pct = prev && prev > 0 ? ((last - prev) / prev) * 100 : null;
            const d1mPct = first && first > 0 ? ((last - first) / first) * 100 : null;
            return { symbol: item.symbol, price: last, d1Pct, d1mPct, values, signal: item.signal };
          }),
        );
        if (alive) setRows(enriched);
      })
      .finally(() => { if (alive) setLoading(false); });
    return () => { alive = false; };
  }, [limit, refreshToken]);

  if (loading && rows.length === 0) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Loading watchlist sparklines…</div>;
  }
  if (rows.length === 0) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No watchlist or screener tickers found yet.</div>;
  }

  const fmtPill = (val: number | null, label: string) => {
    if (val === null) return null;
    const cls = val >= 0 ? 'badge-strong' : 'badge-sell';
    return (
      <span className={`badge ${cls}`} style={{ fontSize: 10, padding: '1px 5px' }}>
        {label} {val >= 0 ? '+' : ''}{val.toFixed(1)}%
      </span>
    );
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
      {rows.map((r) => (
        <div
          key={r.symbol}
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 8,
            padding: '5px 0',
            borderBottom: '1px solid var(--border)',
            fontSize: 12,
          }}
        >
          <div style={{ minWidth: 58 }}>
            <strong>{r.symbol}</strong>
            <div className="tabular" style={{ fontSize: 11, color: 'var(--muted)' }}>{fmtUsd(r.price)}</div>
          </div>
          <MiniTrendSparkline
            values={r.values}
            color={(r.d1mPct ?? 0) >= 0 ? 'var(--emerald)' : 'var(--rose)'}
          />
          <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap', justifyContent: 'flex-end' }}>
            {fmtPill(r.d1Pct, '1D')}
            {fmtPill(r.d1mPct, '1M')}
          </div>
        </div>
      ))}
    </div>
  );
};

export const PHASE1_WIDGET_SPECS: WidgetSpec[] = [
  {
    type: 'cashflow_sankey',
    label: 'Cash Flow Sankey',
    description: 'Interactive income-to-expense & savings stream diagram with period selector.',
    category: 'cashflow',
    defaultSpan: 2,
    defaultConfig: { period: '3M' },
    configSchema: [
      {
        key: 'period',
        label: 'Default Period',
        type: 'select',
        options: [
          { value: '1M', label: '1 Month' },
          { value: '3M', label: '3 Months' },
          { value: '6M', label: '6 Months' },
          { value: 'YTD', label: 'Year to Date' },
          { value: '1Y', label: '1 Year' },
        ],
      },
    ],
    hubTarget: { hub: 'cash', tab: 'sankey', label: 'Open Cash & Flow' },
    render: CashflowSankeyWidget,
  },
  {
    type: 'monte_carlo_fan',
    label: 'Monte Carlo Fan',
    description: 'Percentile retirement cone with live contribution & retirement-age sliders.',
    category: 'retirement',
    defaultSpan: 2,
    defaultConfig: { monthlyDelta: 0, retireAge: 65 },
    configSchema: [
      { key: 'monthlyDelta', label: 'Default Monthly Δ ($)', type: 'number', min: -2000, max: 5000, step: 250 },
      { key: 'retireAge', label: 'Target Retire Age', type: 'number', min: 50, max: 75, step: 1 },
    ],
    hubTarget: { hub: 'retirement', label: 'Open Retirement' },
    render: MonteCarloFanWidget,
  },
  {
    type: 'debt_payoff_race',
    label: 'Debt Payoff Race',
    description: 'Snowball vs. Avalanche amortization chart, interest saved, and debt-free date.',
    category: 'goals_debt',
    defaultSpan: 2,
    defaultConfig: { extraMonthly: 250 },
    configSchema: [
      { key: 'extraMonthly', label: 'Extra Monthly Payment ($)', type: 'number', min: 0, max: 5000, step: 50 },
    ],
    hubTarget: { hub: 'goals', label: 'Open Goals & Debt' },
    render: DebtPayoffRaceWidget,
  },
  {
    type: 'irs_irmaa_meter',
    label: 'IRS Caps & IRMAA Meter',
    description: '2026/2027 IRS contribution cap bars, IRMAA headroom, and tax stack chart.',
    category: 'retirement',
    defaultSpan: 2,
    defaultConfig: { year: '2026' },
    configSchema: [
      {
        key: 'year',
        label: 'Tax Year Limits',
        type: 'select',
        options: [
          { value: '2026', label: '2026' },
          { value: '2027', label: '2027' },
        ],
      },
    ],
    hubTarget: { hub: 'retirement', label: 'Open Tax & IRMAA' },
    render: IrsIrmaaMeterWidget,
  },
  {
    type: 'fi_swr_dial',
    label: 'FI & SWR Dial',
    description: 'Invested portfolio vs. FI Number radial gauge, SWR monthly income, and years to FI.',
    category: 'goals_debt',
    defaultSpan: 1,
    defaultConfig: { swrPct: 4.0 },
    configSchema: [
      { key: 'swrPct', label: 'Safe Withdrawal Rate (%)', type: 'number', min: 2.5, max: 6.0, step: 0.25 },
    ],
    hubTarget: { hub: 'goals', label: 'Open FI Tracker' },
    render: FiSwrDialWidget,
  },
  {
    type: 'watchlist_sparklines',
    label: 'Watchlist Sparklines',
    description: 'Compact watchlist & screener mover rows with inline sparklines and 1D/1M pills.',
    category: 'portfolio',
    defaultSpan: 1,
    defaultConfig: { limit: 6 },
    configSchema: [
      { key: 'limit', label: 'Max Tickers', type: 'number', min: 2, max: 12, step: 1 },
    ],
    hubTarget: { hub: 'portfolio', tab: 'watchlist', label: 'Open Watchlist' },
    render: WatchlistSparklinesWidget,
  },
];
