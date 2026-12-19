import React, { useEffect, useState } from 'react';
import { api, EquityCompAnalysis, EquityGrant, fmtUsd } from '../api';

export function EquityCompPanel({ notify }: { notify: (msg: string) => void }) {
  const [grants, setGrants] = useState<EquityGrant[]>([]);
  const [analysis, setAnalysis] = useState<EquityCompAnalysis | null>(null);
  const [filingStatus, setFilingStatus] = useState<'MFJ' | 'SINGLE'>('MFJ');

  const [company, setCompany] = useState('');
  const [ticker, setTicker] = useState('');
  const [grantType, setGrantType] = useState('RSU');
  const [totalShares, setTotalShares] = useState('400');
  const [vestedShares, setVestedShares] = useState('100');
  const [strikePrice, setStrikePrice] = useState('0');
  const [fmv, setFmv] = useState('150');
  const [nextVestDate, setNextVestDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [cadenceMonths, setCadenceMonths] = useState('3');
  const [sharesPerVest, setSharesPerVest] = useState('25');
  const [suppPct, setSuppPct] = useState('22');
  const [margPct, setMargPct] = useState('35');

  const load = async (fs = filingStatus) => {
    try {
      const [g, a] = await Promise.all([api.listEquityGrants(), api.analyzeEquityComp(fs)]);
      setGrants(g);
      setAnalysis(a);
    } catch {
      // ignore initial
    }
  };

  useEffect(() => {
    load(filingStatus);
  }, [filingStatus]);

  const addGrant = async () => {
    if (!company.trim() || !ticker.trim()) {
      notify('Company and Ticker are required.');
      return;
    }
    try {
      await api.upsertEquityGrant({
        id: '',
        account_id: '',
        company: company.trim(),
        ticker: ticker.trim().toUpperCase(),
        grant_type: grantType,
        grant_date: new Date().toISOString().slice(0, 10),
        total_shares: totalShares || '0',
        vested_shares: vestedShares || '0',
        strike_price: strikePrice || '0',
        current_fmv: fmv || '0',
        vest_cadence_months: parseInt(cadenceMonths, 10) || 3,
        next_vest_date: nextVestDate,
        shares_per_vest: sharesPerVest || '0',
        supplemental_withholding_pct: parseFloat(suppPct) || 22,
        marginal_tax_pct: parseFloat(margPct) || 35,
        notes: '',
      });
      setCompany('');
      setTicker('');
      await load();
      notify('Equity grant saved.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>Equity Compensation (RSU / ISO / ESPP Vesting &amp; AMT Tracker)</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Track vest schedules, supplemental withholding tax gaps, ISO AMT exemption headroom, and single-company concentration.
          </div>
        </div>
        <select value={filingStatus} onChange={(e) => setFilingStatus(e.target.value as 'MFJ' | 'SINGLE')}>
          <option value="MFJ">MFJ (AMT Exemption $137k)</option>
          <option value="SINGLE">Single (AMT Exemption $88.1k)</option>
        </select>
      </div>

      {analysis && (
        <>
          {analysis.concentration_alert && (
            <div style={{ padding: 10, borderRadius: 6, border: '1px solid var(--amber)', background: 'var(--amber-soft)', marginBottom: 12, fontSize: 12.5 }}>
              <strong>Concentration Alert:</strong> {analysis.concentration_alert}
            </div>
          )}
          <div className="grid-4" style={{ marginBottom: 12 }}>
            <div className="kpi-card">
              <div className="kpi-label">Vested / Unvested Value</div>
              <div className="kpi-value tabular">{fmtUsd(analysis.total_vested_value)} / {fmtUsd(analysis.total_unvested_value)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Next 12m Gross Vests</div>
              <div className="kpi-value tabular">{fmtUsd(analysis.next_12m_vest_value)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Est. Withholding Tax Gap</div>
              <div className={`kpi-value tabular ${analysis.next_12m_tax_gap > 0 ? 'neg' : 'pos'}`}>
                {fmtUsd(analysis.next_12m_tax_gap)}
              </div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">ISO AMT Headroom</div>
              <div className="kpi-value tabular">{fmtUsd(analysis.iso_amt_headroom_mfj)}</div>
            </div>
          </div>
        </>
      )}

      <div className="form-grid" style={{ marginBottom: 12 }}>
        <label>Company <input value={company} onChange={(e) => setCompany(e.target.value)} placeholder="Acme Corp" /></label>
        <label>Ticker <input value={ticker} onChange={(e) => setTicker(e.target.value)} placeholder="ACME" /></label>
        <label>
          Type
          <select value={grantType} onChange={(e) => setGrantType(e.target.value)}>
            <option value="RSU">RSU</option>
            <option value="ISO">ISO</option>
            <option value="NSO">NSO</option>
            <option value="ESPP">ESPP</option>
          </select>
        </label>
        <label>Total Shares <input className="tabular" value={totalShares} onChange={(e) => setTotalShares(e.target.value)} /></label>
        <label>Vested Shares <input className="tabular" value={vestedShares} onChange={(e) => setVestedShares(e.target.value)} /></label>
        <label>Strike ($) <input className="tabular" value={strikePrice} onChange={(e) => setStrikePrice(e.target.value)} /></label>
        <label>Current FMV ($) <input className="tabular" value={fmv} onChange={(e) => setFmv(e.target.value)} /></label>
        <label>Next Vest Date <input type="date" value={nextVestDate} onChange={(e) => setNextVestDate(e.target.value)} /></label>
        <label>Shares / Vest <input className="tabular" value={sharesPerVest} onChange={(e) => setSharesPerVest(e.target.value)} /></label>
        <label>Cadence (mo) <input className="tabular" value={cadenceMonths} onChange={(e) => setCadenceMonths(e.target.value)} /></label>
        <label>Supp. Withhold % <input className="tabular" value={suppPct} onChange={(e) => setSuppPct(e.target.value)} /></label>
        <label>Marginal Tax % <input className="tabular" value={margPct} onChange={(e) => setMargPct(e.target.value)} /></label>
      </div>
      <div className="row" style={{ justifyContent: 'flex-end', marginBottom: 12 }}>
        <button className="btn btn-primary" onClick={addGrant}>+ Add Equity Grant</button>
      </div>

      {grants.length > 0 && (
        <table style={{ marginBottom: 12 }}>
          <thead>
            <tr>
              <th>Company / Ticker</th>
              <th>Type</th>
              <th className="num">Vested / Total</th>
              <th className="num">FMV</th>
              <th>Next Vest</th>
              <th className="num">Tax Gap Rate</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {grants.map((g) => (
              <tr key={g.id}>
                <td><strong>{g.company}</strong> ({g.ticker})</td>
                <td><span className="badge badge-hold">{g.grant_type}</span></td>
                <td className="num tabular">{g.vested_shares} / {g.total_shares}</td>
                <td className="num tabular">{fmtUsd(g.current_fmv)}</td>
                <td className="tabular">{g.next_vest_date}</td>
                <td className="num tabular">{(g.marginal_tax_pct - g.supplemental_withholding_pct).toFixed(1)}%</td>
                <td className="num">
                  <button
                    className="btn btn-sm btn-danger"
                    onClick={async () => {
                      await api.deleteEquityGrant(g.id);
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

      {analysis && analysis.upcoming_vests.length > 0 && (
        <div>
          <div style={{ fontSize: 12.5, fontWeight: 600, marginBottom: 6 }}>Upcoming 12-Month Vesting Calendar</div>
          <table>
            <thead>
              <tr>
                <th>Vest Date</th>
                <th>Grant</th>
                <th className="num">Shares</th>
                <th className="num">Gross Value</th>
                <th className="num">Supp. Withheld</th>
                <th className="num">Est. Marginal Tax</th>
                <th className="num">Extra Tax Needed</th>
              </tr>
            </thead>
            <tbody>
              {analysis.upcoming_vests.slice(0, 8).map((v, idx) => (
                <tr key={idx}>
                  <td className="tabular">{v.vest_date}</td>
                  <td>{v.company} ({v.ticker} · {v.grant_type})</td>
                  <td className="num tabular">{v.shares}</td>
                  <td className="num tabular">{fmtUsd(v.gross_value)}</td>
                  <td className="num tabular">{fmtUsd(v.supplemental_withheld)}</td>
                  <td className="num tabular">{fmtUsd(v.est_marginal_tax)}</td>
                  <td className={`num tabular ${v.tax_gap > 0 ? 'neg' : 'pos'}`}>{fmtUsd(v.tax_gap)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
