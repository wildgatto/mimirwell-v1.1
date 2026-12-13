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
}
