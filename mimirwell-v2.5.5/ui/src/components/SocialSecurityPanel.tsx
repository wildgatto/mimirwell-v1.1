import React, { useEffect, useState } from 'react';
import { api, fmtUsd, SocialSecurityAnalysis, SocialSecurityInput } from '../api';

export function SocialSecurityPanel({
  spouseAAge,
  spouseBAge,
  notify,
}: {
  spouseAAge: number;
  spouseBAge: number;
  notify: (msg: string) => void;
}) {
  const [input, setInput] = useState<SocialSecurityInput>({
    spouse_a_age: spouseAAge || 60,
    spouse_a_fra_pia_monthly: 3200,
    spouse_b_age: spouseBAge || 58,
    spouse_b_fra_pia_monthly: 1800,
    fra_age: 67,
    cola_pct: 2.4,
    discount_rate_pct: 3.0,
    life_expectancy_a: 88,
    life_expectancy_b: 90,
    other_retirement_income: 85000,
    filing_status_mfj: true,
  });
  const [result, setResult] = useState<SocialSecurityAnalysis | null>(null);
  const [showFullGrid, setShowFullGrid] = useState(false);

  const runAnalysis = async (nextInput = input) => {
    try {
      const res = await api.analyzeSocialSecurity(nextInput);
      setResult(res);
    } catch (e) {
      notify(`Social Security analysis failed: ${e}`);
    }
  };

  useEffect(() => {
    void runAnalysis();
  }, []);

  const keyAges = [62, 65, 67, 70];

  return (
    <div className="panel" style={{ marginTop: 14 }}>
      <div className="panel-head">
        <div>
          <h2 style={{ margin: 0 }}>Social Security Claiming Age &amp; Spousal Coordination Optimizer</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Compares claiming ages 62–70 for both spouses, survivor step-up, break-even ages, Roth conversion window &amp; IRMAA cliff
          </div>
        </div>
        <button className="btn btn-primary" onClick={() => void runAnalysis()}>
          Recalculate SS Grid
        </button>
      </div>

      <div className="grid-eq" style={{ marginBottom: 12 }}>
        <label>
          Spouse A Current Age
          <input type="number" value={input.spouse_a_age} onChange={(e) => setInput({ ...input, spouse_a_age: Number(e.target.value) })} />
        </label>
        <label>
          Spouse A FRA PIA ($/mo at 67)
          <input type="number" value={input.spouse_a_fra_pia_monthly} onChange={(e) => setInput({ ...input, spouse_a_fra_pia_monthly: Number(e.target.value) })} />
        </label>
        <label>
          Spouse A Life Expectancy
          <input type="number" value={input.life_expectancy_a} onChange={(e) => setInput({ ...input, life_expectancy_a: Number(e.target.value) })} />
        </label>
        <label>
          Spouse B Current Age
          <input type="number" value={input.spouse_b_age} onChange={(e) => setInput({ ...input, spouse_b_age: Number(e.target.value) })} />
        </label>
        <label>
          Spouse B FRA PIA ($/mo at 67)
          <input type="number" value={input.spouse_b_fra_pia_monthly} onChange={(e) => setInput({ ...input, spouse_b_fra_pia_monthly: Number(e.target.value) })} />
        </label>
        <label>
          Spouse B Life Expectancy
          <input type="number" value={input.life_expectancy_b} onChange={(e) => setInput({ ...input, life_expectancy_b: Number(e.target.value) })} />
        </label>
        <label>
          COLA % / Discount Rate %
          <div className="row" style={{ gap: 6 }}>
            <input type="number" step="0.1" value={input.cola_pct} onChange={(e) => setInput({ ...input, cola_pct: Number(e.target.value) })} style={{ width: 80 }} />
            <input type="number" step="0.1" value={input.discount_rate_pct} onChange={(e) => setInput({ ...input, discount_rate_pct: Number(e.target.value) })} style={{ width: 80 }} />
          </div>
        </label>
        <label>
          Other Retirement Income ($/yr)
          <input type="number" value={input.other_retirement_income} onChange={(e) => setInput({ ...input, other_retirement_income: Number(e.target.value) })} />
        </label>
      </div>

      {result && (
        <>
          <div className="kpi-grid" style={{ marginBottom: 12 }}>
            <div className="kpi">
              <div className="k">Optimal PV Pair</div>
              <div className="v" style={{ color: 'var(--emerald)' }}>
                A:{result.optimal_pv.age_a} / B:{result.optimal_pv.age_b}
              </div>
              <div className="sub">PV: {fmtUsd(result.optimal_pv.lifetime_pv)} · Nominal: {fmtUsd(result.optimal_pv.lifetime_nominal)}</div>
            </div>
            <div className="kpi">
              <div className="k">Survivor Benefit (Max)</div>
              <div className="v">{fmtUsd(result.optimal_pv.survivor_monthly_benefit)}/mo</div>
              <div className="sub">Combined at claim: {fmtUsd(result.optimal_pv.combined_monthly_initial)}/mo</div>
            </div>
            <div className="kpi">
              <div className="k">Roth Conversion Window</div>
              <div className="v" style={{ color: 'var(--sky)' }}>{result.roth_window_years} yrs</div>
              <div className="sub">SS Taxable Est: {result.ss_taxable_pct_est}% (Provisional {fmtUsd(result.provisional_income_at_optimal_pv)})</div>
            </div>
            <div className="kpi">
              <div className="k">IRMAA Tier 1 Headroom</div>
              <div className="v" style={{ color: result.irmaa_tier1_headroom >= 0 ? 'var(--emerald)' : 'var(--rose)' }}>
                {fmtUsd(result.irmaa_tier1_headroom)}
              </div>
              <div className="sub">Below $218k MFJ Tier 1 cliff</div>
            </div>
          </div>

          <div className="grid-eq" style={{ marginBottom: 12 }}>
            <div className="surface-tint" style={{ padding: 10 }}>
              <div style={{ fontWeight: 600, marginBottom: 6 }}>Break-Even Ages</div>
              <table className="tbl">
                <thead>
                  <tr><th>Comparison</th><th className="right">Early/mo</th><th className="right">Delayed/mo</th><th className="right">Break-Even</th></tr>
                </thead>
                <tbody>
                  {result.breakevens.map((b) => (
                    <tr key={b.label}>
                      <td>{b.label}</td>
                      <td className="right tabular">{fmtUsd(b.monthly_early)}</td>
                      <td className="right tabular">{fmtUsd(b.monthly_delayed)}</td>
                      <td className="right tabular"><strong>{b.breakeven_age ? `Age ${b.breakeven_age}` : '—'}</strong></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div className="surface-tint" style={{ padding: 10 }}>
              <div className="row" style={{ justifyContent: 'space-between', marginBottom: 6 }}>
                <span style={{ fontWeight: 600 }}>Spousal Coordination Matrix ({showFullGrid ? 'All 81 Pairs' : 'Key Ages 62 / 65 / 67 / 70'})</span>
                <button className="btn btn-sm" onClick={() => setShowFullGrid((v) => !v)}>
                  {showFullGrid ? 'Key Ages Only' : 'Show All 81'}
                </button>
              </div>
              <div style={{ maxHeight: 240, overflow: 'auto' }}>
                <table className="tbl">
                  <thead>
                    <tr><th>A / B Age</th><th className="right">Combined/mo</th><th className="right">Survivor/mo</th><th className="right">Lifetime PV</th></tr>
                  </thead>
                  <tbody>
                    {result.grid
                      .filter((g) => showFullGrid || (keyAges.includes(g.age_a) && keyAges.includes(g.age_b)))
                      .sort((a, b) => b.lifetime_pv - a.lifetime_pv)
                      .map((g) => {
                        const isBest = g.age_a === result.optimal_pv.age_a && g.age_b === result.optimal_pv.age_b;
                        return (
                          <tr key={`${g.age_a}-${g.age_b}`} style={isBest ? { background: 'var(--emerald-soft)' } : undefined}>
                            <td><strong>{g.age_a} / {g.age_b}</strong> {isBest && <span className="badge">Best PV</span>}</td>
                            <td className="right tabular">{fmtUsd(g.combined_monthly_initial)}</td>
                            <td className="right tabular">{fmtUsd(g.survivor_monthly_benefit)}</td>
                            <td className="right tabular"><strong>{fmtUsd(g.lifetime_pv)}</strong></td>
                          </tr>
                        );
                      })}
                  </tbody>
                </table>
              </div>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
