import React, { useEffect, useState } from 'react';
import { api, PortfolioXRayResult } from '../api';

export const PortfolioXRayPanel: React.FC = () => {
  const [data, setData] = useState<PortfolioXRayResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.getPortfolioXray().then(setData).catch((e) => setError(String(e)));
  }, []);

  const fmt = (n: number) => `$${Math.round(n).toLocaleString()}`;

  return (
    <div className="bg-slate-900/70 border border-slate-800 rounded-xl p-4 space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-base font-semibold text-slate-100">Portfolio X-Ray Treemap & Tax-Smart Rebalance Cart</h3>
          <p className="text-xs text-slate-400">Holdings sized by weight, colored by unrealized gain, with multi-bucket tax-smart rebalance orders</p>
        </div>
        {data && (
          <div className="flex gap-3 text-xs">
            <span className="px-2.5 py-1 rounded bg-slate-800 text-slate-200">Total: <strong>{fmt(data.total_value)}</strong></span>
            <span className="px-2.5 py-1 rounded bg-emerald-950/60 border border-emerald-700/40 text-emerald-200">Est. Tax Drag: <strong>{fmt(data.estimated_total_tax_drag)}</strong></span>
          </div>
        )}
      </div>

      {error && <div className="text-xs text-rose-400">{error}</div>}

      {data && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="flex flex-wrap gap-2">
            {data.holdings.slice(0, 12).map((h) => {
              const pos = h.unrealized_gain >= 0;
              return (
                <div
                  key={`${h.symbol}-${h.tax_bucket}`}
                  style={{ flexGrow: Math.max(1, Math.round(h.weight_pct)) }}
                  className={`min-w-[110px] p-2.5 rounded-lg border ${
                    pos ? 'bg-emerald-950/40 border-emerald-700/40' : 'bg-rose-950/40 border-rose-700/40'
                  }`}
                >
                  <div className="flex justify-between items-center text-xs font-semibold text-slate-100">
                    <span>{h.symbol}</span>
                    <span>{h.weight_pct.toFixed(1)}%</span>
                  </div>
                  <div className="text-[11px] text-slate-300 mt-0.5">{fmt(h.market_value)}</div>
                  <div className={`text-[11px] ${pos ? 'text-emerald-400' : 'text-rose-400'}`}>
                    {pos ? '+' : ''}{h.gain_pct.toFixed(1)}% · {h.tax_bucket}
                  </div>
                </div>
              );
            })}
          </div>

          <div className="space-y-2">
            <div className="text-xs font-semibold text-slate-300 uppercase tracking-wider">Tax-Smart Rebalance Cart</div>
            {data.rebalance_orders.length === 0 ? (
              <div className="text-xs text-slate-400">Portfolio is within target bands.</div>
            ) : (
              <div className="space-y-1.5">
                {data.rebalance_orders.map((o, idx) => (
                  <div key={idx} className="flex items-center justify-between text-xs bg-slate-950/70 border border-slate-800 rounded-lg px-3 py-2">
                    <div>
                      <span className={`font-semibold mr-2 ${o.action === 'BUY' ? 'text-emerald-400' : 'text-amber-400'}`}>{o.action}</span>
                      <span className="text-slate-100 font-medium">{o.symbol}</span>
                      <span className="text-slate-400 ml-2">({o.tax_bucket})</span>
                      <div className="text-[11px] text-slate-400">{o.rationale}</div>
                    </div>
                    <div className="text-right">
                      <div className="text-slate-100 font-semibold">{fmt(o.amount)}</div>
                      <div className="text-[11px] text-slate-400">Tax: {fmt(o.estimated_tax_impact)}</div>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
