import { SoloBusinessBridgePanel } from '../V23BacklogPanels';
import { EntityPnlPanel } from '../EntityPnlPanel';
import { BizOperationsPanel } from '../BizOperationsPanel';
import React, { useEffect, useMemo, useState } from 'react';
import {
  AccountTreeNode,
  api,
  ArAgingReport,
  BizCustomer,
  BizInvoice,
  BizLead,
  BizLineItem,
  BizQuote,
  BusinessSummary,
  fmtUsd,
  InvoicePayment,
} from '../../api';

type BizTab = 'customers' | 'leads' | 'quotes' | 'invoices' | 'aging' | 'recurring' | 'pnl';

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

  // Print / PDF preview state
  const [printHtml, setPrintHtml] = useState<string | null>(null);
  const [printTitle, setPrintTitle] = useState('Document');
  const [issuerName, setIssuerName] = useState('MimirWell Business');

  // Recurring invoices state
  const [recurringList, setRecurringList] = useState<
    {
      id: string;
      customer_id: string;
      customer_name: string;
      title: string;
      cadence_days: number;
      next_issue_date: string;
      tax_rate_pct: string;
      discount_amount: string;
      notes: string;
      items: BizLineItem[];
      active: boolean;
      last_generated_date: string | null;
    }[]
  >([]);
  const [recCustId, setRecCustId] = useState('');
  const [recTitle, setRecTitle] = useState('');
  const [recCadence, setRecCadence] = useState(30);
  const [recNextDate, setRecNextDate] = useState(new Date().toISOString().slice(0, 10));
  const [recDesc, setRecDesc] = useState('Monthly Retainer');
  const [recAmt, setRecAmt] = useState('1000');

  // Business P&L / Schedule C state
  const [pnlYear, setPnlYear] = useState(new Date().getFullYear());
  const [pnlReport, setPnlReport] = useState<{
    year: number;
    invoiced_revenue: string;
    collected_revenue: string;
    outstanding_ar: string;
    total_expenses: string;
    net_profit: string;
    expense_lines: { category: string; schedule_c_line: string; amount: string }[];
  } | null>(null);
  const [arAging, setArAging] = useState<ArAgingReport | null>(null);
  const [invPayments, setInvPayments] = useState<InvoicePayment[]>([]);

  const assetAccts = useMemo(() => tree.filter((a) => a.account.account_type === 'Asset'), [tree]);
  const incomeAccts = useMemo(() => tree.filter((a) => a.account.account_type === 'Income'), [tree]);

  const loadAll = async () => {
    try {
      const [s, c, l, q, i, rec, pnl, aging] = await Promise.all([
        api.getBusinessSummary(),
        api.listBizCustomers(),
        api.listBizLeads(),
        api.listBizQuotes(),
        api.listBizInvoices(),
        api.listBizRecurringInvoices().catch(() => []),
        api.getBusinessPnlReport(pnlYear).catch(() => null),
        api.getBizArAging().catch(() => null),
      ]);
      setSummary(s);
      setCustomers(c);
      setLeads(l);
      setQuotes(q);
      setInvoices(i);
      setRecurringList(rec);
      setPnlReport(pnl);
      setArAging(aging);
      if (!recCustId && c.length > 0) setRecCustId(c[0].id);
    } catch (e) {
      notify(`Failed to load business data: ${e}`);
    }
  };

  useEffect(() => {
    loadAll();
  }, []);

  useEffect(() => {
    api.getBusinessPnlReport(pnlYear).then(setPnlReport).catch(() => {});
  }, [pnlYear]);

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
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
            {(['customers', 'leads', 'quotes', 'invoices', 'aging', 'recurring', 'pnl'] as BizTab[]).map((t) => (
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
                  : t === 'invoices'
                  ? `Invoices (${invoices.length})`
                  : t === 'aging'
                  ? 'AR Aging'
                  : t === 'recurring'
                  ? `Recurring (${recurringList.length})`
                  : 'P&L / Schedule C'}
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
                        className="btn btn-sm"
                        onClick={async () => {
                          const html = await api.renderBizQuoteHtml(q.id, issuerName);
                          setPrintTitle(`Quote_${q.quote_number}`);
                          setPrintHtml(html);
                        }}
                      >
                        Print / PDF
                      </button>{' '}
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
                      setInvPayments([]);
                      await loadAll();
                      await onRefresh();
                      notify(`Recorded payment for ${payInv.invoice_number}.`);
                    }}
                  >
                    Post Payment
                  </button>
                </div>
                {invPayments.length > 0 && (
                  <div style={{ marginTop: 12, paddingTop: 10, borderTop: '1px solid var(--border)' }}>
                    <strong style={{ fontSize: 12 }}>Recorded Partial Payments ({invPayments.length})</strong>
                    <table style={{ marginTop: 6 }}>
                      <thead>
                        <tr><th>Date</th><th>Method</th><th className="right">Amount</th><th className="right">Del</th></tr>
                      </thead>
                      <tbody>
                        {invPayments.map((p) => (
                          <tr key={p.id}>
                            <td>{p.payment_date}</td>
                            <td>{p.method}</td>
                            <td className="right tabular pos">{fmtUsd(p.amount)}</td>
                            <td className="right">
                              <button
                                className="btn btn-sm btn-danger"
                                onClick={async () => {
                                  const upd = await api.deleteBizInvoicePayment(p.id);
                                  setPayInv(upd);
                                  setInvPayments(await api.listBizInvoicePayments(upd.id));
                                  await loadAll();
                                  notify('Payment removed.');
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
                )}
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
                            onClick={async () => {
                              setPayInv(inv);
                              setPayAmt(inv.balance_due);
                              try {
                                setInvPayments(await api.listBizInvoicePayments(inv.id));
                              } catch {
                                setInvPayments([]);
                              }
                            }}
                          >
                            Pay
                          </button>{' '}
                        </>
                      )}
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          const html = await api.renderBizInvoiceHtml(inv.id, issuerName);
                          setPrintTitle(`Invoice_${inv.invoice_number}`);
                          setPrintHtml(html);
                        }}
                      >
                        Print / PDF
                      </button>{' '}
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

        {/* ── AR AGING TAB ─────────────────────────────────────────────── */}
        {tab === 'aging' && arAging && (
          <>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
              <strong style={{ fontSize: 13 }}>Accounts Receivable Aging (As of {arAging.as_of_date})</strong>
              <span className="badge badge-watch">Total Outstanding AR: {fmtUsd(arAging.total_outstanding)}</span>
            </div>
            <div className="kpi-grid" style={{ marginBottom: 14 }}>
              {arAging.buckets.map((b) => (
                <div key={b.bucket} className="kpi">
                  <div className="label">{b.bucket}</div>
                  <div className={`val tabular ${b.bucket === '90+ Days' && Number(b.total_due) > 0 ? 'neg' : ''}`}>
                    {fmtUsd(b.total_due)}
                  </div>
                  <div style={{ fontSize: 11, color: 'var(--muted)' }}>{b.invoice_count} invoice(s)</div>
                </div>
              ))}
            </div>
            <table>
              <thead>
                <tr>
                  <th>Invoice #</th>
                  <th>Customer</th>
                  <th>Due Date</th>
                  <th>Bucket</th>
                  <th className="right">Days Past Due</th>
                  <th className="right">Total</th>
                  <th className="right">Paid</th>
                  <th className="right">Balance Due</th>
                </tr>
              </thead>
              <tbody>
                {arAging.invoices.length === 0 ? (
                  <tr><td colSpan={8} style={{ color: 'var(--muted)', textAlign: 'center' }}>No unpaid or partially paid invoices!</td></tr>
                ) : (
                  arAging.invoices.map((r) => (
                    <tr key={r.invoice_id}>
                      <td><strong>{r.invoice_number}</strong></td>
                      <td>{r.customer_name}</td>
                      <td>{r.due_date || '—'}</td>
                      <td>
                        <span className={`badge ${r.bucket === '90+ Days' || r.bucket === '61-90 Days' ? 'badge-sell' : r.bucket === 'Current' ? 'badge-strong' : 'badge-watch'}`}>
                          {r.bucket}
                        </span>
                      </td>
                      <td className="right tabular">{r.days_past_due}</td>
                      <td className="right tabular">{fmtUsd(r.total)}</td>
                      <td className="right tabular pos">{fmtUsd(r.amount_paid)}</td>
                      <td className="right tabular neg"><strong>{fmtUsd(r.balance_due)}</strong></td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </>
        )}

        {/* ── RECURRING INVOICES TAB ─────────────────────────────────────── */}
        {tab === 'recurring' && (
          <>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
              <strong style={{ fontSize: 13 }}>Recurring Invoice Schedules</strong>
              <button
                className="btn btn-primary"
                onClick={async () => {
                  const created = await api.runDueBizRecurringInvoices();
                  await loadAll();
                  notify(`Generated ${created.length} due recurring invoice(s).`);
                }}
              >
                Generate Due Invoices
              </button>
            </div>
            <form
              className="surface-tint"
              style={{ display: 'flex', gap: 8, flexWrap: 'wrap', padding: 10, marginBottom: 12, alignItems: 'flex-end' }}
              onSubmit={async (e) => {
                e.preventDefault();
                const cid = recCustId || customers[0]?.id;
                if (!cid || !recTitle.trim()) return;
                await api.upsertBizRecurringInvoice({
                  id: '',
                  customer_id: cid,
                  customer_name: '',
                  title: recTitle.trim(),
                  cadence_days: recCadence,
                  next_issue_date: recNextDate,
                  tax_rate_pct: '0',
                  discount_amount: '0',
                  notes: '',
                  items: [{ id: '', description: recDesc || recTitle.trim(), quantity: '1', unit_price: recAmt || '0', line_total: recAmt || '0' }],
                  active: true,
                  last_generated_date: null,
                });
                setRecTitle('');
                await loadAll();
                notify('Saved recurring invoice schedule.');
              }}
            >
              <label>Customer
                <select value={recCustId} onChange={(e) => setRecCustId(e.target.value)}>
                  {customers.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
                </select>
              </label>
              <label>Schedule Title
                <input value={recTitle} onChange={(e) => setRecTitle(e.target.value)} placeholder="Monthly Retainer" required />
              </label>
              <label>Line Description
                <input value={recDesc} onChange={(e) => setRecDesc(e.target.value)} placeholder="Service description" />
              </label>
              <label>Amount ($)
                <input type="number" step="0.01" value={recAmt} onChange={(e) => setRecAmt(e.target.value)} style={{ width: 95 }} />
              </label>
              <label>Cadence (days)
                <input type="number" value={recCadence} onChange={(e) => setRecCadence(parseInt(e.target.value || '30', 10))} style={{ width: 80 }} />
              </label>
              <label>Next Issue Date
                <input type="date" value={recNextDate} onChange={(e) => setRecNextDate(e.target.value)} />
              </label>
              <button type="submit" className="btn btn-primary">+ Add Schedule</button>
            </form>
            <table>
              <thead>
                <tr>
                  <th>Title</th>
                  <th>Customer</th>
                  <th>Cadence</th>
                  <th>Next Issue</th>
                  <th>Last Generated</th>
                  <th className="right">Amount</th>
                  <th className="right">Actions</th>
                </tr>
              </thead>
              <tbody>
                {recurringList.map((r) => {
                  const tot = r.items.reduce((s, it) => s + Number(it.line_total || 0), 0);
                  return (
                    <tr key={r.id}>
                      <td><strong>{r.title}</strong></td>
                      <td>{r.customer_name}</td>
                      <td>Every {r.cadence_days}d</td>
                      <td>{r.next_issue_date}</td>
                      <td style={{ color: 'var(--muted)' }}>{r.last_generated_date || '—'}</td>
                      <td className="right tabular">{fmtUsd(tot)}</td>
                      <td className="right">
                        <button
                          className="btn btn-sm btn-danger"
                          onClick={async () => {
                            await api.deleteBizRecurringInvoice(r.id);
                            await loadAll();
                          }}
                        >
                          Del
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </>
        )}

        {/* ── BUSINESS P&L / SCHEDULE C TAB ──────────────────────────────── */}
        {tab === 'pnl' && (
          <>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12, flexWrap: 'wrap', gap: 8 }}>
              <div>
                <strong style={{ fontSize: 13 }}>Business Profit &amp; Loss + IRS Schedule C Summary</strong>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                  Aggregates collected invoice revenue and business-tagged Expense accounts from your ledger.
                </div>
              </div>
              <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                  Year
                  <input type="number" value={pnlYear} onChange={(e) => setPnlYear(parseInt(e.target.value || '2026', 10))} style={{ width: 85 }} />
                </label>
                <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                  Issuer Name
                  <input value={issuerName} onChange={(e) => setIssuerName(e.target.value)} style={{ width: 160 }} />
                </label>
              </div>
            </div>
            {pnlReport && (
              <>
                <div className="kpi-grid" style={{ marginBottom: 12 }}>
                  <div className="kpi"><div className="label">Invoiced ({pnlReport.year})</div><div className="val">{fmtUsd(pnlReport.invoiced_revenue)}</div></div>
                  <div className="kpi"><div className="label">Collected Cash</div><div className="val pos">{fmtUsd(pnlReport.collected_revenue)}</div></div>
                  <div className="kpi"><div className="label">Business Expenses</div><div className="val neg">{fmtUsd(pnlReport.total_expenses)}</div></div>
                  <div className="kpi"><div className="label">Net Business Profit</div><div className={`val ${Number(pnlReport.net_profit) >= 0 ? 'pos' : 'neg'}`}>{fmtUsd(pnlReport.net_profit)}</div></div>
                </div>
                <table>
                  <thead>
                    <tr>
                      <th>Ledger Expense Account</th>
                      <th>Schedule C Line</th>
                      <th className="right">Amount ({pnlReport.year})</th>
                    </tr>
                  </thead>
                  <tbody>
                    {pnlReport.expense_lines.length === 0 ? (
                      <tr><td colSpan={3} style={{ color: 'var(--muted)', textAlign: 'center' }}>No business-tagged expense splits found in {pnlReport.year} (tag accounts under Business / Schedule C / Office / Software / Legal).</td></tr>
                    ) : (
                      pnlReport.expense_lines.map((line, i) => (
                        <tr key={i}>
                          <td><strong>{line.category}</strong></td>
                          <td><span className="badge">{line.schedule_c_line}</span></td>
                          <td className="right tabular">{fmtUsd(line.amount)}</td>
                        </tr>
                      ))
                    )}
                  </tbody>
                </table>
              </>
            )}
          </>
        )}
      </div>

      {printHtml && (
        <div
          style={{
            position: 'fixed', inset: 0, background: 'rgba(15,23,42,0.72)', zIndex: 1000,
            display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 20,
          }}
        >
          <div className="card" style={{ width: 'min(900px, 96vw)', height: '88vh', display: 'flex', flexDirection: 'column', gap: 10 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <strong>Printable Preview — {printTitle}</strong>
              <div style={{ display: 'flex', gap: 8 }}>
                <button
                  className="btn btn-primary"
                  onClick={() => {
                    const frame = document.getElementById('mw-print-frame') as HTMLIFrameElement | null;
                    frame?.contentWindow?.focus();
                    frame?.contentWindow?.print();
                  }}
                >
                  Print / Save PDF
                </button>
                <button
                  className="btn"
                  onClick={() => {
                    const blob = new Blob([printHtml], { type: 'text/html' });
                    const url = URL.createObjectURL(blob);
                    const a = document.createElement('a');
                    a.href = url;
                    a.download = `${printTitle}.html`;
                    a.click();
                    URL.revokeObjectURL(url);
                  }}
                >
                  Download .html
                </button>
                <button className="btn" onClick={() => setPrintHtml(null)}>Close</button>
              </div>
            </div>
            <iframe
              id="mw-print-frame"
              title="Printable Document"
              srcDoc={printHtml}
              style={{ flex: 1, width: '100%', border: '1px solid var(--border)', borderRadius: 6, background: '#fff' }}
            />
          </div>
        </div>
      )}
      <SoloBusinessBridgePanel />
      <EntityPnlPanel />
      <BizOperationsPanel />
    </div>
  );
}
