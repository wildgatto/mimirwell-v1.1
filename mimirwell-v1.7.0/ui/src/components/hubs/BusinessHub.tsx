import React, { useEffect, useMemo, useState } from 'react';
import {
  AccountTreeNode,
  api,
  BizCustomer,
  BizInvoice,
  BizLead,
  BizLineItem,
  BizQuote,
  BusinessSummary,
  fmtUsd,
} from '../../api';

type BizTab = 'customers' | 'leads' | 'quotes' | 'invoices';

const LEAD_STAGES = ['New', 'Contacted', 'Qualified', 'Proposal', 'Won', 'Lost'];
const LEAD_SOURCES = ['Referral', 'Website', 'Outbound', 'Event', 'Other'];
const QUOTE_STATUSES = ['Draft', 'Sent', 'Accepted', 'Declined', 'Expired'];
const INVOICE_STATUSES = ['Draft', 'Sent', 'Partial', 'Paid', 'Overdue', 'Void'];

function emptyCustomer(): BizCustomer {
  return {
    id: '',
    name: '',
    company: '',
    email: '',
    phone: '',
    address: '',
    tax_id: '',
    status: 'Active',
    notes: '',
    created_at: new Date().toISOString().slice(0, 10),
  };
}

function emptyLead(): BizLead {
  return {
    id: '',
    name: '',
    company: '',
    email: '',
    phone: '',
    source: 'Referral',
    stage: 'New',
    estimated_value: '0',
    probability_pct: 25,
    expected_close_date: '',
    notes: '',
    converted_customer_id: null,
    created_at: new Date().toISOString().slice(0, 10),
  };
}

function emptyLine(): BizLineItem {
  return { id: '', description: '', quantity: '1', unit_price: '0', line_total: '0' };
}

function emptyQuote(customerId: string): BizQuote {
  const today = new Date().toISOString().slice(0, 10);
  return {
    id: '',
    quote_number: '',
    customer_id: customerId,
    customer_name: '',
    title: '',
    issue_date: today,
    valid_until: '',
    status: 'Draft',
    tax_rate_pct: '0',
    discount_amount: '0',
    subtotal: '0',
    tax_amount: '0',
    total: '0',
    notes: '',
    items: [emptyLine()],
  };
}

function emptyInvoice(customerId: string): BizInvoice {
  const today = new Date();
  const due = new Date(today.getTime() + 30 * 86400_000).toISOString().slice(0, 10);
  return {
    id: '',
    invoice_number: '',
    customer_id: customerId,
    customer_name: '',
    quote_id: null,
    issue_date: today.toISOString().slice(0, 10),
    due_date: due,
    status: 'Draft',
    tax_rate_pct: '0',
    discount_amount: '0',
    subtotal: '0',
    tax_amount: '0',
    total: '0',
    amount_paid: '0',
    balance_due: '0',
    notes: '',
    items: [emptyLine()],
  };
}

export function BusinessHub({
  tree,
  notify,
  onRefresh,
}: {
  tree: AccountTreeNode[];
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
}) {
  const [tab, setTab] = useState<BizTab>('customers');
  const [summary, setSummary] = useState<BusinessSummary | null>(null);
  const [customers, setCustomers] = useState<BizCustomer[]>([]);
  const [leads, setLeads] = useState<BizLead[]>([]);
  const [quotes, setQuotes] = useState<BizQuote[]>([]);
  const [invoices, setInvoices] = useState<BizInvoice[]>([]);

  const [editCust, setEditCust] = useState<BizCustomer | null>(null);
  const [editLead, setEditLead] = useState<BizLead | null>(null);
  const [editQuote, setEditQuote] = useState<BizQuote | null>(null);
  const [editInv, setEditInv] = useState<BizInvoice | null>(null);

  // Payment modal/drawer state
  const [payInv, setPayInv] = useState<BizInvoice | null>(null);
  const [payAmt, setPayAmt] = useState('');
  const [payDate, setPayDate] = useState(new Date().toISOString().slice(0, 10));
  const [payDepositAcct, setPayDepositAcct] = useState('');
  const [payRevenueAcct, setPayRevenueAcct] = useState('');

  const assetAccts = useMemo(() => tree.filter((a) => a.account.account_type === 'Asset'), [tree]);
  const incomeAccts = useMemo(() => tree.filter((a) => a.account.account_type === 'Income'), [tree]);

  const loadAll = async () => {
    try {
      const [s, c, l, q, i] = await Promise.all([
        api.getBusinessSummary(),
        api.listBizCustomers(),
        api.listBizLeads(),
        api.listBizQuotes(),
        api.listBizInvoices(),
      ]);
      setSummary(s);
      setCustomers(c);
      setLeads(l);
      setQuotes(q);
      setInvoices(i);
    } catch (e) {
      notify(`Failed to load business data: ${e}`);
    }
  };

  useEffect(() => {
    loadAll();
  }, []);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <div className="kpi-grid">
        <div className="kpi">
          <div className="kpi-label">Customers & Leads</div>
          <div className="kpi-value tabular">{summary?.total_customers ?? 0}</div>
          <div className="kpi-sub">{summary?.active_leads ?? 0} active leads</div>
        </div>
        <div className="kpi">
          <div className="kpi-label">Weighted Pipeline</div>
          <div className="kpi-value tabular">{fmtUsd(summary?.weighted_pipeline_value ?? '0')}</div>
          <div className="kpi-sub">
            Open quotes: {summary?.open_quotes_count ?? 0} ({fmtUsd(summary?.open_quotes_value ?? '0')})
          </div>
        </div>
        <div className="kpi">
          <div className="kpi-label">Invoiced / Collected</div>
          <div className="kpi-value tabular pos">{fmtUsd(summary?.total_collected ?? '0')}</div>
          <div className="kpi-sub">Total billed: {fmtUsd(summary?.total_invoiced ?? '0')}</div>
        </div>
        <div className="kpi">
          <div className="kpi-label">Accounts Receivable</div>
          <div className={`kpi-value tabular ${(summary?.overdue_count ?? 0) > 0 ? 'neg' : ''}`}>
            {fmtUsd(summary?.accounts_receivable ?? '0')}
          </div>
          <div className="kpi-sub">
            {summary?.overdue_count ?? 0} overdue ({fmtUsd(summary?.overdue_amount ?? '0')})
          </div>
        </div>
      </div>

      <div className="card">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginBottom: 12 }}>
          <div style={{ display: 'flex', gap: 6 }}>
            {(['customers', 'leads', 'quotes', 'invoices'] as BizTab[]).map((t) => (
              <button
                key={t}
                className={`btn ${tab === t ? 'btn-primary' : ''}`}
                onClick={() => setTab(t)}
              >
                {t === 'customers'
                  ? `Customers (${customers.length})`
                  : t === 'leads'
                  ? `Leads (${leads.length})`
                  : t === 'quotes'
                  ? `Quotes (${quotes.length})`
                  : `Invoices (${invoices.length})`}
              </button>
            ))}
          </div>
          <div>
            {tab === 'customers' && (
              <button className="btn btn-primary" onClick={() => setEditCust(emptyCustomer())}>
                + New Customer
              </button>
            )}
            {tab === 'leads' && (
              <button className="btn btn-primary" onClick={() => setEditLead(emptyLead())}>
                + New Lead
              </button>
            )}
            {tab === 'quotes' && (
              <button
                className="btn btn-primary"
                onClick={() => {
                  if (customers.length === 0) {
                    notify('Create a customer first before creating a quote.');
                    return;
                  }
                  setEditQuote(emptyQuote(customers[0].id));
                }}
              >
                + New Quote
              </button>
            )}
            {tab === 'invoices' && (
              <button
                className="btn btn-primary"
                onClick={() => {
                  if (customers.length === 0) {
                    notify('Create a customer first before creating an invoice.');
                    return;
                  }
                  setEditInv(emptyInvoice(customers[0].id));
                }}
              >
                + New Invoice
              </button>
            )}
          </div>
        </div>

        {/* ── CUSTOMERS TAB ─────────────────────────────────────────────── */}
        {tab === 'customers' && (
          <>
            {editCust && (
              <form
                className="surface-tint"
                style={{ padding: 12, marginBottom: 12 }}
                onSubmit={async (e) => {
                  e.preventDefault();
                  if (!editCust.name.trim()) return;
                  await api.upsertBizCustomer(editCust);
                  setEditCust(null);
                  await loadAll();
                  notify('Saved customer.');
                }}
              >
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: 10 }}>
                  <label>Name *<input value={editCust.name} onChange={(e) => setEditCust({ ...editCust, name: e.target.value })} required /></label>
                  <label>Company<input value={editCust.company} onChange={(e) => setEditCust({ ...editCust, company: e.target.value })} /></label>
                  <label>Email<input type="email" value={editCust.email} onChange={(e) => setEditCust({ ...editCust, email: e.target.value })} /></label>
                  <label>Phone<input value={editCust.phone} onChange={(e) => setEditCust({ ...editCust, phone: e.target.value })} /></label>
                  <label>Status
                    <select value={editCust.status} onChange={(e) => setEditCust({ ...editCust, status: e.target.value })}>
                      {['Active', 'VIP', 'Inactive'].map((s) => <option key={s} value={s}>{s}</option>)}
                    </select>
                  </label>
                  <label>Tax ID / EIN<input value={editCust.tax_id} onChange={(e) => setEditCust({ ...editCust, tax_id: e.target.value })} /></label>
                  <label style={{ gridColumn: 'span 2' }}>Address<input value={editCust.address} onChange={(e) => setEditCust({ ...editCust, address: e.target.value })} /></label>
                </div>
                <div style={{ marginTop: 10, display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
                  <button type="button" className="btn" onClick={() => setEditCust(null)}>Cancel</button>
                  <button type="submit" className="btn btn-primary">Save Customer</button>
                </div>
              </form>
            )}
            <table>
              <thead>
                <tr>
                  <th>Name</th>
                  <th>Company</th>
                  <th>Email</th>
                  <th>Phone</th>
                  <th>Status</th>
                  <th className="right">Actions</th>
                </tr>
              </thead>
              <tbody>
                {customers.map((c) => (
                  <tr key={c.id}>
                    <td><strong>{c.name}</strong></td>
                    <td>{c.company || '—'}</td>
                    <td>{c.email || '—'}</td>
                    <td>{c.phone || '—'}</td>
                    <td><span className="badge">{c.status}</span></td>
                    <td className="right" style={{ whiteSpace: 'nowrap' }}>
                      <button className="btn btn-sm" onClick={() => setEditCust(c)}>Edit</button>{' '}
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async () => {
                          await api.deleteBizCustomer(c.id);
                          await loadAll();
                          notify('Deleted customer.');
                        }}
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}

        {/* ── LEADS TAB ─────────────────────────────────────────────────── */}
        {tab === 'leads' && (
          <>
            {editLead && (
              <form
                className="surface-tint"
                style={{ padding: 12, marginBottom: 12 }}
                onSubmit={async (e) => {
                  e.preventDefault();
                  if (!editLead.name.trim()) return;
                  await api.upsertBizLead(editLead);
                  setEditLead(null);
                  await loadAll();
                  notify('Saved lead.');
                }}
              >
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 10 }}>
                  <label>Contact Name *<input value={editLead.name} onChange={(e) => setEditLead({ ...editLead, name: e.target.value })} required /></label>
                  <label>Company<input value={editLead.company} onChange={(e) => setEditLead({ ...editLead, company: e.target.value })} /></label>
                  <label>Email<input value={editLead.email} onChange={(e) => setEditLead({ ...editLead, email: e.target.value })} /></label>
                  <label>Source
                    <select value={editLead.source} onChange={(e) => setEditLead({ ...editLead, source: e.target.value })}>
                      {LEAD_SOURCES.map((s) => <option key={s} value={s}>{s}</option>)}
                    </select>
                  </label>
                  <label>Stage
                    <select value={editLead.stage} onChange={(e) => setEditLead({ ...editLead, stage: e.target.value })}>
                      {LEAD_STAGES.map((s) => <option key={s} value={s}>{s}</option>)}
                    </select>
                  </label>
                  <label>Est. Value ($)<input type="number" step="0.01" value={editLead.estimated_value} onChange={(e) => setEditLead({ ...editLead, estimated_value: e.target.value })} /></label>
                  <label>Probability (%)<input type="number" min={0} max={100} value={editLead.probability_pct} onChange={(e) => setEditLead({ ...editLead, probability_pct: parseInt(e.target.value || '0', 10) })} /></label>
                  <label>Expected Close<input type="date" value={editLead.expected_close_date} onChange={(e) => setEditLead({ ...editLead, expected_close_date: e.target.value })} /></label>
                </div>
                <div style={{ marginTop: 10, display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
                  <button type="button" className="btn" onClick={() => setEditLead(null)}>Cancel</button>
                  <button type="submit" className="btn btn-primary">Save Lead</button>
                </div>
              </form>
            )}
            <table>
              <thead>
                <tr>
                  <th>Lead</th>
                  <th>Company</th>
                  <th>Stage</th>
                  <th>Source</th>
                  <th className="right">Est. Value</th>
                  <th className="right">Prob %</th>
                  <th className="right">Actions</th>
                </tr>
              </thead>
              <tbody>
                {leads.map((l) => (
                  <tr key={l.id}>
                    <td><strong>{l.name}</strong></td>
                    <td>{l.company || '—'}</td>
                    <td><span className="badge">{l.stage}</span></td>
                    <td>{l.source}</td>
                    <td className="right tabular">{fmtUsd(l.estimated_value)}</td>
                    <td className="right tabular">{l.probability_pct}%</td>
                    <td className="right" style={{ whiteSpace: 'nowrap' }}>
                      {!l.converted_customer_id && (
                        <>
                          <button
                            className="btn btn-sm btn-primary"
                            onClick={async () => {
                              const c = await api.convertBizLeadToCustomer(l.id);
                              await loadAll();
                              notify(`Converted lead "${l.name}" to customer "${c.name}".`);
                            }}
                          >
                            Convert
                          </button>{' '}
                        </>
                      )}
                      <button className="btn btn-sm" onClick={() => setEditLead(l)}>Edit</button>{' '}
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async () => {
                          await api.deleteBizLead(l.id);
                          await loadAll();
                        }}
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}

        {/* ── QUOTES TAB ────────────────────────────────────────────────── */}
        {tab === 'quotes' && (
          <>
            {editQuote && (
              <form
                className="surface-tint"
                style={{ padding: 12, marginBottom: 12 }}
                onSubmit={async (e) => {
                  e.preventDefault();
                  await api.upsertBizQuote(editQuote);
                  setEditQuote(null);
                  await loadAll();
                  notify('Saved quote.');
                }}
              >
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 10, marginBottom: 10 }}>
                  <label>Customer
                    <select value={editQuote.customer_id} onChange={(e) => setEditQuote({ ...editQuote, customer_id: e.target.value })}>
                      {customers.map((c) => <option key={c.id} value={c.id}>{c.name}{c.company ? ` (${c.company})` : ''}</option>)}
                    </select>
                  </label>
                  <label>Title<input value={editQuote.title} onChange={(e) => setEditQuote({ ...editQuote, title: e.target.value })} placeholder="Project / Proposal title" /></label>
                  <label>Status
                    <select value={editQuote.status} onChange={(e) => setEditQuote({ ...editQuote, status: e.target.value })}>
                      {QUOTE_STATUSES.map((s) => <option key={s} value={s}>{s}</option>)}
                    </select>
                  </label>
                  <label>Valid Until<input type="date" value={editQuote.valid_until} onChange={(e) => setEditQuote({ ...editQuote, valid_until: e.target.value })} /></label>
                  <label>Tax Rate (%)<input type="number" step="0.1" value={editQuote.tax_rate_pct} onChange={(e) => setEditQuote({ ...editQuote, tax_rate_pct: e.target.value })} /></label>
                  <label>Discount ($)<input type="number" step="0.01" value={editQuote.discount_amount} onChange={(e) => setEditQuote({ ...editQuote, discount_amount: e.target.value })} /></label>
                </div>
                <strong style={{ fontSize: 12 }}>Line Items</strong>
                {editQuote.items.map((item, idx) => (
                  <div key={idx} style={{ display: 'flex', gap: 8, marginTop: 6 }}>
                    <input
                      placeholder="Description"
                      value={item.description}
                      style={{ flex: 2 }}
                      onChange={(e) => {
                        const next = [...editQuote.items];
                        next[idx] = { ...item, description: e.target.value };
                        setEditQuote({ ...editQuote, items: next });
                      }}
                    />
                    <input
                      type="number"
                      step="0.01"
                      placeholder="Qty"
                      value={item.quantity}
                      style={{ width: 80 }}
                      onChange={(e) => {
                        const next = [...editQuote.items];
                        next[idx] = { ...item, quantity: e.target.value };
                        setEditQuote({ ...editQuote, items: next });
                      }}
                    />
                    <input
                      type="number"
                      step="0.01"
                      placeholder="Unit $"
                      value={item.unit_price}
                      style={{ width: 110 }}
                      onChange={(e) => {
                        const next = [...editQuote.items];
                        next[idx] = { ...item, unit_price: e.target.value };
                        setEditQuote({ ...editQuote, items: next });
                      }}
                    />
                    <button
                      type="button"
                      className="btn btn-sm btn-danger"
                      onClick={() => setEditQuote({ ...editQuote, items: editQuote.items.filter((_, i) => i !== idx) })}
                    >
                      ×
                    </button>
                  </div>
                ))}
                <div style={{ marginTop: 10, display: 'flex', justifyContent: 'space-between' }}>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => setEditQuote({ ...editQuote, items: [...editQuote.items, emptyLine()] })}
                  >
                    + Add Line
                  </button>
                  <div style={{ display: 'flex', gap: 8 }}>
                    <button type="button" className="btn" onClick={() => setEditQuote(null)}>Cancel</button>
                    <button type="submit" className="btn btn-primary">Save Quote</button>
                  </div>
                </div>
              </form>
            )}
            <table>
              <thead>
                <tr>
                  <th>Quote #</th>
                  <th>Customer</th>
                  <th>Title</th>
                  <th>Status</th>
                  <th className="right">Total</th>
                  <th className="right">Actions</th>
                </tr>
              </thead>
              <tbody>
                {quotes.map((q) => (
                  <tr key={q.id}>
                    <td><strong>{q.quote_number}</strong></td>
                    <td>{q.customer_name}</td>
                    <td>{q.title || '—'}</td>
                    <td><span className="badge">{q.status}</span></td>
                    <td className="right tabular"><b>{fmtUsd(q.total)}</b></td>
                    <td className="right" style={{ whiteSpace: 'nowrap' }}>
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={async () => {
                          const due = new Date(Date.now() + 30 * 86400_000).toISOString().slice(0, 10);
                          const inv = await api.convertBizQuoteToInvoice(q.id, due);
                          await loadAll();
                          setTab('invoices');
                          notify(`Converted ${q.quote_number} to ${inv.invoice_number}.`);
                        }}
                      >
                        To Invoice
                      </button>{' '}
                      <button className="btn btn-sm" onClick={() => setEditQuote(q)}>Edit</button>{' '}
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async () => {
                          await api.deleteBizQuote(q.id);
                          await loadAll();
                        }}
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}

        {/* ── INVOICES TAB ──────────────────────────────────────────────── */}
        {tab === 'invoices' && (
          <>
            {editInv && (
              <form
                className="surface-tint"
                style={{ padding: 12, marginBottom: 12 }}
                onSubmit={async (e) => {
                  e.preventDefault();
                  await api.upsertBizInvoice(editInv);
                  setEditInv(null);
                  await loadAll();
                  notify('Saved invoice.');
                }}
              >
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 10, marginBottom: 10 }}>
                  <label>Customer
                    <select value={editInv.customer_id} onChange={(e) => setEditInv({ ...editInv, customer_id: e.target.value })}>
                      {customers.map((c) => <option key={c.id} value={c.id}>{c.name}{c.company ? ` (${c.company})` : ''}</option>)}
                    </select>
                  </label>
                  <label>Issue Date<input type="date" value={editInv.issue_date} onChange={(e) => setEditInv({ ...editInv, issue_date: e.target.value })} /></label>
                  <label>Due Date<input type="date" value={editInv.due_date} onChange={(e) => setEditInv({ ...editInv, due_date: e.target.value })} /></label>
                  <label>Status
                    <select value={editInv.status} onChange={(e) => setEditInv({ ...editInv, status: e.target.value })}>
                      {INVOICE_STATUSES.map((s) => <option key={s} value={s}>{s}</option>)}
                    </select>
                  </label>
                  <label>Tax Rate (%)<input type="number" step="0.1" value={editInv.tax_rate_pct} onChange={(e) => setEditInv({ ...editInv, tax_rate_pct: e.target.value })} /></label>
                  <label>Discount ($)<input type="number" step="0.01" value={editInv.discount_amount} onChange={(e) => setEditInv({ ...editInv, discount_amount: e.target.value })} /></label>
                </div>
                <strong style={{ fontSize: 12 }}>Line Items</strong>
                {editInv.items.map((item, idx) => (
                  <div key={idx} style={{ display: 'flex', gap: 8, marginTop: 6 }}>
                    <input
                      placeholder="Description"
                      value={item.description}
                      style={{ flex: 2 }}
                      onChange={(e) => {
                        const next = [...editInv.items];
                        next[idx] = { ...item, description: e.target.value };
                        setEditInv({ ...editInv, items: next });
                      }}
                    />
                    <input
                      type="number"
                      step="0.01"
                      placeholder="Qty"
                      value={item.quantity}
                      style={{ width: 80 }}
                      onChange={(e) => {
                        const next = [...editInv.items];
                        next[idx] = { ...item, quantity: e.target.value };
                        setEditInv({ ...editInv, items: next });
                      }}
                    />
                    <input
                      type="number"
                      step="0.01"
                      placeholder="Unit $"
                      value={item.unit_price}
                      style={{ width: 110 }}
                      onChange={(e) => {
                        const next = [...editInv.items];
                        next[idx] = { ...item, unit_price: e.target.value };
                        setEditInv({ ...editInv, items: next });
                      }}
                    />
                    <button
                      type="button"
                      className="btn btn-sm btn-danger"
                      onClick={() => setEditInv({ ...editInv, items: editInv.items.filter((_, i) => i !== idx) })}
                    >
                      ×
                    </button>
                  </div>
                ))}
                <div style={{ marginTop: 10, display: 'flex', justifyContent: 'space-between' }}>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => setEditInv({ ...editInv, items: [...editInv.items, emptyLine()] })}
                  >
                    + Add Line
                  </button>
                  <div style={{ display: 'flex', gap: 8 }}>
                    <button type="button" className="btn" onClick={() => setEditInv(null)}>Cancel</button>
                    <button type="submit" className="btn btn-primary">Save Invoice</button>
                  </div>
                </div>
              </form>
            )}

            {payInv && (
              <div className="surface-tint" style={{ padding: 12, marginBottom: 12 }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 8 }}>
                  <strong>Record Payment — {payInv.invoice_number} (Balance: {fmtUsd(payInv.balance_due)})</strong>
                  <button className="btn btn-sm" onClick={() => setPayInv(null)}>Cancel</button>
                </div>
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: 10 }}>
                  <label>Payment Amount ($)<input type="number" step="0.01" value={payAmt} onChange={(e) => setPayAmt(e.target.value)} /></label>
                  <label>Date<input type="date" value={payDate} onChange={(e) => setPayDate(e.target.value)} /></label>
                  <label>Deposit To (Optional Ledger Post)
                    <select value={payDepositAcct} onChange={(e) => setPayDepositAcct(e.target.value)}>
                      <option value="">None (Invoice only)</option>
                      {assetAccts.map((a) => <option key={a.account.id} value={a.account.id}>{a.full_path || a.account.name}</option>)}
                    </select>
                  </label>
                  <label>Revenue Account (Optional)
                    <select value={payRevenueAcct} onChange={(e) => setPayRevenueAcct(e.target.value)}>
                      <option value="">None</option>
                      {incomeAccts.map((a) => <option key={a.account.id} value={a.account.id}>{a.full_path || a.account.name}</option>)}
                    </select>
                  </label>
                </div>
                <div style={{ marginTop: 10, display: 'flex', justifyContent: 'flex-end' }}>
                  <button
                    className="btn btn-primary"
                    onClick={async () => {
                      await api.recordBizInvoicePayment(
                        payInv.id,
                        payAmt,
                        payDate,
                        payDepositAcct || null,
                        payRevenueAcct || null
                      );
                      setPayInv(null);
                      await loadAll();
                      await onRefresh();
                      notify(`Recorded payment for ${payInv.invoice_number}.`);
                    }}
                  >
                    Post Payment
                  </button>
                </div>
              </div>
            )}

            <table>
              <thead>
                <tr>
                  <th>Invoice #</th>
                  <th>Customer</th>
                  <th>Due Date</th>
                  <th>Status</th>
                  <th className="right">Total</th>
                  <th className="right">Paid</th>
                  <th className="right">Balance</th>
                  <th className="right">Actions</th>
                </tr>
              </thead>
              <tbody>
                {invoices.map((inv) => (
                  <tr key={inv.id}>
                    <td><strong>{inv.invoice_number}</strong></td>
                    <td>{inv.customer_name}</td>
                    <td>{inv.due_date || '—'}</td>
                    <td><span className="badge">{inv.status}</span></td>
                    <td className="right tabular">{fmtUsd(inv.total)}</td>
                    <td className="right tabular pos">{fmtUsd(inv.amount_paid)}</td>
                    <td className="right tabular"><b>{fmtUsd(inv.balance_due)}</b></td>
                    <td className="right" style={{ whiteSpace: 'nowrap' }}>
                      {Number(inv.balance_due) > 0 && (
                        <>
                          <button
                            className="btn btn-sm btn-primary"
                            onClick={() => {
                              setPayInv(inv);
                              setPayAmt(inv.balance_due);
                            }}
                          >
                            Pay
                          </button>{' '}
                        </>
                      )}
                      <button className="btn btn-sm" onClick={() => setEditInv(inv)}>Edit</button>{' '}
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async () => {
                          await api.deleteBizInvoice(inv.id);
                          await loadAll();
                        }}
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}
      </div>
    </div>
  );
}
