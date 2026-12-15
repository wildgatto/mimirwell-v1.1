import React, { useEffect, useState } from 'react';
import { api, FlightSimResult, fmtUsd, LifeEvent } from '../api';

const PRESET_EVENTS: LifeEvent[] = [
  { id: 'vacation_home', name: 'Buy Vacation Home ($650k)', start_year_offset: 3, duration_years: 20, one_time_cost: 160000, annual_income_delta: 0, annual_spending_delta: 28000, market_shock_pct: 0 },
  { id: 'sabbatical', name: '1-Year Sabbatical (Zero Income)', start_year_offset: 2, duration_years: 1, one_time_cost: 0, annual_income_delta: -120000, annual_spending_delta: 0, market_shock_pct: 0 },
  { id: 'business', name: 'Launch Side Business (-$80k Y1, +$45k/yr)', start_year_offset: 1, duration_years: 10, one_time_cost: 80000, annual_income_delta: 45000, annual_spending_delta: 0, market_shock_pct: 0 },
  { id: 'crash', name: 'Severe Market Crash (-30% Year 2)', start_year_offset: 2, duration_years: 1, one_time_cost: 0, annual_income_delta: 0, annual_spending_delta: 0, market_shock_pct: -30 },
];

export function WealthFlightSimPanel() {
  const [netWorth, setNetWorth] = useState(1450000);
  const [annualIncome, setAnnualIncome] = useState(140000);
  const [annualSpending, setAnnualSpending] = useState(85000);
  const [returnPct, setReturnPct] = useState(7.0);
  const [enabledIds, setEnabledIds] = useState<Record<string, boolean>>({});
  const [res, setRes] = useState<FlightSimResult | null>(null);

  useEffect(() => {
    api
      .getFiLiveBaseline()
      .then((b) => {
        const nw = parseFloat(b.liquid_investable_net_worth) || 0;
        const sp = parseFloat(b.trailing_12m_spend) || 0;
        const inc = parseFloat(b.trailing_12m_income) || 0;
        if (nw > 0) setNetWorth(Math.round(nw));
        if (sp > 1000) setAnnualSpending(Math.round(sp));
        if (inc > 1000) setAnnualIncome(Math.round(inc));
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    api
      .simulateWealthFlight({
        current_age: 42,
        retirement_age: 60,
        horizon_years: 25,
        starting_net_worth: netWorth,
        annual_income: annualIncome,
        annual_spending: annualSpending,
        expected_return_pct: returnPct,
        volatility_pct: 14,
        inflation_pct: 2.5,
        fi_target_multiple: 25,
        events: PRESET_EVENTS.filter((e) => !!enabledIds[e.id]),
      })
      .then(setRes)
      .catch(() => {});
  }, [netWorth, annualIncome, annualSpending, returnPct, enabledIds]);

  const maxVal = res
    ? Math.max(...res.points.map((p) => Math.max(p.baseline_p50, p.scenario_p50, 1)))
    : 1;

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>Wealth Flight Simulator — Life-Event What-If Timeline</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Toggle life events to compare Baseline vs. Scenario P50 net worth trajectories (auto-seeded from live ledger).
          </div>
        </div>
        {res && (
          <div className="row" style={{ gap: 10 }}>
            <span className="badge badge-hold">Baseline FI: Yr {res.baseline_fi_year_offset ?? '25+'}</span>
            <span className={`badge ${(res.fi_date_delta_years ?? 0) <= 0 ? 'badge-buy' : 'badge-sell'}`}>
              Scenario FI: Yr {res.scenario_fi_year_offset ?? '25+'} ({(res.fi_date_delta_years ?? 0) >= 0 ? `+${res.fi_date_delta_years ?? 0}` : res.fi_date_delta_years} yrs)
            </span>
          </div>
        )}
      </div>

      <div className="form-grid" style={{ marginBottom: 12 }}>
        <label>Starting Liquid NW ($) <input type="number" className="tabular" value={netWorth} onChange={(e) => setNetWorth(Number(e.target.value))} /></label>
        <label>Annual Income ($) <input type="number" className="tabular" value={annualIncome} onChange={(e) => setAnnualIncome(Number(e.target.value))} /></label>
        <label>Annual Spending ($) <input type="number" className="tabular" value={annualSpending} onChange={(e) => setAnnualSpending(Number(e.target.value))} /></label>
        <label>Expected Return (%) <input type="number" step="0.5" className="tabular" value={returnPct} onChange={(e) => setReturnPct(Number(e.target.value))} /></label>
      </div>

      <div className="row" style={{ flexWrap: 'wrap', gap: 8, marginBottom: 14 }}>
        {PRESET_EVENTS.map((ev) => {
          const on = !!enabledIds[ev.id];
          return (
            <button
              key={ev.id}
              onClick={() => setEnabledIds((prev) => ({ ...prev, [ev.id]: !prev[ev.id] }))}
              className={`btn btn-sm ${on ? 'btn-primary' : ''}`}
            >
              {on ? '✓ ' : '+ '}{ev.name}
            </button>
          );
        })}
      </div>

      {res && (
        <div className="surface-tint" style={{ padding: 10, borderRadius: 8 }}>
          <svg viewBox="0 0 640 200" style={{ width: '100%', height: 190 }}>
            <polyline
              fill="none"
              stroke="var(--muted)"
              strokeWidth="2"
              strokeDasharray="4 4"
              points={res.points
                .map((p, i) => `${(i / (res.points.length - 1)) * 620 + 10},${185 - (p.baseline_p50 / maxVal) * 165}`)
                .join(' ')}
            />
            <polyline
              fill="none"
              stroke="var(--teal)"
              strokeWidth="3"
              points={res.points
                .map((p, i) => `${(i / (res.points.length - 1)) * 620 + 10},${185 - (p.scenario_p50 / maxVal) * 165}`)
                .join(' ')}
            />
          </svg>
          <div className="row" style={{ justifyContent: 'space-between', fontSize: 12, color: 'var(--muted)', marginTop: 6 }}>
            <span>Dashed: Baseline P50 ({fmtUsd(res.baseline_terminal_p50)})</span>
            <span style={{ color: 'var(--teal)', fontWeight: 600 }}>
              Solid: Scenario P50 ({fmtUsd(res.scenario_terminal_p50)})
            </span>
          </div>
        </div>
      )}
    </div>
  );
}
