import React, { useEffect, useState } from 'react';
import { api } from '../api';

export const BizOperationsPanel: React.FC = () => {
  const [subTab, setSubTab] = useState<'ap' | 'projects' | 'crm'>('ap');
  const [summary, setSummary] = useState<any>(null);
  const [vendors, setVendors] = useState<any[]>([]);
  const [bills, setBills] = useState<any[]>([]);
  const [projects, setProjects] = useState<any[]>([]);
  const [timeEntries, setTimeEntries] = useState<any[]>([]);
  const [mileage, setMileage] = useState<any[]>([]);
  const [contacts, setContacts] = useState<any[]>([]);
  const [interactions, setInteractions] = useState<any[]>([]);
  const [catalog, setCatalog] = useState<any[]>([]);

  const [vendorName, setVendorName] = useState('');
  const [billAmount, setBillAmount] = useState('500');
  const [projName, setProjName] = useState('');
  const [milesInput, setMilesInput] = useState('25');
  const [milePurpose, setMilePurpose] = useState('');
  const [catName, setCatName] = useState('');
  const [catPrice, setCatPrice] = useState('150');

  const load = async () => {
    try {
      const [sum, v, b, p, t, m, ct, intr, cat] = await Promise.all([
        api.getBizOperationsSummary('25000'),
        api.listBizVendors(),
        api.listBizBills(),
        api.listBizProjects(),
        api.listBizTimeEntries(),
        api.listBizMileageLogs(),
        api.listBizContacts(),
        api.listBizInteractions(),
        api.listBizCatalogItems(),
      ]);
      setSummary(sum);
      setVendors(v);
      setBills(b);
      setProjects(p);
      setTimeEntries(t);
      setMileage(m);
      setContacts(ct);
      setInteractions(intr);
      setCatalog(cat);
    } catch {
      // offline/empty
    }
  };

  useEffect(() => {
    load();
  }, []);

  return (
    <div className="panel" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <div>
          <h3 style={{ margin: 0 }}>Business &amp; CRM Operations Suite</h3>
          <p style={{ margin: '4px 0 0', fontSize: '0.85rem', opacity: 0.75 }}>
            AP Bills, 1099-NEC Alerts, Projects, Time, Mileage, CRM &amp; Catalog
          </p>
        </div>
        <div style={{ display: 'flex', gap: 6 }}>
          <button className={subTab === 'ap' ? 'btn-primary' : 'btn-secondary'} onClick={() => setSubTab('ap')}>AP &amp; 1099-NEC</button>
          <button className={subTab === 'projects' ? 'btn-primary' : 'btn-secondary'} onClick={() => setSubTab('projects')}>Projects &amp; Mileage</button>
          <button className={subTab === 'crm' ? 'btn-primary' : 'btn-secondary'} onClick={() => setSubTab('crm')}>CRM &amp; Catalog</button>
        </div>
      </div>

      {summary && (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: 10, marginBottom: 14 }}>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>90-Day Runway</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem' }}>{summary.cash_runway?.runway_days ?? 0} days</div>
          </div>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>1099-NEC Alerts</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem' }}>{summary.nec_alerts?.length ?? 0}</div>
          </div>
          <div style={{ padding: 10, borderRadius: 8, background: 'rgba(255,255,255,0.03)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '0.75rem', opacity: 0.7 }}>Catalog Gross Margin</div>
            <div style={{ fontWeight: 700, fontSize: '1.05rem' }}>{Number(summary.catalog_margin?.gross_margin_pct ?? 0).toFixed(1)}%</div>
          </div>
        </div>
      )}

      {subTab === 'ap' && (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 14 }}>
          <div>
            <h4 style={{ margin: '0 0 8px' }}>Vendors ({vendors.length})</h4>
            <div style={{ display: 'flex', gap: 6, marginBottom: 8 }}>
              <input value={vendorName} onChange={e => setVendorName(e.target.value)} placeholder="Vendor name" style={{ flex: 1 }} />
              <button className="btn-secondary" onClick={async () => {
                if (!vendorName.trim()) return;
                await api.upsertBizVendor({ id: '', name: vendorName.trim(), email: '', tin_masked: '', w9_on_file: false, is_1099_eligible: true, notes: '' });
                setVendorName('');
                load();
              }}>Add</button>
            </div>
            {vendors.map(v => (
              <div key={v.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.85rem', padding: '4px 0' }}>
                <span>{v.name} {v.is_1099_eligible ? '• 1099' : ''}</span>
                <button className="btn-secondary" style={{ padding: '2px 6px', fontSize: '0.75rem' }} onClick={async () => { await api.deleteBizVendor(v.id); load(); }}>×</button>
              </div>
            ))}
          </div>
          <div>
            <h4 style={{ margin: '0 0 8px' }}>AP Bills ({bills.length})</h4>
            <div style={{ display: 'flex', gap: 6, marginBottom: 8 }}>
              <input value={billAmount} onChange={e => setBillAmount(e.target.value)} placeholder="Amount" style={{ width: 100 }} />
              <button className="btn-secondary" onClick={async () => {
                const vid = vendors[0]?.id || 'default-vendor';
                await api.upsertBizBill({ id: '', vendor_id: vid, bill_number: `BILL-${bills.length + 1}`, issue_date: '2026-01-01', due_date: '2026-01-31', amount: billAmount || '0', paid_amount: '0', status: 'unpaid', category: 'Contractor' });
                load();
              }}>Add Bill</button>
            </div>
            {bills.map(b => (
              <div key={b.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.85rem', padding: '4px 0' }}>
                <span>{b.bill_number} — ${b.amount} ({b.status})</span>
                <div style={{ display: 'flex', gap: 4 }}>
                  {b.status !== 'paid' && (
                    <button className="btn-secondary" style={{ padding: '2px 6px', fontSize: '0.75rem' }} onClick={async () => {
                      await api.recordBizBillPayment({ id: '', bill_id: b.id, payment_date: '2026-01-15', amount: b.amount, method: 'ACH' });
                      load();
                    }}>Pay</button>
                  )}
                  <button className="btn-secondary" style={{ padding: '2px 6px', fontSize: '0.75rem' }} onClick={async () => { await api.deleteBizBill(b.id); load(); }}>×</button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {subTab === 'projects' && (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 14 }}>
          <div>
            <h4 style={{ margin: '0 0 8px' }}>Projects ({projects.length}) &amp; Time ({timeEntries.length})</h4>
            <div style={{ display: 'flex', gap: 6, marginBottom: 8 }}>
              <input value={projName} onChange={e => setProjName(e.target.value)} placeholder="Project name" style={{ flex: 1 }} />
              <button className="btn-secondary" onClick={async () => {
                if (!projName.trim()) return;
                await api.upsertBizProject({ id: '', customer_id: 'default', name: projName.trim(), billing_type: 'hourly', hourly_rate: '150', retainer_budget: '0', status: 'active' });
                setProjName('');
                load();
              }}>Add</button>
            </div>
            {projects.map(p => (
              <div key={p.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.85rem', padding: '4px 0' }}>
                <span>{p.name} (${p.hourly_rate}/hr)</span>
                <button className="btn-secondary" style={{ padding: '2px 6px', fontSize: '0.75rem' }} onClick={async () => { await api.deleteBizProject(p.id); load(); }}>×</button>
              </div>
            ))}
          </div>
          <div>
            <h4 style={{ margin: '0 0 8px' }}>IRS Mileage Logs ({mileage.length})</h4>
            <div style={{ display: 'flex', gap: 6, marginBottom: 8 }}>
              <input value={milePurpose} onChange={e => setMilePurpose(e.target.value)} placeholder="Trip purpose" style={{ flex: 1 }} />
              <input value={milesInput} onChange={e => setMilesInput(e.target.value)} placeholder="Miles" style={{ width: 70 }} />
              <button className="btn-secondary" onClick={async () => {
                if (!milePurpose.trim()) return;
                await api.upsertBizMileageLog({ id: '', trip_date: '2026-01-15', purpose: milePurpose.trim(), miles: Number(milesInput) || 0, rate_per_mile: '0.70' });
                setMilePurpose('');
                load();
              }}>Log</button>
            </div>
            {mileage.map(m => (
              <div key={m.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.85rem', padding: '4px 0' }}>
                <span>{m.trip_date}: {m.purpose} ({m.miles} mi)</span>
                <button className="btn-secondary" style={{ padding: '2px 6px', fontSize: '0.75rem' }} onClick={async () => { await api.deleteBizMileageLog(m.id); load(); }}>×</button>
              </div>
            ))}
          </div>
        </div>
      )}

      {subTab === 'crm' && (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 14 }}>
          <div>
            <h4 style={{ margin: '0 0 8px' }}>CRM Contacts ({contacts.length}) &amp; Interactions ({interactions.length})</h4>
            <p style={{ fontSize: '0.85rem', opacity: 0.75 }}>
              {contacts.length} contacts and {interactions.length} logged interactions synced.
            </p>
          </div>
          <div>
            <h4 style={{ margin: '0 0 8px' }}>Product/Service Catalog ({catalog.length})</h4>
            <div style={{ display: 'flex', gap: 6, marginBottom: 8 }}>
              <input value={catName} onChange={e => setCatName(e.target.value)} placeholder="Service/SKU name" style={{ flex: 1 }} />
              <input value={catPrice} onChange={e => setCatPrice(e.target.value)} placeholder="Price" style={{ width: 80 }} />
              <button className="btn-secondary" onClick={async () => {
                if (!catName.trim()) return;
                await api.upsertBizCatalogItem({ id: '', sku: `SKU-${catalog.length + 1}`, name: catName.trim(), unit_price: catPrice || '0', cogs: '0', taxable: true, stock_qty: 0 });
                setCatName('');
                load();
              }}>Add</button>
            </div>
            {catalog.map(c => (
              <div key={c.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.85rem', padding: '4px 0' }}>
                <span>{c.sku}: {c.name} (${c.unit_price})</span>
                <button className="btn-secondary" style={{ padding: '2px 6px', fontSize: '0.75rem' }} onClick={async () => { await api.deleteBizCatalogItem(c.id); load(); }}>×</button>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
