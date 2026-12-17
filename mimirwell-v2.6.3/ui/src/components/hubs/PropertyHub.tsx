import { PropertyProFormaPanel } from '../V23BacklogPanels';
import { PropertyPhase2Panel } from '../PropertyPhase2Panel';
import { PropertyPhase3Panel } from '../PropertyPhase3Panel';
import React, { useEffect, useMemo, useState } from 'react';
import {
  AccountTreeNode,
  api,
  fmtUsd,
  PropertyAsset,
  PropertyLtvPmiStatus,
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
    sub_type: '',
    land_value: '0',
    placed_in_service_date: '',
    recovery_period_yrs: '27.5',
    mileage_or_hours_unit: '',
    condition_grade: '',
    location_room: '',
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
  const [maintLogs, setMaintLogs] = useState<PropertyMaintenanceLog[]>([]);
  const [rentalEntries, setRentalEntries] = useState<PropertyRentalEntry[]>([]);
  const [ltvStatus, setLtvStatus] = useState<PropertyLtvPmiStatus | null>(null);
  const [scheduleE, setScheduleE] = useState<ScheduleEReport | null>(null);
  const [scheduleEYear, setScheduleEYear] = useState<number>(new Date().getFullYear());
  const [unifiedScheduleE, setUnifiedScheduleE] = useState<boolean>(true);
  const [maintFilter, setMaintFilter] = useState<'all' | 'repair' | 'capex'>('all');
  const [editing, setEditing] = useState<PropertyAsset | null>(null);
  const [loading, setLoading] = useState(false);

  // Valuation form
  const [valDate, setValDate] = useState(new Date().toISOString().slice(0, 10));
  const [valAmount, setValAmount] = useState('');
  const [valSource, setValSource] = useState('Manual Appraisal');
  const [valNotes, setValNotes] = useState('');

  // Maintenance add / inline edit form
  const [editMaintId, setEditMaintId] = useState<string | null>(null);
  const [maintDate, setMaintDate] = useState(new Date().toISOString().slice(0, 10));
  const [maintCat, setMaintCat] = useState('Maintenance');
  const [maintDesc, setMaintDesc] = useState('');
  const [maintCost, setMaintCost] = useState('');
  const [maintVendor, setMaintVendor] = useState('');
  const [maintCapEx, setMaintCapEx] = useState(false);
  const [maintOdo, setMaintOdo] = useState('');

  // Rental add / inline edit form
  const [editRentalId, setEditRentalId] = useState<string | null>(null);
  const [rentalDate, setRentalDate] = useState(new Date().toISOString().slice(0, 10));
  const [rentalKind, setRentalKind] = useState<'Income' | 'Expense'>('Income');
  const [rentalLine, setRentalLine] = useState('Rents Received');
  const [rentalAmt, setRentalAmt] = useState('');
  const [rentalDesc, setRentalDesc] = useState('');

  // Funding / bank account picker for 1-click Post to Ledger
  const [fundingAccountId, setFundingAccountId] = useState<string>('');

  const liabilityAccounts = useMemo(
    () => tree.filter((n) => n.account.account_type === 'Liability' && !n.has_children),
    [tree],
  );
  const assetAccounts = useMemo(
    () => tree.filter((n) => n.account.account_type === 'Asset' && !n.has_children),
    [tree],
  );
  const liquidAccounts = useMemo(
    () =>
      tree.filter(
        (n) =>
          !n.has_children &&
          (n.account.account_type === 'Asset' || n.account.account_type === 'Liability'),
      ),
    [tree],
  );

  useEffect(() => {
    if (!fundingAccountId && liquidAccounts.length > 0) {
      const preferred =
        liquidAccounts.find((a) => a.account.is_liquid && a.account.account_type === 'Asset') ??
        liquidAccounts[0];
      setFundingAccountId(preferred.account.id);
    }
  }, [liquidAccounts, fundingAccountId]);

  const loadAll = async () => {
    setLoading(true);
    try {
      const [list, sum, rep] = await Promise.all([
        api.listPropertyAssets(),
        api.getPropertySummary(),
        unifiedScheduleE
          ? api.getUnifiedScheduleEReport(scheduleEYear)
          : api.getScheduleEReport(scheduleEYear),
      ]);
      setAssets(list);
      setSummary(sum);
      setScheduleE(rep);
      if (selectedId && !list.some((a) => a.id === selectedId)) {
        setSelectedId(list[0]?.id ?? null);
      } else if (!selectedId && list.length > 0) {
        setSelectedId(list[0].id);
      }
    } catch (e: any) {
      notify(`Failed to load properties: ${e}`);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadAll();
  }, [scheduleEYear, unifiedScheduleE]);

  useEffect(() => {
    if (!selectedId) {
      setValuations([]);
      setMaintLogs([]);
      setRentalEntries([]);
      setLtvStatus(null);
      return;
    }
    let cancelled = false;
    Promise.all([
      api.listPropertyValuations(selectedId),
      api.listPropertyMaintenance(selectedId),
      api.listPropertyRentalEntries(selectedId),
      api.getPropertyLtvPmiStatus(selectedId).catch(() => null),
    ])
      .then(([vals, mlogs, rent, ltv]) => {
        if (cancelled) return;
        setValuations(vals);
        setMaintLogs(mlogs);
        setRentalEntries(rent);
        setLtvStatus(ltv);
      })
      .catch((e) => notify(`Failed to load property details: ${e}`));
    return () => {
      cancelled = true;
    };
  }, [selectedId]);

  const selected = useMemo(
    () => assets.find((a) => a.id === selectedId) ?? null,
    [assets, selectedId],
  );

  const filteredMaintLogs = useMemo(() => {
    if (maintFilter === 'repair') return maintLogs.filter((m) => !m.is_capital_improvement);
    if (maintFilter === 'capex') return maintLogs.filter((m) => m.is_capital_improvement);
    return maintLogs;
  }, [maintLogs, maintFilter]);

  const maintStats = useMemo(() => {
    const repairTotal = maintLogs
      .filter((m) => !m.is_capital_improvement)
      .reduce((acc, m) => acc + Number(m.cost || 0), 0);
    const capexTotal = maintLogs
      .filter((m) => m.is_capital_improvement)
      .reduce((acc, m) => acc + Number(m.cost || 0), 0);
    const budget = Number(selected?.annual_maintenance_budget || 0);
    const pct = budget > 0 ? Math.min(100, (repairTotal / budget) * 100) : 0;
    return { repairTotal, capexTotal, budget, pct };
  }, [maintLogs, selected]);

  const proFormaDefaults = useMemo(() => {
    if (!selected) return undefined;
    const annualIncome = rentalEntries
      .filter((r) => r.kind === 'Income')
      .reduce((acc, r) => acc + Number(r.amount || 0), 0);
    const monthlyRent = annualIncome > 0 ? Math.round(annualIncome / 12) : undefined;
    const carrying =
      Number(selected.annual_tax_cost || 0) +
      Number(selected.annual_insurance_cost || 0) +
      Number(selected.annual_maintenance_budget || 0);
    return {
      propertyName: selected.name,
      purchasePrice: Number(selected.purchase_price || 0),
      currentValue: Number(selected.current_value || 0),
      landValue: Number(selected.land_value || 0),
      capitalImprovements: maintStats.capexTotal,
      annualOperatingExpenses: carrying > 0 ? carrying : undefined,
      grossMonthlyRent: monthlyRent,
      recoveryPeriodYears: Number(selected.recovery_period_yrs || 27.5),
    };
  }, [selected, rentalEntries, maintStats.capexTotal]);

  const saveAsset = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editing || !editing.name.trim()) return;
    try {
      const saved = await api.upsertPropertyAsset(editing);
      setEditing(null);
      setSelectedId(saved.id);
      await loadAll();
      await onRefresh();
      notify(`Saved property "${saved.name}"`);
    } catch (err: any) {
      notify(`Save failed: ${err}`);
    }
  };

  const deleteAsset = async (asset: PropertyAsset) => {
    if (
      !window.confirm(
        `Delete "${asset.name}" and all its valuation, maintenance, and rental history? This cannot be undone.`,
      )
    ) {
      return;
    }
    try {
      await api.deletePropertyAsset(asset.id);
      if (selectedId === asset.id) setSelectedId(null);
      await loadAll();
      await onRefresh();
      notify(`Deleted "${asset.name}"`);
    } catch (err: any) {
      notify(`Delete failed: ${err}`);
    }
  };

  const addValuation = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedId || !valAmount.trim()) return;
    try {
      await api.recordPropertyValuation(selectedId, valDate, valAmount, valSource, valNotes);
      setValAmount('');
      setValNotes('');
      await loadAll();
      const vals = await api.listPropertyValuations(selectedId);
      setValuations(vals);
      notify('Recorded valuation');
    } catch (err: any) {
      notify(`Valuation failed: ${err}`);
    }
  };

  const saveMaint = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedId || !maintDesc.trim()) return;
    const payload: PropertyMaintenanceLog = {
      id: editMaintId ?? '',
      property_id: selectedId,
      service_date: maintDate,
      category: maintCat,
      description: maintDesc,
      cost: maintCost || '0',
      vendor: maintVendor,
      is_capital_improvement: maintCapEx,
      odometer_or_hours: maintOdo.trim() ? Number(maintOdo) : null,
    };
    try {
      if (editMaintId) {
        await api.updatePropertyMaintenance(payload);
        notify('Updated maintenance log');
      } else {
        await api.addPropertyMaintenance(payload);
        notify('Added maintenance log');
      }
      setEditMaintId(null);
      setMaintDesc('');
      setMaintCost('');
      setMaintVendor('');
      setMaintCapEx(false);
      setMaintOdo('');
      await loadAll();
      setMaintLogs(await api.listPropertyMaintenance(selectedId));
    } catch (err: any) {
      notify(`Maintenance save failed: ${err}`);
    }
  };

  const startEditMaint = (m: PropertyMaintenanceLog) => {
    setEditMaintId(m.id);
    setMaintDate(m.service_date);
    setMaintCat(m.category);
    setMaintDesc(m.description);
    setMaintCost(String(m.cost));
    setMaintVendor(m.vendor);
    setMaintCapEx(m.is_capital_improvement);
    setMaintOdo(m.odometer_or_hours != null ? String(m.odometer_or_hours) : '');
  };

  const deleteMaint = async (m: PropertyMaintenanceLog) => {
    if (!window.confirm(`Delete maintenance log "${m.description}" (${fmtUsd(m.cost)})?`)) return;
    try {
      await api.deletePropertyMaintenance(m.id);
      await loadAll();
      if (selectedId) setMaintLogs(await api.listPropertyMaintenance(selectedId));
      notify('Deleted maintenance log');
    } catch (err: any) {
      notify(`Delete failed: ${err}`);
    }
  };

  const postMaintToLedger = async (m: PropertyMaintenanceLog) => {
    if (!fundingAccountId) {
      notify('Select a funding/bank account first.');
      return;
    }
    try {
      const txId = await api.postPropertyMaintenanceToLedger(m.id, fundingAccountId, null);
      notify(`Posted maintenance to double-entry ledger (tx ${txId.slice(0, 8)}…)`);
      if (selectedId) setMaintLogs(await api.listPropertyMaintenance(selectedId));
      await onRefresh();
    } catch (err: any) {
      notify(`Ledger post failed: ${err}`);
    }
  };

  const onRentalLineChange = (line: string) => {
    setRentalLine(line);
    if (line === 'Rents Received') {
      setRentalKind('Income');
    } else if (rentalKind === 'Income') {
      setRentalKind('Expense');
    }
  };

  const onRentalKindChange = (kind: 'Income' | 'Expense') => {
    setRentalKind(kind);
    if (kind === 'Income') {
      setRentalLine('Rents Received');
    } else if (rentalLine === 'Rents Received') {
      setRentalLine('Repairs');
    }
  };

  const saveRental = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedId || !rentalAmt.trim()) return;
    const payload: PropertyRentalEntry = {
      id: editRentalId ?? '',
      property_id: selectedId,
      property_name: selected?.name ?? '',
      entry_date: rentalDate,
      kind: rentalKind,
      schedule_e_line: rentalLine,
      amount: rentalAmt,
      description: rentalDesc,
    };
    try {
      if (editRentalId) {
        await api.updatePropertyRentalEntry(payload);
        notify('Updated rental entry');
      } else {
        await api.addPropertyRentalEntry(payload);
        notify('Added rental entry');
      }
      setEditRentalId(null);
      setRentalAmt('');
      setRentalDesc('');
      await loadAll();
      setRentalEntries(await api.listPropertyRentalEntries(selectedId));
    } catch (err: any) {
      notify(`Rental save failed: ${err}`);
    }
  };

  const startEditRental = (r: PropertyRentalEntry) => {
    setEditRentalId(r.id);
    setRentalDate(r.entry_date);
    setRentalKind(r.kind === 'Income' ? 'Income' : 'Expense');
    setRentalLine(r.schedule_e_line);
    setRentalAmt(String(r.amount));
    setRentalDesc(r.description);
  };

  const deleteRental = async (r: PropertyRentalEntry) => {
    if (!window.confirm(`Delete rental entry "${r.schedule_e_line}" (${fmtUsd(r.amount)})?`)) return;
    try {
      await api.deletePropertyRentalEntry(r.id);
      await loadAll();
      if (selectedId) setRentalEntries(await api.listPropertyRentalEntries(selectedId));
      notify('Deleted rental entry');
    } catch (err: any) {
      notify(`Delete failed: ${err}`);
    }
  };

  const postRentalToLedger = async (r: PropertyRentalEntry) => {
    if (!fundingAccountId) {
      notify('Select a bank/cash account first.');
      return;
    }
    try {
      const txId = await api.postPropertyRentalToLedger(r.id, fundingAccountId, null);
      notify(`Posted rental entry to ledger (tx ${txId.slice(0, 8)}…)`);
      if (selectedId) setRentalEntries(await api.listPropertyRentalEntries(selectedId));
      await onRefresh();
    } catch (err: any) {
      notify(`Ledger post failed: ${err}`);
    }
  };

  const downloadScheduleECsv = async () => {
    try {
      const csv = await api.exportScheduleECsv(scheduleEYear);
      const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `mimirwell-schedule-e-${scheduleEYear}.csv`;
      a.click();
      URL.revokeObjectURL(url);
      notify(`Exported Schedule E CSV for ${scheduleEYear}`);
    } catch (err: any) {
      notify(`CSV export failed: ${err}`);
    }
  };

  const runDynamicPricing = async () => {
    try {
      const res = await api.runDynamicPropertyPricing(null, null, null);
      await loadAll();
      notify(`Updated dynamic pricing for ${res.length} asset(s)`);
    } catch (err: any) {
      notify(`Dynamic pricing failed: ${err}`);
    }
  };

  const syncFromLedger = async () => {
    try {
      const res = await api.syncPropertiesFromLedgerAccounts();
      await loadAll();
      notify(
        `Synced from ledger: ${res.created_count} created, ${res.updated_count} updated, ${res.linked_loans_count} loans linked`,
      );
    } catch (err: any) {
      notify(`Sync failed: ${err}`);
    }
  };

  const syncSelectedToLedger = async () => {
    if (!selected) return;
    try {
      const msg = await api.syncPropertyValueToLedger(selected.id);
      await onRefresh();
      notify(msg);
    } catch (err: any) {
      notify(`Ledger sync failed: ${err}`);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      {/* Header & Top Actions */}
      <div className="card" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', flexWrap: 'wrap', gap: 8 }}>
        <div style={{ flex: '1 1 300px', minWidth: 0 }}>
          <h2 style={{ margin: 0, lineHeight: 1.2 }}>Property, Rental &amp; Tangible Assets (v2.5.5)</h2>
          <div className="muted" style={{ fontSize: 12 }}>
            Adjusted Cost Basis (CapEx Rollup) · Double-Entry Ledger Posting · Unified Schedule E · Live Pro Forma
          </div>
        </div>
        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          <button className="btn btn-primary btn-sm" onClick={() => setEditing(emptyAsset())}>
            + Add Asset
          </button>
          <button className="btn btn-sm" onClick={syncFromLedger} disabled={loading}>
            Sync From Ledger
          </button>
          <button className="btn btn-sm" onClick={runDynamicPricing} disabled={loading}>
            Run Dynamic Pricing
          </button>
          <button
            className="btn btn-sm"
            onClick={async () => {
              try {
                await api.fetchPropertyBenchmarks();
                notify('Refreshed FHFA / market benchmarks');
              } catch (e: any) {
                notify(`Benchmark refresh failed: ${e}`);
              }
            }}
          >
            Refresh FRED HPI
          </button>
        </div>
      </div>

      {/* Portfolio KPI Summary */}
      {summary && (
        <div className="grid-4">
          <div className="kpi-card">
            <span>Gross Value / Equity</span>
            <strong className="tabular">
              {fmtUsd(summary.total_gross_value)} / {fmtUsd(summary.total_net_equity)}
            </strong>
          </div>
          <div className="kpi-card">
            <span>Adjusted Cost Basis (incl. CapEx)</span>
            <strong className="tabular">
              {fmtUsd(summary.total_cost_basis)}
              {summary.total_capital_improvements && Number(summary.total_capital_improvements) > 0
                ? ` (+${fmtUsd(summary.total_capital_improvements)} CapEx)`
                : ''}
            </strong>
          </div>
          <div className="kpi-card">
            <span>Unrealized Gain / Linked Debt</span>
            <strong className="tabular">
              {fmtUsd(summary.total_unrealized_gain)} / {fmtUsd(summary.total_linked_debt)}
            </strong>
          </div>
          <div className="kpi-card">
            <span>Annual Carrying / Maint. Spend</span>
            <strong className="tabular">
              {fmtUsd(summary.total_annual_carrying_cost)} / {fmtUsd(summary.total_maintenance_spend)}
            </strong>
          </div>
        </div>
      )}

      {/* Add / Edit Property Modal Card */}
      {editing && (
        <form className="card" onSubmit={saveAsset}>
          <h3 style={{ marginTop: 0 }}>{editing.id ? `Edit ${editing.name}` : 'New Property / Tangible Asset'}</h3>
          <div className="grid-4" style={{ gap: 8 }}>
            <label className="field">
              <span>Name *</span>
              <input value={editing.name} onChange={(e) => setEditing({ ...editing, name: e.target.value })} required />
            </label>
            <label className="field">
              <span>Type</span>
              <select
                value={editing.property_type}
                onChange={(e) => setEditing({ ...editing, property_type: e.target.value })}
              >
                {PROPERTY_TYPES.map((t) => (
                  <option key={t} value={t}>{t}</option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Sub-Type (e.g. Primary, LTR, SUV)</span>
              <input value={editing.sub_type ?? ''} onChange={(e) => setEditing({ ...editing, sub_type: e.target.value })} />
            </label>
            <label className="field">
              <span>Address / VIN / Serial</span>
              <input value={editing.identifier} onChange={(e) => setEditing({ ...editing, identifier: e.target.value })} />
            </label>
            <label className="field">
              <span>Purchase Date</span>
              <input type="date" value={editing.purchase_date} onChange={(e) => setEditing({ ...editing, purchase_date: e.target.value })} />
            </label>
            <label className="field">
              <span>Purchase Price ($)</span>
              <input value={editing.purchase_price} onChange={(e) => setEditing({ ...editing, purchase_price: e.target.value })} />
            </label>
            <label className="field">
              <span>Current Value ($)</span>
              <input value={editing.current_value} onChange={(e) => setEditing({ ...editing, current_value: e.target.value })} />
            </label>
            <label className="field">
              <span>Land Value ($) (Non-Depreciable)</span>
              <input value={editing.land_value ?? '0'} onChange={(e) => setEditing({ ...editing, land_value: e.target.value })} />
            </label>
            <label className="field">
              <span>Linked Ledger Asset Account</span>
              <select
                value={editing.asset_account_id ?? ''}
                onChange={(e) => setEditing({ ...editing, asset_account_id: e.target.value || null })}
              >
                <option value="">— None —</option>
                {assetAccounts.map((a) => (
                  <option key={a.account.id} value={a.account.id}>{a.full_path}</option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Linked Mortgage / Loan Account</span>
              <select
                value={editing.loan_account_id ?? ''}
                onChange={(e) => setEditing({ ...editing, loan_account_id: e.target.value || null })}
              >
                <option value="">— None —</option>
                {liabilityAccounts.map((a) => (
                  <option key={a.account.id} value={a.account.id}>{a.full_path}</option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Placed In Service / Recovery (Yrs)</span>
              <div style={{ display: 'flex', gap: 4 }}>
                <input
                  type="date"
                  value={editing.placed_in_service_date ?? ''}
                  onChange={(e) => setEditing({ ...editing, placed_in_service_date: e.target.value })}
                  style={{ width: '60%' }}
                />
                <input
                  value={editing.recovery_period_yrs ?? '27.5'}
                  onChange={(e) => setEditing({ ...editing, recovery_period_yrs: e.target.value })}
                  style={{ width: '40%' }}
                />
              </div>
            </label>
            <label className="field">
              <span>Pricing Provider / Annual Rate %</span>
              <div style={{ display: 'flex', gap: 4 }}>
                <select
                  value={editing.pricing_provider}
                  onChange={(e) => setEditing({ ...editing, pricing_provider: e.target.value })}
                  style={{ width: '58%' }}
                >
                  {PRICING_PROVIDERS.map((p) => (
                    <option key={p} value={p}>{p}</option>
                  ))}
                </select>
                <input
                  value={editing.annual_appreciation_pct}
                  onChange={(e) => setEditing({ ...editing, annual_appreciation_pct: e.target.value })}
                  style={{ width: '42%' }}
                />
              </div>
            </label>
            <label className="field">
              <span>Annual Tax ($)</span>
              <input value={editing.annual_tax_cost} onChange={(e) => setEditing({ ...editing, annual_tax_cost: e.target.value })} />
            </label>
            <label className="field">
              <span>Annual Insurance ($)</span>
              <input value={editing.annual_insurance_cost} onChange={(e) => setEditing({ ...editing, annual_insurance_cost: e.target.value })} />
            </label>
            <label className="field">
              <span>Annual Repair Budget ($)</span>
              <input value={editing.annual_maintenance_budget} onChange={(e) => setEditing({ ...editing, annual_maintenance_budget: e.target.value })} />
            </label>
            <label className="field">
              <span>Year Built / Model &amp; Metric (SqFt/Mi)</span>
              <div style={{ display: 'flex', gap: 4 }}>
                <input
                  placeholder="Year"
                  value={editing.year_built_or_model ?? ''}
                  onChange={(e) => setEditing({ ...editing, year_built_or_model: e.target.value ? Number(e.target.value) : null })}
                  style={{ width: '45%' }}
                />
                <input
                  placeholder="SqFt/Mi"
                  value={editing.metric_value ?? ''}
                  onChange={(e) => setEditing({ ...editing, metric_value: e.target.value ? Number(e.target.value) : null })}
                  style={{ width: '55%' }}
                />
              </div>
            </label>
          </div>
          <div style={{ display: 'flex', gap: 8, marginTop: 12 }}>
            <button type="submit" className="btn btn-primary btn-sm">Save Asset</button>
            <button type="button" className="btn btn-sm" onClick={() => setEditing(null)}>Cancel</button>
          </div>
        </form>
      )}

      {/* Asset List Table */}
      <div className="card">
        <table className="data-table">
          <thead>
            <tr>
              <th>Asset</th>
              <th>Type</th>
              <th className="num">Purchase</th>
              <th className="num">Current Value</th>
              <th>Provider</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {assets.map((a) => (
              <tr
                key={a.id}
                onClick={() => setSelectedId(a.id)}
                style={{
                  cursor: 'pointer',
                  background: a.id === selectedId ? 'var(--bg-subtle, rgba(99,102,241,0.08))' : undefined,
                }}
              >
                <td>
                  <strong>{a.name}</strong>
                  {a.sub_type && <span className="badge" style={{ marginLeft: 6 }}>{a.sub_type}</span>}
                  {a.identifier && <div className="muted" style={{ fontSize: 11 }}>{a.identifier}</div>}
                </td>
                <td>{a.property_type}</td>
                <td className="num tabular">{fmtUsd(a.purchase_price)}</td>
                <td className="num tabular">{fmtUsd(a.current_value)}</td>
                <td>{a.pricing_provider}</td>
                <td onClick={(e) => e.stopPropagation()} style={{ display: 'flex', gap: 6 }}>
                  <button className="btn btn-sm" onClick={() => setEditing(a)}>Edit</button>
                  <button className="btn btn-sm" onClick={() => deleteAsset(a)}>Delete</button>
                </td>
              </tr>
            ))}
            {assets.length === 0 && (
              <tr>
                <td colSpan={6} className="muted">No properties or tangible assets yet. Click "+ Add Asset" or "Sync From Ledger".</td>
              </tr>
            )}
          </tbody>
        </table>
      </div>

      {/* Selected Asset Detail Workspace */}
      {selected && (
        <>
          <div className="card">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
              <div>
                <h3 style={{ margin: 0 }}>{selected.name} — Controls &amp; LTV / PMI Status</h3>
                {ltvStatus && (
                  <div style={{ fontSize: 12, marginTop: 4 }}>
                    <strong>LTV: {Number(ltvStatus.ltv_pct).toFixed(2)}%</strong> · Debt {fmtUsd(ltvStatus.linked_debt)} ·{' '}
                    <span className="badge">{ltvStatus.status_label}</span>
                    {Number(ltvStatus.principal_to_80_ltv) > 0 && (
                      <span className="muted"> · {fmtUsd(ltvStatus.principal_to_80_ltv)} to 80% LTV</span>
                    )}
                  </div>
                )}
              </div>
              <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
                <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 6 }}>
                  <span>Ledger Cash/Bank Account:</span>
                  <select value={fundingAccountId} onChange={(e) => setFundingAccountId(e.target.value)}>
                    {liquidAccounts.map((a) => (
                      <option key={a.account.id} value={a.account.id}>{a.full_path}</option>
                    ))}
                  </select>
                </label>
                {selected.asset_account_id && (
                  <button className="btn btn-sm" onClick={syncSelectedToLedger}>
                    Mark-to-Market to Ledger
                  </button>
                )}
              </div>
            </div>

            {/* CapEx vs Repair Budget Bar */}
            <div style={{ marginTop: 12, paddingTop: 12, borderTop: '1px solid var(--border, #e5e7eb)' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, marginBottom: 4 }}>
                <span>
                  Repair Spend: <strong className="tabular">{fmtUsd(maintStats.repairTotal)}</strong>
                  {maintStats.budget > 0 ? ` / ${fmtUsd(maintStats.budget)} Annual Budget (${maintStats.pct.toFixed(0)}%)` : ''}
                </span>
                <span>
                  Capital Improvements (Basis +): <strong className="tabular">{fmtUsd(maintStats.capexTotal)}</strong>
                </span>
              </div>
              {maintStats.budget > 0 && (
                <div style={{ height: 8, background: 'var(--bg-subtle, #e5e7eb)', borderRadius: 4, overflow: 'hidden' }}>
                  <div
                    style={{
                      width: `${maintStats.pct}%`,
                      height: '100%',
                      background: maintStats.pct > 90 ? '#e11d48' : '#10b981',
                    }}
                  />
                </div>
              )}
            </div>
          </div>

          {/* Maintenance & CapEx Log */}
          <div className="card">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
              <h3 style={{ margin: 0 }}>Maintenance &amp; Capital Improvements ({selected.name})</h3>
              <div style={{ display: 'flex', gap: 4 }}>
                {(['all', 'repair', 'capex'] as const).map((f) => (
                  <button
                    key={f}
                    className={`btn btn-sm ${maintFilter === f ? 'btn-primary' : ''}`}
                    onClick={() => setMaintFilter(f)}
                  >
                    {f === 'all' ? 'All' : f === 'repair' ? 'Repairs' : 'CapEx Only'}
                  </button>
                ))}
              </div>
            </div>
            <form onSubmit={saveMaint} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
              <input type="date" value={maintDate} onChange={(e) => setMaintDate(e.target.value)} />
              <select value={maintCat} onChange={(e) => setMaintCat(e.target.value)}>
                {MAINT_CATEGORIES.map((c) => <option key={c} value={c}>{c}</option>)}
              </select>
              <input placeholder="Description *" value={maintDesc} onChange={(e) => setMaintDesc(e.target.value)} required />
              <input placeholder="Cost ($)" value={maintCost} onChange={(e) => setMaintCost(e.target.value)} />
              <input placeholder="Vendor" value={maintVendor} onChange={(e) => setMaintVendor(e.target.value)} />
              <input placeholder="Odometer / Hours" value={maintOdo} onChange={(e) => setMaintOdo(e.target.value)} />
              <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12 }}>
                <input type="checkbox" checked={maintCapEx} onChange={(e) => setMaintCapEx(e.target.checked)} />
                Capital Improvement (CapEx)
              </label>
              <div style={{ display: 'flex', gap: 4 }}>
                <button type="submit" className="btn btn-primary btn-sm">
                  {editMaintId ? 'Update Log' : '+ Add Log'}
                </button>
                {editMaintId && (
                  <button type="button" className="btn btn-sm" onClick={() => { setEditMaintId(null); setMaintDesc(''); setMaintCost(''); }}>
                    Cancel
                  </button>
                )}
              </div>
            </form>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Category</th>
                  <th>Description</th>
                  <th>Vendor</th>
                  <th className="num">Cost</th>
                  <th>Ledger</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {filteredMaintLogs.map((m) => (
                  <tr key={m.id}>
                    <td className="tabular">{m.service_date}</td>
                    <td>
                      {m.category} {m.is_capital_improvement && <span className="badge">CapEx</span>}
                    </td>
                    <td>
                      {m.description}
                      {m.odometer_or_hours != null && <span className="muted"> ({m.odometer_or_hours.toLocaleString()})</span>}
                    </td>
                    <td>{m.vendor}</td>
                    <td className="num tabular">{fmtUsd(m.cost)}</td>
                    <td>
                      {m.transaction_id ? (
                        <span className="badge">Posted ✓</span>
                      ) : (
                        <button className="btn btn-sm" onClick={() => postMaintToLedger(m)}>Post to Ledger</button>
                      )}
                    </td>
                    <td style={{ display: 'flex', gap: 4 }}>
                      <button className="btn btn-sm" onClick={() => startEditMaint(m)}>Edit</button>
                      <button className="btn btn-sm" onClick={() => deleteMaint(m)}>Del</button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {/* Rental Income / Expenses & Valuation History */}
          <div className="card">
            <h3 style={{ marginTop: 0 }}>Rental Income &amp; Schedule E Entries ({selected.name})</h3>
            <form onSubmit={saveRental} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
              <input type="date" value={rentalDate} onChange={(e) => setRentalDate(e.target.value)} />
              <select value={rentalKind} onChange={(e) => onRentalKindChange(e.target.value as 'Income' | 'Expense')}>
                <option value="Income">Income</option>
                <option value="Expense">Expense</option>
              </select>
              <select value={rentalLine} onChange={(e) => onRentalLineChange(e.target.value)}>
                {SCHEDULE_E_LINES.map((l) => <option key={l} value={l}>{l}</option>)}
              </select>
              <input placeholder="Amount ($)" value={rentalAmt} onChange={(e) => setRentalAmt(e.target.value)} required />
              <input placeholder="Description / Tenant / Unit" value={rentalDesc} onChange={(e) => setRentalDesc(e.target.value)} />
              <div style={{ display: 'flex', gap: 4 }}>
                <button type="submit" className="btn btn-primary btn-sm">
                  {editRentalId ? 'Update Entry' : '+ Add Entry'}
                </button>
                {editRentalId && (
                  <button type="button" className="btn btn-sm" onClick={() => { setEditRentalId(null); setRentalAmt(''); setRentalDesc(''); }}>
                    Cancel
                  </button>
                )}
              </div>
            </form>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Kind</th>
                  <th>Schedule E Line</th>
                  <th>Description</th>
                  <th className="num">Amount</th>
                  <th>Ledger</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {rentalEntries.map((r) => (
                  <tr key={r.id}>
                    <td className="tabular">{r.entry_date}</td>
                    <td>{r.kind}</td>
                    <td>{r.schedule_e_line}</td>
                    <td>{r.description}</td>
                    <td className="num tabular">{fmtUsd(r.amount)}</td>
                    <td>
                      {r.transaction_id ? (
                        <span className="badge">Posted ✓</span>
                      ) : (
                        <button className="btn btn-sm" onClick={() => postRentalToLedger(r)}>Post to Ledger</button>
                      )}
                    </td>
                    <td style={{ display: 'flex', gap: 4 }}>
                      <button className="btn btn-sm" onClick={() => startEditRental(r)}>Edit</button>
                      <button className="btn btn-sm" onClick={() => deleteRental(r)}>Del</button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {/* Valuations */}
          <div className="card">
            <h3 style={{ marginTop: 0 }}>Valuation History ({selected.name})</h3>
            <form onSubmit={addValuation} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
              <input type="date" value={valDate} onChange={(e) => setValDate(e.target.value)} />
              <input placeholder="Value ($)" value={valAmount} onChange={(e) => setValAmount(e.target.value)} required />
              <input placeholder="Source" value={valSource} onChange={(e) => setValSource(e.target.value)} />
              <div style={{ display: 'flex', gap: 4 }}>
                <input placeholder="Notes" value={valNotes} onChange={(e) => setValNotes(e.target.value)} />
                <button type="submit" className="btn btn-primary btn-sm">Record</button>
              </div>
            </form>
            <table className="data-table">
              <thead>
                <tr><th>Date</th><th className="num">Value</th><th>Source</th><th>Notes</th></tr>
              </thead>
              <tbody>
                {valuations.map((v) => (
                  <tr key={v.id}>
                    <td className="tabular">{v.valuation_date}</td>
                    <td className="num tabular">{fmtUsd(v.value)}</td>
                    <td>{v.source}</td>
                    <td>{v.notes}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {/* Live-Hydrated Pro Forma Panel */}
          <PropertyProFormaPanel defaults={proFormaDefaults} />
          <PropertyPhase2Panel propertyId={selected.id} propertyName={selected.name} propertyType={selected.property_type} fundingAccountId={fundingAccountId} notify={notify} />
          <PropertyPhase3Panel propertyId={selected.id} propertyName={selected.name} notify={notify} />
        </>
      )}

      {/* Unified Schedule E Tax Rollup */}
      {scheduleE && (
        <div className="card">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', flexWrap: 'wrap', gap: 8 }}>
            <h3 style={{ margin: 0, flex: '1 1 auto', minWidth: 0 }}>IRS Schedule E Summary ({scheduleE.year})</h3>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 4 }}>
                <input
                  type="checkbox"
                  checked={unifiedScheduleE}
                  onChange={(e) => setUnifiedScheduleE(e.target.checked)}
                />
                Include non-capital Maintenance logs
              </label>
              <input
                type="number"
                value={scheduleEYear}
                onChange={(e) => setScheduleEYear(Number(e.target.value) || new Date().getFullYear())}
                style={{ width: 84 }}
              />
              <button className="btn btn-primary btn-sm" onClick={downloadScheduleECsv}>
                Export CPA CSV
              </button>
            </div>
          </div>
          <div className="grid-4" style={{ marginTop: 12 }}>
            <div className="kpi-card"><span>Total Rents</span><strong className="tabular">{fmtUsd(scheduleE.total_rents)}</strong></div>
            <div className="kpi-card"><span>Total Expenses</span><strong className="tabular">{fmtUsd(scheduleE.total_expenses)}</strong></div>
            <div className="kpi-card"><span>Net Rental Income</span><strong className="tabular">{fmtUsd(scheduleE.net_rental_income)}</strong></div>
            <div className="kpi-card"><span>Properties Reported</span><strong className="tabular">{scheduleE.properties.length}</strong></div>
          </div>
        </div>
      )}
    </div>
  );
}
