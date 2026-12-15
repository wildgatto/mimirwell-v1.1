import React, { useEffect, useState } from 'react';
import { api, fmtUsd, NetWorthWaterfallResult } from '../api';

export function NetWorthWaterfallPanel() {
  const [data, setData] = useState<NetWorthWaterfallResult | null>(null);

  useEffect(() => {
    api.getNetWorthWaterfall().then(setData).catch(() => {});
  }, []);

  if (!data) return null;

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
        <div>
          <h2 style={{ margin: 0 }}>Net Worth &ldquo;Time Machine&rdquo; Waterfall &amp; Milestone Trophy Room</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            12-month net worth attribution (Net Savings vs. Market &amp; Appreciation) and unlocked wealth milestones.
          </div>
        </div>
        <span className="badge badge-hold">
          Current Net Worth: {fmtUsd(data.ending_net_worth)}
        </span>
      </div>

      <div className="grid-4" style={{ marginBottom: 14 }}>
        <div className="kpi-card">
          <div className="kpi-label">12m Ago Net Worth</div>
          <div className="kpi-value tabular">{fmtUsd(data.starting_net_worth)}</div>
        </div>
        {data.steps.slice(0, 3).map((s, idx) => (
          <div key={idx} className="kpi-card">
            <div className="kpi-label">{s.label}</div>
            <div className={`kpi-value tabular ${s.amount >= 0 ? 'pos' : 'neg'}`}>
              {s.amount >= 0 ? '+' : ''}{fmtUsd(s.amount)}
            </div>
          </div>
        ))}
      </div>

      <div style={{ fontSize: 12.5, fontWeight: 600, marginBottom: 8 }}>Milestone Trophy Room</div>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(175px, 1fr))', gap: 8 }}>
        {data.trophies.map((m) => (
          <div
            key={m.id}
            className="surface-tint"
            style={{
              padding: 10,
              borderRadius: 6,
              border: `1px solid ${m.unlocked ? 'var(--teal)' : 'var(--border)'}`,
              opacity: m.unlocked ? 1 : 0.6,
            }}
          >
            <div style={{ fontWeight: 700, fontSize: 12.5 }}>
              {m.unlocked ? '🏆 ' : '🔒 '}{m.title}
            </div>
            <div className="tabular" style={{ fontSize: 11, color: 'var(--muted)', marginTop: 2 }}>
              Target: {fmtUsd(m.target_value)}
            </div>
            <div className="tabular" style={{ fontSize: 11, color: m.unlocked ? 'var(--teal)' : 'var(--muted)', marginTop: 4 }}>
              {m.unlocked ? 'Unlocked' : `${m.progress_pct.toFixed(0)}%`}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
