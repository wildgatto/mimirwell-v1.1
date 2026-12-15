import { PropertyProFormaPanel } from '../V23BacklogPanels';
import React, { useEffect, useMemo, useState } from 'react';
import {
  AccountTreeNode,
  api,
  fmtUsd,
  PropertyAsset,
  PropertyMaintenanceLog,
  PropertyRentalEntry,
  PropertySummary,
  PropertyValuation,
  ScheduleEReport,
} from '../../api';

const PROPERTY_TYPES = ['RealEstate', 'Vehicle', 'Equipment', 'Collectible', 'Other'];
const PRICING_PROVIDERS = ['model', 'fhfa_index', 'kbb_est', 'zillow_est', 'manual'];
const MAINT_CATEGORIES = ['Maintenance', 'Repair', 'Improvement', 'Tax', 'Insurance', 'Registration'];
const SCHEDULE_E_LINES = [
  'Rents Received',
  'Advertising',
  'Auto & Travel',
  'Cleaning & Maintenance',
  'Commissions',
  'Insurance',
  'Legal & Professional',
  'Management Fees',
  'Mortgage Interest',
  'Other Interest',
  'Repairs',
  'Supplies',
  'Taxes',
  'Utilities',
  'Depreciation',
  'Other',
];

function emptyAsset(): PropertyAsset {
  const today = new Date().toISOString().slice(0, 10);
  return {
    id: '',
    name: '',
    property_type: 'RealEstate',
    identifier: '',
    purchase_date: today,
    purchase_price: '0',
    current_value: '0',
    loan_account_id: null,
    asset_account_id: null,
    annual_appreciation_pct: '3.5',
    annual_tax_cost: '0',
    annual_insurance_cost: '0',
    annual_maintenance_budget: '0',
    metric_value: null,
    year_built_or_model: null,
    auto_price_enabled: true,
    pricing_provider: 'model',
    last_valued_at: today,
    notes: '',
  };
}

export function PropertyHub({
  tree,
  notify,
  onRefresh,
}: {
  tree: AccountTreeNode[];
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
}) {
  const [assets, setAssets] = useState<PropertyAsset[]>([]);
  const [summary, setSummary] = useState<PropertySummary | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [valuations, setValuations] = useState<PropertyValuation[]>([]);
  const [maintenance, setMaintenance] = useState<PropertyMaintenanceLog[]>([]);
  const [editing, setEditing] = useState<PropertyAsset | null>(null);
  const [indexDelta, setIndexDelta] = useState('');
  const [busy, setBusy] = useState(false);
  const [benchmarks, setBenchmarks] = useState<
    {
      cache_key: string;
      source: string;
      region_or_segment: string;
      index_value: string;
      yoy_change_pct: string;
      as_of_date: string;
      fetched_at: string;
      is_live: boolean;
    }[]
  >([]);
  const [pricingLog, setPricingLog] = useState<
    { ts: string; name: string; prev: string; next: string; delta: string; deltaPct: string; methodology: string }[]
  >([]);

  // Manual valuation form
  const [manValDate, setManValDate] = useState(new Date().toISOString().slice(0, 10));
  const [manValAmt, setManValAmt] = useState('');
  const [manValNotes, setManValNotes] = useState('');

  // Maintenance form
  const [maintDate, setMaintDate] = useState(new Date().toISOString().slice(0, 10));
  const [maintCat, setMaintCat] = useState('Maintenance');
  const [maintDesc, setMaintDesc] = useState('');
  const [maintCost, setMaintCost] = useState('');
  const [maintVendor, setMaintVendor] = useState('');
  const [maintCap, setMaintCap] = useState(false);

  // Rental & Schedule E state
  const [rentalEntries, setRentalEntries] = useState<PropertyRentalEntry[]>([]);
  const [scheduleEYear, setScheduleEYear] = useState<number>(new Date().getFullYear());
  const [scheduleEReport, setScheduleEReport] = useState<ScheduleEReport | null>(null);
  const [rentDate, setRentDate] = useState(new Date().toISOString().slice(0, 10));
  const [rentKind, setRentKind] = useState<'Income' | 'Expense'>('Income');
  const [rentLine, setRentLine] = useState('Rents Received');
  const [rentAmt, setRentAmt] = useState('');
  const [rentDesc, setRentDesc] = useState('');

  const liabilityAccts = useMemo(
    () => tree.filter((a) => a.account.account_type === 'Liability'),
    [tree]
  );

  const loadPropertyData = async () => {
    try {
      const [a, s, se] = await Promise.all([
        api.listPropertyAssets(),
        api.getPropertySummary(),
        api.getScheduleEReport(scheduleEYear),
      ]);
      setAssets(a);
      setSummary(s);
      setScheduleEReport(se);
      if (selectedId && !a.some((x) => x.id === selectedId)) {
        setSelectedId(null);
      }
    } catch (e) {
      notify(`Failed to load properties: ${e}`);
    }
  };

  const loadSelectedDetails = async (pid: string) => {
    try {
      const [vals, logs, rents] = await Promise.all([
        api.listPropertyValuations(pid),
        api.listPropertyMaintenance(pid),
        api.listPropertyRentalEntries(pid),
      ]);
      setValuations(vals);
      setMaintenance(logs);
      setRentalEntries(rents);
    } catch (e) {
      notify(`Failed to load property details: ${e}`);
    }
  };

  useEffect(() => {
    loadPropertyData();
    api.listPropertyBenchmarks().then(setBenchmarks).catch(() => {});
  }, []);

  useEffect(() => {
    if (selectedId) {
      loadSelectedDetails(selectedId);
    } else {
      setValuations([]);
      setMaintenance([]);
    }
  }, [selectedId]);

  const selectedAsset = useMemo(
    () => assets.find((a) => a.id === selectedId) ?? null,
    [assets, selectedId]
  );

  const handleSaveAsset = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editing || !editing.name.trim()) {
      notify('Property name is required.');
      return;
    }
    setBusy(true);
    try {
      const saved = await api.upsertPropertyAsset(editing);
      setEditing(null);
      setSelectedId(saved.id);
      await loadPropertyData();
      await onRefresh();
      notify(`Saved property "${saved.name}".`);
    } catch (err) {
      notify(`${err}`);
    } finally {
      setBusy(false);
    }
  };

  const handleDynamicUpdate = async (propertyId?: string) => {
    setBusy(true);
    try {
      const res = await api.runDynamicPropertyPricing(
        propertyId ?? null,
        null,
        indexDelta.trim() ? indexDelta.trim() : null
      );
      await loadPropertyData();
      if (selectedId) await loadSelectedDetails(selectedId);
      if (res.length === 0) {
        notify('No auto-priced properties were eligible (enable "Auto Dynamic Pricing" on an asset or click Reprice on a row).');
      } else {
        const ts = new Date().toLocaleTimeString();
        const nameMap = new Map(assets.map((a) => [a.id, a.name]));
        const entries = res.map((r) => ({
          ts,
          name: nameMap.get(r.property_id) ?? r.property_id,
          prev: r.previous_value,
          next: r.estimated_value,
          delta: r.delta,
          deltaPct: r.delta_pct,
          methodology: r.methodology,
        }));
        setPricingLog((prev) => [...entries, ...prev].slice(0, 50));
        const changed = res.filter((r) => Number(r.delta) !== 0).length;
        notify(
          changed > 0
            ? `Updated dynamic pricing for ${changed} of ${res.length} asset(s).`
            : `Evaluated ${res.length} asset(s) — 0 value changes (see Pricing Log below for details).`
        );
      }
    } catch (err) {
      notify(`${err}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <div className="kpi-grid">
        <div className="kpi">
          <div className="kpi-label">Gross Property Value</div>
          <div className="kpi-value tabular">{fmtUsd(summary?.total_gross_value ?? '0')}</div>
          <div className="kpi-sub">{summary?.total_count ?? 0} tracked assets</div>
        </div>
        <div className="kpi">
          <div className="kpi-label">Linked Debt</div>
          <div className="kpi-value tabular neg">{fmtUsd(summary?.total_linked_debt ?? '0')}</div>
          <div className="kpi-sub">Mortgages & auto loans</div>
        </div>
        <div className="kpi">
          <div className="kpi-label">Net Property Equity</div>
          <div className="kpi-value tabular pos">{fmtUsd(summary?.total_net_equity ?? '0')}</div>
          <div className="kpi-sub">Unrealized gain: {fmtUsd(summary?.total_unrealized_gain ?? '0')}</div>
        </div>
        <div className="kpi">
          <div className="kpi-label">Annual Carrying Cost</div>
          <div className="kpi-value tabular">{fmtUsd(summary?.total_annual_carrying_cost ?? '0')}</div>
          <div className="kpi-sub">Logged maint: {fmtUsd(summary?.total_maintenance_spend ?? '0')}</div>
        </div>
      </div>

      <div className="card">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginBottom: 10 }}>
          <div>
            <strong style={{ fontSize: 14 }}>Property & Physical Asset Portfolio</strong>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Track real estate, vehicles, equipment, and collectibles with dynamic appreciation/depreciation pricing.
            </div>
          </div>
          <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
            <input
              type="number"
              step="0.1"
              placeholder="Market index Δ %"
              title="Optional regional/market index adjustment percentage for dynamic pricing"
              value={indexDelta}
              onChange={(e) => setIndexDelta(e.target.value)}
              style={{ width: 135 }}
            />
            <button
              className="btn"
              disabled={busy}
              title="Import or sync Asset accounts under Property / Real Estate / Vehicles from your ledger"
              onClick={async () => {
                setBusy(true);
                try {
                  const res = await api.syncPropertiesFromLedgerAccounts();
                  await loadPropertyData();
                  notify(`Synced from ledger: ${res.created_count} imported, ${res.updated_count} updated, ${res.linked_loans_count} loan(s) linked.`);
                } catch (e) {
                  notify(`${e}`);
                } finally {
                  setBusy(false);
                }
              }}
            >
              Sync from Ledger
            </button>
            <button
              className="btn"
              disabled={busy}
              title="Fetch public FHFA Housing Price Index & market benchmarks (with offline fallback)"
              onClick={async () => {
                setBusy(true);
                try {
                  const res = await api.fetchPropertyBenchmarks();
                  setBenchmarks(res);
                  const liveCount = res.filter((b) => b.is_live).length;
                  notify(
                    liveCount > 0
                      ? `Fetched ${liveCount} live market benchmark(s) + ${res.length - liveCount} baseline(s).`
                      : `Offline mode: loaded ${res.length} cached/baseline market benchmarks.`
                  );
                } catch (e) {
                  notify(`${e}`);
                } finally {
                  setBusy(false);
                }
              }}
            >
              Fetch Market Comps
            </button>
            <button
              className="btn"
              disabled={busy}
              onClick={() => handleDynamicUpdate()}
            >
              Run Dynamic Pricing (All)
            </button>
            <button
              className="btn btn-primary"
              onClick={() => setEditing(emptyAsset())}
            >
              + Add Property
            </button>
          </div>
        </div>

        {benchmarks.length > 0 && (
          <div className="surface-tint" style={{ display: 'flex', gap: 10, flexWrap: 'wrap', alignItems: 'center', padding: '8px 10px', marginBottom: 10, fontSize: 12 }}>
            <strong style={{ fontSize: 12 }}>Market Comps:</strong>
            {benchmarks.map((bm) => {
              const yoy = Number(bm.yoy_change_pct);
              return (
                <button
                  key={bm.cache_key}
                  type="button"
                  className="btn btn-sm"
                  title={`Click to apply ${bm.yoy_change_pct}% to Market Index Δ% (${bm.source}, as of ${bm.as_of_date})`}
                  onClick={() => {
                    setIndexDelta(bm.yoy_change_pct);
                    notify(`Applied ${bm.region_or_segment} (${yoy >= 0 ? '+' : ''}${bm.yoy_change_pct}%) to Market Index Δ%.`);
                  }}
                >
                  {bm.region_or_segment}:{' '}
                  <span className={yoy >= 0 ? 'pos' : 'neg'}>
                    {yoy >= 0 ? '+' : ''}{bm.yoy_change_pct}%
                  </span>{' '}
                  <span style={{ color: 'var(--muted)', fontSize: 10 }}>
                    ({bm.is_live ? 'Live' : 'Baseline'})
                  </span>
                </button>
              );
            })}
          </div>
        )}

        {editing && (
          <form onSubmit={handleSaveAsset} className="surface-tint" style={{ padding: 12, marginBottom: 12 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 8 }}>
              <strong>{editing.id ? `Edit ${editing.name}` : 'New Property / Physical Asset'}</strong>
              <button type="button" className="btn btn-sm" onClick={() => setEditing(null)}>Cancel</button>
            </div>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 10 }}>
              <label>
                Name *
                <input value={editing.name} onChange={(e) => setEditing({ ...editing, name: e.target.value })} placeholder="e.g. Primary Home" required />
              </label>
              <label>
                Type
                <select
                  value={editing.property_type}
                  onChange={(e) => {
                    const pt = e.target.value;
                    const defRate = pt === 'RealEstate' ? '3.5' : pt === 'Vehicle' ? '-12.0' : pt === 'Equipment' ? '-10.0' : '2.0';
                    const isDefaultRate = ['3.5', '-12.0', '-10.0', '2.0', '0', '0.0'].includes(editing.annual_appreciation_pct);
                    setEditing({
                      ...editing,
                      property_type: pt,
                      annual_appreciation_pct: !editing.id || isDefaultRate ? defRate : editing.annual_appreciation_pct,
                    });
                  }}
                >
                  {PROPERTY_TYPES.map((t) => <option key={t} value={t}>{t}</option>)}
                </select>
              </label>
              <label>
                Address / VIN / Serial
                <input value={editing.identifier} onChange={(e) => setEditing({ ...editing, identifier: e.target.value })} placeholder="Optional identifier" />
              </label>
              <label>
                Purchase Date
                <input type="date" value={editing.purchase_date} onChange={(e) => setEditing({ ...editing, purchase_date: e.target.value })} />
              </label>
              <label>
                Purchase Price ($)
                <input type="number" step="0.01" value={editing.purchase_price} onChange={(e) => setEditing({ ...editing, purchase_price: e.target.value })} />
              </label>
              <label>
                Current Value ($)
                <input type="number" step="0.01" value={editing.current_value} onChange={(e) => setEditing({ ...editing, current_value: e.target.value })} />
              </label>
              <label>
                Annual Rate (% / yr)
                <input type="number" step="0.1" value={editing.annual_appreciation_pct} onChange={(e) => setEditing({ ...editing, annual_appreciation_pct: e.target.value })} />
              </label>
              <label>
                Pricing Provider
                <select value={editing.pricing_provider} onChange={(e) => setEditing({ ...editing, pricing_provider: e.target.value })}>
                  {PRICING_PROVIDERS.map((p) => <option key={p} value={p}>{p}</option>)}
                </select>
              </label>
              <label>
                Linked Loan Account
                <select value={editing.loan_account_id ?? ''} onChange={(e) => setEditing({ ...editing, loan_account_id: e.target.value || null })}>
                  <option value="">None</option>
                  {liabilityAccts.map((a) => <option key={a.account.id} value={a.account.id}>{a.full_path || a.account.name}</option>)}
                </select>
              </label>
              <label>
                {editing.property_type === 'Vehicle' ? 'Mileage' : 'Sq Ft / Size'}
                <input
                  type="number"
                  value={editing.metric_value ?? ''}
                  onChange={(e) => setEditing({ ...editing, metric_value: e.target.value ? parseInt(e.target.value, 10) : null })}
                />
              </label>
              <label>
                Year Built / Model Year
                <input
                  type="number"
                  value={editing.year_built_or_model ?? ''}
                  onChange={(e) => setEditing({ ...editing, year_built_or_model: e.target.value ? parseInt(e.target.value, 10) : null })}
                />
              </label>
              <label>
                Annual Property Tax ($)
                <input type="number" step="0.01" value={editing.annual_tax_cost} onChange={(e) => setEditing({ ...editing, annual_tax_cost: e.target.value })} />
              </label>
              <label>
                Annual Insurance ($)
                <input type="number" step="0.01" value={editing.annual_insurance_cost} onChange={(e) => setEditing({ ...editing, annual_insurance_cost: e.target.value })} />
              </label>
              <label>
                Annual Maint. Budget ($)
                <input type="number" step="0.01" value={editing.annual_maintenance_budget} onChange={(e) => setEditing({ ...editing, annual_maintenance_budget: e.target.value })} />
              </label>
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginTop: 18 }}>
                <input type="checkbox" checked={editing.auto_price_enabled} onChange={(e) => setEditing({ ...editing, auto_price_enabled: e.target.checked })} />
                Auto Dynamic Pricing
              </label>
            </div>
            <div style={{ marginTop: 10, display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
              <button type="submit" className="btn btn-primary" disabled={busy}>Save Property</button>
            </div>
          </form>
        )}

        {assets.length === 0 ? (
          <div style={{ padding: 18, textAlign: 'center', color: 'var(--muted)' }}>
            No properties tracked yet. Click <b>+ Add Property</b> to add a house, vehicle, or physical asset.
          </div>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Name</th>
                <th>Type</th>
                <th>Identifier</th>
                <th className="right">Purchase</th>
                <th className="right">Current Value</th>
                <th className="right">Rate %/yr</th>
                <th>Last Valued</th>
                <th className="right">Actions</th>
              </tr>
            </thead>
            <tbody>
              {assets.map((a) => (
                <tr
                  key={a.id}
                  style={{ background: selectedId === a.id ? 'var(--sky-soft)' : undefined, cursor: 'pointer' }}
                  onClick={() => setSelectedId(a.id)}
                >
                  <td><strong>{a.name}</strong></td>
                  <td><span className="badge">{a.property_type}</span></td>
                  <td style={{ color: 'var(--muted)' }}>{a.identifier || '—'}</td>
                  <td className="right tabular">{fmtUsd(a.purchase_price)}</td>
                  <td className="right tabular"><b>{fmtUsd(a.current_value)}</b></td>
                  <td className="right tabular">{a.annual_appreciation_pct}%</td>
                  <td>{a.last_valued_at || '—'}</td>
                  <td className="right" style={{ whiteSpace: 'nowrap' }} onClick={(e) => e.stopPropagation()}>
                    <button className="btn btn-sm" disabled={busy} onClick={() => handleDynamicUpdate(a.id)}>Reprice</button>{' '}
                    {a.asset_account_id && (
                      <>
                        <button
                          className="btn btn-sm"
                          disabled={busy}
                          title="Post balanced double-entry adjustment to sync this value into the linked ledger account"
                          onClick={async () => {
                            setBusy(true);
                            try {
                              const msg = await api.syncPropertyValueToLedger(a.id);
                              await onRefresh();
                              notify(msg);
                            } catch (e) {
                              notify(`${e}`);
                            } finally {
                              setBusy(false);
                            }
                          }}
                        >
                          Sync -&gt; Ledger
                        </button>{' '}
                      </>
                    )}
                    <button className="btn btn-sm" onClick={() => setEditing(a)}>Edit</button>{' '}
                    <button
                      className="btn btn-sm btn-danger"
                      onClick={async () => {
                        await api.deletePropertyAsset(a.id);
                        await loadPropertyData();
                        notify(`Deleted "${a.name}".`);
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

      {pricingLog.length > 0 && (
        <div className="card">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
            <strong style={{ fontSize: 13 }}>Dynamic Pricing Pull Log ({pricingLog.length})</strong>
            <button className="btn btn-sm" onClick={() => setPricingLog([])}>Clear Log</button>
          </div>
          <table>
            <thead>
              <tr>
                <th>Time</th>
                <th>Asset</th>
                <th className="right">Previous</th>
                <th className="right">New Value</th>
                <th className="right">Change</th>
                <th>Details / Methodology</th>
              </tr>
            </thead>
            <tbody>
              {pricingLog.map((entry, idx) => {
                const d = Number(entry.delta);
                return (
                  <tr key={idx}>
                    <td style={{ fontSize: 11, color: 'var(--muted)', whiteSpace: 'nowrap' }}>{entry.ts}</td>
                    <td><strong>{entry.name}</strong></td>
                    <td className="right tabular">{fmtUsd(entry.prev)}</td>
                    <td className="right tabular"><b>{fmtUsd(entry.next)}</b></td>
                    <td className={`right tabular ${d > 0 ? 'pos' : d < 0 ? 'neg' : ''}`}>
                      {d > 0 ? '+' : ''}{fmtUsd(entry.delta)} ({entry.deltaPct}%)
                    </td>
                    <td style={{ fontSize: 11, color: 'var(--muted)' }}>{entry.methodology}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {selectedAsset && (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 14 }}>
          <div className="card">
            <strong style={{ fontSize: 13 }}>Valuation History — {selectedAsset.name}</strong>
            {valuations.length >= 2 && (() => {
              const pts = [...valuations].reverse();
              const vals = pts.map((p) => Number(p.value) || 0);
              const minV = Math.min(...vals);
              const maxV = Math.max(...vals);
              const span = maxV - minV || 1;
              const w = 420;
              const h = 110;
              const pad = 12;
              const coords = pts.map((p, i) => {
                const x = pad + (i / (pts.length - 1)) * (w - pad * 2);
                const y = h - pad - (((Number(p.value) || 0) - minV) / span) * (h - pad * 2);
                return { x, y, p };
              });
              const poly = coords.map((c) => `${c.x.toFixed(1)},${c.y.toFixed(1)}`).join(' ');
              return (
                <div style={{ marginTop: 8, marginBottom: 8 }}>
                  <svg viewBox={`0 0 ${w} ${h}`} style={{ width: '100%', height: 110, background: 'var(--bg-elevated)', borderRadius: 6, border: '1px solid var(--border)' }}>
                    <polyline fill="none" stroke="var(--accent)" strokeWidth="2.2" points={poly} />
                    {coords.map((c, idx) => (
                      <circle key={idx} cx={c.x} cy={c.y} r="3.2" fill="var(--accent)">
                        <title>{`${c.p.valuation_date}: ${fmtUsd(c.p.value)} (${c.p.source})`}</title>
                      </circle>
                    ))}
                  </svg>
                  <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: 'var(--muted)', marginTop: 2 }}>
                    <span>Min: {fmtUsd(minV)}</span>
                    <span>Max: {fmtUsd(maxV)}</span>
                  </div>
                </div>
              );
            })()}
            <div style={{ display: 'flex', gap: 6, marginTop: 8, marginBottom: 10, flexWrap: 'wrap' }}>
              <input type="date" value={manValDate} onChange={(e) => setManValDate(e.target.value)} />
              <input type="number" step="0.01" placeholder="Value ($)" value={manValAmt} onChange={(e) => setManValAmt(e.target.value)} style={{ width: 110 }} />
              <input placeholder="Notes" value={manValNotes} onChange={(e) => setManValNotes(e.target.value)} style={{ flex: 1 }} />
              <button
                className="btn btn-sm btn-primary"
                onClick={async () => {
                  if (!manValAmt) return;
                  await api.recordPropertyValuation(selectedAsset.id, manValDate, manValAmt, 'Manual', manValNotes);
                  setManValAmt('');
                  setManValNotes('');
                  await loadPropertyData();
                  await loadSelectedDetails(selectedAsset.id);
                  notify('Recorded manual valuation.');
                }}
              >
                + Record
              </button>
            </div>
            <table>
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Source</th>
                  <th className="right">Value</th>
                  <th>Notes</th>
                </tr>
              </thead>
              <tbody>
                {valuations.map((v) => (
                  <tr key={v.id}>
                    <td>{v.valuation_date}</td>
                    <td><span className="badge">{v.source}</span></td>
                    <td className="right tabular">{fmtUsd(v.value)}</td>
                    <td style={{ fontSize: 11, color: 'var(--muted)' }}>{v.notes || '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="card">
            <strong style={{ fontSize: 13 }}>Maintenance & Improvements — {selectedAsset.name}</strong>
            <div style={{ display: 'flex', gap: 6, marginTop: 8, marginBottom: 10, flexWrap: 'wrap' }}>
              <input type="date" value={maintDate} onChange={(e) => setMaintDate(e.target.value)} />
              <select value={maintCat} onChange={(e) => setMaintCat(e.target.value)}>
                {MAINT_CATEGORIES.map((c) => <option key={c} value={c}>{c}</option>)}
              </select>
              <input placeholder="Description" value={maintDesc} onChange={(e) => setMaintDesc(e.target.value)} style={{ flex: 1, minWidth: 120 }} />
              <input type="number" step="0.01" placeholder="Cost ($)" value={maintCost} onChange={(e) => setMaintCost(e.target.value)} style={{ width: 90 }} />
              <input placeholder="Vendor" value={maintVendor} onChange={(e) => setMaintVendor(e.target.value)} style={{ width: 100 }} />
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                <input type="checkbox" checked={maintCap} onChange={(e) => setMaintCap(e.target.checked)} />
                CapEx
              </label>
              <button
                className="btn btn-sm btn-primary"
                onClick={async () => {
                  if (!maintDesc.trim()) return;
                  await api.addPropertyMaintenance({
                    id: '',
                    property_id: selectedAsset.id,
                    service_date: maintDate,
                    category: maintCat,
                    description: maintDesc.trim(),
                    cost: maintCost || '0',
                    vendor: maintVendor.trim(),
                    is_capital_improvement: maintCap,
                  });
                  setMaintDesc('');
                  setMaintCost('');
                  setMaintVendor('');
                  setMaintCap(false);
                  await loadPropertyData();
                  await loadSelectedDetails(selectedAsset.id);
                  notify('Added maintenance log.');
                }}
              >
                + Log
              </button>
            </div>
            <table>
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Category</th>
                  <th>Description</th>
                  <th className="right">Cost</th>
                  <th className="right">Del</th>
                </tr>
              </thead>
              <tbody>
                {maintenance.map((m) => (
                  <tr key={m.id}>
                    <td>{m.service_date}</td>
                    <td><span className="badge">{m.category}{m.is_capital_improvement ? ' (CapEx)' : ''}</span></td>
                    <td>{m.description}{m.vendor ? ` — ${m.vendor}` : ''}</td>
                    <td className="right tabular">{fmtUsd(m.cost)}</td>
                    <td className="right">
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async () => {
                          await api.deletePropertyMaintenance(m.id);
                          await loadPropertyData();
                          await loadSelectedDetails(selectedAsset.id);
                        }}
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {selectedAsset && (
        <div className="card">
          <h3>Rental Income &amp; Schedule E Log — {selectedAsset.name}</h3>
          <div className="row" style={{ gap: 8, flexWrap: 'wrap', marginBottom: 10 }}>
            <input type="date" value={rentDate} onChange={(e) => setRentDate(e.target.value)} />
            <select
              value={rentKind}
              onChange={(e) => {
                const k = e.target.value as 'Income' | 'Expense';
                setRentKind(k);
                setRentLine(k === 'Income' ? 'Rents Received' : 'Repairs');
              }}
            >
              <option value="Income">Rental Income</option>
              <option value="Expense">Schedule E Expense</option>
            </select>
            <select value={rentLine} onChange={(e) => setRentLine(e.target.value)}>
              {SCHEDULE_E_LINES.map((l) => (
                <option key={l} value={l}>{l}</option>
              ))}
            </select>
            <input
              className="tabular"
              placeholder="Amount ($)"
              value={rentAmt}
              onChange={(e) => setRentAmt(e.target.value)}
              style={{ width: 110 }}
            />
            <input
              placeholder="Description / Tenant / Vendor"
              value={rentDesc}
              onChange={(e) => setRentDesc(e.target.value)}
              style={{ flex: 1, minWidth: 160 }}
            />
            <button
              className="btn btn-sm btn-primary"
              onClick={async () => {
                if (!rentAmt.trim()) return;
                try {
                  await api.addPropertyRentalEntry({
                    id: '',
                    property_id: selectedAsset.id,
                    property_name: selectedAsset.name,
                    entry_date: rentDate,
                    kind: rentKind,
                    schedule_e_line: rentLine,
                    amount: rentAmt.trim(),
                    description: rentDesc.trim(),
                  });
                  setRentAmt('');
                  setRentDesc('');
                  await loadPropertyData();
                  await loadSelectedDetails(selectedAsset.id);
                  notify('Added rental / Schedule E entry.');
                } catch (e) {
                  notify(`${e}`);
                }
              }}
            >
              + Add Entry
            </button>
          </div>
          {rentalEntries.length === 0 ? (
            <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>No rental income or Schedule E entries recorded for this property.</div>
          ) : (
            <table>
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Kind</th>
                  <th>Schedule E Line</th>
                  <th>Description</th>
                  <th className="right">Amount</th>
                  <th className="right">Del</th>
                </tr>
              </thead>
              <tbody>
                {rentalEntries.map((r) => (
                  <tr key={r.id}>
                    <td>{r.entry_date}</td>
                    <td><span className={`badge ${r.kind === 'Income' ? 'badge-strong' : 'badge-watch'}`}>{r.kind}</span></td>
                    <td>{r.schedule_e_line}</td>
                    <td>{r.description || '—'}</td>
                    <td className={`right tabular ${r.kind === 'Income' ? 'pos' : 'neg'}`}>{fmtUsd(r.amount)}</td>
                    <td className="right">
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async () => {
                          await api.deletePropertyRentalEntry(r.id);
                          await loadPropertyData();
                          await loadSelectedDetails(selectedAsset.id);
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
      )}

      {scheduleEReport && (
        <div className="card">
          <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
            <h3 style={{ margin: 0 }}>IRS Schedule E Rental Summary ({scheduleEReport.year})</h3>
            <div className="row" style={{ gap: 8 }}>
              <input
                type="number"
                value={scheduleEYear}
                onChange={async (e) => {
                  const yr = Number(e.target.value) || new Date().getFullYear();
                  setScheduleEYear(yr);
                  try {
                    setScheduleEReport(await api.getScheduleEReport(yr));
                  } catch {}
                }}
                style={{ width: 90 }}
              />
              <span className="badge">Rents: {fmtUsd(scheduleEReport.total_rents)}</span>
              <span className="badge">Expenses: {fmtUsd(scheduleEReport.total_expenses)}</span>
              <span className={`badge ${Number(scheduleEReport.net_rental_income) >= 0 ? 'badge-strong' : 'badge-sell'}`}>
                Net: {fmtUsd(scheduleEReport.net_rental_income)}
              </span>
            </div>
          </div>
          {scheduleEReport.properties.length === 0 ? (
            <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>No Schedule E rental activity recorded for {scheduleEReport.year}.</div>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
              {scheduleEReport.properties.map((p) => (
                <div key={p.property_id} className="surface-tint" style={{ padding: 10, borderRadius: 8 }}>
                  <div className="row" style={{ justifyContent: 'space-between', marginBottom: 6 }}>
                    <strong>{p.property_name}</strong>
                    <span className="tabular">
                      Rents {fmtUsd(p.total_rents)} − Expenses {fmtUsd(p.total_expenses)} ={' '}
                      <strong className={Number(p.net_rental_income) >= 0 ? 'pos' : 'neg'}>{fmtUsd(p.net_rental_income)}</strong>
                    </span>
                  </div>
                  {p.lines.length > 0 && (
                    <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap', fontSize: 12 }}>
                      {p.lines.map((l) => (
                        <span key={l.line} className="badge">{l.line}: {fmtUsd(l.amount)}</span>
                      ))}
                    </div>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      )}
      <PropertyProFormaPanel />
    </div>
  );
}
