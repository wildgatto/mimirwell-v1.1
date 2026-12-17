pub mod entity_pnl;
pub mod operations;
pub mod solo_retirement;
pub use entity_pnl::{compute_entity_pnl_summary, EntityPnlSummary, EntityWorkspaceRow};
pub use solo_retirement::{analyze_solo_business_bridge, SoloBusinessInput, SoloBusinessResult};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    pub id: String,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub tax_id: String,
    pub status: String, // Active, Inactive, VIP
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lead {
    pub id: String,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub source: String, // Referral, Website, Outbound, Event, Other
    pub stage: String,  // New, Contacted, Qualified, Proposal, Won, Lost
    pub estimated_value: Decimal,
    pub probability_pct: i32,
    pub expected_close_date: String,
    pub notes: String,
    pub converted_customer_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentLineItem {
    pub id: String,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub line_total: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    pub id: String,
    pub quote_number: String,
    pub customer_id: String,
    pub customer_name: String,
    pub title: String,
    pub issue_date: String,
    pub valid_until: String,
    pub status: String, // Draft, Sent, Accepted, Declined, Expired
    pub tax_rate_pct: Decimal,
    pub discount_amount: Decimal,
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
    pub total: Decimal,
    pub notes: String,
    pub items: Vec<DocumentLineItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: String,
    pub invoice_number: String,
    pub customer_id: String,
    pub customer_name: String,
    pub quote_id: Option<String>,
    pub issue_date: String,
    pub due_date: String,
    pub status: String, // Draft, Sent, Partial, Paid, Overdue, Void
    pub tax_rate_pct: Decimal,
    pub discount_amount: Decimal,
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
    pub total: Decimal,
    pub amount_paid: Decimal,
    pub balance_due: Decimal,
    pub notes: String,
    pub items: Vec<DocumentLineItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentTotals {
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
    pub total: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessSummary {
    pub total_customers: usize,
    pub active_leads: usize,
    pub weighted_pipeline_value: Decimal,
    pub open_quotes_count: usize,
    pub open_quotes_value: Decimal,
    pub total_invoiced: Decimal,
    pub total_collected: Decimal,
    pub accounts_receivable: Decimal,
    pub overdue_count: usize,
    pub overdue_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurringInvoice {
    pub id: String,
    pub customer_id: String,
    pub customer_name: String,
    pub title: String,
    pub cadence_days: i64,
    pub next_issue_date: String,
    pub tax_rate_pct: Decimal,
    pub discount_amount: Decimal,
    pub notes: String,
    pub items: Vec<DocumentLineItem>,
    pub active: bool,
    pub last_generated_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPnlLine {
    pub category: String,
    pub schedule_c_line: String,
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPnlReport {
    pub year: i32,
    pub invoiced_revenue: Decimal,
    pub collected_revenue: Decimal,
    pub outstanding_ar: Decimal,
    pub total_expenses: Decimal,
    pub net_profit: Decimal,
    pub expense_lines: Vec<BusinessPnlLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoicePayment {
    pub id: String,
    pub invoice_id: String,
    pub payment_date: String,
    pub amount: Decimal,
    pub method: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArAgingBucket {
    pub bucket: String,
    pub invoice_count: usize,
    pub total_due: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArAgingInvoiceRow {
    pub invoice_id: String,
    pub invoice_number: String,
    pub customer_name: String,
    pub issue_date: String,
    pub due_date: String,
    pub status: String,
    pub total: Decimal,
    pub amount_paid: Decimal,
    pub balance_due: Decimal,
    pub days_past_due: i64,
    pub bucket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArAgingReport {
    pub as_of_date: String,
    pub total_outstanding: Decimal,
    pub buckets: Vec<ArAgingBucket>,
    pub invoices: Vec<ArAgingInvoiceRow>,
}

pub fn build_ar_aging_report(as_of_date: &str, invoices: &[Invoice]) -> ArAgingReport {
    let as_of = chrono::NaiveDate::parse_from_str(as_of_date.trim(), "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());
    let bucket_order = ["Current", "1-30 Days", "31-60 Days", "61-90 Days", "90+ Days"];
    let mut bucket_counts: std::collections::HashMap<&'static str, (usize, Decimal)> =
        bucket_order.iter().map(|&b| (b, (0, Decimal::ZERO))).collect();
    let mut rows = Vec::new();
    let mut total_outstanding = Decimal::ZERO;

    for inv in invoices {
        if inv.status.eq_ignore_ascii_case("Void") || inv.status.eq_ignore_ascii_case("Paid") {
            continue;
        }
        let due = (inv.total - inv.amount_paid).round_dp(2);
        if due <= Decimal::ZERO {
            continue;
        }
        let due_dt = chrono::NaiveDate::parse_from_str(inv.due_date.trim(), "%Y-%m-%d")
            .unwrap_or(as_of);
        let days_past_due = (as_of - due_dt).num_days().max(0);
        let bucket = if days_past_due == 0 {
            "Current"
        } else if days_past_due <= 30 {
            "1-30 Days"
        } else if days_past_due <= 60 {
            "31-60 Days"
        } else if days_past_due <= 90 {
            "61-90 Days"
        } else {
            "90+ Days"
        };
        if let Some(entry) = bucket_counts.get_mut(bucket) {
            entry.0 += 1;
            entry.1 += due;
        }
        total_outstanding += due;
        rows.push(ArAgingInvoiceRow {
            invoice_id: inv.id.clone(),
            invoice_number: inv.invoice_number.clone(),
            customer_name: inv.customer_name.clone(),
            issue_date: inv.issue_date.clone(),
            due_date: inv.due_date.clone(),
            status: inv.status.clone(),
            total: inv.total,
            amount_paid: inv.amount_paid,
            balance_due: due,
            days_past_due,
            bucket: bucket.to_string(),
        });
    }

    rows.sort_by(|a, b| b.days_past_due.cmp(&a.days_past_due));
    let buckets = bucket_order
        .iter()
        .map(|&b| {
            let (cnt, sum) = bucket_counts.get(b).copied().unwrap_or((0, Decimal::ZERO));
            ArAgingBucket {
                bucket: b.to_string(),
                invoice_count: cnt,
                total_due: sum.round_dp(2),
            }
        })
        .collect();

    ArAgingReport {
        as_of_date: as_of.format("%Y-%m-%d").to_string(),
        total_outstanding: total_outstanding.round_dp(2),
        buckets,
        invoices: rows,
    }
}

pub fn map_schedule_c_line(category: &str) -> &'static str {
    let low = category.to_ascii_lowercase();
    if low.contains("advertis") || low.contains("marketing") {
        "Line 8: Advertising"
    } else if low.contains("auto") || low.contains("vehicle") || low.contains("mileage") || low.contains("fuel") {
        "Line 9: Car & Truck Expenses"
    } else if low.contains("contract") || low.contains("subcontract") {
        "Line 11: Contract Labor"
    } else if low.contains("insur") {
        "Line 15: Insurance"
    } else if low.contains("legal") || low.contains("account") || low.contains("cpa") || low.contains("consult") {
        "Line 17: Legal & Professional"
    } else if low.contains("office") || low.contains("postage") {
        "Line 18: Office Expense"
    } else if low.contains("rent") || low.contains("lease") {
        "Line 20b: Rent / Lease"
    } else if low.contains("repair") || low.contains("maint") {
        "Line 21: Repairs & Maintenance"
    } else if low.contains("suppl") {
        "Line 22: Supplies"
    } else if low.contains("tax") || low.contains("licens") {
        "Line 23: Taxes & Licenses"
    } else if low.contains("travel") || low.contains("lodg") {
        "Line 24a: Travel"
    } else if low.contains("meal") {
        "Line 24b: Deductible Meals"
    } else if low.contains("utilit") || low.contains("internet") || low.contains("phone") {
        "Line 25: Utilities"
    } else {
        "Line 27a: Other Expenses (Software/Misc)"
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn render_doc_html(
    doc_kind: &str,
    doc_number: &str,
    status: &str,
    issue_date: &str,
    due_or_valid_label: &str,
    due_or_valid_date: &str,
    issuer_name: &str,
    customer: Option<&Customer>,
    customer_name_fallback: &str,
    items: &[DocumentLineItem],
    subtotal: Decimal,
    discount_amount: Decimal,
    tax_rate_pct: Decimal,
    tax_amount: Decimal,
    total: Decimal,
    amount_paid: Option<Decimal>,
    balance_due: Option<Decimal>,
    notes: &str,
) -> String {
    let cust_name = customer.map(|c| c.name.as_str()).filter(|s| !s.is_empty()).unwrap_or(customer_name_fallback);
    let cust_company = customer.map(|c| c.company.as_str()).unwrap_or("");
    let cust_email = customer.map(|c| c.email.as_str()).unwrap_or("");
    let cust_addr = customer.map(|c| c.address.as_str()).unwrap_or("");

    let mut rows_html = String::new();
    for item in items {
        rows_html.push_str(&format!(
            "<tr><td>{}</td><td class='num'>{}</td><td class='num'>${:.2}</td><td class='num'>${:.2}</td></tr>\n",
            escape_html(&item.description),
            item.quantity,
            item.unit_price,
            item.line_total
        ));
    }
    if items.is_empty() {
        rows_html.push_str("<tr><td colspan='4' style='color:#64748b;text-align:center'>No line items</td></tr>");
    }

    let paid_block = match (amount_paid, balance_due) {
        (Some(paid), Some(due)) => format!(
            "<tr><td>Amount Paid</td><td class='num'>${:.2}</td></tr>
             <tr class='grand'><td>Balance Due</td><td class='num'>${:.2}</td></tr>",
            paid, due
        ),
        _ => String::new(),
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>{doc_kind} {doc_num}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; color: #0f172a; margin: 0; padding: 32px; background: #fff; }}
  .sheet {{ max-width: 820px; margin: 0 auto; }}
  .header {{ display: flex; justify-content: space-between; align-items: flex-start; border-bottom: 2px solid #0f172a; padding-bottom: 16px; margin-bottom: 24px; }}
  .brand {{ font-size: 22px; font-weight: 700; letter-spacing: -0.02em; }}
  .doc-title {{ text-align: right; }}
  .doc-title h1 {{ margin: 0; font-size: 26px; letter-spacing: 0.04em; text-transform: uppercase; color: #1e293b; }}
  .badge {{ display: inline-block; padding: 3px 10px; border-radius: 999px; font-size: 12px; font-weight: 600; background: #e2e8f0; color: #1e293b; margin-top: 6px; }}
  .meta {{ display: flex; justify-content: space-between; gap: 24px; margin-bottom: 28px; }}
  .meta-box h3 {{ margin: 0 0 6px 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: #64748b; }}
  .meta-box p {{ margin: 2px 0; font-size: 14px; }}
  table {{ width: 100%; border-collapse: collapse; margin-bottom: 24px; }}
  th {{ text-align: left; font-size: 12px; text-transform: uppercase; letter-spacing: 0.04em; color: #475569; border-bottom: 2px solid #cbd5e1; padding: 10px 8px; }}
  td {{ padding: 10px 8px; border-bottom: 1px solid #e2e8f0; font-size: 14px; }}
  th.num, td.num {{ text-align: right; font-variant-numeric: tabular-nums; }}
  .totals {{ width: 320px; margin-left: auto; }}
  .totals td {{ border-bottom: 1px solid #e2e8f0; padding: 6px 8px; }}
  .totals tr.grand td {{ font-weight: 700; font-size: 16px; border-top: 2px solid #0f172a; border-bottom: 2px solid #0f172a; }}
  .notes {{ margin-top: 28px; padding: 14px; background: #f8fafc; border-left: 3px solid #94a3b8; font-size: 13px; color: #334155; }}
  @media print {{ body {{ padding: 0; }} .no-print {{ display: none; }} }}
</style>
</head>
<body>
<div class="sheet">
  <div class="header">
    <div>
      <div class="brand">{issuer}</div>
      <div style="font-size:12px;color:#64748b;margin-top:4px;">Generated by MimirWell</div>
    </div>
    <div class="doc-title">
      <h1>{doc_kind}</h1>
      <div style="font-size:15px;font-weight:600;margin-top:4px;">#{doc_num}</div>
      <span class="badge">{status}</span>
    </div>
  </div>
  <div class="meta">
    <div class="meta-box">
      <h3>Bill To</h3>
      <p><strong>{cust_name}</strong></p>
      {company_line}
      {addr_line}
      {email_line}
    </div>
    <div class="meta-box" style="text-align:right;">
      <h3>Document Details</h3>
      <p><strong>Issue Date:</strong> {issue_date}</p>
      <p><strong>{due_label}:</strong> {due_date}</p>
    </div>
  </div>
  <table>
    <thead>
      <tr><th>Description</th><th class="num">Qty</th><th class="num">Unit Price</th><th class="num">Line Total</th></tr>
    </thead>
    <tbody>
      {rows_html}
    </tbody>
  </table>
  <table class="totals">
    <tr><td>Subtotal</td><td class="num">${subtotal:.2}</td></tr>
    <tr><td>Discount</td><td class="num">-${discount:.2}</td></tr>
    <tr><td>Tax ({tax_rate}%)</td><td class="num">${tax_amt:.2}</td></tr>
    <tr class="grand"><td>Total</td><td class="num">${total:.2}</td></tr>
    {paid_block}
  </table>
  {notes_block}
</div>
</body>
</html>"#,
        doc_kind = escape_html(doc_kind),
        doc_num = escape_html(doc_number),
        status = escape_html(status),
        issuer = escape_html(if issuer_name.trim().is_empty() { "MimirWell Business" } else { issuer_name.trim() }),
        cust_name = escape_html(cust_name),
        company_line = if cust_company.is_empty() { String::new() } else { format!("<p>{}</p>", escape_html(cust_company)) },
        addr_line = if cust_addr.is_empty() { String::new() } else { format!("<p>{}</p>", escape_html(cust_addr)) },
        email_line = if cust_email.is_empty() { String::new() } else { format!("<p>{}</p>", escape_html(cust_email)) },
        issue_date = escape_html(issue_date),
        due_label = escape_html(due_or_valid_label),
        due_date = escape_html(if due_or_valid_date.is_empty() { "Upon Receipt" } else { due_or_valid_date }),
        rows_html = rows_html,
        subtotal = subtotal,
        discount = discount_amount,
        tax_rate = tax_rate_pct,
        tax_amt = tax_amount,
        total = total,
        paid_block = paid_block,
        notes_block = if notes.trim().is_empty() {
            String::new()
        } else {
            format!("<div class='notes'><strong>Notes:</strong> {}</div>", escape_html(notes))
        },
    )
}

pub fn render_invoice_html(invoice: &Invoice, customer: Option<&Customer>, issuer_name: &str) -> String {
    render_doc_html(
        "Invoice",
        &invoice.invoice_number,
        &invoice.status,
        &invoice.issue_date,
        "Due Date",
        &invoice.due_date,
        issuer_name,
        customer,
        &invoice.customer_name,
        &invoice.items,
        invoice.subtotal,
        invoice.discount_amount,
        invoice.tax_rate_pct,
        invoice.tax_amount,
        invoice.total,
        Some(invoice.amount_paid),
        Some(invoice.balance_due),
        &invoice.notes,
    )
}

pub fn render_quote_html(quote: &Quote, customer: Option<&Customer>, issuer_name: &str) -> String {
    render_doc_html(
        "Quote",
        &quote.quote_number,
        &quote.status,
        &quote.issue_date,
        "Valid Until",
        &quote.valid_until,
        issuer_name,
        customer,
        &quote.customer_name,
        &quote.items,
        quote.subtotal,
        quote.discount_amount,
        quote.tax_rate_pct,
        quote.tax_amount,
        quote.total,
        None,
        None,
        &quote.notes,
    )
}

/// Computes subtotal, tax, and grand total for a quote or invoice from its line items.
pub fn compute_document_totals(
    items: &[DocumentLineItem],
    tax_rate_pct: Decimal,
    discount_amount: Decimal,
) -> DocumentTotals {
    let subtotal: Decimal = items
        .iter()
        .map(|i| (i.quantity * i.unit_price).round_dp(2))
        .sum();
    let discounted = (subtotal - discount_amount.max(Decimal::ZERO)).max(Decimal::ZERO);
    let tax_amount = (discounted * (tax_rate_pct.max(Decimal::ZERO) / Decimal::from(100))).round_dp(2);
    let total = (discounted + tax_amount).round_dp(2);
    DocumentTotals {
        subtotal: subtotal.round_dp(2),
        tax_amount,
        total,
    }
}

/// Resolves the effective status of an invoice given total, amount_paid, current status, and due_date.
pub fn resolve_invoice_status(
    current_status: &str,
    total: Decimal,
    amount_paid: Decimal,
    due_date: &str,
    as_of_date: &str,
) -> String {
    if current_status.eq_ignore_ascii_case("Void") {
        return "Void".to_string();
    }
    if total > Decimal::ZERO && amount_paid >= total {
        return "Paid".to_string();
    }
    if amount_paid > Decimal::ZERO && amount_paid < total {
        if !due_date.is_empty() && !as_of_date.is_empty() && due_date < as_of_date {
            return "Overdue".to_string();
        }
        return "Partial".to_string();
    }
    if current_status.eq_ignore_ascii_case("Draft") {
        return "Draft".to_string();
    }
    if !due_date.is_empty() && !as_of_date.is_empty() && due_date < as_of_date {
        return "Overdue".to_string();
    }
    "Sent".to_string()
}

/// Computes high-level CRM, pipeline, quoting, and AR metrics for the Business Hub.
pub fn summarize_business(
    customers: &[Customer],
    leads: &[Lead],
    quotes: &[Quote],
    invoices: &[Invoice],
    as_of_date: &str,
) -> BusinessSummary {
    let total_customers = customers.len();
    let mut active_leads = 0usize;
    let mut weighted_pipeline_value = Decimal::ZERO;

    for l in leads {
        if !l.stage.eq_ignore_ascii_case("Won") && !l.stage.eq_ignore_ascii_case("Lost") {
            active_leads += 1;
            let prob = Decimal::from(l.probability_pct.clamp(0, 100)) / Decimal::from(100);
            weighted_pipeline_value += (l.estimated_value * prob).round_dp(2);
        }
    }

    let mut open_quotes_count = 0usize;
    let mut open_quotes_value = Decimal::ZERO;
    for q in quotes {
        if q.status.eq_ignore_ascii_case("Draft") || q.status.eq_ignore_ascii_case("Sent") {
            open_quotes_count += 1;
            open_quotes_value += q.total;
        }
    }

    let mut total_invoiced = Decimal::ZERO;
    let mut total_collected = Decimal::ZERO;
    let mut accounts_receivable = Decimal::ZERO;
    let mut overdue_count = 0usize;
    let mut overdue_amount = Decimal::ZERO;

    for inv in invoices {
        if inv.status.eq_ignore_ascii_case("Void") {
            continue;
        }
        total_invoiced += inv.total;
        total_collected += inv.amount_paid;
        let due = (inv.total - inv.amount_paid).max(Decimal::ZERO);
        accounts_receivable += due;

        let eff = resolve_invoice_status(
            &inv.status,
            inv.total,
            inv.amount_paid,
            &inv.due_date,
            as_of_date,
        );
        if eff == "Overdue" && due > Decimal::ZERO {
            overdue_count += 1;
            overdue_amount += due;
        }
    }

    BusinessSummary {
        total_customers,
        active_leads,
        weighted_pipeline_value: weighted_pipeline_value.round_dp(2),
        open_quotes_count,
        open_quotes_value: open_quotes_value.round_dp(2),
        total_invoiced: total_invoiced.round_dp(2),
        total_collected: total_collected.round_dp(2),
        accounts_receivable: accounts_receivable.round_dp(2),
        overdue_count,
        overdue_amount: overdue_amount.round_dp(2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_totals_apply_discount_and_tax() {
        let items = vec![
            DocumentLineItem {
                id: "1".into(),
                description: "Consulting".into(),
                quantity: Decimal::from(10),
                unit_price: Decimal::from(150),
                line_total: Decimal::from(1500),
            },
            DocumentLineItem {
                id: "2".into(),
                description: "Setup".into(),
                quantity: Decimal::from(1),
                unit_price: Decimal::from(500),
                line_total: Decimal::from(500),
            },
        ];
        let tot = compute_document_totals(&items, Decimal::new(80, 1), Decimal::from(200));
        assert_eq!(tot.subtotal, Decimal::from(2000));
        // (2000 - 200) * 8% = 144, total = 1800 + 144 = 1944
        assert_eq!(tot.tax_amount, Decimal::from(144));
        assert_eq!(tot.total, Decimal::from(1944));
    }

    #[test]
    fn summarize_business_tracks_pipeline_and_ar() {
        let leads = vec![Lead {
            id: "l1".into(),
            name: "Prospect A".into(),
            company: "Acme Corp".into(),
            email: "".into(),
            phone: "".into(),
            source: "Referral".into(),
            stage: "Proposal".into(),
            estimated_value: Decimal::from(10_000),
            probability_pct: 50,
            expected_close_date: "2026-12-31".into(),
            notes: "".into(),
            converted_customer_id: None,
            created_at: "2026-01-01".into(),
        }];
        let invoices = vec![Invoice {
            id: "i1".into(),
            invoice_number: "INV-001".into(),
            customer_id: "c1".into(),
            customer_name: "Client One".into(),
            quote_id: None,
            issue_date: "2026-01-01".into(),
            due_date: "2026-02-01".into(),
            status: "Sent".into(),
            tax_rate_pct: Decimal::ZERO,
            discount_amount: Decimal::ZERO,
            subtotal: Decimal::from(1200),
            tax_amount: Decimal::ZERO,
            total: Decimal::from(1200),
            amount_paid: Decimal::from(200),
            balance_due: Decimal::from(1000),
            notes: "".into(),
            items: vec![],
        }];
        let sum = summarize_business(&[], &leads, &[], &invoices, "2026-03-01");
        assert_eq!(sum.active_leads, 1);
        assert_eq!(sum.weighted_pipeline_value, Decimal::from(5000));
        assert_eq!(sum.accounts_receivable, Decimal::from(1000));
        assert_eq!(sum.overdue_count, 1);
        assert_eq!(sum.overdue_amount, Decimal::from(1000));
    }

    #[test]
    fn render_invoice_html_escapes_and_includes_totals() {
        let inv = Invoice {
            id: "i1".into(),
            invoice_number: "INV-2026-001".into(),
            customer_id: "c1".into(),
            customer_name: "Client <One>".into(),
            quote_id: None,
            issue_date: "2026-12-01".into(),
            due_date: "2026-12-31".into(),
            status: "Sent".into(),
            tax_rate_pct: Decimal::ZERO,
            discount_amount: Decimal::ZERO,
            subtotal: Decimal::from(500),
            tax_amount: Decimal::ZERO,
            total: Decimal::from(500),
            amount_paid: Decimal::ZERO,
            balance_due: Decimal::from(500),
            notes: "Thank you".into(),
            items: vec![DocumentLineItem {
                id: "1".into(),
                description: "Advisory & Strategy".into(),
                quantity: Decimal::from(5),
                unit_price: Decimal::from(100),
                line_total: Decimal::from(500),
            }],
        };
        let html = render_invoice_html(&inv, None, "MimirWell Studio");
        assert!(html.contains("INV-2026-001"));
        assert!(html.contains("Client &lt;One&gt;"));
        assert!(html.contains("Advisory &amp; Strategy"));
        assert!(html.contains("$500.00"));
    }
}
