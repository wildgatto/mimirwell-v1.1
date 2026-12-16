import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { fmtUsd } from '../api';

type Tab = 'macrs' | 'tax_appeal' | 'collectibles' | 'equipment' | 'binders';

export function PropertyPhase3Panel({
  propertyId,
  propertyName,
  notify,
}: {
  propertyId: string;
  propertyName: string;
  notify: (msg: string) => void;
}) {
  const [tab, setTab] = useState<Tab>('macrs');
  const [taxYear, setTaxYear] = useState(new Date().getFullYear());
  const [macrs, setMacrs] = useState<any[]>([]);
  const [taxAssessments, setTaxAssessments] = useState<any[]>([]);
  const [appealAnalysis, setAppealAnalysis] = useState<any | null>(null);
  const [collectibles, setCollectibles] = useState<any[]>([]);
  const [collSum, setCollSum] = useState<any | null>(null);
  const [equipSum, setEquipSum] = useState<any | null>(null);
  const [alerts, setAlerts] = useState<any[]>([]);

  // Quick-add states
  const [compName, setCompName] = useState('Building Structure');
  const [compBasis, setCompBasis] = useState('320000');
  const [compRecovery, setCompRecovery] = useState('27.5');
  const [compPis, setCompPis] = useState(new Date().toISOString().slice(0, 10));
  const [assessVal, setAssessVal] = useState('');
  const [marketVal, setMarketVal] = useState('');
  const [millage, setMillage] = useState('20.5');
  const [collTitle, setCollTitle] = useState('');
  const [collBasis, setCollBasis] = useState('');
  const [collVal, setCollVal] = useState('');
  const [eqHours, setEqHours] = useState('');
  const [eqBizPct, setEqBizPct] = useState('75');

  const reload = async () => {
    try {
      const [m, ta, aa, ci, cs, es, al] = await Promise.all([
        invoke<any[]>('get_property_macrs_for_year', { propertyId, taxYear }),
        invoke<any[]>('list_property_tax_assessments', { propertyId }),
        invoke<any>('get_property_tax_appeal_analysis', { propertyId }),
        invoke<any[]>('list_collectible_items', { propertyId }),
        invoke<any>('get_collectibles_tax_summary', { propertyId }),
        invoke<any>('get_equipment_sec179_summary', { propertyId }),
        invoke<any[]>('generate_property_action_alerts'),
      ]);
      setMacrs(m);
      setTaxAssessments(ta);
      setAppealAnalysis(aa);
      setCollectibles(ci);
      setCollSum(cs);
      setEquipSum(es);
      setAlerts(al);
    } catch (e: any) {
      notify(`Phase 3 load error: ${e}`);
    }
  };

  useEffect(() => {
    if (propertyId) void reload();
  }, [propertyId, taxYear]);

  const downloadHtml = (html: string, filename: string) => {
    const blob = new Blob([html], { type: 'text/html;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  };

  const addMacrs = async (e: React.FormEvent) => {
    e.preventDefault();
    await invoke('upsert_depreciation_schedule', {
      row: {
        id: '',
        property_id: propertyId,
        asset_component: compName,
        placed_in_service_date: compPis,
        depreciable_basis: compBasis,
        recovery_period_yrs: compRecovery,
        method: compRecovery === '5' || compRecovery === '7' ? 'GDS_200DB' : 'GDS_SL',
        convention: compRecovery === '27.5' || compRecovery === '39' ? 'MM' : 'HY',
        bonus_depreciation_pct: '0',
        accumulated_prior_depr: '0',
      },
    });
    await reload();
    notify('Added MACRS depreciation component');
  };

  const addAssessment = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!assessVal) return;
    await invoke('upsert_property_tax_assessment', {
      assessment: {
        id: '',
        property_id: propertyId,
        tax_year: taxYear,
        assessed_value: assessVal,
        market_value_est: marketVal || assessVal,
        homestead_exemption: '50000',
        millage_rate: millage,
        annual_tax_bill: '0',
        appeal_status: 'Considering',
        appeal_deadline: null,
        appeal_notes: '',
      },
    });
    setAssessVal('');
    await reload();
    notify('Saved property tax assessment');
  };

  const addCollectible = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!collTitle.trim()) return;
    await invoke('upsert_collectible_item', {
      item: {
        id: '',
        property_id: propertyId,
        title: collTitle,
        category: 'Collectible',
        grading_authority: '',
        grade_or_cert_no: '',
        acquisition_date: new Date().toISOString().slice(0, 10),
        cost_basis: collBasis || '0',
        estimated_value: collVal || '0',
        insurance_rider_amount: '0',
        provenance_notes: '',
      },
    });
    setCollTitle('');
    await reload();
    notify('Added collectible item');
  };

  const addEquipLog = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!eqHours) return;
    await invoke('add_equipment_usage_log', {
      log: {
        id: '',
        property_id: propertyId,
        log_date: new Date().toISOString().slice(0, 10),
        hours_reading: eqHours,
        business_use_pct: eqBizPct,
        notes: '',
      },
    });
    setEqHours('');
    await reload();
    notify('Logged equipment hours');
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>Tax-Grade, Appeals &amp; Binders (v2.7.0) — {propertyName}</h3>
        <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap' }}>
          {(
            [
              ['macrs', 'MACRS & 4797'],
              ['tax_appeal', 'Tax Appeals'],
              ['collectibles', 'Collectibles (28%)'],
              ['equipment', 'Equipment / Sec. 179'],
              ['binders', `Binders & Alerts (${alerts.length})`],
            ] as [Tab, string][]
          ).map(([k, label]) => (
            <button key={k} className={`btn btn-sm ${tab === k ? 'btn-primary' : ''}`} onClick={() => setTab(k)}>
              {label}
            </button>
          ))}
        </div>
      </div>

      {tab === 'macrs' && (
        <>
          <form onSubmit={addMacrs} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Component (Building, Appliances)" value={compName} onChange={(e) => setCompName(e.target.value)} />
            <input placeholder="Depreciable Basis ($)" value={compBasis} onChange={(e) => setCompBasis(e.target.value)} />
            <select value={compRecovery} onChange={(e) => setCompRecovery(e.target.value)}>
              <option value="27.5">27.5-yr Residential</option>
              <option value="39">39-yr Nonresidential</option>
              <option value="5">5-yr Personal Property</option>
              <option value="7">7-yr Furniture/Equip</option>
              <option value="15">15-yr Land Improv.</option>
            </select>
            <div style={{ display: 'flex', gap: 4 }}>
              <input type="date" value={compPis} onChange={(e) => setCompPis(e.target.value)} />
              <button type="submit" className="btn btn-primary btn-sm">Add</button>
            </div>
          </form>
          <table className="data-table">
            <thead><tr><th>Component</th><th>Recovery</th><th className="num">{taxYear} Allowance</th><th className="num">Remaining Basis</th></tr></thead>
            <tbody>
              {macrs.map((m, idx) => (
                <tr key={idx}>
                  <td><strong>{m.component}</strong></td>
                  <td>{m.recovery_period_yrs} yr</td>
                  <td className="num tabular">{fmtUsd(m.annual_depreciation)}</td>
                  <td className="num tabular">{fmtUsd(m.remaining_basis)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {tab === 'tax_appeal' && (
        <>
          {appealAnalysis && (
            <div className="card" style={{ marginBottom: 12 }}>
              <strong>{appealAnalysis.recommendation}</strong>
              <div className="muted" style={{ fontSize: 12 }}>
                Over-assessed: {fmtUsd(appealAnalysis.over_assessment_amount)} · Est. Annual Savings: {fmtUsd(appealAnalysis.estimated_annual_tax_savings)}
              </div>
            </div>
          )}
          <form onSubmit={addAssessment} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Assessed Value ($)" value={assessVal} onChange={(e) => setAssessVal(e.target.value)} required />
            <input placeholder="Market Est. ($)" value={marketVal} onChange={(e) => setMarketVal(e.target.value)} />
            <input placeholder="Millage Rate (per $1k)" value={millage} onChange={(e) => setMillage(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm">+ Log Assessment</button>
          </form>
          <table className="data-table">
            <thead><tr><th>Year</th><th className="num">Assessed</th><th className="num">Market Est.</th><th>Status</th></tr></thead>
            <tbody>
              {taxAssessments.map((t) => (
                <tr key={t.id}>
                  <td>{t.tax_year}</td>
                  <td className="num tabular">{fmtUsd(t.assessed_value)}</td>
                  <td className="num tabular">{fmtUsd(t.market_value_est)}</td>
                  <td><span className="badge">{t.appeal_status}</span></td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {tab === 'collectibles' && (
        <>
          {collSum && (
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card"><span>Market Value</span><strong className="tabular">{fmtUsd(collSum.total_market_value)}</strong></div>
              <div className="kpi-card"><span>Unrealized Gain</span><strong className="tabular">{fmtUsd(collSum.total_unrealized_gain)}</strong></div>
              <div className="kpi-card"><span>Max 28% IRS LTCG</span><strong className="tabular">{fmtUsd(collSum.max_28pct_ltcg_tax_exposure)}</strong></div>
              <div className="kpi-card"><span>Uninsured Gap</span><strong className="tabular">{fmtUsd(collSum.uninsured_value_gap)}</strong></div>
            </div>
          )}
          <form onSubmit={addCollectible} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Collectible Title" value={collTitle} onChange={(e) => setCollTitle(e.target.value)} required />
            <input placeholder="Cost Basis ($)" value={collBasis} onChange={(e) => setCollBasis(e.target.value)} />
            <input placeholder="Market Value ($)" value={collVal} onChange={(e) => setCollVal(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm">+ Add Item</button>
          </form>
        </>
      )}

      {tab === 'equipment' && (
        <>
          {equipSum && (
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card"><span>Latest Hours</span><strong className="tabular">{equipSum.latest_hours} hrs</strong></div>
              <div className="kpi-card"><span>Avg Business Use</span><strong className="tabular">{equipSum.avg_business_use_pct}%</strong></div>
              <div className="kpi-card"><span>Sec. 179 Qualified</span><strong>{equipSum.sec_179_qualified ? 'YES (≥ 50%)' : 'No'}</strong></div>
              <div className="kpi-card"><span>Deductible Basis</span><strong className="tabular">{fmtUsd(equipSum.deductible_sec_179_basis)}</strong></div>
            </div>
          )}
          <form onSubmit={addEquipLog} className="grid-4" style={{ gap: 8 }}>
            <input placeholder="Hour Meter Reading" value={eqHours} onChange={(e) => setEqHours(e.target.value)} required />
            <input placeholder="Business Use %" value={eqBizPct} onChange={(e) => setEqBizPct(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm">+ Log Usage</button>
          </form>
        </>
      )}

      {tab === 'binders' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
            <button
              className="btn btn-primary btn-sm"
              onClick={async () => {
                const html = await invoke<string>('export_insurance_claim_binder_html', { propertyId });
                downloadHtml(html, `insurance-claim-binder-${propertyName.toLowerCase().replace(/\s+/g, '-')}.html`);
                notify('Exported Insurance Claim Binder HTML');
              }}
            >
              Export Insurance Claim Binder (HTML)
            </button>
            <button
              className="btn btn-sm"
              onClick={async () => {
                const html = await invoke<string>('export_vehicle_provenance_html', { propertyId });
                downloadHtml(html, `vehicle-provenance-${propertyName.toLowerCase().replace(/\s+/g, '-')}.html`);
                notify('Exported Vehicle Provenance Dossier HTML');
              }}
            >
              Export Vehicle Provenance Dossier (HTML)
            </button>
          </div>
          {alerts.length > 0 && (
            <table className="data-table">
              <thead><tr><th>Severity</th><th>Category</th><th>Alert</th></tr></thead>
              <tbody>
                {alerts.map((a, idx) => (
                  <tr key={idx}>
                    <td><span className="badge">{a.severity}</span></td>
                    <td>{a.category}</td>
                    <td>{a.message}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}
    </div>
  );
}
