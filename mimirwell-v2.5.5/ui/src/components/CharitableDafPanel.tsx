import React, { useEffect, useState } from 'react';
import { api, CharitableGift, CharitablePlanResult, fmtUsd } from '../api';

export function CharitableDafPanel({ notify }: { notify: (msg: string) => void }) {
  const [gifts, setGifts] = useState<CharitableGift[]>([]);
  const [plan, setPlan] = useState<CharitablePlanResult | null>(null);

  const [filingStatus, setFilingStatus] = useState<'MFJ' | 'SINGLE'>('MFJ');
  const [margPct, setMargPct] = useState('24');
  const [ltcgPct, setLtcgPct] = useState('15');
  const [annualGiving, setAnnualGiving] = useState('12000');
  const [otherItemized, setOtherItemized] = useState('18000');
  const [stockFmv, setStockFmv] = useState('24000');
  const [stockBasis, setStockBasis] = useState('8000');
  const [bunchYears, setBunchYears] = useState('2');
  const [age, setAge] = useState('62');
  const [annualRmd, setAnnualRmd] = useState('35000');
  const [qcdAmt, setQcdAmt] = useState('10000');

  const [recipient, setRecipient] = useState('');
  const [vehicle, setVehicle] = useState('Appreciated Stock');
  const [ticker, setTicker] = useState('');
  const [fmv, setFmv] = useState('2500');
  const [basis, setBasis] = useState('1000');

  const load = async () => {
    try {
      const [g, p] = await Promise.all([
        api.listCharitableGifts(),
        api.analyzeCharitablePlan({
          filing_status: filingStatus,
          marginal_tax_pct: parseFloat(margPct) || 24,
          ltcg_tax_pct: parseFloat(ltcgPct) || 15,
          annual_giving_target: parseFloat(annualGiving) || 0,
          other_itemized_deductions: parseFloat(otherItemized) || 0,
          appreciated_stock_fmv: parseFloat(stockFmv) || 0,
          appreciated_stock_basis: parseFloat(stockBasis) || 0,
          bunching_years: parseInt(bunchYears, 10) || 2,
          age: parseInt(age, 10) || 62,
          annual_rmd: parseFloat(annualRmd) || 0,
          qcd_amount: parseFloat(qcdAmt) || 0,
        }),
      ]);
      setGifts(g);
      setPlan(p);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    load();
  }, [filingStatus, margPct, ltcgPct, annualGiving, otherItemized, stockFmv, stockBasis, bunchYears, age, annualRmd, qcdAmt]);

  const addGift = async () => {
    if (!recipient.trim()) {
      notify('Recipient / DAF name is required.');
      return;
    }
    try {
      const today = new Date().toISOString().slice(0, 10);
      await api.upsertCharitableGift({
        id: '',
        gift_date: today,
        recipient: recipient.trim(),
        vehicle,
        ticker: ticker.trim().toUpperCase(),
        shares: '0',
        fair_market_value: fmv || '0',
        cost_basis: basis || '0',
        tax_year: parseInt(today.slice(0, 4), 10) || 2026,
        notes: '',
      });
      setRecipient('');
      setTicker('');
      await load();
      notify('Charitable gift logged.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <h2 style={{ margin: '0 0 4px 0' }}>Charitable Giving, Donor-Advised Fund (DAF) &amp; QCD Planner</h2>
      <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 12 }}>
        Compare standard deduction vs. multi-year DAF bunching with appreciated stock, plus age 70½+ Qualified Charitable Distributions (QCD).
      </div>

      {plan && (
        <>
          <div style={{ padding: 10, borderRadius: 6, border: '1px solid var(--teal)', background: 'var(--teal-soft)', marginBottom: 12, fontSize: 12.5 }}>
            <strong>Strategy Summary:</strong> {plan.recommendation}
          </div>
          <div className="grid-4" style={{ marginBottom: 12 }}>
            <div className="kpi-card">
              <div className="kpi-label">Std vs Annual Itemized</div>
              <div className="kpi-value tabular">{fmtUsd(plan.standard_deduction)} / {fmtUsd(plan.annual_itemized_total)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">DAF Bunched Tax Saved</div>
              <div className="kpi-value tabular pos">{fmtUsd(plan.daf_bunching_tax_saved_over_cycle)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">LTCG Tax Avoided (Stock)</div>
              <div className="kpi-value tabular pos">{fmtUsd(plan.capital_gains_avoided_via_stock)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">QCD RMD Offset / Tax Saved</div>
              <div className="kpi-value tabular">{plan.qcd_eligible ? `${fmtUsd(plan.qcd_rmd_offset)} / ${fmtUsd(plan.qcd_agi_tax_saved)}` : 'Age < 70½'}</div>
            </div>
          </div>
        </>
      )}

      <div className="form-grid" style={{ marginBottom: 10 }}>
        <label>
          Filing
          <select value={filingStatus} onChange={(e) => setFilingStatus(e.target.value as 'MFJ' | 'SINGLE')}>
            <option value="MFJ">MFJ</option>
            <option value="SINGLE">Single</option>
          </select>
        </label>
        <label>Marginal Tax % <input className="tabular" value={margPct} onChange={(e) => setMargPct(e.target.value)} /></label>
        <label>LTCG Rate % <input className="tabular" value={ltcgPct} onChange={(e) => setLtcgPct(e.target.value)} /></label>
        <label>Annual Giving ($) <input className="tabular" value={annualGiving} onChange={(e) => setAnnualGiving(e.target.value)} /></label>
        <label>Other Itemized ($) <input className="tabular" value={otherItemized} onChange={(e) => setOtherItemized(e.target.value)} /></label>
        <label>Bunch Years <input className="tabular" value={bunchYears} onChange={(e) => setBunchYears(e.target.value)} /></label>
        <label>Stock FMV ($) <input className="tabular" value={stockFmv} onChange={(e) => setStockFmv(e.target.value)} /></label>
        <label>Stock Basis ($) <input className="tabular" value={stockBasis} onChange={(e) => setStockBasis(e.target.value)} /></label>
        <label>Age <input className="tabular" value={age} onChange={(e) => setAge(e.target.value)} /></label>
        <label>Est. RMD ($) <input className="tabular" value={annualRmd} onChange={(e) => setAnnualRmd(e.target.value)} /></label>
        <label>QCD Amount ($) <input className="tabular" value={qcdAmt} onChange={(e) => setQcdAmt(e.target.value)} /></label>
      </div>

      <div className="form-grid" style={{ marginBottom: 10 }}>
        <label>Recipient / DAF <input value={recipient} onChange={(e) => setRecipient(e.target.value)} placeholder="Fidelity Charitable / Charity" /></label>
        <label>
          Vehicle
          <select value={vehicle} onChange={(e) => setVehicle(e.target.value)}>
            <option value="Appreciated Stock">Appreciated Stock</option>
            <option value="DAF Contribution">DAF Contribution</option>
            <option value="DAF Grant">DAF Grant</option>
            <option value="QCD">QCD (IRA)</option>
            <option value="Cash">Cash</option>
          </select>
        </label>
        <label>Ticker <input value={ticker} onChange={(e) => setTicker(e.target.value)} placeholder="Optional" /></label>
        <label>FMV ($) <input className="tabular" value={fmv} onChange={(e) => setFmv(e.target.value)} /></label>
        <label>Cost Basis ($) <input className="tabular" value={basis} onChange={(e) => setBasis(e.target.value)} /></label>
      </div>
      <div className="row" style={{ justifyContent: 'flex-end', marginBottom: 12 }}>
        <button className="btn btn-primary" onClick={addGift}>+ Log Charitable Gift</button>
      </div>

      {gifts.length > 0 && (
        <table>
          <thead>
            <tr>
              <th>Date</th>
              <th>Recipient</th>
              <th>Vehicle</th>
              <th>Ticker</th>
              <th className="num">FMV</th>
              <th className="num">Basis</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {gifts.map((g) => (
              <tr key={g.id}>
                <td className="tabular">{g.gift_date}</td>
                <td>{g.recipient}</td>
                <td><span className="badge badge-hold">{g.vehicle}</span></td>
                <td>{g.ticker || '—'}</td>
                <td className="num tabular">{fmtUsd(g.fair_market_value)}</td>
                <td className="num tabular">{fmtUsd(g.cost_basis)}</td>
                <td className="num">
                  <button
                    className="btn btn-sm btn-danger"
                    onClick={async () => {
                      await api.deleteCharitableGift(g.id);
                      await load();
                    }}
                  >
                    Del
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
