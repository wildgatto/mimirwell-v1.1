import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { fmtUsd } from '../api';

type Tab = 'pm' | 'systems' | 'leases' | 'loans' | 'fuel' | 'inventory';

export function PropertyPhase2Panel({
  propertyId,
  propertyName,
  propertyType,
  fundingAccountId,
  notify,
}: {
  propertyId: string;
  propertyName: string;
  propertyType: string;
  fundingAccountId?: string;
  notify: (msg: string) => void;
}) {
  const [tab, setTab] = useState<Tab>(propertyType === 'Vehicle' ? 'fuel' : 'pm');
  const [tasks, setTasks] = useState<any[]>([]);
  const [systems, setSystems] = useState<any[]>([]);
  const [capex, setCapex] = useState<any | null>(null);
  const [leases, setLeases] = useState<any[]>([]);
  const [rentRoll, setRentRoll] = useState<any | null>(null);
  const [loans, setLoans] = useState<any[]>([]);
  const [lienSum, setLienSum] = useState<any | null>(null);
  const [fuelLogs, setFuelLogs] = useState<any[]>([]);
  const [fuelStats, setFuelStats] = useState<any | null>(null);
  const [inventory, setInventory] = useState<any[]>([]);
  const [covC, setCovC] = useState('150000');
  const [covGap, setCovGap] = useState<any | null>(null);

  // Quick-add form states
  const [pmTitle, setPmTitle] = useState('');
  const [pmDays, setPmDays] = useState('90');
  const [pmCost, setPmCost] = useState('45');
  const [sysName, setSysName] = useState('');
  const [sysCost, setSysCost] = useState('12000');
  const [sysLife, setSysLife] = useState('15');
  const [sysInstalled, setSysInstalled] = useState(new Date().toISOString().slice(0, 10));
  const [tenantName, setTenantName] = useState('');
  const [leaseRent, setLeaseRent] = useState('2400');
  const [leaseDep, setLeaseDep] = useState('2400');
  const [leaseStart, setLeaseStart] = useState(new Date().toISOString().slice(0, 10));
  const [leaseEnd, setLeaseEnd] = useState('');
  const [fuelOdo, setFuelOdo] = useState('');
  const [fuelQty, setFuelQty] = useState('');
  const [fuelPrice, setFuelPrice] = useState('');
  const [invRoom, setInvRoom] = useState('Living Room');
  const [invName, setInvName] = useState('');
  const [invCost, setInvCost] = useState('');

  const reload = async () => {
    try {
      const [t, s, c, l, rr, ln, ls, fl, fs, inv] = await Promise.all([
        invoke<any[]>('list_property_maint_tasks', { propertyId }),
        invoke<any[]>('list_property_systems', { propertyId }),
        invoke<any>('get_property_capex_reserve', { propertyId }),
        invoke<any[]>('list_property_leases', { propertyId }),
        invoke<any>('get_rent_roll_summary', { propertyId }),
        invoke<any[]>('list_property_loans', { propertyId }),
        invoke<any>('get_property_combined_liens', { propertyId }),
        invoke<any[]>('list_vehicle_fuel_logs', { propertyId }),
        invoke<any>('get_vehicle_efficiency_stats', { propertyId }),
        invoke<any[]>('list_home_inventory_items', { propertyId }),
      ]);
      setTasks(t);
      setSystems(s);
      setCapex(c);
      setLeases(l);
      setRentRoll(rr);
      setLoans(ln);
      setLienSum(ls);
      setFuelLogs(fl);
      setFuelStats(fs);
      setInventory(inv);
      const gap = await invoke<any>('get_home_inventory_coverage_gap', {
        propertyId,
        coverageCLimit: covC,
      });
      setCovGap(gap);
    } catch (e: any) {
      notify(`Phase 2 load error: ${e}`);
    }
  };

  useEffect(() => {
    if (propertyId) void reload();
  }, [propertyId]);

  const addPmTask = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!pmTitle.trim()) return;
    const due = new Date(Date.now() + Number(pmDays || 90) * 86400000).toISOString().slice(0, 10);
    await invoke('upsert_property_maint_task', {
      task: {
        id: '',
        property_id: propertyId,
        title: pmTitle,
        category: 'Maintenance',
        interval_days: Number(pmDays) || 90,
        interval_miles_or_hours: null,
        last_done_date: null,
        last_done_metric: null,
        next_due_date: due,
        next_due_metric: null,
        estimated_cost: pmCost || '0',
        priority: 'Normal',
        active: true,
        notes: '',
      },
    });
    setPmTitle('');
    await reload();
    notify('Added preventive maintenance task');
  };

  const completePmTask = async (t: any) => {
    const today = new Date().toISOString().slice(0, 10);
    await invoke('complete_maint_task_and_log', {
      taskId: t.id,
      completedDate: today,
      actualCost: String(t.estimated_cost ?? '0'),
      vendor: 'Self / Scheduled',
      completedMetric: null,
    });
    await reload();
    notify(`Completed "${t.title}" and logged maintenance`);
  };

  const addSystem = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!sysName.trim()) return;
    await invoke('upsert_property_system', {
      system: {
        id: '',
        property_id: propertyId,
        system_name: sysName,
        manufacturer: '',
        model_number: '',
        serial_number: '',
        installed_date: sysInstalled,
        expected_lifespan_yrs: Number(sysLife) || 15,
        replacement_cost: sysCost || '0',
        warranty_expires: null,
        warranty_provider: '',
        manual_url_or_path: '',
        notes: '',
      },
    });
    setSysName('');
    await reload();
    notify('Added home system & updated CapEx reserve');
  };

  const addLease = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!tenantName.trim()) return;
    await invoke('upsert_property_lease', {
      lease: {
        id: '',
        property_id: propertyId,
        unit_id: null,
        tenant_name: tenantName,
        tenant_contact: '',
        start_date: leaseStart,
        end_date: leaseEnd || leaseStart,
        monthly_rent: leaseRent || '0',
        security_deposit: leaseDep || '0',
        deposit_liability_account_id: null,
        late_fee_grace_days: 5,
        late_fee_amount: '75',
        status: 'Active',
        notes: '',
      },
    });
    setTenantName('');
    await reload();
    notify('Saved lease');
  };

  const addFuel = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!fuelOdo || !fuelQty) return;
    await invoke('add_vehicle_fuel_log', {
      log: {
        id: '',
        property_id: propertyId,
        fill_date: new Date().toISOString().slice(0, 10),
        odometer: Number(fuelOdo),
        quantity: fuelQty,
        unit: 'gal',
        unit_price: fuelPrice || '0',
        total_cost: '0',
        is_full_tank: true,
        station: '',
        transaction_id: null,
      },
    });
    setFuelOdo('');
    setFuelQty('');
    await reload();
    notify('Logged fuel fill-up');
  };

  const addInv = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!invName.trim()) return;
    await invoke('upsert_home_inventory_item', {
      item: {
        id: '',
        property_id: propertyId,
        room: invRoom,
        item_name: invName,
        category: 'Contents',
        brand_model: '',
        serial_number: '',
        purchase_date: new Date().toISOString().slice(0, 10),
        purchase_price: invCost || '0',
        replacement_cost: invCost || '0',
        receipt_id: null,
        notes: '',
      },
    });
    setInvName('');
    setInvCost('');
    await reload();
    notify('Added home inventory item');
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>Operations Suite (v2.6.0) — {propertyName}</h3>
        <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap' }}>
          {(
            [
              ['pm', 'Preventive Maint'],
              ['systems', 'Systems & CapEx'],
              ['leases', 'Rent Roll & Leases'],
              ['loans', 'Loans & CLTV'],
              ['fuel', 'Fuel / EV'],
              ['inventory', 'Home Inventory'],
            ] as [Tab, string][]
          ).map(([k, label]) => (
            <button key={k} className={`btn btn-sm ${tab === k ? 'btn-primary' : ''}`} onClick={() => setTab(k)}>
              {label}
            </button>
          ))}
        </div>
      </div>

      {tab === 'pm' && (
        <>
          <form onSubmit={addPmTask} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Task (e.g. HVAC Filter)" value={pmTitle} onChange={(e) => setPmTitle(e.target.value)} required />
            <input placeholder="Interval Days" value={pmDays} onChange={(e) => setPmDays(e.target.value)} />
            <input placeholder="Est. Cost ($)" value={pmCost} onChange={(e) => setPmCost(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm">+ Add PM Schedule</button>
          </form>
          <table className="data-table">
            <thead><tr><th>Task</th><th>Next Due</th><th className="num">Est. Cost</th><th>Action</th></tr></thead>
            <tbody>
              {tasks.map((t) => (
                <tr key={t.id}>
                  <td><strong>{t.title}</strong></td>
                  <td className="tabular">{t.next_due_date ?? '—'}</td>
                  <td className="num tabular">{fmtUsd(t.estimated_cost)}</td>
                  <td><button className="btn btn-sm" onClick={() => completePmTask(t)}>Complete &amp; Log</button></td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {tab === 'systems' && (
        <>
          {capex && (
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card"><span>Replacement Exposure</span><strong className="tabular">{fmtUsd(capex.total_replacement_exposure)}</strong></div>
              <div className="kpi-card"><span>Recommended CapEx / Mo</span><strong className="tabular">{fmtUsd(capex.recommended_monthly_reserve)}/mo</strong></div>
              <div className="kpi-card"><span>Systems Tracked</span><strong className="tabular">{systems.length}</strong></div>
              <div className="kpi-card"><span>Active Warranties</span><strong className="tabular">{capex.systems.filter((x: any) => x.warranty_active).length}</strong></div>
            </div>
          )}
          <form onSubmit={addSystem} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="System (Roof, HVAC, Water Heater)" value={sysName} onChange={(e) => setSysName(e.target.value)} required />
            <input type="date" value={sysInstalled} onChange={(e) => setSysInstalled(e.target.value)} />
            <input placeholder="Lifespan (yrs)" value={sysLife} onChange={(e) => setSysLife(e.target.value)} />
            <div style={{ display: 'flex', gap: 4 }}>
              <input placeholder="Repl. Cost ($)" value={sysCost} onChange={(e) => setSysCost(e.target.value)} />
              <button type="submit" className="btn btn-primary btn-sm">Add</button>
            </div>
          </form>
          <table className="data-table">
            <thead><tr><th>System</th><th>Installed</th><th className="num">Lifespan</th><th className="num">Repl. Cost</th></tr></thead>
            <tbody>
              {systems.map((s) => (
                <tr key={s.id}>
                  <td><strong>{s.system_name}</strong></td>
                  <td className="tabular">{s.installed_date}</td>
                  <td className="num">{s.expected_lifespan_yrs} yr</td>
                  <td className="num tabular">{fmtUsd(s.replacement_cost)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {tab === 'leases' && (
        <>
          {rentRoll && (
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card"><span>Monthly Contract Rent</span><strong className="tabular">{fmtUsd(rentRoll.monthly_contract_rent)}</strong></div>
              <div className="kpi-card"><span>Deposits Held</span><strong className="tabular">{fmtUsd(rentRoll.total_security_deposits_held)}</strong></div>
              <div className="kpi-card"><span>Occupancy</span><strong className="tabular">{rentRoll.occupancy_rate_pct}%</strong></div>
              <div className="kpi-card"><span>Expiring ≤ 90d</span><strong className="tabular">{rentRoll.leases_expiring_within_90d.length}</strong></div>
            </div>
          )}
          <form onSubmit={addLease} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Tenant Name" value={tenantName} onChange={(e) => setTenantName(e.target.value)} required />
            <input placeholder="Monthly Rent ($)" value={leaseRent} onChange={(e) => setLeaseRent(e.target.value)} />
            <input placeholder="Security Deposit ($)" value={leaseDep} onChange={(e) => setLeaseDep(e.target.value)} />
            <div style={{ display: 'flex', gap: 4 }}>
              <input type="date" value={leaseEnd} onChange={(e) => setLeaseEnd(e.target.value)} title="Lease End Date" />
              <button type="submit" className="btn btn-primary btn-sm">Add</button>
            </div>
          </form>
          <table className="data-table">
            <thead><tr><th>Tenant</th><th>Term</th><th className="num">Rent</th><th className="num">Deposit</th><th>Ledger</th></tr></thead>
            <tbody>
              {leases.map((l) => (
                <tr key={l.id}>
                  <td><strong>{l.tenant_name}</strong></td>
                  <td className="tabular">{l.start_date} → {l.end_date}</td>
                  <td className="num tabular">{fmtUsd(l.monthly_rent)}</td>
                  <td className="num tabular">{fmtUsd(l.security_deposit)}</td>
                  <td>
                    {l.deposit_liability_account_id ? (
                      <span className="badge">Deposit Held ✓</span>
                    ) : fundingAccountId ? (
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          await invoke('post_security_deposit_to_ledger', {
                            leaseId: l.id,
                            bankEscrowAccountId: fundingAccountId,
                          });
                          await reload();
                          notify('Posted security deposit liability to ledger');
                        }}
                      >
                        Post Deposit
                      </button>
                    ) : (
                      <span className="muted">Select Bank Acct</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {tab === 'loans' && lienSum && (
        <div className="grid-4">
          <div className="kpi-card"><span>Combined Debt</span><strong className="tabular">{fmtUsd(lienSum.combined_debt)}</strong></div>
          <div className="kpi-card"><span>Combined LTV</span><strong className="tabular">{lienSum.combined_ltv_pct}%</strong></div>
          <div className="kpi-card"><span>Monthly PITI + PMI</span><strong className="tabular">{fmtUsd(lienSum.total_monthly_piti_pmi)}</strong></div>
          <div className="kpi-card"><span>PMI Status</span><strong>{lienSum.pmi_removable_now ? 'ELIGIBLE TO REMOVE' : `${fmtUsd(lienSum.total_monthly_pmi)}/mo`}</strong></div>
        </div>
      )}

      {tab === 'fuel' && (
        <>
          {fuelStats && (
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card"><span>Avg Efficiency</span><strong className="tabular">{fuelStats.average_mpg_or_mpkwh} MPG/mi-kWh</strong></div>
              <div className="kpi-card"><span>Fuel Cost / Mile</span><strong className="tabular">${fuelStats.fuel_cost_per_mile}/mi</strong></div>
              <div className="kpi-card"><span>Total TCO / Mile</span><strong className="tabular">${fuelStats.total_tco_per_mile}/mi</strong></div>
              <div className="kpi-card"><span>Miles Tracked</span><strong className="tabular">{fuelStats.total_miles_tracked.toLocaleString()}</strong></div>
            </div>
          )}
          <form onSubmit={addFuel} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Odometer" value={fuelOdo} onChange={(e) => setFuelOdo(e.target.value)} required />
            <input placeholder="Gallons / kWh" value={fuelQty} onChange={(e) => setFuelQty(e.target.value)} required />
            <input placeholder="Unit Price ($)" value={fuelPrice} onChange={(e) => setFuelPrice(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm">+ Log Fill-Up</button>
          </form>
          <table className="data-table">
            <thead><tr><th>Date</th><th className="num">Odometer</th><th className="num">Qty</th><th className="num">Total</th></tr></thead>
            <tbody>
              {fuelLogs.map((f) => (
                <tr key={f.id}>
                  <td className="tabular">{f.fill_date}</td>
                  <td className="num tabular">{f.odometer.toLocaleString()}</td>
                  <td className="num tabular">{f.quantity} {f.unit}</td>
                  <td className="num tabular">{fmtUsd(f.total_cost)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {tab === 'inventory' && (
        <>
          {covGap && (
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card"><span>Documented Contents</span><strong className="tabular">{fmtUsd(covGap.total_replacement_cost)}</strong></div>
              <div className="kpi-card"><span>Coverage C Limit</span><strong className="tabular">{fmtUsd(covGap.coverage_c_limit)}</strong></div>
              <div className="kpi-card"><span>Coverage Gap</span><strong className="tabular">{fmtUsd(covGap.coverage_gap)}</strong></div>
              <div className="kpi-card"><span>Items Logged</span><strong className="tabular">{covGap.item_count}</strong></div>
            </div>
          )}
          <form onSubmit={addInv} className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
            <input placeholder="Room" value={invRoom} onChange={(e) => setInvRoom(e.target.value)} />
            <input placeholder="Item Name" value={invName} onChange={(e) => setInvName(e.target.value)} required />
            <input placeholder="Replacement Cost ($)" value={invCost} onChange={(e) => setInvCost(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm">+ Add Item</button>
          </form>
          <table className="data-table">
            <thead><tr><th>Room</th><th>Item</th><th className="num">Replacement Cost</th></tr></thead>
            <tbody>
              {inventory.map((i) => (
                <tr key={i.id}>
                  <td>{i.room}</td>
                  <td><strong>{i.item_name}</strong></td>
                  <td className="num tabular">{fmtUsd(i.replacement_cost)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}
