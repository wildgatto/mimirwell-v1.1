import React, { useEffect, useState } from 'react';
import { api, fmtUsd, HsaReceipt, HsaVaultProjection } from '../api';

export function HsaVaultPanel({ notify }: { notify: (msg: string) => void }) {
  const [receipts, setReceipts] = useState<HsaReceipt[]>([]);
  const [proj, setProj] = useState<HsaVaultProjection | null>(null);

  const [serviceDate, setServiceDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [provider, setProvider] = useState('');
  const [category, setCategory] = useState('Medical');
  const [amount, setAmount] = useState('150');
  const [receiptRef, setReceiptRef] = useState('');

  const [hsaBal, setHsaBal] = useState('18000');
  const [annualContrib, setAnnualContrib] = useState('8750');
  const [retPct, setRetPct] = useState('7.0');
  const [margPct, setMargPct] = useState('24');
  const [years, setYears] = useState('15');

  const load = async () => {
    try {
      const [recs, base] = await Promise.all([api.listHsaReceipts(), api.getFiLiveBaseline()]);
      setReceipts(recs);
      const liveHsa = parseFloat(base.hsa_balance) || parseFloat(hsaBal) || 0;
      if (parseFloat(base.hsa_balance) > 0) setHsaBal(base.hsa_balance);
      const unrem = recs.filter((r) => !r.reimbursed).reduce((s, r) => s + (parseFloat(r.amount) || 0), 0);
      const rem = recs.filter((r) => r.reimbursed).reduce((s, r) => s + (parseFloat(r.amount) || 0), 0);
      const p = await api.projectHsaVault({
        current_hsa_balance: liveHsa,
        annual_contribution: parseFloat(annualContrib) || 0,
        expected_return_pct: parseFloat(retPct) || 7,
        marginal_tax_pct: parseFloat(margPct) || 24,
        unreimbursed_receipts_total: unrem,
        reimbursed_receipts_total: rem,
        annual_new_unreimbursed_medical: 1200,
        years: parseInt(years, 10) || 15,
      });
      setProj(p);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    load();
  }, [annualContrib, retPct, margPct, years]);

  const addReceipt = async () => {
    if (!provider.trim()) {
      notify('Provider name is required.');
      return;
    }
    try {
      await api.upsertHsaReceipt({
        id: '',
        service_date: serviceDate,
        provider: provider.trim(),
        category,
        amount: amount || '0',
        reimbursed: false,
        reimbursed_date: '',
        receipt_ref: receiptRef.trim(),
        notes: '',
        created_at: '',
      });
      setProvider('');
      setReceiptRef('');
      await load();
      notify('Medical receipt banked in HSA Shoebox.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <h2 style={{ margin: '0 0 4px 0' }}>HSA &ldquo;Shoebox&rdquo; Medical Receipt Vault &amp; Tax-Free Growth Optimizer</h2>
      <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 12 }}>
        Bank qualified unreimbursed medical receipts today while your HSA compounds tax-free for retirement withdrawals.
      </div>

      {proj && (
        <div className="grid-4" style={{ marginBottom: 12 }}>
          <div className="kpi-card">
            <div className="kpi-label">Banked Shoebox Receipts</div>
            <div className="kpi-value tabular pos">{fmtUsd(proj.current_shoebox_banked)}</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">Projected HSA ({years} yr)</div>
            <div className="kpi-value tabular">{fmtUsd(proj.projected_hsa_balance)}</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">Projected Shoebox</div>
            <div className="kpi-value tabular">{fmtUsd(proj.projected_shoebox_receipts)}</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">Triple-Tax Alpha Saved</div>
            <div className="kpi-value tabular pos">{fmtUsd(proj.est_triple_tax_alpha_saved)}</div>
          </div>
        </div>
      )}

      <div className="form-grid" style={{ marginBottom: 10 }}>
        <label>HSA Balance ($) <input className="tabular" value={hsaBal} onChange={(e) => setHsaBal(e.target.value)} /></label>
        <label>Annual Contrib ($) <input className="tabular" value={annualContrib} onChange={(e) => setAnnualContrib(e.target.value)} /></label>
        <label>Return (%) <input className="tabular" value={retPct} onChange={(e) => setRetPct(e.target.value)} /></label>
        <label>Marginal Tax (%) <input className="tabular" value={margPct} onChange={(e) => setMargPct(e.target.value)} /></label>
        <label>Horizon (yrs) <input className="tabular" value={years} onChange={(e) => setYears(e.target.value)} /></label>
      </div>

      <div className="form-grid" style={{ marginBottom: 10 }}>
        <label>Service Date <input type="date" value={serviceDate} onChange={(e) => setServiceDate(e.target.value)} /></label>
        <label>Provider <input value={provider} onChange={(e) => setProvider(e.target.value)} placeholder="City Dental / Clinic" /></label>
        <label>
          Category
          <select value={category} onChange={(e) => setCategory(e.target.value)}>
            <option value="Medical">Medical</option>
            <option value="Dental">Dental</option>
            <option value="Vision">Vision</option>
            <option value="Rx">Rx / Pharmacy</option>
            <option value="Other">Other</option>
          </select>
        </label>
        <label>Amount ($) <input className="tabular" value={amount} onChange={(e) => setAmount(e.target.value)} /></label>
        <label>Receipt Ref / File <input value={receiptRef} onChange={(e) => setReceiptRef(e.target.value)} placeholder="2026_dental.pdf" /></label>
      </div>
      <div className="row" style={{ justifyContent: 'flex-end', marginBottom: 12 }}>
        <button className="btn btn-primary" onClick={addReceipt}>+ Log Shoebox Receipt</button>
      </div>

      {receipts.length > 0 && (
        <table>
          <thead>
            <tr>
              <th>Date</th>
              <th>Provider</th>
              <th>Category</th>
              <th>Ref</th>
              <th className="num">Amount</th>
              <th>Status</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {receipts.map((r) => (
              <tr key={r.id}>
                <td className="tabular">{r.service_date}</td>
                <td>{r.provider}</td>
                <td>{r.category}</td>
                <td style={{ fontSize: 11.5, color: 'var(--muted)' }}>{r.receipt_ref || '—'}</td>
                <td className="num tabular">{fmtUsd(r.amount)}</td>
                <td>
                  <button
                    className={`btn btn-sm ${r.reimbursed ? '' : 'btn-primary'}`}
                    onClick={async () => {
                      await api.upsertHsaReceipt({
                        ...r,
                        reimbursed: !r.reimbursed,
                        reimbursed_date: !r.reimbursed ? new Date().toISOString().slice(0, 10) : '',
                      });
                      await load();
                    }}
                  >
                    {r.reimbursed ? 'Reimbursed' : 'Banked (Unreimbursed)'}
                  </button>
                </td>
                <td className="num">
                  <button
                    className="btn btn-sm btn-danger"
                    onClick={async () => {
                      await api.deleteHsaReceipt(r.id);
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
