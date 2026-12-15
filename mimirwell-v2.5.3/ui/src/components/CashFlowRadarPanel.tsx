import React, { useEffect, useState } from 'react';
import { api, CashFlowRadarResult, fmtUsd } from '../api';

export function CashFlowRadarPanel() {
  const [radar, setRadar] = useState<CashFlowRadarResult | null>(null);

  useEffect(() => {
    api.getCashflowRadar().then(setRadar).catch(() => {});
  }, []);

  if (!radar) return null;

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
        <div>
          <h2 style={{ margin: 0 }}>Subscription Vampire Radar &amp; Runway Burn Gauge</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Emergency cash runway at current vs. lean burn, plus recurring charge &amp; price-creep detection.
          </div>
        </div>
        <span className="badge badge-buy">
          No-Spend Streak: {radar.no_spend_streak_days}d
        </span>
      </div>

      <div className="grid-4" style={{ marginBottom: 14 }}>
        <div className="kpi-card">
          <div className="kpi-label">Liquid Cash</div>
          <div className="kpi-value tabular">{fmtUsd(radar.liquid_cash)}</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Monthly Burn (Current)</div>
          <div className="kpi-value tabular">{fmtUsd(radar.monthly_current_burn)}</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Runway (Current Burn)</div>
          <div className="kpi-value tabular pos">{radar.runway_months_current} mo</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Runway (Lean Burn)</div>
          <div className="kpi-value tabular">{radar.runway_months_lean} mo</div>
        </div>
      </div>

      {radar.vampires.length > 0 && (
        <div>
          <div style={{ fontSize: 12.5, fontWeight: 600, marginBottom: 6 }}>
            Detected Recurring Charges &amp; Price Hikes ({radar.vampires.length})
          </div>
          <table>
            <thead>
              <tr>
                <th>Merchant</th>
                <th className="num">Occurrences</th>
                <th className="num">Avg Charge</th>
                <th className="num">Est. Annual</th>
                <th>Flag</th>
              </tr>
            </thead>
            <tbody>
              {radar.vampires.slice(0, 8).map((v, i) => (
                <tr key={i}>
                  <td><strong>{v.merchant}</strong></td>
                  <td className="num tabular">{v.occurrences}</td>
                  <td className="num tabular">{fmtUsd(v.monthly_cost)}</td>
                  <td className="num tabular">{fmtUsd(v.annual_cost)}</td>
                  <td>
                    {v.price_hike_pct && v.price_hike_pct > 2 ? (
                      <span className="badge badge-sell">+{v.price_hike_pct.toFixed(1)}% hike</span>
                    ) : (
                      <span className="badge badge-hold">Recurring</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
