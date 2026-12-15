import React, { useEffect, useState } from 'react';
import { api, fmtUsd, PortfolioXRayResult } from '../api';

export function PortfolioXRayPanel() {
  const [xray, setXray] = useState<PortfolioXRayResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = () => {
    api
      .getPortfolioXray()
      .then((d) => {
        setXray(d);
        setError(null);
      })
      .catch((e) => setError(String(e)));
  };

  useEffect(() => {
    load();
  }, []);

  if (error) {
    return (
      <div className="card" style={{ marginTop: 16 }}>
        <div style={{ color: 'var(--red, #ef4444)', fontSize: 13 }}>X-Ray error: {error}</div>
      </div>
    );
  }
  if (!xray) return null;

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
        <div>
          <h2 style={{ margin: 0 }}>Portfolio X-Ray Heatmap &amp; Tax-Smart Rebalance Cart</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Holdings sized by market value and colored by unrealized gain/loss; rebalance orders use your configured Allocation Targets.
          </div>
        </div>
        <button onClick={load} className="btn btn-sm">Refresh X-Ray</button>
      </div>

      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6, marginBottom: 14 }}>
        {xray.holdings.slice(0, 18).map((h, i) => {
          const isPos = h.gain_pct >= 0;
          const basisPct = Math.max(8, Math.min(34, h.weight_pct * 2.2));
          return (
            <div
              key={`${h.symbol}-${i}`}
              className="surface-tint"
              style={{
                flex: `1 1 ${basisPct}%`,
                minWidth: 115,
                padding: 8,
                borderRadius: 6,
                borderLeft: `3px solid ${isPos ? 'var(--teal)' : 'var(--red, #ef4444)'}`,
              }}
            >
              <div className="row" style={{ justifyContent: 'space-between', fontWeight: 700, fontSize: 12.5 }}>
                <span>{h.symbol}</span>
                <span className={`tabular ${isPos ? 'pos' : 'neg'}`}>
                  {isPos ? '+' : ''}{h.gain_pct.toFixed(1)}%
                </span>
              </div>
              <div className="tabular" style={{ fontSize: 11.5, color: 'var(--muted)', marginTop: 2 }}>
                {fmtUsd(h.market_value)} · {h.weight_pct.toFixed(1)}%
              </div>
              <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>{h.tax_bucket}</div>
            </div>
          );
        })}
      </div>

      {xray.rebalance_orders.length > 0 && (
        <div>
          <div style={{ fontSize: 12.5, fontWeight: 600, marginBottom: 6 }}>
            Tax-Smart Rebalance Cart (Total Value: {fmtUsd(xray.total_value)})
          </div>
          <table>
            <thead>
              <tr>
                <th>Action</th>
                <th>Asset Class</th>
                <th>Target Bucket</th>
                <th className="num">Amount</th>
                <th>Rationale</th>
              </tr>
            </thead>
            <tbody>
              {xray.rebalance_orders.map((o, idx) => (
                <tr key={idx}>
                  <td>
                    <span className={`badge ${o.action === 'BUY' ? 'badge-buy' : 'badge-sell'}`}>
                      {o.action}
                    </span>
                  </td>
                  <td><strong>{o.asset_class}</strong></td>
                  <td>{o.tax_bucket}</td>
                  <td className="num tabular">{fmtUsd(o.amount)}</td>
                  <td style={{ fontSize: 11.5, color: 'var(--muted)' }}>{o.rationale}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
