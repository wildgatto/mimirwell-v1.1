import React, { useEffect, useState } from 'react';
import { api, fmtUsd, RetirementInput } from '../api';

interface TimelineMilestone {
  age: number;
  label: string;
  net_cashflow: string;
}

interface LifetimeYearRow {
  age: number;
  calendar_year: number;
  salary_income: string;
  ss_income: string;
  portfolio_withdrawal: string;
  rmd_amount: string;
  milestone_cashflow: string;
  federal_tax: string;
  state_tax: string;
  effective_tax_rate_pct: number;
  marginal_bracket_pct: number;
  ending_portfolio: string;
  guardrail_action: string;
}

interface CohortStressResult {
  cohort_name: string;
  start_year: number;
  survived_to_end: boolean;
  depletion_age: number | null;
  ending_portfolio: string;
  worst_drawdown_pct: number;
}

interface StateTaxArbitrage {
  from_state: string;
  to_state: string;
  relocate_age: number;
  cumulative_state_tax_from: string;
  cumulative_state_tax_to: string;
  lifetime_tax_savings: string;
}

interface LifetimeTimelineResult {
  rows: LifetimeYearRow[];
  cohort_stress_tests: CohortStressResult[];
  state_tax_arbitrage: StateTaxArbitrage | null;
  projected_ending_portfolio: string;
  total_lifetime_federal_tax: string;
  total_lifetime_state_tax: string;
}

const US_STATES = [
  'CA', 'NY', 'NJ', 'MA', 'IL', 'CO', 'FL', 'TX', 'WA', 'NV', 'WY', 'SD', 'AK', 'TN', 'NH',
  'AZ', 'GA', 'NC', 'OH', 'OR', 'PA', 'UT', 'VA',
];

export function LifetimeTimelinePanel({
  retInput,
  notify,
}: {
  retInput: RetirementInput;
  notify?: (msg: string) => void;
}) {
  const totalPortfolio = Math.max(
    0,
    (retInput.taxable_balance || 0) + (retInput.traditional_balance || 0) + (retInput.roth_balance || 0)
  );

  const [currentAge, setCurrentAge] = useState(retInput.spouse_a_age || 50);
  const [retirementAge, setRetirementAge] = useState(Math.max((retInput.spouse_a_age || 50) + 5, 60));
  const [lifeExpectancy, setLifeExpectancy] = useState(95);
  const [portfolioStr, setPortfolioStr] = useState(String(totalPortfolio || 0));
  const [salaryStr, setSalaryStr] = useState('145000');
  const [spendingStr, setSpendingStr] = useState(String(retInput.annual_spending || 0));

  useEffect(() => {
    setPortfolioStr(String(totalPortfolio));
  }, [totalPortfolio]);

  useEffect(() => {
    setSpendingStr(String(retInput.annual_spending || 0));
  }, [retInput.annual_spending]);
  const [ssAge, setSsAge] = useState(retInput.spouse_a_ss_age || 67);
  const [ssBenefitStr, setSsBenefitStr] = useState(
    String((retInput.spouse_a_ss_annual || 32000) + (retInput.spouse_b_ss_annual || 0))
  );
  const [rmdAge, setRmdAge] = useState(73);
  const [currentState, setCurrentState] = useState(retInput.state_code || 'CA');
  const [relocateState, setRelocateState] = useState('FL');
  const [relocateAge, setRelocateAge] = useState(60);
  const [useGuardrails, setUseGuardrails] = useState(true);
  const [milestones, setMilestones] = useState<TimelineMilestone[]>([
    { age: 62, label: 'Downsize Home', net_cashflow: '180000' },
  ]);
  const [newMsAge, setNewMsAge] = useState(58);
  const [newMsLabel, setNewMsLabel] = useState('Sabbatical');
  const [newMsAmt, setNewMsAmt] = useState('-35000');
  const [showTable, setShowTable] = useState(false);

  const [result, setResult] = useState<LifetimeTimelineResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const runSimulation = async () => {
    setLoading(true);
    setErr(null);
    try {
      const res = await api.simulateLifetimeTimeline({
        current_age: Number(currentAge),
        retirement_age: Number(retirementAge),
        life_expectancy: Number(lifeExpectancy),
        current_portfolio: portfolioStr || '0',
        annual_salary: salaryStr || '0',
        annual_spending: spendingStr || '0',
        ss_start_age: Number(ssAge),
        ss_annual_benefit: ssBenefitStr || '0',
        rmd_start_age: Number(rmdAge),
        filing_status: retInput.filing_status ?? 'MFJ',
        current_state: currentState,
        relocate_state: relocateState ? relocateState : null,
        relocate_age: relocateState ? Number(relocateAge) : null,
        expected_return_pct: retInput.expected_return_pct || 7.0,
        inflation_pct: retInput.inflation_pct || 2.5,
        use_guyton_klinger: useGuardrails,
        milestones,
      });
      setResult(res);
      notify?.('Lifetime timeline & historical SoRR simulation updated.');
    } catch (e: any) {
      setErr(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    runSimulation();
  }, []);

  const rows = result?.rows ?? [];
  const maxCashflow = Math.max(
    1,
    ...rows.map(
      (r) =>
        Number(r.salary_income) +
        Number(r.ss_income) +
        Number(r.portfolio_withdrawal) +
        Number(r.federal_tax) +
        Number(r.state_tax)
    )
  );

  return (
    <div className="card" style={{ marginTop: 14 }}>
      <div className="row" style={{ justifyContent: 'space-between', alignItems: 'center', marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>Interactive Lifetime Cash-Flow, Tax-Bracket &amp; SoRR Timeline (Age to {lifeExpectancy})</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Year-by-Year Income &amp; Tax Stack · Guyton-Klinger Guardrails · 1929/1966/1973/2000/2008 Cohorts · State Tax Relocation Arbitrage
          </div>
        </div>
        <button className="btn btn-primary" onClick={runSimulation} disabled={loading}>
          {loading ? 'Simulating...' : 'Run Lifetime Timeline'}
        </button>
      </div>

      <div className="form-grid" style={{ marginBottom: 12 }}>
        <label>Current Age <input type="number" value={currentAge} onChange={(e) => setCurrentAge(Number(e.target.value))} /></label>
        <label>Retire Age <input type="number" value={retirementAge} onChange={(e) => setRetirementAge(Number(e.target.value))} /></label>
        <label>Horizon Age <input type="number" value={lifeExpectancy} onChange={(e) => setLifeExpectancy(Number(e.target.value))} /></label>
        <label>Portfolio ($) <input type="number" value={portfolioStr} onChange={(e) => setPortfolioStr(e.target.value)} /></label>
        <label>Salary ($) <input type="number" value={salaryStr} onChange={(e) => setSalaryStr(e.target.value)} /></label>
        <label>Spending ($) <input type="number" value={spendingStr} onChange={(e) => setSpendingStr(e.target.value)} /></label>
        <label>SS Start Age <input type="number" value={ssAge} onChange={(e) => setSsAge(Number(e.target.value))} /></label>
        <label>SS Benefit ($) <input type="number" value={ssBenefitStr} onChange={(e) => setSsBenefitStr(e.target.value)} /></label>
        <label>RMD Age <input type="number" value={rmdAge} onChange={(e) => setRmdAge(Number(e.target.value))} /></label>
        <label>
          Current State
          <select value={currentState} onChange={(e) => setCurrentState(e.target.value)}>
            {US_STATES.map((st) => <option key={st} value={st}>{st}</option>)}
          </select>
        </label>
        <label>
          Relocate To
          <select value={relocateState} onChange={(e) => setRelocateState(e.target.value)}>
            <option value="">No Move</option>
            {US_STATES.map((st) => <option key={st} value={st}>{st}</option>)}
          </select>
        </label>
        <label>Relocate Age <input type="number" value={relocateAge} onChange={(e) => setRelocateAge(Number(e.target.value))} /></label>
      </div>

      <div className="row" style={{ gap: 12, marginBottom: 12, flexWrap: 'wrap', alignItems: 'center' }}>
        <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12.5 }}>
          <input type="checkbox" checked={useGuardrails} onChange={(e) => setUseGuardrails(e.target.checked)} />
          Enable Guyton-Klinger Guardrails
        </label>
        <span style={{ color: 'var(--border)' }}>|</span>
        <span style={{ fontSize: 12, color: 'var(--muted)' }}>Milestones:</span>
        {milestones.map((m, i) => (
          <span key={i} className="pill" style={{ fontSize: 11.5 }}>
            Age {m.age}: {m.label} ({fmtUsd(m.net_cashflow)})
            <button
              type="button"
              onClick={() => setMilestones(milestones.filter((_, idx) => idx !== i))}
              style={{ marginLeft: 6, background: 'none', border: 'none', cursor: 'pointer', color: 'inherit' }}
              title="Remove milestone"
            >
              ×
            </button>
          </span>
        ))}
        <div className="row" style={{ gap: 4, alignItems: 'center' }}>
          <input type="number" value={newMsAge} onChange={(e) => setNewMsAge(Number(e.target.value))} style={{ width: 58 }} title="Milestone Age" />
          <input type="text" value={newMsLabel} onChange={(e) => setNewMsLabel(e.target.value)} style={{ width: 105 }} placeholder="Label" />
          <input type="number" value={newMsAmt} onChange={(e) => setNewMsAmt(e.target.value)} style={{ width: 85 }} title="Net Cashflow (+/-)" />
          <button
            className="btn"
            onClick={() => {
              if (!newMsLabel.trim()) return;
              setMilestones([...milestones, { age: newMsAge, label: newMsLabel.trim(), net_cashflow: newMsAmt || '0' }]);
            }}
          >
            + Milestone
          </button>
        </div>
      </div>

      {err && <div style={{ color: 'var(--danger)', fontSize: 12.5, marginBottom: 8 }}>{err}</div>}

      {result && (
        <>
          <div className="kpi-grid" style={{ marginBottom: 14 }}>
            <div className="kpi-card">
              <div className="kpi-label">Age {lifeExpectancy} Ending Portfolio</div>
              <div className="kpi-val">{fmtUsd(result.projected_ending_portfolio)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Lifetime Federal Tax</div>
              <div className="kpi-val">{fmtUsd(result.total_lifetime_federal_tax)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Lifetime State Tax</div>
              <div className="kpi-val">{fmtUsd(result.total_lifetime_state_tax)}</div>
            </div>
            {result.state_tax_arbitrage && (
              <div className="kpi-card" style={{ borderColor: 'var(--good)' }}>
                <div className="kpi-label">
                  Relocation Arbitrage ({result.state_tax_arbitrage.from_state} → {result.state_tax_arbitrage.to_state} @ {result.state_tax_arbitrage.relocate_age})
                </div>
                <div className="kpi-val" style={{ color: 'var(--good)' }}>
                  +{fmtUsd(result.state_tax_arbitrage.lifetime_tax_savings)} saved
                </div>
                <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                  {fmtUsd(result.state_tax_arbitrage.cumulative_state_tax_from)} → {fmtUsd(result.state_tax_arbitrage.cumulative_state_tax_to)}
                </div>
              </div>
            )}
          </div>

          {/* Stacked Cash-Flow & Tax Chart (Age to 95) */}
          <div style={{ marginBottom: 14 }}>
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 6 }}>
              <strong style={{ fontSize: 13 }}>Age-to-{lifeExpectancy} Cash-Flow &amp; Tax Stack</strong>
              <div className="row" style={{ gap: 10, fontSize: 11.5 }}>
                <span><span style={{ display: 'inline-block', width: 10, height: 10, background: '#3b82f6', marginRight: 4 }} />Salary</span>
                <span><span style={{ display: 'inline-block', width: 10, height: 10, background: '#10b981', marginRight: 4 }} />Social Security</span>
                <span><span style={{ display: 'inline-block', width: 10, height: 10, background: '#f59e0b', marginRight: 4 }} />Portfolio Draw</span>
                <span><span style={{ display: 'inline-block', width: 10, height: 10, background: '#ef4444', marginRight: 4 }} />Fed + State Tax</span>
              </div>
            </div>
            <svg viewBox="0 0 820 180" style={{ width: '100%', height: 185, background: 'var(--panel)', borderRadius: 8, border: '1px solid var(--border)' }}>
              {rows.map((r, idx) => {
                const barW = Math.max(4, Math.floor(780 / Math.max(1, rows.length)) - 2);
                const x = 20 + idx * (780 / Math.max(1, rows.length));
                const sal = Number(r.salary_income);
                const ss = Number(r.ss_income);
                const draw = Number(r.portfolio_withdrawal);
                const tax = Number(r.federal_tax) + Number(r.state_tax);
                const hScale = 140 / maxCashflow;
                const hSal = sal * hScale;
                const hSs = ss * hScale;
                const hDraw = draw * hScale;
                const hTax = tax * hScale;
                let y = 155;
                return (
                  <g key={r.age}>
                    <title>
                      {`Age ${r.age} (${r.calendar_year}): Salary ${fmtUsd(r.salary_income)}, SS ${fmtUsd(r.ss_income)}, Draw ${fmtUsd(r.portfolio_withdrawal)}, Tax ${fmtUsd(tax)} (${r.marginal_bracket_pct}% bracket), End ${fmtUsd(r.ending_portfolio)}`}
                    </title>
                    {hSal > 0 && <rect x={x} y={(y -= hSal)} width={barW} height={hSal} fill="#3b82f6" />}
                    {hSs > 0 && <rect x={x} y={(y -= hSs)} width={barW} height={hSs} fill="#10b981" />}
                    {hDraw > 0 && <rect x={x} y={(y -= hDraw)} width={barW} height={hDraw} fill="#f59e0b" />}
                    {hTax > 0 && <rect x={x} y={(y -= hTax)} width={barW} height={hTax} fill="#ef4444" />}
                    {idx % 5 === 0 && (
                      <text x={x + barW / 2} y={170} fontSize={9} textAnchor="middle" fill="var(--muted)">
                        {r.age}
                      </text>
                    )}
                  </g>
                );
              })}
            </svg>
          </div>

          {/* Historical Cohort Sequence-of-Returns Stress Tests */}
          <div style={{ marginBottom: 12 }}>
            <strong style={{ fontSize: 13, display: 'block', marginBottom: 6 }}>
              Historical Sequence-of-Returns Stress Tests (1929 / 1966 / 1973 / 2000 / 2008)
            </strong>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 8 }}>
              {result.cohort_stress_tests.map((c) => (
                <div
                  key={c.start_year}
                  className="kpi-card"
                  style={{ borderColor: c.survived_to_end ? 'var(--good)' : 'var(--danger)' }}
                >
                  <div style={{ fontWeight: 600, fontSize: 12.5 }}>{c.cohort_name}</div>
                  <div style={{ fontSize: 12, marginTop: 4, color: c.survived_to_end ? 'var(--good)' : 'var(--danger)' }}>
                    {c.survived_to_end ? `Survived to ${lifeExpectancy}` : `Depleted at Age ${c.depletion_age ?? '?'}`}
                  </div>
                  <div style={{ fontSize: 11.5, color: 'var(--muted)', marginTop: 2 }}>
                    End: {fmtUsd(c.ending_portfolio)} · Max DD: {c.worst_drawdown_pct.toFixed(1)}%
                  </div>
                </div>
              ))}
            </div>
          </div>

          <button className="btn" onClick={() => setShowTable((v) => !v)}>
            {showTable ? 'Hide Age-by-Age Table' : `Show Age-by-Age Table (${rows.length} years)`}
          </button>

          {showTable && (
            <div style={{ maxHeight: 300, overflowY: 'auto', marginTop: 10 }}>
              <table className="table">
                <thead>
                  <tr>
                    <th>Age</th>
                    <th>Year</th>
                    <th>Salary</th>
                    <th>SS</th>
                    <th>Draw</th>
                    <th>RMD</th>
                    <th>Fed Tax</th>
                    <th>State Tax</th>
                    <th>Bracket</th>
                    <th>Guardrail</th>
                    <th>Ending Bal</th>
                  </tr>
                </thead>
                <tbody>
                  {rows.map((r) => (
                    <tr key={r.age}>
                      <td>{r.age}</td>
                      <td>{r.calendar_year}</td>
                      <td>{fmtUsd(r.salary_income)}</td>
                      <td>{fmtUsd(r.ss_income)}</td>
                      <td>{fmtUsd(r.portfolio_withdrawal)}</td>
                      <td>{fmtUsd(r.rmd_amount)}</td>
                      <td>{fmtUsd(r.federal_tax)}</td>
                      <td>{fmtUsd(r.state_tax)}</td>
                      <td>{r.marginal_bracket_pct.toFixed(0)}%</td>
                      <td>{r.guardrail_action}</td>
                      <td>{fmtUsd(r.ending_portfolio)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}
    </div>
  );
}
