import React, { useEffect, useState } from 'react';
import { api, fmtUsd, PortfolioRiskAnalysis } from '../api';

export function PortfolioRiskPanel({ notify }: { notify: (msg: string) => void }) {
  const [risk, setRisk] = useState<PortfolioRiskAnalysis | null>(null);

  const loadRisk = async () => {
    try {
      setRisk(await api.getPortfolioRiskAnalysis());
    } catch (e) {
      notify(`Portfolio risk analysis failed: ${e}`);
    }
  };

  useEffect(() => {
    void loadRisk();
  }, []);

  if (!risk) return null;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14, marginTop: 14 }}>
      <div className="panel">
        <div className="panel-head">
          <div>
            <h2 style={{ margin: 0 }}>Geography, ETF Overlap &amp; Drawdown Stress Tests</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Top-5 concentration: {risk.top_5_concentration_pct.toFixed(1)}% · Effective holdings (1/HHI): {risk.effective_holdings_count.toFixed(1)}
            </div>
          </div>
          <button className="btn" onClick={() => void loadRisk()}>Refresh Risk</button>
        </div>

        <div className="grid-eq" style={{ marginBottom: 12 }}>
          <div className="surface-tint" style={{ padding: 10 }}>
            <div style={{ fontWeight: 600, marginBottom: 6 }}>Geography &amp; Asset Class Exposure</div>
            <table className="tbl">
              <thead><tr><th>Region / Bucket</th><th className="right">Value</th><th className="right">Weight</th></tr></thead>
              <tbody>
                {risk.geography_breakdown.map((g) => (
                  <tr key={g.region}>
                    <td>{g.region}</td>
                    <td className="right tabular">{fmtUsd(g.market_value)}</td>
                    <td className="right tabular"><strong>{g.weight_pct.toFixed(1)}%</strong></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="surface-tint" style={{ padding: 10 }}>
            <div style={{ fontWeight: 600, marginBottom: 6 }}>Overlap &amp; Concentration Alerts ({risk.overlap_warnings.length})</div>
            {risk.overlap_warnings.length === 0 ? (
              <div style={{ fontSize: 12, color: 'var(--emerald)' }}>No major ETF overlap or single-position concentration (&gt;15%) detected.</div>
            ) : (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                {risk.overlap_warnings.map((w, idx) => (
                  <div key={idx} style={{ padding: 8, borderRadius: 6, border: '1px solid var(--border)' }}>
                    <div className="row" style={{ justifyContent: 'space-between' }}>
                      <strong>{w.title}</strong>
                      <span className="badge">{w.combined_weight_pct.toFixed(1)}%</span>
                    </div>
                    <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 4 }}>{w.detail}</div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        <div style={{ marginBottom: 12 }}>
          <div style={{ fontWeight: 600, marginBottom: 6 }}>Historical &amp; Macro Drawdown Stress Tests</div>
          <table className="tbl">
            <thead>
              <tr>
                <th>Scenario</th>
                <th>Shock Profile</th>
                <th className="right">Est. Drawdown</th>
                <th className="right">Est. Loss</th>
                <th className="right">Post-Shock Value</th>
                <th>Worst Hit</th>
              </tr>
            </thead>
            <tbody>
              {risk.stress_tests.map((st) => (
                <tr key={st.scenario}>
                  <td><strong>{st.scenario}</strong></td>
                  <td style={{ fontSize: 12, color: 'var(--muted)' }}>{st.description}</td>
                  <td className="right tabular" style={{ color: 'var(--rose)' }}>{st.estimated_drawdown_pct.toFixed(1)}%</td>
                  <td className="right tabular" style={{ color: 'var(--rose)' }}>{fmtUsd(st.estimated_loss_usd)}</td>
                  <td className="right tabular">{fmtUsd(st.post_shock_value)}</td>
                  <td><span className="badge">{st.worst_hit_ticker}</span></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        {risk.correlation_matrix.tickers.length >= 2 && (
          <div>
            <div style={{ fontWeight: 600, marginBottom: 6 }}>
              Top Holdings Correlation Matrix ({risk.correlation_matrix.data_source === 'quote_history' ? 'Historical Returns' : 'Asset-Class Modeled'})
            </div>
            <div style={{ overflow: 'auto' }}>
              <table className="tbl">
                <thead>
                  <tr>
                    <th>Ticker</th>
                    {risk.correlation_matrix.tickers.map((t) => (
                      <th key={t} className="right">{t}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {risk.correlation_matrix.tickers.map((t, i) => (
                    <tr key={t}>
                      <td><strong>{t}</strong></td>
                      {risk.correlation_matrix.matrix[i].map((val, j) => {
                        const bg =
                          i === j
                            ? 'var(--surface-2)'
                            : val >= 0.75
                              ? 'rgba(244, 63, 94, 0.14)'
                              : val <= 0.25
                                ? 'rgba(16, 185, 129, 0.14)'
                                : undefined;
                        return (
                          <td key={j} className="right tabular" style={{ background: bg }}>
                            {val.toFixed(2)}
                          </td>
                        );
                      })}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
