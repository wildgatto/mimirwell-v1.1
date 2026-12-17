import React, { useEffect, useState } from 'react';
import {
  api,
  BeneficiaryDesignation,
  fmtUsd,
  InheritedIraComparison,
  InheritedIraInput,
} from '../api';

export function BeneficiaryEstatePanel({ notify }: { notify: (msg: string) => void }) {
  const [rows, setRows] = useState<BeneficiaryDesignation[]>([]);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editPrimary, setEditPrimary] = useState('');
  const [editPrimaryPct, setEditPrimaryPct] = useState('100');
  const [editContingent, setEditContingent] = useState('');
  const [editContingentPct, setEditContingentPct] = useState('100');
  const [editPerStirpes, setEditPerStirpes] = useState(false);
  const [editNotes, setEditNotes] = useState('');

  const [iraInput, setIraInput] = useState<InheritedIraInput>({
    account_balance: 500000,
    expected_return_pct: 6.0,
    heir_marginal_rate_pct: 32.0,
    heir_peak_earning_years_remaining: 3,
    heir_post_peak_rate_pct: 22.0,
    decedent_had_begun_rmds: false,
    is_roth_ira: false,
  });
  const [iraResult, setIraResult] = useState<InheritedIraComparison | null>(null);

  const loadMatrix = async () => {
    try {
      const list = await api.listBeneficiaryDesignations();
      setRows(list);
    } catch (e) {
      notify(`Failed to load beneficiary matrix: ${e}`);
    }
  };

  const runIraModel = async (next = iraInput) => {
    try {
      setIraResult(await api.modelInheritedIra10Yr(next));
    } catch (e) {
      notify(`Inherited IRA model failed: ${e}`);
    }
  };

  useEffect(() => {
    void loadMatrix();
    void runIraModel();
  }, []);

  const missingPrimary = rows.filter((r) => !r.primary_beneficiary.trim() && Number(r.balance) > 0).length;
  const missingContingent = rows.filter((r) => !r.contingent_beneficiary.trim() && Number(r.balance) > 0).length;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14, marginTop: 14 }}>
      <div className="panel">
        <div className="panel-head">
          <div>
            <h2 style={{ margin: 0 }}>Account Beneficiary Matrix</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Primary &amp; contingent beneficiary coverage across asset/liability accounts ({missingPrimary} missing primary · {missingContingent} missing contingent)
            </div>
          </div>
          <button className="btn" onClick={() => void loadMatrix()}>Refresh Matrix</button>
        </div>

        <div style={{ maxHeight: 320, overflow: 'auto' }}>
          <table className="tbl">
            <thead>
              <tr>
                <th>Account</th>
                <th>Tax Bucket</th>
                <th className="right">Balance</th>
                <th>Primary Beneficiary</th>
                <th>Contingent Beneficiary</th>
                <th>Per Stirpes</th>
                <th className="right">Edit</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <React.Fragment key={r.account_id}>
                  <tr>
                    <td><strong>{r.account_name}</strong></td>
                    <td><span className="badge">{r.tax_bucket}</span></td>
                    <td className="right tabular">{fmtUsd(r.balance)}</td>
                    <td style={{ color: r.primary_beneficiary ? 'var(--text)' : 'var(--rose)' }}>
                      {r.primary_beneficiary ? `${r.primary_beneficiary} (${r.primary_pct}%)` : 'Missing'}
                    </td>
                    <td style={{ color: r.contingent_beneficiary ? 'var(--text)' : 'var(--amber)' }}>
                      {r.contingent_beneficiary ? `${r.contingent_beneficiary} (${r.contingent_pct}%)` : 'None'}
                    </td>
                    <td>{r.per_stirpes ? 'Yes' : 'No'}</td>
                    <td className="right">
                      <button
                        className="btn btn-sm"
                        onClick={() => {
                          setEditingId(r.account_id);
                          setEditPrimary(r.primary_beneficiary);
                          setEditPrimaryPct(String(r.primary_pct));
                          setEditContingent(r.contingent_beneficiary);
                          setEditContingentPct(String(r.contingent_pct));
                          setEditPerStirpes(r.per_stirpes);
                          setEditNotes(r.notes);
                        }}
                      >
                        Edit
                      </button>
                    </td>
                  </tr>
                  {editingId === r.account_id && (
                    <tr>
                      <td colSpan={7}>
                        <div className="surface-tint" style={{ padding: 10 }}>
                          <div className="grid-eq" style={{ marginBottom: 8 }}>
                            <label>Primary Beneficiary<input value={editPrimary} onChange={(e) => setEditPrimary(e.target.value)} placeholder="e.g. Spouse / Trust" /></label>
                            <label>Primary %<input type="number" value={editPrimaryPct} onChange={(e) => setEditPrimaryPct(e.target.value)} /></label>
                            <label>Contingent Beneficiary<input value={editContingent} onChange={(e) => setEditContingent(e.target.value)} placeholder="e.g. Children Equal" /></label>
                            <label>Contingent %<input type="number" value={editContingentPct} onChange={(e) => setEditContingentPct(e.target.value)} /></label>
                            <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginTop: 18 }}>
                              <input type="checkbox" checked={editPerStirpes} onChange={(e) => setEditPerStirpes(e.target.checked)} />
                              Per Stirpes
                            </label>
                            <label>Notes<input value={editNotes} onChange={(e) => setEditNotes(e.target.value)} placeholder="TOD / POD / Trust ref" /></label>
                          </div>
                          <div className="row" style={{ gap: 8 }}>
                            <button
                              className="btn btn-primary btn-sm"
                              onClick={async () => {
                                await api.upsertBeneficiaryDesignation(
                                  r.account_id,
                                  editPrimary,
                                  Number(editPrimaryPct) || 100,
                                  editContingent,
                                  Number(editContingentPct) || 100,
                                  editPerStirpes,
                                  editNotes,
                                );
                                setEditingId(null);
                                await loadMatrix();
                                notify(`Saved beneficiary designation for ${r.account_name}.`);
                              }}
                            >
                              Save Designation
                            </button>
                            <button className="btn btn-sm" onClick={() => setEditingId(null)}>Cancel</button>
                          </div>
                        </div>
                      </td>
                    </tr>
                  )}
                </React.Fragment>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      <div className="panel">
        <div className="panel-head">
          <div>
            <h2 style={{ margin: 0 }}>Inherited IRA 10-Year Rule Modeler (SECURE Act)</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Compares Level 1/N, Year-10 Cliff, and Bracket-Aware distributions for non-spouse heirs
            </div>
          </div>
          <button className="btn btn-primary" onClick={() => void runIraModel()}>
            Model 10-Year Tax Drag
          </button>
        </div>

        <div className="grid-eq" style={{ marginBottom: 12 }}>
          <label>Inherited IRA Balance ($)<input type="number" value={iraInput.account_balance} onChange={(e) => setIraInput({ ...iraInput, account_balance: Number(e.target.value) })} /></label>
          <label>Expected Return (%)<input type="number" step="0.1" value={iraInput.expected_return_pct} onChange={(e) => setIraInput({ ...iraInput, expected_return_pct: Number(e.target.value) })} /></label>
          <label>Heir Peak Rate (%)<input type="number" step="0.5" value={iraInput.heir_marginal_rate_pct} onChange={(e) => setIraInput({ ...iraInput, heir_marginal_rate_pct: Number(e.target.value) })} /></label>
          <label>Peak Earning Yrs Left<input type="number" value={iraInput.heir_peak_earning_years_remaining} onChange={(e) => setIraInput({ ...iraInput, heir_peak_earning_years_remaining: Number(e.target.value) })} /></label>
          <label>Heir Post-Peak Rate (%)<input type="number" step="0.5" value={iraInput.heir_post_peak_rate_pct} onChange={(e) => setIraInput({ ...iraInput, heir_post_peak_rate_pct: Number(e.target.value) })} /></label>
          <div className="row" style={{ gap: 12, alignItems: 'center', marginTop: 14 }}>
            <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
              <input type="checkbox" checked={iraInput.decedent_had_begun_rmds} onChange={(e) => setIraInput({ ...iraInput, decedent_had_begun_rmds: e.target.checked })} />
              Decedent Begun RMDs
            </label>
            <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
              <input type="checkbox" checked={iraInput.is_roth_ira} onChange={(e) => setIraInput({ ...iraInput, is_roth_ira: e.target.checked })} />
              Roth IRA
            </label>
          </div>
        </div>

        {iraResult && (
          <>
            <div className="kpi-grid" style={{ marginBottom: 12 }}>
              <div className="kpi">
                <div className="k">Level 1/N Strategy</div>
                <div className="v">{fmtUsd(iraResult.level_after_tax_wealth)}</div>
                <div className="sub">Total Tax: {fmtUsd(iraResult.level_total_tax)}</div>
              </div>
              <div className="kpi">
                <div className="k">Year-10 Cliff</div>
                <div className="v">{fmtUsd(iraResult.year10_cliff_after_tax_wealth)}</div>
                <div className="sub">Total Tax: {fmtUsd(iraResult.year10_cliff_total_tax)}</div>
              </div>
              <div className="kpi">
                <div className="k">Smart Bracket-Aware</div>
                <div className="v" style={{ color: 'var(--emerald)' }}>{fmtUsd(iraResult.smart_bracket_after_tax_wealth)}</div>
                <div className="sub">Total Tax: {fmtUsd(iraResult.smart_bracket_total_tax)}</div>
              </div>
              <div className="kpi">
                <div className="k">Tax Saved vs. Cliff</div>
                <div className="v" style={{ color: iraResult.tax_savings_smart_vs_cliff >= 0 ? 'var(--emerald)' : 'var(--amber)' }}>
                  {fmtUsd(iraResult.tax_savings_smart_vs_cliff)}
                </div>
                <div className="sub">10-Year cumulative tax diff</div>
              </div>
            </div>

            <div style={{ maxHeight: 240, overflow: 'auto' }}>
              <table className="tbl">
                <thead>
                  <tr>
                    <th>Year</th>
                    <th className="right">Level Dist / Tax</th>
                    <th className="right">Cliff Dist / Tax</th>
                    <th className="right">Smart Dist / Tax</th>
                  </tr>
                </thead>
                <tbody>
                  {iraResult.schedule.map((row) => (
                    <tr key={row.year}>
                      <td>Year {row.year}</td>
                      <td className="right tabular">{fmtUsd(row.level_distribution)} / {fmtUsd(row.level_tax)}</td>
                      <td className="right tabular">{fmtUsd(row.lump_sum_distribution)} / {fmtUsd(row.lump_sum_tax)}</td>
                      <td className="right tabular"><strong>{fmtUsd(row.smart_distribution)}</strong> / {fmtUsd(row.smart_tax)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
