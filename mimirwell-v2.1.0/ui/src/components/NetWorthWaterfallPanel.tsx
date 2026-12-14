import React, { useEffect, useState } from 'react';
import { api, NetWorthWaterfallResult } from '../api';

export const NetWorthWaterfallPanel: React.FC = () => {
  const [data, setData] = useState<NetWorthWaterfallResult | null>(null);

  useEffect(() => {
    api.getNetWorthWaterfall().then(setData).catch(() => {});
  }, []);

  const fmt = (n: number) => `$${Math.round(n).toLocaleString()}`;

  return (
    <div className="bg-slate-900/70 border border-slate-800 rounded-xl p-4 space-y-4">
      <div>
        <h3 className="text-base font-semibold text-slate-100">Net Worth "Time Machine" Waterfall & Milestone Trophy Room</h3>
        <p className="text-xs text-slate-400">12-month net worth attribution (Savings vs. Market Gains) and unlockable milestone badges</p>
      </div>

      {data && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="space-y-2">
            {data.steps.map((s, i) => (
              <div key={i} className="flex items-center justify-between text-xs bg-slate-950/60 border border-slate-800 rounded-lg px-3 py-2">
                <span className="text-slate-300 font-medium">{s.label}</span>
                <span className={`font-semibold ${
                  s.step_type === 'positive' ? 'text-emerald-400' : s.step_type === 'negative' ? 'text-rose-400' : 'text-slate-100'
                }`}>
                  {s.step_type === 'positive' ? '+' : ''}{fmt(s.amount)}
                </span>
              </div>
            ))}
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-3 gap-2">
            {data.trophies.map((t) => (
              <div
                key={t.id}
                className={`p-2.5 rounded-lg border text-xs ${
                  t.unlocked ? 'bg-amber-950/40 border-amber-600/50 text-amber-100' : 'bg-slate-950/50 border-slate-800 text-slate-400'
                }`}
              >
                <div className="font-semibold">{t.unlocked ? '🏆 ' : '🔒 '}{t.title}</div>
                <div className="text-[11px] mt-1">{t.progress_pct.toFixed(0)}% complete</div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
