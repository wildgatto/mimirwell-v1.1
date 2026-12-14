import React, { useEffect, useState } from 'react';
import { api, CashFlowRadarResult } from '../api';

export const CashFlowRadarPanel: React.FC = () => {
  const [data, setData] = useState<CashFlowRadarResult | null>(null);

  useEffect(() => {
    api.getCashflowRadar().then(setData).catch(() => {});
  }, []);

  const fmt = (n: number) => `$${Math.round(n).toLocaleString()}`;

  return (
    <div className="bg-slate-900/70 border border-slate-800 rounded-xl p-4 space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-base font-semibold text-slate-100">Subscription Vampire Radar & Runway Burn Gauge</h3>
          <p className="text-xs text-slate-400">Emergency cash runway (current vs. lean burn), no-spend streak, and recurring subscription price-hike detector</p>
        </div>
        {data && (
          <div className="flex gap-2 text-xs">
            <span className="px-2.5 py-1 rounded bg-emerald-950/60 border border-emerald-700/40 text-emerald-200">
              No-Spend Streak: <strong>{data.no_spend_streak_days}d</strong>
            </span>
          </div>
        )}
      </div>

      {data && (
        <>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-xs">
            <div className="bg-slate-950/70 border border-slate-800 rounded-lg p-3">
              <div className="text-slate-400">Liquid Cash</div>
              <div className="text-lg font-bold text-slate-100">{fmt(data.liquid_cash)}</div>
            </div>
            <div className="bg-slate-950/70 border border-slate-800 rounded-lg p-3">
              <div className="text-slate-400">Current Runway</div>
              <div className="text-lg font-bold text-indigo-400">{data.runway_months_current.toFixed(1)} mo</div>
              <div className="text-[11px] text-slate-500">{fmt(data.monthly_current_burn)}/mo burn</div>
            </div>
            <div className="bg-slate-950/70 border border-slate-800 rounded-lg p-3">
              <div className="text-slate-400">Lean Runway</div>
              <div className="text-lg font-bold text-emerald-400">{data.runway_months_lean.toFixed(1)} mo</div>
              <div className="text-[11px] text-slate-500">{fmt(data.monthly_lean_burn)}/mo lean</div>
            </div>
            <div className="bg-slate-950/70 border border-slate-800 rounded-lg p-3">
              <div className="text-slate-400">Subscriptions / Yr</div>
              <div className="text-lg font-bold text-amber-400">{fmt(data.total_annual_subscriptions)}</div>
              <div className="text-[11px] text-slate-500">{fmt(data.total_monthly_subscriptions)}/mo</div>
            </div>
          </div>

          {data.vampires.length > 0 && (
            <div className="space-y-1.5">
              <div className="text-xs font-semibold text-slate-300 uppercase tracking-wider">Detected Recurring Charges</div>
              {data.vampires.slice(0, 8).map((v, i) => (
                <div key={i} className="flex items-center justify-between text-xs bg-slate-950/60 border border-slate-800 rounded-lg px-3 py-2">
                  <div>
                    <span className="font-medium text-slate-100">{v.merchant}</span>
                    <span className={`ml-2 px-1.5 py-0.5 rounded text-[10px] ${v.price_hike_pct ? 'bg-rose-950 text-rose-300' : 'bg-slate-800 text-slate-300'}`}>
                      {v.flag}{v.price_hike_pct ? ` +${v.price_hike_pct.toFixed(1)}%` : ''}
                    </span>
                  </div>
                  <div className="text-slate-200 font-semibold">{fmt(v.monthly_cost)}/mo · {fmt(v.annual_cost)}/yr</div>
                </div>
              ))}
            </div>
          )}
        </>
      )}
    </div>
  );
};
