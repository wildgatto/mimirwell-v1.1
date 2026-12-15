import React, { useEffect, useState } from 'react';
import { api, fmtUsd } from '../api';

export const PredictiveModelingPanel: React.FC = () => {
  const [purchase, setPurchase] = useState('250000');
  const [crashPct, setCrashPct] = useState('25');
  const [data, setData] = useState<any>(null);

  const run = async () => {
    try {
      const res = await api.runMonteCarloAndWhatIf(purchase, parseFloat(crashPct) || 25);
      setData(res);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    void run();
  }, []);

  if (!data) return null;

  return (
    <div className="card">
      <div className="header-row" style={{ marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>Monte Carlo 30-Yr Net Worth &amp; What-If Engine</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Starting Net Worth: <b>{fmtUsd(data.starting_net_worth)}</b>
          </div>
        </div>
        <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
          <input value={purchase} onChange={(e) => setPurchase(e.target.value)} style={{ width: 100 }} placeholder="Purchase ($)" />
          <input value={crashPct} onChange={(e) => setCrashPct(e.target.value)} style={{ width: 70 }} placeholder="Crash %" />
          <button className="btn btn-sm btn-primary" onClick={run}>Simulate</button>
        </div>
      </div>

      <table style={{ marginBottom: 12 }}>
        <thead>
          <tr>
            <th>Year</th>
            <th className="right">P10 (Conservative)</th>
            <th className="right">P50 (Median)</th>
            <th className="right">P90 (Optimistic)</th>
          </tr>
        </thead>
        <tbody>
          {data.monte_carlo_30yr.map((pt: any) => (
            <tr key={pt.year}>
              <td>Year {pt.year}</td>
              <td className="right tabular">{fmtUsd(pt.p10_net_worth)}</td>
              <td className="right tabular pos"><b>{fmtUsd(pt.p50_net_worth)}</b></td>
              <td className="right tabular">{fmtUsd(pt.p90_net_worth)}</td>
            </tr>
          ))}
        </tbody>
      </table>

      <h3 style={{ margin: '8px 0' }}>What-If Stress Scenarios</h3>
      <table>
        <thead>
          <tr>
            <th>Scenario</th>
            <th className="right">Immediate Impact</th>
            <th className="right">10-Yr Delta</th>
            <th>Vault Readiness Note</th>
          </tr>
        </thead>
        <tbody>
          {data.what_if_scenarios.map((s: any, i: number) => (
            <tr key={i}>
              <td><b>{s.scenario_name}</b></td>
              <td className="right tabular neg">{fmtUsd(s.immediate_net_worth_impact)}</td>
              <td className="right tabular neg">{fmtUsd(s.projected_10yr_delta)}</td>
              <td style={{ fontSize: 12 }}>{s.vault_readiness_note}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
