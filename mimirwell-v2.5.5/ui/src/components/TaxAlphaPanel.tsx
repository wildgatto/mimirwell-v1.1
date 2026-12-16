import React, { useEffect, useState } from 'react';
import { api, fmtUsd, TaxAlphaResult } from '../api';

export function TaxAlphaPanel() {
  const [ytdGains, setYtdGains] = useState(18500);
  const [tlhAvail, setTlhAvail] = useState(6400);
  const [magi, setMagi] = useState(165000);
  const [k401, setK401] = useState(19500);
  const [hsa, setHsa] = useState(6200);
  const [charitable, setCharitable] = useState(0);
  const [res, setRes] = useState<TaxAlphaResult | null>(null);

  useEffect(() => {
    const curYear = new Date().getFullYear();
    Promise.all([
      api.listLotDisposals(curYear).catch(() => []),
      api.findTlhOpportunities().catch(() => []),
      api.listCharitableGifts().catch(() => []),
    ]).then(([disposals, tlh, gifts]) => {
      const ytd = disposals
        .filter((d) => d.disposed_date.startsWith(String(curYear)))
        .reduce((s, d) => s + (parseFloat(d.realized_gain) || 0), 0);
      const tlhSum = tlh.reduce((s, t) => s + Math.abs(parseFloat(t.unrealized_loss) || 0), 0);
      const giftSum = gifts
        .filter((g) => g.tax_year === curYear)
        .reduce((s, g) => s + (parseFloat(g.fair_market_value) || 0), 0);
      if (ytd !== 0) setYtdGains(Math.round(ytd));
      if (tlhSum > 0) setTlhAvail(Math.round(tlhSum));
      if (giftSum > 0) setCharitable(Math.round(giftSum));
    });
  }, []);

  useEffect(() => {
    api
      .analyzeTaxAlpha({
        filing_status: 'MFJ',
        taxable_ordinary_income: magi,
        ytd_realized_st_gain: 0,
        ytd_realized_lt_gain: ytdGains,
        tlh_harvestable_loss: tlhAvail,
        k401_contributed: k401,
        hsa_contributed: hsa,
        ira_contributed: 7500,
        daf_contributed: charitable,
        tax_year: new Date().getFullYear(),
      })
      .then(setRes)
      .catch(() => {});
  }, [ytdGains, tlhAvail, magi, k401, hsa, charitable]);

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>&ldquo;Tax Alpha&rdquo; Year-End Harvest &amp; Bracket-Fill Command Center</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Actionable year-end tax checklist auto-seeded from YTD lot disposals, TLH opportunities, and charitable gifts.
          </div>
        </div>
        {res && (
          <span className="badge badge-buy" style={{ fontSize: 13, padding: '6px 10px' }}>
            Est. Tax Alpha: {fmtUsd(res.total_estimated_tax_alpha)}
          </span>
        )}
      </div>

      <div className="form-grid" style={{ marginBottom: 12 }}>
        <label>YTD Realized Gains ($) <input type="number" className="tabular" value={ytdGains} onChange={(e) => setYtdGains(Number(e.target.value))} /></label>
        <label>TLH Available ($) <input type="number" className="tabular" value={tlhAvail} onChange={(e) => setTlhAvail(Number(e.target.value))} /></label>
        <label>Estimated MAGI ($) <input type="number" className="tabular" value={magi} onChange={(e) => setMagi(Number(e.target.value))} /></label>
        <label>401(k) YTD ($) <input type="number" className="tabular" value={k401} onChange={(e) => setK401(Number(e.target.value))} /></label>
        <label>HSA YTD ($) <input type="number" className="tabular" value={hsa} onChange={(e) => setHsa(Number(e.target.value))} /></label>
        <label>Charitable YTD ($) <input type="number" className="tabular" value={charitable} onChange={(e) => setCharitable(Number(e.target.value))} /></label>
      </div>

      {res && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          {res.items.map((a, i) => (
            <div key={i} className="surface-tint" style={{ padding: 10, borderRadius: 6, display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 12 }}>
              <div>
                <div style={{ fontWeight: 600, fontSize: 13 }}>{a.title}</div>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>{a.detail}</div>
              </div>
              <span className="badge badge-buy" style={{ whiteSpace: 'nowrap' }}>
                +{fmtUsd(a.dollar_impact)}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
