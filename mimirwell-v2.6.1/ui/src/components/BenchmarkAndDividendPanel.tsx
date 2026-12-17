import React, { useEffect, useState } from 'react';
import { api } from '../api';

export const BenchmarkAndDividendPanel: React.FC = () => {
  const [horizon, setHorizon] = useState<'1M' | 'YTD' | '1Y' | '3Y' | '5Y' | 'All'>('1Y');
  const [bench, setBench] = useState<any>(null);
  const [divs, setDivs] = useState<any[]>([]);

  useEffect(() => {
    api.getPortfolioBenchmark(horizon).then(setBench).catch(() => {});
  }, [horizon]);

  useEffect(() => {
    api.projectDividends().then(setDivs).catch(() => {});
  }, []);

  const totalAnnualDiv = divs.reduce((acc, d) => acc + (Number(d.projected_annual_dividend || d.annual_dividend || 0)), 0);

  return (
    <div className="panel" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <div>
          <h3 style={{ margin: 0 }}>TWR / XIRR Benchmarking &amp; 12-Month Dividend Forecast</h3>
          <p style={{ margin: '4px 0 0', fontSize: '0.85rem', opacity: 0.75 }}>
            Cashflow-adjusted Time-Weighted &amp; Money-Weighted returns vs. SPY &amp; 60/40
          </p>
        </div>
        <div style={{ display: 'flex', gap: 4 }}>
          {(['1M', 'YTD', '1Y', '3Y', '5Y', 'All'] as const).map(h => (
            <button
              key={h}
              className={horizon === h ? 'btn-primary' : 'btn-secondary'}
              style={{ padding: '4px 10px', fontSize: '0.8rem' }}
              onClick={() => setHorizon(h)}
            >
              {h}
            </button>
          ))}
        </div>
      </div>

      {bench && (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: 10, marginBottom: 14 }}>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>Portfolio TWR ({bench.horizon})</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem', color: bench.portfolio_twr_pct >= 0 ? '#4ade80' : '#f87171' }}>
              {bench.portfolio_twr_pct.toFixed(2)}%
            </div>
          </div>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>Portfolio XIRR</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem' }}>{bench.portfolio_xirr_pct.toFixed(2)}%</div>
          </div>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>SPY Benchmark</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem' }}>{bench.spy_return_pct.toFixed(2)}%</div>
          </div>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>60/40 Benchmark</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem' }}>{bench.balanced_60_40_pct.toFixed(2)}%</div>
          </div>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>Alpha vs SPY</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem', color: bench.alpha_vs_spy_pct >= 0 ? '#4ade80' : '#f87171' }}>
              {bench.alpha_vs_spy_pct >= 0 ? '+' : ''}{bench.alpha_vs_spy_pct.toFixed(2)}%
            </div>
          </div>
        </div>
      )}

      <div style={{ padding: 12, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
          <h4 style={{ margin: 0 }}>12-Month Forward Dividend Forecast</h4>
          <span style={{ fontWeight: 700, color: '#4ade80' }}>
            Est. Annual: ${totalAnnualDiv.toLocaleString('en-US', { maximumFractionDigits: 0 })}
          </span>
        </div>
        {divs.length === 0 ? (
          <p style={{ fontSize: '0.85rem', opacity: 0.7, margin: 0 }}>No dividend-paying holdings detected yet.</p>
        ) : (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(160px, 1fr))', gap: 8 }}>
            {divs.slice(0, 12).map((d, i) => (
              <div key={i} style={{ fontSize: '0.82rem', padding: '6px 8px', borderRadius: 6, background: 'rgba(255,255,255,0.02)' }}>
                <strong>{d.ticker || d.month || `Item ${i + 1}`}</strong>: ${Number(d.projected_annual_dividend || d.annual_dividend || 0).toFixed(2)}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
};
