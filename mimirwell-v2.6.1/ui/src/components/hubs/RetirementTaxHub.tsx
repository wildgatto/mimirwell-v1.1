import { EstimatedTaxAndMagiPanel } from '../V23BacklogPanels';
import { RothLadderOptimizerPanel } from '../V25EnginesPanel';
import { LifetimeTimelinePanel } from '../LifetimeTimelinePanel';
import React, { useEffect, useState } from 'react';
import {
  AnnualTaxSummary,
  api,
  BacktestOptions,
  BacktestResult,
  fmtUsd,
  RetirementInput,
  RetirementResult,
  ScenarioComparison,
  TlhCandidate,
} from '../../api';
import {
  CohortHeatmapStrip,
  MonteCarloConeChart,
  RetirementTaxStackChart,
} from '../Charts';
import { SocialSecurityPanel } from '../SocialSecurityPanel';
import { CharitableDafPanel } from '../CharitableDafPanel';
import { WealthFlightSimPanel } from '../WealthFlightSimPanel';
import { TaxAlphaPanel } from '../TaxAlphaPanel';

const US_STATES = [
  'AL', 'AK', 'AZ', 'AR', 'CA', 'CO', 'CT', 'DE', 'DC', 'FL', 'GA', 'HI', 'ID', 'IL', 'IN', 'IA', 'KS',
  'KY', 'LA', 'ME', 'MD', 'MA', 'MI', 'MN', 'MS', 'MO', 'MT', 'NE', 'NV', 'NH', 'NJ', 'NM', 'NY', 'NC',
  'ND', 'OH', 'OK', 'OR', 'PA', 'RI', 'SC', 'SD', 'TN', 'TX', 'UT', 'VT', 'VA', 'WA', 'WV', 'WI', 'WY',
];

export function RetirementTaxHub({
  retInput,
  setRetInput,
  retOut,
  setRetOut,
  notify,
}: {
  retInput: RetirementInput;
  setRetInput: (r: RetirementInput) => void;
  retOut: RetirementResult | null;
  setRetOut: (r: RetirementResult) => void;
  notify: (msg: string) => void;
}) {
  const [btOpts, setBtOpts] = useState<BacktestOptions>({
    withdrawal_order: 'taxable_first',
    enable_guardrails: true,
    guardrail_cut_pct: 10,
    guardrail_raise_pct: 5,
  });
  const [backtestOut, setBacktestOut] = useState<BacktestResult | null>(null);
  const [planBSpend, setPlanBSpend] = useState(78000);
  const [planBOrder, setPlanBOrder] = useState<'taxable_first' | 'pro_rata' | 'traditional_first'>('taxable_first');
  const [planBGuardrails, setPlanBGuardrails] = useState(true);
  const [scenarioCmp, setScenarioCmp] = useState<ScenarioComparison | null>(null);

  const [taxYear, setTaxYear] = useState<number>(new Date().getFullYear());
  const [taxSummary, setTaxSummary] = useState<AnnualTaxSummary | null>(null);
  const [tlhCandidates, setTlhCandidates] = useState<TlhCandidate[]>([]);
  const [simHarvestAmt, setSimHarvestAmt] = useState<number>(0);
  const [packetHtml, setPacketHtml] = useState<string | null>(null);

  useEffect(() => {
    api.getAnnualTaxSummary(taxYear).then(setTaxSummary).catch(() => { });
    api.findTlhOpportunities().then(setTlhCandidates).catch(() => { });
  }, [taxYear]);

  return (
    <>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 14 }}>
        <div>
          <h1 style={{ margin: 0, fontSize: 22, color: 'var(--text-strong)' }}>Retirement, Roth Ladder &amp; Tax Forecaster</h1>
          <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>
            Monte Carlo Guardrails · 50-State + NIIT Brackets · Coast FIRE · SoRR Stress Tests · Estate Legacy
          </div>
        </div>
        <div className="row" style={{ gap: 8 }}>
          <button
            className="btn"
            onClick={async () => {
              try {
                const [t, h, bars] = await Promise.all([
                  api.getAccountTree(false, 'All'),
                  api.listHoldings(),
                  api.getMonthlyCashflowBars(12),
                ]);
                let taxable = 0;
                let traditional = 0;
                let roth = 0;
                for (const hold of h) {
                  const mv = Math.max(0, Number(hold.market_value) || 0);
                  const b = (hold.tax_bucket || '').toLowerCase();
                  if (b === 'traditional') traditional += mv;
                  else if (b === 'roth' || b === 'hsa') roth += mv;
                  else if (b === 'taxable') taxable += mv;
                }
                for (const node of t) {
                  if (node.has_children || node.account.account_type !== 'Asset' || !node.account.is_liquid) continue;
                  if ((node.account.asset_category || '').toLowerCase() === 'investments') continue;
                  const bal = Math.max(0, Number(node.direct_balance) || 0);
                  if (bal <= 0) continue;
                  const b = (node.account.tax_bucket || '').toLowerCase();
                  if (b === 'traditional') traditional += bal;
                  else if (b === 'roth' || b === 'hsa') roth += bal;
                  else taxable += bal;
                }
                const activeExp = bars.filter((m) => Number(m.expense) > 0);
                const annSpend =
                  activeExp.length > 0
                    ? Math.round((activeExp.reduce((acc, m) => acc + Number(m.expense), 0) / activeExp.length) * 12)
                    : retInput.annual_spending;
                const next = {
                  ...retInput,
                  taxable_balance: Math.round(taxable),
                  traditional_balance: Math.round(traditional),
                  roth_balance: Math.round(roth),
                  annual_spending: annSpend,
                };
                setRetInput(next);
                setRetOut(await api.runRetirement(next));
                notify('Pulled live Portfolio tax buckets & Cash Flow annual spending.');
              } catch (e) {
                notify(`Sync failed: ${e}`);
              }
            }}
          >
            Sync Portfolio &amp; Cash Flow
          </button>
          <button
            className="btn btn-primary"
            onClick={async () => {
              setRetOut(await api.runRetirement(retInput));
              notify('Retirement projection updated.');
            }}
          >
            Recalculate Projection
          </button>
        </div>
      </div>

      <div className="card">
        <h2>Household Parameters, State Tax &amp; Roth Ladder Controls</h2>
        <div className="form-grid">
          <label>Spouse A Age <input type="number" value={retInput.spouse_a_age} onChange={(e) => setRetInput({ ...retInput, spouse_a_age: Number(e.target.value) })} /></label>
          <label>Spouse B Age <input type="number" value={retInput.spouse_b_age} onChange={(e) => setRetInput({ ...retInput, spouse_b_age: Number(e.target.value) })} /></label>
          <label>Spouse A SS Age <input type="number" value={retInput.spouse_a_ss_age} onChange={(e) => setRetInput({ ...retInput, spouse_a_ss_age: Number(e.target.value) })} /></label>
          <label>Spouse B SS Age <input type="number" value={retInput.spouse_b_ss_age} onChange={(e) => setRetInput({ ...retInput, spouse_b_ss_age: Number(e.target.value) })} /></label>
          <label>Spouse A SS Annual <input type="number" value={retInput.spouse_a_ss_annual} onChange={(e) => setRetInput({ ...retInput, spouse_a_ss_annual: Number(e.target.value) })} /></label>
          <label>Spouse B SS Annual <input type="number" value={retInput.spouse_b_ss_annual} onChange={(e) => setRetInput({ ...retInput, spouse_b_ss_annual: Number(e.target.value) })} /></label>
          <label>Taxable Bucket ($) <input type="number" value={retInput.taxable_balance} onChange={(e) => setRetInput({ ...retInput, taxable_balance: Number(e.target.value) })} /></label>
          <label>Traditional Pre-Tax ($) <input type="number" value={retInput.traditional_balance} onChange={(e) => setRetInput({ ...retInput, traditional_balance: Number(e.target.value) })} /></label>
          <label>Roth Bucket ($) <input type="number" value={retInput.roth_balance} onChange={(e) => setRetInput({ ...retInput, roth_balance: Number(e.target.value) })} /></label>
          <label>Annual Spending ($) <input type="number" value={retInput.annual_spending} onChange={(e) => setRetInput({ ...retInput, annual_spending: Number(e.target.value) })} /></label>
          <label>ACA Bridge / yr <input type="number" value={retInput.healthcare_bridge_annual} onChange={(e) => setRetInput({ ...retInput, healthcare_bridge_annual: Number(e.target.value) })} /></label>
          <label>Part-Time Income/yr <input type="number" value={retInput.part_time_income_annual} onChange={(e) => setRetInput({ ...retInput, part_time_income_annual: Number(e.target.value) })} /></label>
          <label>Part-Time Years <input type="number" value={retInput.part_time_years} onChange={(e) => setRetInput({ ...retInput, part_time_years: Number(e.target.value) })} /></label>
          <label>Nominal Return (%) <input type="number" step="0.5" value={retInput.expected_return_pct} onChange={(e) => setRetInput({ ...retInput, expected_return_pct: Number(e.target.value) })} /></label>
          <label>Inflation (%) <input type="number" step="0.2" value={retInput.inflation_pct} onChange={(e) => setRetInput({ ...retInput, inflation_pct: Number(e.target.value) })} /></label>
          <label>
            State Tax Domicile
            <select value={retInput.state_code ?? 'TX'} onChange={(e) => setRetInput({ ...retInput, state_code: e.target.value })}>
              {US_STATES.map((st) => (
                <option key={st} value={st}>{st}</option>
              ))}
            </select>
          </label>
          <label>
            Filing Status
            <select value={retInput.filing_status ?? 'MFJ'} onChange={(e) => setRetInput({ ...retInput, filing_status: e.target.value })}>
              <option value="MFJ">Married Filing Jointly</option>
              <option value="Single">Single</option>
            </select>
          </label>
          <label>
            Roth Target Bracket
            <select value={retInput.target_roth_bracket_pct ?? 22} onChange={(e) => setRetInput({ ...retInput, target_roth_bracket_pct: Number(e.target.value) })}>
              <option value={12}>12% Bracket</option>
              <option value={22}>22% Bracket</option>
              <option value={24}>24% Bracket</option>
            </select>
          </label>
        </div>
        <div className="row">
          <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <input
              type="checkbox"
              checked={retInput.enable_roth_ladder ?? true}
              onChange={(e) => setRetInput({ ...retInput, enable_roth_ladder: e.target.checked })}
            />
            Model Multi-Year Roth Conversion Ladder
          </label>
          <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <input
              type="checkbox"
              checked={retInput.enable_guardrails ?? true}
              onChange={(e) => setRetInput({ ...retInput, enable_guardrails: e.target.checked })}
            />
            Guyton-Klinger MC Dynamic Spending Guardrails
          </label>
        </div>
      </div>

      {retOut && (
        <>
          <div className="kpi-grid">
            <div className="kpi">
              <div className="label">Monte Carlo Success</div>
              <div className={`val ${retOut.success_rate_pct >= 80 ? 'pos' : 'warn'}`}>{retOut.success_rate_pct}%</div>
              <div className="sub">Est. MAGI: {fmtUsd(retOut.current_est_magi)}</div>
            </div>
            <div className="kpi">
              <div className="label">FIRE / Coast FIRE Target</div>
              <div className="val">{fmtUsd(retOut.coast_fire_target ?? 0)}</div>
              <div className="sub">
                FIRE 25x: {fmtUsd(retOut.fire_number ?? 0)} ·{' '}
                <strong className={retOut.coast_fire_reached ? 'pos' : 'warn'}>
                  {retOut.coast_fire_reached ? 'Coast FIRE Reached' : 'Building'}
                </strong>
              </div>
            </div>
            <div className="kpi">
              <div className="label">IRMAA &amp; Roth Headroom</div>
              <div className="val pos">{fmtUsd(retOut.irmaa_headroom)}</div>
              <div className="sub">
                22% Roth: {fmtUsd(retOut.roth_conversion_headroom_22pct)} · Rec: {fmtUsd(retOut.recommended_annual_roth_conversion ?? 0)}/yr
              </div>
            </div>
            <div className="kpi">
              <div className="label">RMD / Est. Yr-1 State Tax</div>
              <div className="val">{fmtUsd(retOut.est_state_tax_yr1 ?? 0)}</div>
              <div className="sub">RMD Start Age {retOut.rmd_start_age ?? 73} · Peak {fmtUsd(retOut.peak_est_rmd ?? 0)}/yr</div>
            </div>
          </div>

          <div className="card">
            <h2 style={{ marginTop: 0 }}>Monte Carlo Confidence Bands &amp; Annual Tax / MAGI / RMD Stack</h2>
            <MonteCarloConeChart projections={retOut.projections} fmtUsd={fmtUsd} />
            <RetirementTaxStackChart projections={retOut.projections} irmaaCliff={retOut.irmaa_cliff_mfj_2026} fmtUsd={fmtUsd} />
            {retOut.ss_claiming_notes && (
              <div className="surface-tint" style={{ marginTop: 12, padding: 10, fontSize: 12 }}>
                <strong>Social Security Timing Note:</strong> {retOut.ss_claiming_notes}
              </div>
            )}
          </div>

          {(retOut.stress_tests ?? []).length > 0 && (
            <div className="card">
              <h2 style={{ marginTop: 0 }}>Deterministic Sequence-of-Returns Stress Tests</h2>
              <div className="grid-3">
                {retOut.stress_tests?.map((st) => (
                  <div key={st.name} className="surface-tint" style={{ padding: 12 }}>
                    <div className="row" style={{ justifyContent: 'space-between', marginBottom: 4 }}>
                      <strong>{st.name}</strong>
                      <span className={`badge ${st.survived ? 'badge-strong' : 'badge-sell'}`}>
                        {st.survived ? 'Survived' : `Depleted Yr ${st.years_depleted ?? '?'}`}
                      </span>
                    </div>
                    <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 8 }}>{st.description}</div>
                    <div className="tabular" style={{ fontSize: 12.5 }}>
                      Min Bal: <b>{fmtUsd(st.min_balance)}</b> · End: <b>{fmtUsd(st.ending_balance)}</b>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="grid-eq">
            {(retOut.roth_ladder ?? []).length > 0 && (
              <div className="card">
                <h2 style={{ marginTop: 0 }}>Multi-Year Roth Conversion Ladder</h2>
                <div style={{ maxHeight: 310, overflowY: 'auto' }}>
                  <table>
                    <thead>
                      <tr>
                        <th>Age</th>
                        <th className="num">Convert</th>
                        <th className="num">Est Tax</th>
                        <th className="num">Rem Trad</th>
                        <th className="num">Proj Roth</th>
                      </tr>
                    </thead>
                    <tbody>
                      {retOut.roth_ladder?.map((y) => (
                        <tr key={y.year_offset}>
                          <td className="tabular">{y.spouse_a_age} <span style={{ fontSize: 10.5, color: 'var(--muted)' }}>({y.bracket_note})</span></td>
                          <td className="num pos">{fmtUsd(y.converted_amount)}</td>
                          <td className="num warn">{fmtUsd(y.est_conversion_tax)}</td>
                          <td className="num">{fmtUsd(y.remaining_traditional)}</td>
                          <td className="num pos">{fmtUsd(y.projected_roth)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {retOut.estate_legacy && (
              <div className="card">
                <h2 style={{ marginTop: 0 }}>After-Tax Estate Legacy Projection (Age {retOut.estate_legacy.horizon_age_a})</h2>
                <div className="kpi-grid">
                  <div className="kpi">
                    <div className="label">Projected Gross Estate</div>
                    <div className="val">{fmtUsd(retOut.estate_legacy.projected_gross_estate_p50)}</div>
                  </div>
                  <div className="kpi">
                    <div className="label">SECURE 10-Yr Heir Tax Drag</div>
                    <div className="val neg">-{fmtUsd(retOut.estate_legacy.est_heir_income_tax_drag)}</div>
                  </div>
                  <div className="kpi">
                    <div className="label">Net After-Tax Heir Legacy</div>
                    <div className="val pos">{fmtUsd(retOut.estate_legacy.projected_after_tax_legacy_p50)}</div>
                  </div>
                </div>
                <table>
                  <tbody>
                    <tr><td>Taxable Step-Up Bucket</td><td className="num">{fmtUsd(retOut.estate_legacy.projected_taxable_bucket)}</td></tr>
                    <tr><td>Traditional Pre-Tax Bucket</td><td className="num">{fmtUsd(retOut.estate_legacy.projected_traditional_bucket)}</td></tr>
                    <tr><td>Tax-Free Roth Bucket</td><td className="num pos">{fmtUsd(retOut.estate_legacy.projected_roth_bucket)}</td></tr>
                  </tbody>
                </table>
              </div>
            )}
          </div>
        </>
      )}

      <div className="card">
        <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
          <h2 style={{ margin: 0 }}>Historical Market Backtest (1928–2025) &amp; Scenario Comparator</h2>
          <div className="row">
            <select value={btOpts.withdrawal_order} onChange={(e) => setBtOpts({ ...btOpts, withdrawal_order: e.target.value as BacktestOptions['withdrawal_order'] })}>
              <option value="taxable_first">Order: Taxable First</option>
              <option value="pro_rata">Order: Pro-Rata</option>
              <option value="traditional_first">Order: Traditional First</option>
            </select>
            <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
              <input type="checkbox" checked={btOpts.enable_guardrails} onChange={(e) => setBtOpts({ ...btOpts, enable_guardrails: e.target.checked })} />
              Guardrails (-{btOpts.guardrail_cut_pct}% / +{btOpts.guardrail_raise_pct}%)
            </label>
            <button
              className="btn btn-primary"
              onClick={async () => {
                setBacktestOut(await api.runHistoricalBacktest(retInput, btOpts));
                notify('Historical backtest completed across all rolling 30-year market cohorts.');
              }}
            >
              Run Historical Backtest
            </button>
          </div>
        </div>

        {backtestOut && (
          <div style={{ marginBottom: 14 }}>
            <div className="kpi-grid">
              <div className="kpi"><div className="label">Historical Success</div><div className="val pos">{backtestOut.historical_success_rate_pct}% ({backtestOut.survived_cohorts}/{backtestOut.total_cohorts})</div></div>
              <div className="kpi"><div className="label">Median Ending Balance</div><div className="val">{fmtUsd(backtestOut.median_ending_balance)}</div></div>
              <div className="kpi"><div className="label">Worst Historical Cohort ({backtestOut.worst_cohort_year})</div><div className="val neg">{fmtUsd(backtestOut.worst_ending_balance)}</div></div>
              <div className="kpi"><div className="label">Est. Lifetime Tax Saved</div><div className="val pos">{fmtUsd(backtestOut.est_lifetime_tax_saved)}</div></div>
            </div>
            <CohortHeatmapStrip cohorts={backtestOut.cohorts} fmtUsd={fmtUsd} />
          </div>
        )}

        <hr style={{ borderColor: 'var(--border)', margin: '16px 0' }} />
        <h3>Side-by-Side Scenario Compare (Plan A vs Plan B)</h3>
        <div className="row">
          <label>Plan B Spending ($) <input type="number" value={planBSpend} onChange={(e) => setPlanBSpend(Number(e.target.value))} style={{ width: 120 }} /></label>
          <label>
            Plan B Withdrawal Order
            <select value={planBOrder} onChange={(e) => setPlanBOrder(e.target.value as typeof planBOrder)}>
              <option value="taxable_first">Taxable First</option>
              <option value="pro_rata">Pro-Rata</option>
              <option value="traditional_first">Traditional First</option>
            </select>
          </label>
          <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <input type="checkbox" checked={planBGuardrails} onChange={(e) => setPlanBGuardrails(e.target.checked)} />
            Plan B Guardrails
          </label>
          <button
            className="btn"
            onClick={async () => {
              const planB = { ...retInput, annual_spending: planBSpend };
              const optsB = { ...btOpts, withdrawal_order: planBOrder, enable_guardrails: planBGuardrails };
              setScenarioCmp(await api.compareRetirementScenarios('Current Plan', retInput, btOpts, `Plan B ($${planBSpend}/yr)`, planB, optsB));
            }}
          >
            Compare Scenarios A vs B
          </button>
        </div>

        {scenarioCmp && (
          <table style={{ marginTop: 12 }}>
            <thead>
              <tr><th>Metric</th><th className="num">{scenarioCmp.plan_a_label}</th><th className="num">{scenarioCmp.plan_b_label}</th></tr>
            </thead>
            <tbody>
              <tr><td>Monte Carlo Success %</td><td className="num">{scenarioCmp.plan_a_mc_success_pct}%</td><td className="num">{scenarioCmp.plan_b_mc_success_pct}%</td></tr>
              <tr><td>Historical Cohort Success %</td><td className="num">{scenarioCmp.plan_a_hist_success_pct}%</td><td className="num">{scenarioCmp.plan_b_hist_success_pct}%</td></tr>
              <tr><td>Median Monte Carlo End</td><td className="num">{fmtUsd(scenarioCmp.plan_a_p50_end)}</td><td className="num">{fmtUsd(scenarioCmp.plan_b_p50_end)}</td></tr>
              <tr><td>Historical Median End</td><td className="num">{fmtUsd(scenarioCmp.plan_a_hist_median_end)}</td><td className="num">{fmtUsd(scenarioCmp.plan_b_hist_median_end)}</td></tr>
            </tbody>
          </table>
        )}
      </div>

      <div className="card">
        <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
          <h2 style={{ margin: 0 }}>Year-End Tax-Loss Harvesting &amp; Unified Tax Prep Packet</h2>
          <div className="row" style={{ gap: 8 }}>
            <input
              type="number"
              value={taxYear}
              onChange={(e) => setTaxYear(Number(e.target.value) || new Date().getFullYear())}
              style={{ width: 90 }}
            />
            <button
              className="btn"
              onClick={async () => {
                try {
                  setPacketHtml(await api.getTaxPrepPacketHtml(taxYear));
                } catch (e) {
                  notify(`${e}`);
                }
              }}
            >
              Preview / Print Tax Packet
            </button>
            <button
              className="btn btn-primary"
              onClick={async () => {
                const p = await api.saveFile(`Export ${taxYear} Tax Prep Packet`, `MimirWell_TaxPrepPacket_${taxYear}.html`);
                if (p) notify(await api.exportTaxPrepPacketHtml(taxYear, p));
              }}
            >
              Export Tax Packet (.html)
            </button>
          </div>
        </div>

        {taxSummary && (() => {
          const baseNet = Number(taxSummary.net_taxable_gain_loss || 0);
          const harvest = Math.max(0, simHarvestAmt);
          const adjNet = baseNet - harvest;
          const ordDeduction = adjNet < 0 ? Math.min(3000, Math.abs(adjNet)) : 0;
          const carryforward = adjNet < -3000 ? Math.abs(adjNet) - 3000 : 0;
          return (
            <>
              <div className="kpi-grid" style={{ marginBottom: 12 }}>
                <div className="kpi">
                  <div className="label">YTD Realized ST / LT</div>
                  <div className="val tabular">{fmtUsd(taxSummary.total_realized_gain)}</div>
                  <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                    ST {fmtUsd(taxSummary.short_term_realized_gain)} · LT {fmtUsd(taxSummary.long_term_realized_gain)}
                  </div>
                </div>
                <div className="kpi">
                  <div className="label">Simulated Harvest ($)</div>
                  <input
                    type="number"
                    min={0}
                    step={250}
                    value={simHarvestAmt}
                    onChange={(e) => setSimHarvestAmt(Number(e.target.value) || 0)}
                    style={{ width: '100%', marginTop: 4 }}
                  />
                </div>
                <div className="kpi">
                  <div className="label">Projected Net Capital Gain</div>
                  <div className={`val tabular ${adjNet <= 0 ? 'pos' : 'neg'}`}>{fmtUsd(adjNet)}</div>
                  <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                    Ord. Offset: {fmtUsd(ordDeduction)} · Carryfwd: {fmtUsd(carryforward)}
                  </div>
                </div>
                <div className="kpi">
                  <div className="label">TLH Candidates</div>
                  <div className="val">{tlhCandidates.length}</div>
                  <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                    Avail. Loss: {fmtUsd(tlhCandidates.reduce((a, c) => a + Number(c.unrealized_loss || 0), 0))}
                  </div>
                </div>
              </div>
              {tlhCandidates.length > 0 && (
                <table>
                  <thead>
                    <tr>
                      <th>Ticker</th>
                      <th>Account</th>
                      <th className="num">Unrealized Loss</th>
                      <th>Wash-Sale Check</th>
                      <th>Replacement ETFs</th>
                    </tr>
                  </thead>
                  <tbody>
                    {tlhCandidates.map((c, idx) => (
                      <tr key={idx}>
                        <td><strong>{c.ticker}</strong></td>
                        <td>{c.account_name}</td>
                        <td className="num neg">{fmtUsd(c.unrealized_loss)}</td>
                        <td><span className={`badge ${c.wash_sale_conflict ? 'badge-sell' : 'badge-strong'}`}>{c.wash_sale_reason}</span></td>
                        <td style={{ fontSize: 12 }}>{c.replacement_etfs.join(', ') || '—'}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </>
          );
        })()}
      </div>

      <SocialSecurityPanel spouseAAge={retInput.spouse_a_age} spouseBAge={retInput.spouse_b_age} notify={notify} />
      <CharitableDafPanel notify={notify} />
      <WealthFlightSimPanel />
      <TaxAlphaPanel />

      {packetHtml && (
        <div
          style={{
            position: 'fixed', inset: 0, background: 'rgba(15,23,42,0.72)', zIndex: 1000,
            display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 20,
          }}
        >
          <div className="card" style={{ width: 'min(940px, 96vw)', height: '88vh', display: 'flex', flexDirection: 'column', gap: 10 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <strong>Unified Tax Prep Packet — {taxYear} (Schedule C, Schedule E, Form 8949, Retirement)</strong>
              <div style={{ display: 'flex', gap: 8 }}>
                <button
                  className="btn btn-primary"
                  onClick={() => {
                    const frame = document.getElementById('mw-tax-packet-frame') as HTMLIFrameElement | null;
                    frame?.contentWindow?.focus();
                    frame?.contentWindow?.print();
                  }}
                >
                  Print / Save PDF
                </button>
                <button className="btn" onClick={() => setPacketHtml(null)}>Close</button>
              </div>
            </div>
            <iframe
              id="mw-tax-packet-frame"
              title="Unified Tax Prep Packet"
              srcDoc={packetHtml}
              style={{ flex: 1, width: '100%', border: '1px solid var(--border)', borderRadius: 6, background: '#fff' }}
            />
          </div>
        </div>
      )}
      <EstimatedTaxAndMagiPanel />
      <RothLadderOptimizerPanel />
      <LifetimeTimelinePanel retInput={retInput} notify={notify} />
    </>
  );
}
