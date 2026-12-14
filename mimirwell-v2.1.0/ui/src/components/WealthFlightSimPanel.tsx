import React, { useEffect, useState } from 'react';
import { api, FlightSimResult, LifeEvent } from '../api';

const PRESET_EVENTS: LifeEvent[] = [
  { id: 'vacation_home', name: 'Vacation Home Purchase', start_year_offset: 3, duration_years: 20, one_time_cost: 120000, annual_income_delta: 0, annual_spending_delta: 14000, market_shock_pct: 0 },
  { id: 'sabbatical', name: 'Sabbatical Year', start_year_offset: 2, duration_years: 1, one_time_cost: 15000, annual_income_delta: -140000, annual_spending_delta: 0, market_shock_pct: 0 },
  { id: 'business_launch', name: 'Business Launch', start_year_offset: 1, duration_years: 2, one_time_cost: 50000, annual_income_delta: -60000, annual_spending_delta: 0, market_shock_pct: 0 },
  { id: 'market_crash', name: 'Market Crash (-30%)', start_year_offset: 2, duration_years: 1, one_time_cost: 0, annual_income_delta: 0, annual_spending_delta: 0, market_shock_pct: -30 },
];

export const WealthFlightSimPanel: React.FC = () => {
  const [selectedIds, setSelectedIds] = useState<string[]>(['sabbatical']);
  const [startingNw, setStartingNw] = useState(450000);
  const [annualIncome, setAnnualIncome] = useState(160000);
  const [annualSpending, setAnnualSpending] = useState(85000);
  const [result, setResult] = useState<FlightSimResult | null>(null);

  useEffect(() => {
    const events = PRESET_EVENTS.filter((e) => selectedIds.includes(e.id));
    api.simulateWealthFlight({
      current_age: 36,
      retirement_age: 62,
      horizon_years: 25,
      starting_net_worth: startingNw,
      annual_income: annualIncome,
      annual_spending: annualSpending,
      expected_return_pct: 7.0,
      volatility_pct: 14.0,
      inflation_pct: 2.5,
      fi_target_multiple: 25,
      events,
    }).then(setResult).catch(() => {});
  }, [selectedIds, startingNw, annualIncome, annualSpending]);

  const toggle = (id: string) => {
    setSelectedIds((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  const fmt = (n: number) => `$${Math.round(n).toLocaleString()}`;
  const maxVal = result ? Math.max(...result.points.map((p) => p.scenario_p90), result.baseline_terminal_p50, 1) : 1;

  return (
    <div className="bg-slate-900/70 border border-slate-800 rounded-xl p-4 space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-base font-semibold text-slate-100">Wealth Flight Simulator</h3>
          <p className="text-xs text-slate-400">Toggle life events to compare Baseline vs. P10/P50/P90 trajectory & FI date delta</p>
        </div>
        {result && (
          <div className="flex gap-3 text-xs">
            <span className="px-2.5 py-1 rounded bg-slate-800 text-slate-200">
              FI Target: <strong>{fmt(result.fi_target)}</strong>
            </span>
            <span className="px-2.5 py-1 rounded bg-indigo-950/60 border border-indigo-700/40 text-indigo-200">
              FI Delta: <strong>{result.fi_date_delta_years === null ? 'N/A' : `${result.fi_date_delta_years >= 0 ? '+' : ''}${result.fi_date_delta_years} yrs`}</strong>
            </span>
          </div>
        )}
      </div>

      <div className="grid grid-cols-3 gap-3 text-xs">
        <label className="space-y-1">
          <span className="text-slate-400">Starting Net Worth</span>
          <input type="number" value={startingNw} onChange={(e) => setStartingNw(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
        <label className="space-y-1">
          <span className="text-slate-400">Annual Income</span>
          <input type="number" value={annualIncome} onChange={(e) => setAnnualIncome(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
        <label className="space-y-1">
          <span className="text-slate-400">Annual Spending</span>
          <input type="number" value={annualSpending} onChange={(e) => setAnnualSpending(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
      </div>

      <div className="flex flex-wrap gap-2">
        {PRESET_EVENTS.map((ev) => {
          const active = selectedIds.includes(ev.id);
          return (
            <button
              key={ev.id}
              onClick={() => toggle(ev.id)}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium border transition ${
                active ? 'bg-indigo-600/30 border-indigo-500 text-indigo-100' : 'bg-slate-950 border-slate-800 text-slate-400 hover:text-slate-200'
              }`}
            >
              {ev.name}
            </button>
          );
        })}
      </div>

      {result && (
        <div className="space-y-2">
          <svg viewBox="0 0 600 160" className="w-full h-40 bg-slate-950/60 rounded-lg border border-slate-800/80">
            <polyline
              fill="none"
              stroke="#64748b"
              strokeWidth="2"
              strokeDasharray="4 4"
              points={result.points.map((p, i) => `${(i / Math.max(result.points.length - 1, 1)) * 580 + 10},${150 - (p.baseline_p50 / maxVal) * 135}`).join(' ')}
            />
            <polyline
              fill="none"
              stroke="#22c55e"
              strokeWidth="1.5"
              strokeOpacity="0.6"
              points={result.points.map((p, i) => `${(i / Math.max(result.points.length - 1, 1)) * 580 + 10},${150 - (p.scenario_p90 / maxVal) * 135}`).join(' ')}
            />
            <polyline
              fill="none"
              stroke="#818cf8"
              strokeWidth="2.5"
              points={result.points.map((p, i) => `${(i / Math.max(result.points.length - 1, 1)) * 580 + 10},${150 - (p.scenario_p50 / maxVal) * 135}`).join(' ')}
            />
            <polyline
              fill="none"
              stroke="#f59e0b"
              strokeWidth="1.5"
              strokeOpacity="0.7"
              points={result.points.map((p, i) => `${(i / Math.max(result.points.length - 1, 1)) * 580 + 10},${150 - (p.scenario_p10 / maxVal) * 135}`).join(' ')}
            />
          </svg>
          <div className="flex flex-wrap gap-4 text-xs text-slate-400">
            <span>Baseline P50: <strong className="text-slate-200">{fmt(result.baseline_terminal_p50)}</strong></span>
            <span>Scenario P10: <strong className="text-amber-400">{fmt(result.scenario_terminal_p10)}</strong></span>
            <span>Scenario P50: <strong className="text-indigo-400">{fmt(result.scenario_terminal_p50)}</strong></span>
            <span>Scenario P90: <strong className="text-emerald-400">{fmt(result.scenario_terminal_p90)}</strong></span>
          </div>
        </div>
      )}
    </div>
  );
};
