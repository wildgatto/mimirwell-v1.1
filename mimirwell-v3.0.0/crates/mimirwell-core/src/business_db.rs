use crate::error::{LedgerError, Result};
use crate::models::SplitInput;
use crate::Database;
use chrono::{Duration, NaiveDate, Utc};
use mimirwell_business::{
    build_ar_aging_report, compute_document_totals, map_schedule_c_line, render_invoice_html,
    render_quote_html, resolve_invoice_status, summarize_business, ArAgingReport,
    BusinessPnlLine, BusinessPnlReport, BusinessSummary, Customer, DocumentLineItem, Invoice,
    InvoicePayment, Lead, Quote, RecurringInvoice,
};
use crate::db_conn::params;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::str::FromStr;
use uuid::Uuid;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or(Decimal::ZERO)
}

impl Database {
    // ── Customers ──────────────────────────────────────────────────────────

    pub fn list_biz_customers(&self) -> Result<Vec<Customer>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, company, email, phone, address, tax_id, status, notes, created_at
             FROM biz_customers
             ORDER BY name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Customer {
                id: r.get(0)?,
                name: r.get(1)?,
                company: r.get(2)?,
                email: r.get(3)?,
                phone: r.get(4)?,
                address: r.get(5)?,
                tax_id: r.get(6)?,
                status: r.get(7)?,
                notes: r.get(8)?,
                created_at: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_biz_customer(&self, mut c: Customer) -> Result<Customer> {
        if c.id.trim().is_empty() {
            c.id = Uuid::new_v4().to_string();
        }
        if c.created_at.trim().is_empty() {
            c.created_at = Utc::now().format("%Y-%m-%d").to_string();
        }
        if c.status.trim().is_empty() {
            c.status = "Active".to_string();
        }
        self.conn.execute(
            "INSERT INTO biz_customers (id, name, company, email, phone, address, tax_id, status, notes, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                company = excluded.company,
                email = excluded.email,
                phone = excluded.phone,
                address = excluded.address,
                tax_id = excluded.tax_id,
                status = excluded.status,
                notes = excluded.notes",
            params![
                c.id,
                c.name,
                c.company,
                c.email,
                c.phone,
                c.address,
                c.tax_id,
                c.status,
                c.notes,
                c.created_at,
            ],
        )?;
        Ok(c)
    }

    pub fn delete_biz_customer(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM biz_customers WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── Leads ──────────────────────────────────────────────────────────────

    pub fn list_biz_leads(&self) -> Result<Vec<Lead>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, company, email, phone, source, stage, estimated_value,
                    probability_pct, expected_close_date, notes, converted_customer_id, created_at
             FROM biz_leads
             ORDER BY created_at DESC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let val_str: String = r.get(7)?;
            Ok(Lead {
                id: r.get(0)?,
                name: r.get(1)?,
                company: r.get(2)?,
                email: r.get(3)?,
                phone: r.get(4)?,
                source: r.get(5)?,
                stage: r.get(6)?,
                estimated_value: dec(&val_str),
                probability_pct: r.get(8)?,
                expected_close_date: r.get(9)?,
                notes: r.get(10)?,
                converted_customer_id: r.get(11)?,
                created_at: r.get(12)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_biz_lead(&self, mut l: Lead) -> Result<Lead> {
        if l.id.trim().is_empty() {
            l.id = Uuid::new_v4().to_string();
        }
        if l.created_at.trim().is_empty() {
            l.created_at = Utc::now().format("%Y-%m-%d").to_string();
        }
        if l.stage.trim().is_empty() {
            l.stage = "New".to_string();
        }
        self.conn.execute(
            "INSERT INTO biz_leads (
                id, name, company, email, phone, source, stage, estimated_value,
                probability_pct, expected_close_date, notes, converted_customer_id, created_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                company = excluded.company,
                email = excluded.email,
                phone = excluded.phone,
                source = excluded.source,
                stage = excluded.stage,
                estimated_value = excluded.estimated_value,
                probability_pct = excluded.probability_pct,
                expected_close_date = excluded.expected_close_date,
                notes = excluded.notes,
                converted_customer_id = excluded.converted_customer_id",
            params![
                l.id,
                l.name,
                l.company,
                l.email,
                l.phone,
                l.source,
                l.stage,
                l.estimated_value.to_string(),
                l.probability_pct,
                l.expected_close_date,
                l.notes,
                l.converted_customer_id,
                l.created_at,
            ],
        )?;
        Ok(l)
    }

    pub fn delete_biz_lead(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM biz_leads WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn convert_biz_lead_to_customer(&self, lead_id: &str) -> Result<Customer> {
        let leads = self.list_biz_leads()?;
        let mut lead = leads
            .into_iter()
            .find(|l| l.id == lead_id)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Lead {lead_id} not found")))?;
        if let Some(cid) = &lead.converted_customer_id {
            if let Some(existing) = self.list_biz_customers()?.into_iter().find(|c| &c.id == cid) {
                return Ok(existing);
            }
        }
        let customer = self.upsert_biz_customer(Customer {
            id: String::new(),
            name: lead.name.clone(),
            company: lead.company.clone(),
            email: lead.email.clone(),
            phone: lead.phone.clone(),
            address: String::new(),
            tax_id: String::new(),
            status: "Active".to_string(),
            notes: lead.notes.clone(),
            created_at: Utc::now().format("%Y-%m-%d").to_string(),
        })?;
        lead.stage = "Won".to_string();
        lead.probability_pct = 100;
        lead.converted_customer_id = Some(customer.id.clone());
        self.upsert_biz_lead(lead)?;
        Ok(customer)
    }

    // ── Quotes ─────────────────────────────────────────────────────────────

    fn customer_name_map(&self) -> Result<HashMap<String, String>> {
        let mut map = HashMap::new();
        for c in self.list_biz_customers()? {
            let label = if c.company.trim().is_empty() {
                c.name
            } else {
                format!("{} ({})", c.name, c.company)
            };
            map.insert(c.id, label);
        }
        Ok(map)
    }

    fn load_quote_items(&self, quote_id: &str) -> Result<Vec<DocumentLineItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, description, quantity, unit_price FROM biz_quote_items WHERE quote_id = ?1",
        )?;
        let rows = stmt.query_map(params![quote_id], |r| {
            let q_str: String = r.get(2)?;
            let p_str: String = r.get(3)?;
            let qty = dec(&q_str);
            let price = dec(&p_str);
            Ok(DocumentLineItem {
                id: r.get(0)?,
                description: r.get(1)?,
                quantity: qty,
                unit_price: price,
                line_total: (qty * price).round_dp(2),
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn list_biz_quotes(&self) -> Result<Vec<Quote>> {
        let cust_map = self.customer_name_map()?;
        let mut stmt = self.conn.prepare(
            "SELECT id, quote_number, customer_id, title, issue_date, valid_until, status, tax_rate_pct, discount_amount, notes
             FROM biz_quotes
             ORDER BY issue_date DESC, quote_number DESC",
        )?;
        let raw: Vec<(String, String, String, String, String, String, String, String, String, String)> =
            stmt.query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                    r.get(9)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let mut out = Vec::with_capacity(raw.len());
        for (id, quote_number, customer_id, title, issue_date, valid_until, status, tax_str, disc_str, notes) in raw {
            let items = self.load_quote_items(&id)?;
            let tax_rate_pct = dec(&tax_str);
            let discount_amount = dec(&disc_str);
            let tot = compute_document_totals(&items, tax_rate_pct, discount_amount);
            let customer_name = cust_map
                .get(&customer_id)
                .cloned()
                .unwrap_or_else(|| "Unknown".to_string());
            out.push(Quote {
                id,
                quote_number,
                customer_id,
                customer_name,
                title,
                issue_date,
                valid_until,
                status,
                tax_rate_pct,
                discount_amount,
                subtotal: tot.subtotal,
                tax_amount: tot.tax_amount,
                total: tot.total,
                notes,
                items,
            });
        }
        Ok(out)
    }

    pub fn upsert_biz_quote(&self, mut q: Quote) -> Result<Quote> {
        if q.id.trim().is_empty() {
            q.id = Uuid::new_v4().to_string();
        }
        if q.quote_number.trim().is_empty() {
            let count: i64 = self
                .conn
                .query_row("SELECT COUNT(*) FROM biz_quotes", [], |r| r.get(0))
                .unwrap_or(0);
            q.quote_number = format!("Q-{}-{:03}", Utc::now().format("%Y"), count + 1);
        }
        if q.issue_date.trim().is_empty() {
            q.issue_date = Utc::now().format("%Y-%m-%d").to_string();
        }
        if q.status.trim().is_empty() {
            q.status = "Draft".to_string();
        }
        self.conn.execute(
            "INSERT INTO biz_quotes (id, quote_number, customer_id, title, issue_date, valid_until, status, tax_rate_pct, discount_amount, notes)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
             ON CONFLICT(id) DO UPDATE SET
                quote_number = excluded.quote_number,
                customer_id = excluded.customer_id,
                title = excluded.title,
                issue_date = excluded.issue_date,
                valid_until = excluded.valid_until,
                status = excluded.status,
                tax_rate_pct = excluded.tax_rate_pct,
                discount_amount = excluded.discount_amount,
                notes = excluded.notes",
            params![
                q.id,
                q.quote_number,
                q.customer_id,
                q.title,
                q.issue_date,
                q.valid_until,
                q.status,
                q.tax_rate_pct.to_string(),
                q.discount_amount.to_string(),
                q.notes,
            ],
        )?;
        self.conn
            .execute("DELETE FROM biz_quote_items WHERE quote_id = ?1", params![q.id])?;
        for item in &mut q.items {
            if item.id.trim().is_empty() {
                item.id = Uuid::new_v4().to_string();
            }
            item.line_total = (item.quantity * item.unit_price).round_dp(2);
            self.conn.execute(
                "INSERT INTO biz_quote_items (id, quote_id, description, quantity, unit_price)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    item.id,
                    q.id,
                    item.description,
                    item.quantity.to_string(),
                    item.unit_price.to_string(),
                ],
            )?;
        }
        let tot = compute_document_totals(&q.items, q.tax_rate_pct, q.discount_amount);
        q.subtotal = tot.subtotal;
        q.tax_amount = tot.tax_amount;
        q.total = tot.total;
        Ok(q)
    }

    pub fn delete_biz_quote(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM biz_quotes WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn convert_biz_quote_to_invoice(
        &self,
        quote_id: &str,
        due_date: &str,
    ) -> Result<Invoice> {
        let quotes = self.list_biz_quotes()?;
        let mut quote = quotes
            .into_iter()
            .find(|q| q.id == quote_id)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Quote {quote_id} not found")))?;
        quote.status = "Accepted".to_string();
        let _ = self.upsert_biz_quote(quote.clone())?;

        let inv_items: Vec<DocumentLineItem> = quote
            .items
            .iter()
            .map(|i| DocumentLineItem {
                id: String::new(),
                description: i.description.clone(),
                quantity: i.quantity,
                unit_price: i.unit_price,
                line_total: i.line_total,
            })
            .collect();

        self.upsert_biz_invoice(Invoice {
            id: String::new(),
            invoice_number: String::new(),
            customer_id: quote.customer_id,
            customer_name: quote.customer_name,
            quote_id: Some(quote.id),
            issue_date: Utc::now().format("%Y-%m-%d").to_string(),
            due_date: due_date.to_string(),
            status: "Sent".to_string(),
            tax_rate_pct: quote.tax_rate_pct,
            discount_amount: quote.discount_amount,
            subtotal: quote.subtotal,
            tax_amount: quote.tax_amount,
            total: quote.total,
            amount_paid: Decimal::ZERO,
            balance_due: quote.total,
            notes: quote.notes,
            items: inv_items,
        })
    }

    // ── Invoices ───────────────────────────────────────────────────────────

    fn load_invoice_items(&self, invoice_id: &str) -> Result<Vec<DocumentLineItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, description, quantity, unit_price FROM biz_invoice_items WHERE invoice_id = ?1",
        )?;
        let rows = stmt.query_map(params![invoice_id], |r| {
            let q_str: String = r.get(2)?;
            let p_str: String = r.get(3)?;
            let qty = dec(&q_str);
            let price = dec(&p_str);
            Ok(DocumentLineItem {
                id: r.get(0)?,
                description: r.get(1)?,
                quantity: qty,
                unit_price: price,
                line_total: (qty * price).round_dp(2),
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn list_biz_invoices(&self) -> Result<Vec<Invoice>> {
        let cust_map = self.customer_name_map()?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let mut stmt = self.conn.prepare(
            "SELECT id, invoice_number, customer_id, quote_id, issue_date, due_date, status,
                    tax_rate_pct, discount_amount, amount_paid, notes
             FROM biz_invoices
             ORDER BY issue_date DESC, invoice_number DESC",
        )?;
        let raw: Vec<(String, String, String, Option<String>, String, String, String, String, String, String, String)> =
            stmt.query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                    r.get(9)?,
                    r.get(10)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let mut out = Vec::with_capacity(raw.len());
        for (
            id,
            invoice_number,
            customer_id,
            quote_id,
            issue_date,
            due_date,
            status,
            tax_str,
            disc_str,
            paid_str,
            notes,
        ) in raw
        {
            let items = self.load_invoice_items(&id)?;
            let tax_rate_pct = dec(&tax_str);
            let discount_amount = dec(&disc_str);
            let amount_paid = dec(&paid_str);
            let tot = compute_document_totals(&items, tax_rate_pct, discount_amount);
            let balance_due = (tot.total - amount_paid).max(Decimal::ZERO).round_dp(2);
            let eff_status =
                resolve_invoice_status(&status, tot.total, amount_paid, &due_date, &today);
            let customer_name = cust_map
                .get(&customer_id)
                .cloned()
                .unwrap_or_else(|| "Unknown".to_string());
            out.push(Invoice {
                id,
                invoice_number,
                customer_id,
                customer_name,
                quote_id,
                issue_date,
                due_date,
                status: eff_status,
                tax_rate_pct,
                discount_amount,
                subtotal: tot.subtotal,
                tax_amount: tot.tax_amount,
                total: tot.total,
                amount_paid,
                balance_due,
                notes,
                items,
            });
        }
        Ok(out)
    }

    pub fn upsert_biz_invoice(&self, mut inv: Invoice) -> Result<Invoice> {
        if inv.id.trim().is_empty() {
            inv.id = Uuid::new_v4().to_string();
        }
        if inv.invoice_number.trim().is_empty() {
            let count: i64 = self
                .conn
                .query_row("SELECT COUNT(*) FROM biz_invoices", [], |r| r.get(0))
                .unwrap_or(0);
            inv.invoice_number = format!("INV-{}-{:03}", Utc::now().format("%Y"), count + 1);
        }
        if inv.issue_date.trim().is_empty() {
            inv.issue_date = Utc::now().format("%Y-%m-%d").to_string();
        }
        if inv.status.trim().is_empty() {
            inv.status = "Draft".to_string();
        }
        self.conn.execute(
            "INSERT INTO biz_invoices (id, invoice_number, customer_id, quote_id, issue_date, due_date, status, tax_rate_pct, discount_amount, amount_paid, notes)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id) DO UPDATE SET
                invoice_number = excluded.invoice_number,
                customer_id = excluded.customer_id,
                quote_id = excluded.quote_id,
                issue_date = excluded.issue_date,
                due_date = excluded.due_date,
                status = excluded.status,
                tax_rate_pct = excluded.tax_rate_pct,
                discount_amount = excluded.discount_amount,
                amount_paid = excluded.amount_paid,
                notes = excluded.notes",
            params![
                inv.id,
                inv.invoice_number,
                inv.customer_id,
                inv.quote_id,
                inv.issue_date,
                inv.due_date,
                inv.status,
                inv.tax_rate_pct.to_string(),
                inv.discount_amount.to_string(),
                inv.amount_paid.to_string(),
                inv.notes,
            ],
        )?;
        self.conn
            .execute("DELETE FROM biz_invoice_items WHERE invoice_id = ?1", params![inv.id])?;
        for item in &mut inv.items {
            if item.id.trim().is_empty() {
                item.id = Uuid::new_v4().to_string();
            }
            item.line_total = (item.quantity * item.unit_price).round_dp(2);
            self.conn.execute(
                "INSERT INTO biz_invoice_items (id, invoice_id, description, quantity, unit_price)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    item.id,
                    inv.id,
                    item.description,
                    item.quantity.to_string(),
                    item.unit_price.to_string(),
                ],
            )?;
        }
        let tot = compute_document_totals(&inv.items, inv.tax_rate_pct, inv.discount_amount);
        inv.subtotal = tot.subtotal;
        inv.tax_amount = tot.tax_amount;
        inv.total = tot.total;
        inv.balance_due = (inv.total - inv.amount_paid).max(Decimal::ZERO).round_dp(2);
        Ok(inv)
    }

    pub fn delete_biz_invoice(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM biz_invoices WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Records a payment against an invoice and optionally posts a balanced double-entry
    /// transaction into MimirWell's core ledger (Asset debit +, Income credit -).
    pub fn record_biz_invoice_payment(
        &self,
        invoice_id: &str,
        payment_amount: Decimal,
        payment_date: &str,
        deposit_account_id: Option<&str>,
        revenue_account_id: Option<&str>,
    ) -> Result<Invoice> {
        if payment_amount <= Decimal::ZERO {
            return Err(LedgerError::InvalidInput(
                "Payment amount must be positive".to_string(),
            ));
        }
        let invoices = self.list_biz_invoices()?;
        let mut inv = invoices
            .into_iter()
            .find(|i| i.id == invoice_id)
            .ok_or_else(|| {
                LedgerError::InvalidInput(format!("Invoice {invoice_id} not found"))
            })?;

        inv.amount_paid = (inv.amount_paid + payment_amount).round_dp(2);
        let today = if payment_date.trim().is_empty() {
            Utc::now().format("%Y-%m-%d").to_string()
        } else {
            payment_date.to_string()
        };
        inv.status = resolve_invoice_status(
            &inv.status,
            inv.total,
            inv.amount_paid,
            &inv.due_date,
            &today,
        );
        let updated = self.upsert_biz_invoice(inv.clone())?;
        let p_id = Uuid::new_v4().to_string();
        let now_ts = Utc::now().to_rfc3339();
        let method_label = if deposit_account_id.map(|s| !s.trim().is_empty()).unwrap_or(false) {
            "Bank / Ledger"
        } else {
            "Direct"
        };
        let _ = self.conn.execute(
            "INSERT INTO biz_invoice_payments (id, invoice_id, payment_date, amount, method, notes, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                p_id,
                invoice_id,
                today,
                payment_amount.round_dp(2).to_string(),
                method_label,
                "",
                now_ts,
            ],
        );

        if let (Some(dep_id), Some(rev_id)) = (deposit_account_id, revenue_account_id) {
            if !dep_id.trim().is_empty() && !rev_id.trim().is_empty() {
                let desc = format!("Invoice {} Payment ({})", updated.invoice_number, updated.customer_name);
                self.create_transaction_from_inputs(
                    &today,
                    &desc,
                    &[
                        SplitInput {
                            id: None,
                            account_id: dep_id.to_string(),
                            amount: payment_amount.round_dp(2).to_string(),
                            memo: format!("Payment for {}", updated.invoice_number),
                            reconcile_state: "C".to_string(),
                        },
                        SplitInput {
                            id: None,
                            account_id: rev_id.to_string(),
                            amount: (-payment_amount.round_dp(2)).to_string(),
                            memo: format!("Revenue {}", updated.invoice_number),
                            reconcile_state: "C".to_string(),
                        },
                    ],
                )?;
            }
        }
        Ok(updated)
    }

    pub fn get_business_summary(&self) -> Result<BusinessSummary> {
        let customers = self.list_biz_customers()?;
        let leads = self.list_biz_leads()?;
        let quotes = self.list_biz_quotes()?;
        let invoices = self.list_biz_invoices()?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        Ok(summarize_business(
            &customers,
            &leads,
            &quotes,
            &invoices,
            &today,
        ))
    }

    pub fn render_biz_invoice_html(&self, invoice_id: &str, issuer_name: &str) -> Result<String> {
        let inv = self
            .list_biz_invoices()?
            .into_iter()
            .find(|i| i.id == invoice_id)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Invoice {invoice_id} not found")))?;
        let cust = self
            .list_biz_customers()?
            .into_iter()
            .find(|c| c.id == inv.customer_id);
        Ok(render_invoice_html(&inv, cust.as_ref(), issuer_name))
    }

    pub fn render_biz_quote_html(&self, quote_id: &str, issuer_name: &str) -> Result<String> {
        let q = self
            .list_biz_quotes()?
            .into_iter()
            .find(|q| q.id == quote_id)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Quote {quote_id} not found")))?;
        let cust = self
            .list_biz_customers()?
            .into_iter()
            .find(|c| c.id == q.customer_id);
        Ok(render_quote_html(&q, cust.as_ref(), issuer_name))
    }

    // ── Recurring Invoices ─────────────────────────────────────────────────

    pub fn list_biz_recurring_invoices(&self) -> Result<Vec<RecurringInvoice>> {
        let cust_map: HashMap<String, String> = self
            .list_biz_customers()?
            .into_iter()
            .map(|c| (c.id, c.name))
            .collect();
        let mut stmt = self.conn.prepare(
            "SELECT id, customer_id, title, cadence_days, next_issue_date, tax_rate_pct,
                    discount_amount, notes, items_json, active, last_generated_date
             FROM biz_recurring_invoices
             ORDER BY next_issue_date ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let tax_str: String = r.get(5)?;
            let disc_str: String = r.get(6)?;
            let items_json: String = r.get(8)?;
            let active_int: i64 = r.get(9)?;
            let cust_id: String = r.get(1)?;
            let items: Vec<DocumentLineItem> = serde_json::from_str(&items_json).unwrap_or_default();
            Ok(RecurringInvoice {
                id: r.get(0)?,
                customer_name: cust_map.get(&cust_id).cloned().unwrap_or_else(|| "Unknown".into()),
                customer_id: cust_id,
                title: r.get(2)?,
                cadence_days: r.get(3)?,
                next_issue_date: r.get(4)?,
                tax_rate_pct: dec(&tax_str),
                discount_amount: dec(&disc_str),
                notes: r.get(7)?,
                items,
                active: active_int != 0,
                last_generated_date: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn upsert_biz_recurring_invoice(&self, mut rec: RecurringInvoice) -> Result<RecurringInvoice> {
        if rec.id.trim().is_empty() {
            rec.id = Uuid::new_v4().to_string();
        }
        if rec.cadence_days <= 0 {
            rec.cadence_days = 30;
        }
        if rec.next_issue_date.trim().is_empty() {
            rec.next_issue_date = Utc::now().format("%Y-%m-%d").to_string();
        }
        for item in &mut rec.items {
            if item.id.trim().is_empty() {
                item.id = Uuid::new_v4().to_string();
            }
            item.line_total = (item.quantity * item.unit_price).round_dp(2);
        }
        let items_json = serde_json::to_string(&rec.items).unwrap_or_else(|_| "[]".to_string());
        self.conn.execute(
            "INSERT INTO biz_recurring_invoices (
                id, customer_id, title, cadence_days, next_issue_date, tax_rate_pct,
                discount_amount, notes, items_json, active, last_generated_date
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id) DO UPDATE SET
                customer_id = excluded.customer_id,
                title = excluded.title,
                cadence_days = excluded.cadence_days,
                next_issue_date = excluded.next_issue_date,
                tax_rate_pct = excluded.tax_rate_pct,
                discount_amount = excluded.discount_amount,
                notes = excluded.notes,
                items_json = excluded.items_json,
                active = excluded.active,
                last_generated_date = excluded.last_generated_date",
            params![
                rec.id,
                rec.customer_id,
                rec.title,
                rec.cadence_days,
                rec.next_issue_date,
                rec.tax_rate_pct.to_string(),
                rec.discount_amount.to_string(),
                rec.notes,
                items_json,
                if rec.active { 1 } else { 0 },
                rec.last_generated_date,
            ],
        )?;
        Ok(rec)
    }

    pub fn delete_biz_recurring_invoice(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM biz_recurring_invoices WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn run_due_biz_recurring_invoices(&self, as_of_date: Option<&str>) -> Result<Vec<Invoice>> {
        let today = as_of_date
            .map(|s| s.to_string())
            .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());
        let recs = self.list_biz_recurring_invoices()?;
        let mut created = Vec::new();
        for mut rec in recs {
            if !rec.active || rec.next_issue_date > today {
                continue;
            }
            let due_date = NaiveDate::parse_from_str(&today, "%Y-%m-%d")
                .map(|d| (d + Duration::days(30)).format("%Y-%m-%d").to_string())
                .unwrap_or_else(|_| today.clone());
            let tot = compute_document_totals(&rec.items, rec.tax_rate_pct, rec.discount_amount);
            let inv = self.upsert_biz_invoice(Invoice {
                id: String::new(),
                invoice_number: String::new(),
                customer_id: rec.customer_id.clone(),
                customer_name: rec.customer_name.clone(),
                quote_id: None,
                issue_date: today.clone(),
                due_date,
                status: "Sent".to_string(),
                tax_rate_pct: rec.tax_rate_pct,
                discount_amount: rec.discount_amount,
                subtotal: tot.subtotal,
                tax_amount: tot.tax_amount,
                total: tot.total,
                amount_paid: Decimal::ZERO,
                balance_due: tot.total,
                notes: if rec.notes.is_empty() {
                    format!("Recurring: {}", rec.title)
                } else {
                    rec.notes.clone()
                },
                items: rec.items.clone(),
            })?;
            created.push(inv);

            let next_date = NaiveDate::parse_from_str(&rec.next_issue_date, "%Y-%m-%d")
                .map(|d| (d + Duration::days(rec.cadence_days.max(1))).format("%Y-%m-%d").to_string())
                .unwrap_or_else(|_| today.clone());
            rec.last_generated_date = Some(today.clone());
            rec.next_issue_date = next_date;
            self.upsert_biz_recurring_invoice(rec)?;
        }
        Ok(created)
    }

    // ── Business P&L & Schedule C Summary ──────────────────────────────────

    pub fn get_business_pnl_report(&self, year: i32) -> Result<BusinessPnlReport> {
        let yr_prefix = format!("{year:04}-");
        let invoices = self.list_biz_invoices()?;
        let mut invoiced_revenue = Decimal::ZERO;
        let mut collected_revenue = Decimal::ZERO;
        let mut outstanding_ar = Decimal::ZERO;
        for inv in invoices {
            if inv.status.eq_ignore_ascii_case("Void") || !inv.issue_date.starts_with(&yr_prefix) {
                continue;
            }
            invoiced_revenue += inv.total;
            collected_revenue += inv.amount_paid;
            outstanding_ar += (inv.total - inv.amount_paid).max(Decimal::ZERO);
        }

        // Gather business-tagged Expense accounts from the core ledger
        let tree = self.get_account_tree(true, None)?;
        let mut cat_totals: HashMap<String, Decimal> = HashMap::new();
        for node in tree {
            if node.account.account_type != crate::models::AccountType::Expense || node.has_children {
                continue;
            }
            let path_low = node.full_path.to_ascii_lowercase();
            let is_biz = [
                "business", "schedule c", "llc", "consulting", "freelance",
                "office", "software", "advertising", "contract", "legal",
            ]
            .iter()
            .any(|kw| path_low.contains(kw));
            if !is_biz {
                continue;
            }
            let mut stmt = self.conn.prepare(
                "SELECT COALESCE(s.base_amount, s.amount)
                 FROM splits s
                 JOIN transactions t ON t.id = s.transaction_id
                 WHERE s.account_id = ?1 AND t.date LIKE ?2",
            )?;
            let yr_like = format!("{yr_prefix}%");
            let sum: Decimal = stmt
                .query_map(params![node.account.id, yr_like], |r| r.get::<_, String>(0))?
                .filter_map(|r| r.ok())
                .map(|s| dec(&s))
                .sum();
            if sum > Decimal::ZERO {
                *cat_totals.entry(node.account.name).or_insert(Decimal::ZERO) += sum;
            }
        }

        let mut expense_lines: Vec<BusinessPnlLine> = cat_totals
            .into_iter()
            .map(|(category, amount)| BusinessPnlLine {
                schedule_c_line: map_schedule_c_line(&category).to_string(),
                category,
                amount: amount.round_dp(2),
            })
            .collect();
        expense_lines.sort_by(|a, b| b.amount.cmp(&a.amount));
        let total_expenses: Decimal = expense_lines.iter().map(|e| e.amount).sum::<Decimal>().round_dp(2);
        let net_profit = (collected_revenue - total_expenses).round_dp(2);

        Ok(BusinessPnlReport {
            year,
            invoiced_revenue: invoiced_revenue.round_dp(2),
            collected_revenue: collected_revenue.round_dp(2),
            outstanding_ar: outstanding_ar.round_dp(2),
            total_expenses,
            net_profit,
            expense_lines,
        })
    }

    pub fn list_biz_invoice_payments(&self, invoice_id: &str) -> Result<Vec<InvoicePayment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, invoice_id, payment_date, amount, method, notes
             FROM biz_invoice_payments
             WHERE invoice_id = ?1
             ORDER BY payment_date DESC, created_at DESC",
        )?;
        let rows = stmt
            .query_map(params![invoice_id], |r| {
                let amt_str: String = r.get(3)?;
                Ok(InvoicePayment {
                    id: r.get(0)?,
                    invoice_id: r.get(1)?,
                    payment_date: r.get(2)?,
                    amount: dec(&amt_str),
                    method: r.get(4)?,
                    notes: r.get(5)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn delete_biz_invoice_payment(&self, payment_id: &str) -> Result<Invoice> {
        let (invoice_id, amt_str): (String, String) = self.conn.query_row(
            "SELECT invoice_id, amount FROM biz_invoice_payments WHERE id = ?1",
            params![payment_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let amt = dec(&amt_str);
        self.conn.execute("DELETE FROM biz_invoice_payments WHERE id = ?1", params![payment_id])?;
        let inv = self
            .list_biz_invoices()?
            .into_iter()
            .find(|i| i.id == invoice_id)
            .ok_or_else(|| LedgerError::InvalidInput("Invoice not found".into()))?;
        let new_paid = (inv.amount_paid - amt).max(Decimal::ZERO).round_dp(2);
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let base_status = if new_paid.is_zero() { "Sent" } else { &inv.status };
        let new_status = resolve_invoice_status(base_status, inv.total, new_paid, &inv.due_date, &today);
        self.conn.execute(
            "UPDATE biz_invoices SET amount_paid = ?1, status = ?2 WHERE id = ?3",
            params![new_paid.to_string(), new_status, invoice_id],
        )?;
        let updated = self
            .list_biz_invoices()?
            .into_iter()
            .find(|i| i.id == invoice_id)
            .ok_or_else(|| LedgerError::InvalidInput("Updated invoice not found".into()))?;
        Ok(updated)
    }

    pub fn get_biz_ar_aging(&self, as_of_date: Option<&str>) -> Result<ArAgingReport> {
        let today = as_of_date
            .map(|s| s.to_string())
            .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());
        let invoices = self.list_biz_invoices()?;
        Ok(build_ar_aging_report(&today, &invoices))
    }
}
