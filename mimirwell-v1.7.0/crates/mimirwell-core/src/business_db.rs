use crate::error::{LedgerError, Result};
use crate::models::SplitInput;
use crate::Database;
use chrono::Utc;
use mimirwell_business::{
    compute_document_totals, resolve_invoice_status, summarize_business, BusinessSummary, Customer,
    DocumentLineItem, Invoice, Lead, Quote,
};
use rusqlite::params;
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
}
