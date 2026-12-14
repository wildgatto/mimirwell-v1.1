import React, { useEffect, useState } from 'react';
import { api, TaxAlphaResult } from '../api';

export const TaxAlphaPanel: React.FC = () => {
  const [income, setIncome] = useState(220000);
  const [tlhLoss, setTlhLoss] = useState(6500);
  const [k401, setK401] = useState(18500);
  const [hsa, setHsa] = useState(5000);
  const [result, setResult] = useState<TaxAlphaResult | null>(null);

  useEffect(() => {
    api.analyzeTaxAlpha({
      filing_status: 'MFJ',
      taxable_ordinary_income: income,
      ytd_realized_st_gain: 1500,
      ytd_realized_lt_gain: 8000,
      tlh_harvestable_loss: tlhLoss,
      k401_contributed: k401,
      hsa_contributed: hsa,
      ira_contributed: 7500,
      daf_contributed: 0,
      tax_year: 2026,
    }).then(setResult).catch(() => {});
  }, [income, tlhLoss, k401, hsa]);

  const fmt = (n: number) => `$${Math.round(n).toLocaleString()}`;

  return (
    <div className="bg-slate-900/70 border border-slate-800 rounded-xl p-4 space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-base font-semibold text-slate-100">"Tax Alpha" Year-End Harvest & Bracket-Fill Command Center</h3>
          <p className="text-xs text-slate-400">Unified year-end checklist: TLH, 0%/15% LTCG headroom, Roth conversion headroom, and 401(k)/HSA/IRA deadlines</p>
        </div>
        {result && (
          <span className="px-3 py-1 rounded bg-emerald-950/60 border border-emerald-700/40 text-emerald-200 text-xs">
            Est. Tax Alpha: <strong>{fmt(result.total_estimated_tax_alpha)}</strong>
          </span>
        )}
      </div>

      <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-xs">
        <label className="space-y-1">
          <span className="text-slate-400">Taxable Income</span>
          <input type="number" value={income} onChange={(e) => setIncome(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
        <label className="space-y-1">
          <span className="text-slate-400">Harvestable TLH</span>
          <input type="number" value={tlhLoss} onChange={(e) => setTlhLoss(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
        <label className="space-y-1">
          <span className="text-slate-400">401(k) YTD</span>
          <input type="number" value={k401} onChange={(e) => setK401(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
        <label className="space-y-1">
          <span className="text-slate-400">HSA YTD</span>
          <input type="number" value={hsa} onChange={(e) => setHsa(Number(e.target.value) || 0)} className="w-full bg-slate-950 border border-slate-700 rounded px-2 py-1 text-slate-100" />
        </label>
      </div>

      {result && (
        <div className="space-y-2">
          <div className="flex flex-wrap gap-3 text-xs text-slate-300">
            <span>0% LTCG Headroom: <strong>{fmt(result.ltcg_0_pct_headroom)}</strong></span>
            <span>15% LTCG Headroom: <strong>{fmt(result.ltcg_15_pct_headroom)}</strong></span>
            <span>24% Roth Conv. Headroom: <strong>{fmt(result.roth_conversion_headroom)}</strong></span>
          </div>
          <div className="space-y-1.5">
            {result.items.map((item) => (
              <div key={item.id} className="flex items-center justify-between text-xs bg-slate-950/60 border border-slate-800 rounded-lg px-3 py-2">
                <div>
                  <span className="font-semibold text-slate-100">{item.title}</span>
                  <span className={`ml-2 px-1.5 py-0.5 rounded text-[10px] ${item.status === 'Maxed' ? 'bg-emerald-950 text-emerald-300' : 'bg-amber-950 text-amber-300'}`}>
                    {item.status}
                  </span>
                  <div className="text-[11px] text-slate-400">{item.detail}</div>
                </div>
                <div className="text-emerald-400 font-semibold">+{fmt(item.dollar_impact)}</div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
