import React, { useEffect, useState } from 'react';
import { api, Education529Child, Education529Result, fmtUsd } from '../api';

export function Education529Panel({ notify }: { notify: (msg: string) => void }) {
  const [children, setChildren] = useState<Education529Child[]>([
    {
      name: 'Child 1',
      current_age: 10,
      college_start_age: 18,
      years_in_college: 4,
      current_balance: 65000,
      monthly_contribution: 500,
      annual_tuition_today: 28000,
      account_opened_years_ago: 8,
      prior_roth_rollovers: 0,
    },
  ]);
  const [expectedReturn, setExpectedReturn] = useState(6.5);
  const [tuitionInfl, setTuitionInfl] = useState(5.0);
  const [stateTaxRate, setStateTaxRate] = useState(5.0);
  const [stateDedCap, setStateDedCap] = useState(10000);
  const [result, setResult] = useState<Education529Result | null>(null);

  const runAnalysis = async (nextChildren = children) => {
    try {
      const res = await api.analyzeEducation529({
        children: nextChildren,
        expected_return_pct: expectedReturn,
        tuition_inflation_pct: tuitionInfl,
        state_tax_rate_pct: stateTaxRate,
        annual_state_deduction_cap: stateDedCap,
        annual_roth_ira_limit: 7500,
      });
      setResult(res);
    } catch (e) {
      notify(`529 planner failed: ${e}`);
    }
  };

  useEffect(() => {
    void runAnalysis();
  }, []);

  const updateChild = (idx: number, patch: Partial<Education529Child>) => {
    setChildren((prev) => prev.map((c, i) => (i === idx ? { ...c, ...patch } : c)));
  };

  return (
    <div className="panel" style={{ marginTop: 14 }}>
      <div className="panel-head">
        <div>
          <h2 style={{ margin: 0 }}>529 / Education Savings &amp; SECURE 2.0 Roth Rollover Planner</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Multi-child college inflation modeling, state tax deduction estimator &amp; 15-year / $35,000 lifetime 529-to-Roth IRA rollover tracker
          </div>
        </div>
        <div className="row" style={{ gap: 8 }}>
          <button
            className="btn"
            onClick={() => {
              const next = [
                ...children,
                {
                  name: `Child ${children.length + 1}`,
                  current_age: 6,
                  college_start_age: 18,
                  years_in_college: 4,
                  current_balance: 25000,
                  monthly_contribution: 400,
                  annual_tuition_today: 28000,
                  account_opened_years_ago: 4,
                  prior_roth_rollovers: 0,
                },
              ];
              setChildren(next);
              void runAnalysis(next);
            }}
          >
            + Add Child
          </button>
          <button className="btn btn-primary" onClick={() => void runAnalysis()}>
            Run 529 Projection
          </button>
        </div>
      </div>

      <div className="grid-eq" style={{ marginBottom: 12 }}>
        <label>Expected Return (%)<input type="number" step="0.1" value={expectedReturn} onChange={(e) => setExpectedReturn(Number(e.target.value))} /></label>
        <label>Tuition Inflation (%)<input type="number" step="0.1" value={tuitionInfl} onChange={(e) => setTuitionInfl(Number(e.target.value))} /></label>
        <label>State Income Tax Rate (%)<input type="number" step="0.1" value={stateTaxRate} onChange={(e) => setStateTaxRate(Number(e.target.value))} /></label>
        <label>Annual State Deduction Cap ($)<input type="number" value={stateDedCap} onChange={(e) => setStateDedCap(Number(e.target.value))} /></label>
      </div>

      {children.map((c, idx) => (
        <div key={idx} className="surface-tint" style={{ padding: 10, marginBottom: 10 }}>
          <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
            <strong>{c.name}</strong>
            {children.length > 1 && (
              <button
                className="btn btn-sm btn-danger"
                onClick={() => {
                  const next = children.filter((_, i) => i !== idx);
                  setChildren(next);
                  void runAnalysis(next);
                }}
              >
                Remove
              </button>
            )}
          </div>
          <div className="grid-eq">
            <label>Label<input value={c.name} onChange={(e) => updateChild(idx, { name: e.target.value })} /></label>
            <label>Current Age<input type="number" value={c.current_age} onChange={(e) => updateChild(idx, { current_age: Number(e.target.value) })} /></label>
            <label>Current 529 Balance<input type="number" value={c.current_balance} onChange={(e) => updateChild(idx, { current_balance: Number(e.target.value) })} /></label>
            <label>Monthly Contrib<input type="number" value={c.monthly_contribution} onChange={(e) => updateChild(idx, { monthly_contribution: Number(e.target.value) })} /></label>
            <label>Annual Tuition Today<input type="number" value={c.annual_tuition_today} onChange={(e) => updateChild(idx, { annual_tuition_today: Number(e.target.value) })} /></label>
            <label>529 Opened (Yrs Ago)<input type="number" value={c.account_opened_years_ago} onChange={(e) => updateChild(idx, { account_opened_years_ago: Number(e.target.value) })} /></label>
          </div>
        </div>
      ))}

      {result && (
        <>
          <div className="kpi-grid" style={{ marginBottom: 12 }}>
            <div className="kpi">
              <div className="k">Total 529 Balance</div>
              <div className="v">{fmtUsd(result.total_current_balance)}</div>
              <div className="sub">Across {result.children.length} beneficiary(s)</div>
            </div>
            <div className="kpi">
              <div className="k">Projected College Cost</div>
              <div className="v">{fmtUsd(result.total_projected_college_cost)}</div>
              <div className="sub">Inflated at {tuitionInfl}%/yr</div>
            </div>
            <div className="kpi">
              <div className="k">Annual State Tax Savings</div>
              <div className="v" style={{ color: 'var(--emerald)' }}>{fmtUsd(result.total_annual_state_tax_savings)}/yr</div>
              <div className="sub">At {stateTaxRate}% state rate</div>
            </div>
            <div className="kpi">
              <div className="k">SECURE 2.0 Roth Capacity</div>
              <div className="v" style={{ color: 'var(--sky)' }}>{fmtUsd(result.total_secure2_roth_capacity)}</div>
              <div className="sub">Max $35,000 lifetime / child</div>
            </div>
          </div>

          <table className="tbl">
            <thead>
              <tr>
                <th>Beneficiary</th>
                <th className="right">At College</th>
                <th className="right">Total Cost</th>
                <th className="right">Coverage</th>
                <th className="right">Ending Surplus</th>
                <th className="right">15-Yr Rule</th>
                <th className="right">Roth Rollover Cap</th>
              </tr>
            </thead>
            <tbody>
              {result.children.map((cr) => (
                <tr key={cr.name}>
                  <td><strong>{cr.name}</strong> (Age {cr.current_age})</td>
                  <td className="right tabular">{fmtUsd(cr.projected_balance_at_college)}</td>
                  <td className="right tabular">{fmtUsd(cr.projected_total_college_cost)}</td>
                  <td className="right tabular" style={{ color: cr.funding_coverage_pct >= 100 ? 'var(--emerald)' : 'var(--amber)' }}>
                    {cr.funding_coverage_pct.toFixed(1)}%
                  </td>
                  <td className="right tabular">{fmtUsd(cr.projected_ending_surplus)}</td>
                  <td className="right tabular">
                    {cr.secure2_years_until_15yr_rule === 0 ? 'Eligible Now' : `In ${cr.secure2_years_until_15yr_rule} yr(s)`}
                  </td>
                  <td className="right tabular">
                    {fmtUsd(cr.secure2_max_rollover_from_surplus)} ({cr.estimated_rollover_years} yr)
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}
