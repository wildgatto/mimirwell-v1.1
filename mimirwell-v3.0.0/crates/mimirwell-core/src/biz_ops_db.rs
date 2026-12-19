use crate::db_conn::params;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::db::Database;
use crate::error::Result;

fn parse_dec(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or(Decimal::ZERO)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizVendor {
    pub id: String,
    pub name: String,
    pub email: String,
    pub tin_masked: String,
    pub w9_on_file: bool,
    pub is_1099_eligible: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizBill {
    pub id: String,
    pub vendor_id: String,
    pub bill_number: String,
    pub issue_date: String,
    pub due_date: String,
    pub amount: Decimal,
    pub paid_amount: Decimal,
    pub status: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizBillPayment {
    pub id: String,
    pub bill_id: String,
    pub payment_date: String,
    pub amount: Decimal,
    pub method: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizProject {
    pub id: String,
    pub customer_id: String,
    pub name: String,
    pub billing_type: String,
    pub hourly_rate: Decimal,
    pub retainer_budget: Decimal,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizTimeEntry {
    pub id: String,
    pub project_id: String,
    pub entry_date: String,
    pub hours: f64,
    pub billable: bool,
    pub invoiced: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizMileageLog {
    pub id: String,
    pub trip_date: String,
    pub purpose: String,
    pub miles: f64,
    pub rate_per_mile: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizContact {
    pub id: String,
    pub customer_id: String,
    pub name: String,
    pub role: String,
    pub email: String,
    pub phone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizInteraction {
    pub id: String,
    pub customer_id: String,
    pub contact_id: String,
    pub channel: String,
    pub summary: String,
    pub follow_up_date: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BizCatalogItem {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub unit_price: Decimal,
    pub cogs: Decimal,
    pub taxable: bool,
    pub stock_qty: f64,
}

impl Database {
    // ── Vendors ───────────────────────────────────────────────────────────────
    pub fn list_biz_vendors(&self) -> Result<Vec<BizVendor>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, name, email, tin_masked, w9_on_file, is_1099_eligible, notes FROM biz_vendors ORDER BY name ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizVendor {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    email: r.get(2)?,
                    tin_masked: r.get(3)?,
                    w9_on_file: r.get::<_, i64>(4)? != 0,
                    is_1099_eligible: r.get::<_, i64>(5)? != 0,
                    notes: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_vendor(&self, v: &BizVendor) -> Result<()> {
        let id = if v.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { v.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_vendors (id, name, email, tin_masked, w9_on_file, is_1099_eligible, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name, email = excluded.email, tin_masked = excluded.tin_masked,
               w9_on_file = excluded.w9_on_file, is_1099_eligible = excluded.is_1099_eligible, notes = excluded.notes",
            params![id, v.name, v.email, v.tin_masked, if v.w9_on_file { 1 } else { 0 }, if v.is_1099_eligible { 1 } else { 0 }, v.notes],
        )?;
        Ok(())
    }

    pub fn delete_biz_vendor(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_vendors WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── Bills & Payments ──────────────────────────────────────────────────────
    pub fn list_biz_bills(&self) -> Result<Vec<BizBill>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, vendor_id, bill_number, issue_date, due_date, amount, paid_amount, status, category
             FROM biz_bills ORDER BY due_date ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizBill {
                    id: r.get(0)?,
                    vendor_id: r.get(1)?,
                    bill_number: r.get(2)?,
                    issue_date: r.get(3)?,
                    due_date: r.get(4)?,
                    amount: parse_dec(&r.get::<_, String>(5)?),
                    paid_amount: parse_dec(&r.get::<_, String>(6)?),
                    status: r.get(7)?,
                    category: r.get(8)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_bill(&self, b: &BizBill) -> Result<()> {
        let id = if b.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { b.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_bills (id, vendor_id, bill_number, issue_date, due_date, amount, paid_amount, status, category)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
               vendor_id = excluded.vendor_id, bill_number = excluded.bill_number,
               issue_date = excluded.issue_date, due_date = excluded.due_date,
               amount = excluded.amount, paid_amount = excluded.paid_amount,
               status = excluded.status, category = excluded.category",
            params![id, b.vendor_id, b.bill_number, b.issue_date, b.due_date, b.amount.to_string(), b.paid_amount.to_string(), b.status, b.category],
        )?;
        Ok(())
    }

    pub fn delete_biz_bill(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_bill_payments WHERE bill_id = ?1", params![id])?;
        conn.execute("DELETE FROM biz_bills WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn record_biz_bill_payment(&self, p: &BizBillPayment) -> Result<()> {
        let id = if p.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { p.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_bill_payments (id, bill_id, payment_date, amount, method) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, p.bill_id, p.payment_date, p.amount.to_string(), p.method],
        )?;
        let (amt_s, paid_s): (String, String) = conn.query_row(
            "SELECT amount, paid_amount FROM biz_bills WHERE id = ?1",
            params![p.bill_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let total_amt = parse_dec(&amt_s);
        let new_paid = parse_dec(&paid_s) + p.amount;
        let new_status = if new_paid >= total_amt { "paid" } else { "partial" };
        conn.execute(
            "UPDATE biz_bills SET paid_amount = ?1, status = ?2 WHERE id = ?3",
            params![new_paid.to_string(), new_status, p.bill_id],
        )?;
        Ok(())
    }

    // ── Projects & Time Entries ───────────────────────────────────────────────
    pub fn list_biz_projects(&self) -> Result<Vec<BizProject>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, customer_id, name, billing_type, hourly_rate, retainer_budget, status FROM biz_projects ORDER BY name ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizProject {
                    id: r.get(0)?,
                    customer_id: r.get(1)?,
                    name: r.get(2)?,
                    billing_type: r.get(3)?,
                    hourly_rate: parse_dec(&r.get::<_, String>(4)?),
                    retainer_budget: parse_dec(&r.get::<_, String>(5)?),
                    status: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_project(&self, p: &BizProject) -> Result<()> {
        let id = if p.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { p.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_projects (id, customer_id, name, billing_type, hourly_rate, retainer_budget, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               customer_id = excluded.customer_id, name = excluded.name, billing_type = excluded.billing_type,
               hourly_rate = excluded.hourly_rate, retainer_budget = excluded.retainer_budget, status = excluded.status",
            params![id, p.customer_id, p.name, p.billing_type, p.hourly_rate.to_string(), p.retainer_budget.to_string(), p.status],
        )?;
        Ok(())
    }

    pub fn delete_biz_project(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_time_entries WHERE project_id = ?1", params![id])?;
        conn.execute("DELETE FROM biz_projects WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_biz_time_entries(&self) -> Result<Vec<BizTimeEntry>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, entry_date, hours, billable, invoiced, description FROM biz_time_entries ORDER BY entry_date DESC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizTimeEntry {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    entry_date: r.get(2)?,
                    hours: r.get(3)?,
                    billable: r.get::<_, i64>(4)? != 0,
                    invoiced: r.get::<_, i64>(5)? != 0,
                    description: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_time_entry(&self, t: &BizTimeEntry) -> Result<()> {
        let id = if t.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { t.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_time_entries (id, project_id, entry_date, hours, billable, invoiced, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               project_id = excluded.project_id, entry_date = excluded.entry_date, hours = excluded.hours,
               billable = excluded.billable, invoiced = excluded.invoiced, description = excluded.description",
            params![id, t.project_id, t.entry_date, t.hours, if t.billable { 1 } else { 0 }, if t.invoiced { 1 } else { 0 }, t.description],
        )?;
        Ok(())
    }

    pub fn delete_biz_time_entry(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_time_entries WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── Mileage Logs ──────────────────────────────────────────────────────────
    pub fn list_biz_mileage_logs(&self) -> Result<Vec<BizMileageLog>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, trip_date, purpose, miles, rate_per_mile FROM biz_mileage_logs ORDER BY trip_date DESC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizMileageLog {
                    id: r.get(0)?,
                    trip_date: r.get(1)?,
                    purpose: r.get(2)?,
                    miles: r.get(3)?,
                    rate_per_mile: parse_dec(&r.get::<_, String>(4)?),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_mileage_log(&self, m: &BizMileageLog) -> Result<()> {
        let id = if m.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { m.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_mileage_logs (id, trip_date, purpose, miles, rate_per_mile)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
               trip_date = excluded.trip_date, purpose = excluded.purpose,
               miles = excluded.miles, rate_per_mile = excluded.rate_per_mile",
            params![id, m.trip_date, m.purpose, m.miles, m.rate_per_mile.to_string()],
        )?;
        Ok(())
    }

    pub fn delete_biz_mileage_log(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_mileage_logs WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── CRM Contacts & Interactions ───────────────────────────────────────────
    pub fn list_biz_contacts(&self) -> Result<Vec<BizContact>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, customer_id, name, role, email, phone FROM biz_contacts ORDER BY name ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizContact {
                    id: r.get(0)?,
                    customer_id: r.get(1)?,
                    name: r.get(2)?,
                    role: r.get(3)?,
                    email: r.get(4)?,
                    phone: r.get(5)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_contact(&self, c: &BizContact) -> Result<()> {
        let id = if c.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { c.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_contacts (id, customer_id, name, role, email, phone)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
               customer_id = excluded.customer_id, name = excluded.name, role = excluded.role,
               email = excluded.email, phone = excluded.phone",
            params![id, c.customer_id, c.name, c.role, c.email, c.phone],
        )?;
        Ok(())
    }

    pub fn delete_biz_contact(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_contacts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_biz_interactions(&self) -> Result<Vec<BizInteraction>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, customer_id, contact_id, channel, summary, follow_up_date, completed FROM biz_interactions ORDER BY follow_up_date ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizInteraction {
                    id: r.get(0)?,
                    customer_id: r.get(1)?,
                    contact_id: r.get(2)?,
                    channel: r.get(3)?,
                    summary: r.get(4)?,
                    follow_up_date: r.get(5)?,
                    completed: r.get::<_, i64>(6)? != 0,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_interaction(&self, i: &BizInteraction) -> Result<()> {
        let id = if i.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { i.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_interactions (id, customer_id, contact_id, channel, summary, follow_up_date, completed)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               customer_id = excluded.customer_id, contact_id = excluded.contact_id, channel = excluded.channel,
               summary = excluded.summary, follow_up_date = excluded.follow_up_date, completed = excluded.completed",
            params![id, i.customer_id, i.contact_id, i.channel, i.summary, i.follow_up_date, if i.completed { 1 } else { 0 }],
        )?;
        Ok(())
    }

    pub fn delete_biz_interaction(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_interactions WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── Catalog Items ─────────────────────────────────────────────────────────
    pub fn list_biz_catalog_items(&self) -> Result<Vec<BizCatalogItem>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, sku, name, unit_price, cogs, taxable, stock_qty FROM biz_catalog_items ORDER BY name ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BizCatalogItem {
                    id: r.get(0)?,
                    sku: r.get(1)?,
                    name: r.get(2)?,
                    unit_price: parse_dec(&r.get::<_, String>(3)?),
                    cogs: parse_dec(&r.get::<_, String>(4)?),
                    taxable: r.get::<_, i64>(5)? != 0,
                    stock_qty: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_biz_catalog_item(&self, c: &BizCatalogItem) -> Result<()> {
        let id = if c.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { c.id.clone() };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO biz_catalog_items (id, sku, name, unit_price, cogs, taxable, stock_qty)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               sku = excluded.sku, name = excluded.name, unit_price = excluded.unit_price,
               cogs = excluded.cogs, taxable = excluded.taxable, stock_qty = excluded.stock_qty",
            params![id, c.sku, c.name, c.unit_price.to_string(), c.cogs.to_string(), if c.taxable { 1 } else { 0 }, c.stock_qty],
        )?;
        Ok(())
    }

    pub fn delete_biz_catalog_item(&self, id: &str) -> Result<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM biz_catalog_items WHERE id = ?1", params![id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biz_ops_crud_roundtrip() {
        let db = Database::open_in_memory().unwrap();

        db.upsert_biz_vendor(&BizVendor {
            id: "v1".into(),
            name: "Cloud Vendor".into(),
            email: "ap@example.com".into(),
            tin_masked: "**-***9999".into(),
            w9_on_file: true,
            is_1099_eligible: true,
            notes: "".into(),
        })
        .unwrap();
        assert_eq!(db.list_biz_vendors().unwrap().len(), 1);

        db.upsert_biz_bill(&BizBill {
            id: "b1".into(),
            vendor_id: "v1".into(),
            bill_number: "INV-100".into(),
            issue_date: "2026-01-01".into(),
            due_date: "2026-01-31".into(),
            amount: Decimal::from(1000),
            paid_amount: Decimal::ZERO,
            status: "unpaid".into(),
            category: "Contractor".into(),
        })
        .unwrap();
        db.record_biz_bill_payment(&BizBillPayment {
            id: "bp1".into(),
            bill_id: "b1".into(),
            payment_date: "2026-01-15".into(),
            amount: Decimal::from(1000),
            method: "ACH".into(),
        })
        .unwrap();
        assert_eq!(db.list_biz_bills().unwrap()[0].status, "paid");

        db.upsert_biz_project(&BizProject {
            id: "p1".into(),
            customer_id: "c1".into(),
            name: "Advisory Retainer".into(),
            billing_type: "hourly".into(),
            hourly_rate: Decimal::from(150),
            retainer_budget: Decimal::from(3000),
            status: "active".into(),
        })
        .unwrap();
        db.upsert_biz_time_entry(&BizTimeEntry {
            id: "te1".into(),
            project_id: "p1".into(),
            entry_date: "2026-01-10".into(),
            hours: 2.5,
            billable: true,
            invoiced: false,
            description: "Architecture review".into(),
        })
        .unwrap();
        assert_eq!(db.list_biz_time_entries().unwrap().len(), 1);

        db.upsert_biz_mileage_log(&BizMileageLog {
            id: "m1".into(),
            trip_date: "2026-01-12".into(),
            purpose: "Client site".into(),
            miles: 42.0,
            rate_per_mile: Decimal::new(70, 2),
        })
        .unwrap();
        assert_eq!(db.list_biz_mileage_logs().unwrap().len(), 1);

        db.upsert_biz_contact(&BizContact {
            id: "ct1".into(),
            customer_id: "c1".into(),
            name: "Jane Doe".into(),
            role: "CFO".into(),
            email: "jane@example.com".into(),
            phone: "555-0100".into(),
        })
        .unwrap();
        db.upsert_biz_interaction(&BizInteraction {
            id: "in1".into(),
            customer_id: "c1".into(),
            contact_id: "ct1".into(),
            channel: "call".into(),
            summary: "Q1 kickoff".into(),
            follow_up_date: "2026-02-01".into(),
            completed: false,
        })
        .unwrap();
        db.upsert_biz_catalog_item(&BizCatalogItem {
            id: "cat1".into(),
            sku: "CONS-HR".into(),
            name: "Consulting Hour".into(),
            unit_price: Decimal::from(200),
            cogs: Decimal::from(50),
            taxable: false,
            stock_qty: 0.0,
        })
        .unwrap();
        assert_eq!(db.list_biz_catalog_items().unwrap().len(), 1);
    }
}
