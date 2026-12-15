import React, { useEffect, useState } from 'react';
import { api, FiLiveBaseline, FiTrackerResult, fmtUsd } from '../api';

export function FiTrackerPanel() {
  const [baseline, setBaseline] = useState<FiLiveBaseline | null>(null);
  const [result, setResult] = useState<FiTrackerResult | null>(null);

  const [liquidNw, setLiquidNw] = useState('500000');
  const [annualSpend, setAnnualSpend] = useState('80000');
  const [annualIncome, setAnnualIncome] = useState('140000');
  const [swrPct, setSwrPct] = useState('4.0');
  const [realRetPct, setRealRetPct] = useState('5.5');
  const [currentAge, setCurrentAge] = useState('42');
  const [targetAge, setTargetAge] = useState('60');

  useEffect(() => {
    api
      .getFiLiveBaseline()
      .then((b) => {
        setBaseline(b);
        const nw = parseFloat(b.liquid_investable_net_worth) || 0;
        const sp = parseFloat(b.trailing_12m_spend) || 0;
        const inc = parseFloat(b.trailing_12m_income) || 0;
        if (nw > 0) setLiquidNw(String(nw));
        if (sp > 1000) setAnnualSpend(String(sp));
        if (inc > 1000) setAnnualIncome(String(inc));
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    api
      .analyzeFiTracker({
        liquid_investable_net_worth: parseFloat(liquidNw) || 0,
        annual_spending: parseFloat(annualSpend) || 1000,
        annual_income: parseFloat(annualIncome) || 1000,
        swr_pct: parseFloat(swrPct) || 4.0,
        expected_real_return_pct: parseFloat(realRetPct) || 5.5,
        current_age: parseInt(currentAge, 10) || 42,
        target_retirement_age: parseInt(targetAge, 10) || 60,
      })
      .then(setResult)
      .catch(() => {});
  }, [liquidNw, annualSpend, annualIncome, swrPct, realRetPct, currentAge, targetAge]);

  const bar = (pct: number, color: string) => (
    <div style={{ height: 8, background: 'var(--border)', borderRadius: 4, overflow: 'hidden', marginTop: 6 }}>
      <div style={{ width: `${Math.min(100, Math.max(0, pct))}%`, height: '100%', background: color }} />
    </div>
  );

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>Financial Independence (FI) &amp; Coast-FI Live Milestone Tracker</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Live-seeded from trailing 12-month ledger spending, income, and liquid investable net worth.
            {baseline && ` (Live 12m Spend: ${fmtUsd(baseline.trailing_12m_spend)} · Liquid NW: ${fmtUsd(baseline.liquid_investable_net_worth)})`}
          </div>
        </div>
      </div>

      <div className="form-grid" style={{ marginBottom: 12 }}>
        <label>Liquid Investable NW ($) <input className="tabular" value={liquidNw} onChange={(e) => setLiquidNw(e.target.value)} /></label>
        <label>Annual Spending ($) <input className="tabular" value={annualSpend} onChange={(e) => setAnnualSpend(e.target.value)} /></label>
        <label>Annual Income ($) <input className="tabular" value={annualIncome} onChange={(e) => setAnnualIncome(e.target.value)} /></label>
        <label>
          SWR (%)
          <select value={swrPct} onChange={(e) => setSwrPct(e.target.value)}>
            <option value="3.25">3.25% (Ultra-Safe)</option>
            <option value="3.5">3.50% (Conservative)</option>
            <option value="4.0">4.00% (Standard)</option>
            <option value="4.5">4.50% (Flexible)</option>
          </select>
        </label>
        <label>Real Return (%) <input className="tabular" value={realRetPct} onChange={(e) => setRealRetPct(e.target.value)} /></label>
        <label>Current Age <input className="tabular" value={currentAge} onChange={(e) => setCurrentAge(e.target.value)} /></label>
        <label>Target FI Age <input className="tabular" value={targetAge} onChange={(e) => setTargetAge(e.target.value)} /></label>
      </div>

      {result && (
        <>
          <div className="grid-4" style={{ marginBottom: 12 }}>
            <div className="kpi-card">
              <div className="kpi-label">Coast-FI ({result.coast_fi_reached ? 'REACHED' : `${result.coast_fi_pct}%`})</div>
              <div className="kpi-value tabular">{fmtUsd(result.coast_fi_number)}</div>
              {bar(result.coast_fi_pct, 'var(--teal)')}
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Lean-FI ({result.lean_fi_pct}%)</div>
              <div className="kpi-value tabular">{fmtUsd(result.lean_fi_number)}</div>
              {bar(result.lean_fi_pct, 'var(--sky)')}
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Regular-FI ({result.regular_fi_pct}%)</div>
              <div className="kpi-value tabular">{fmtUsd(result.regular_fi_number)}</div>
              {bar(result.regular_fi_pct, 'var(--amber)')}
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Fat-FI ({result.fat_fi_pct}%)</div>
              <div className="kpi-value tabular">{fmtUsd(result.fat_fi_number)}</div>
              {bar(result.fat_fi_pct, 'var(--purple, #8b5cf6)')}
            </div>
          </div>

          <div style={{ fontSize: 12.5, fontWeight: 600, marginBottom: 6 }}>
            Savings Rate Sensitivity (Current: {result.current_savings_rate_pct}% · {result.years_to_regular_fi} yrs to Regular-FI)
          </div>
          <table>
            <thead>
              <tr>
                <th>Scenario</th>
                <th className="num">Savings Rate</th>
                <th className="num">Annual Savings</th>
                <th className="num">Years to Regular-FI</th>
              </tr>
            </thead>
            <tbody>
              {result.sensitivity.map((s) => (
                <tr key={s.label}>
                  <td>{s.label}</td>
                  <td className="num tabular">{s.savings_rate_pct.toFixed(1)}%</td>
                  <td className="num tabular">{fmtUsd(s.annual_savings)}</td>
                  <td className="num tabular"><strong>{s.years_to_regular_fi} yrs</strong></td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}
