use crate::db::Database;
use crate::error::Result;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionVampire {
    pub merchant: String,
    pub monthly_cost: f64,
    pub annual_cost: f64,
    pub occurrences: usize,
    pub price_hike_pct: Option<f64>,
    pub flag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowRadarResult {
    pub liquid_cash: f64,
    pub monthly_current_burn: f64,
    pub monthly_lean_burn: f64,
    pub runway_months_current: f64,
    pub runway_months_lean: f64,
    pub no_spend_streak_days: u32,
    pub total_monthly_subscriptions: f64,
    pub total_annual_subscriptions: f64,
    pub vampires: Vec<SubscriptionVampire>,
}

pub fn compute_cashflow_radar(db: &Database) -> Result<CashFlowRadarResult> {
    let conn = &db.conn;

    // 1. Liquid cash from checking/savings/cash Asset accounts
    let mut stmt = conn.prepare(
        "SELECT COALESCE(SUM(CAST(s.amount AS REAL)), 0.0)
         FROM splits s
         JOIN accounts a ON s.account_id = a.id
         WHERE a.account_type = 'Asset'
           AND (LOWER(a.name) LIKE '%checking%' OR LOWER(a.name) LIKE '%savings%' OR LOWER(a.name) LIKE '%cash%')",
    )?;
    let liquid_cash: f64 = stmt.query_row([], |r| r.get::<_, f64>(0)).unwrap_or(0.0).max(0.0);

    // 2. Trailing 180-day expense splits
    let cutoff = (Utc::now().date_naive() - chrono::Duration::days(180))
        .format("%Y-%m-%d")
        .to_string();
    let mut exp_stmt = conn.prepare(
        "SELECT t.tx_date, t.description, CAST(s.amount AS REAL) as amt
         FROM splits s
         JOIN transactions t ON s.tx_id = t.id
         JOIN accounts a ON s.account_id = a.id
         WHERE a.account_type = 'Expense'
           AND t.tx_date >= ?1
         ORDER BY t.tx_date ASC",
    )?;

    let mut total_expense = 0.0;
    let mut spend_dates: Vec<NaiveDate> = Vec::new();
    let mut by_merchant: HashMap<String, Vec<(String, f64)>> = HashMap::new();

    let rows = exp_stmt.query_map([&cutoff], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, f64>(2)?,
        ))
    })?;

    for row in rows {
        let Ok((date_str, desc, amt)) = row else { continue; };
        if amt <= 0.0 {
            continue;
        }
        total_expense += amt;
        if let Ok(d) = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
            spend_dates.push(d);
        }
        let key = normalize_merchant(&desc);
        if !key.is_empty() {
            by_merchant.entry(key).or_default().push((date_str, amt));
        }
    }

    let monthly_current_burn = round2((total_expense / 6.0).max(0.0));
    let monthly_lean_burn = round2(monthly_current_burn * 0.75);
    let runway_months_current = if monthly_current_burn > 0.0 {
        round2(liquid_cash / monthly_current_burn)
    } else {
        0.0
    };
    let runway_months_lean = if monthly_lean_burn > 0.0 {
        round2(liquid_cash / monthly_lean_burn)
    } else {
        0.0
    };

    // No-spend streak: days since last expense transaction
    let today = Utc::now().date_naive();
    let no_spend_streak_days = spend_dates
        .iter()
        .max()
        .map(|last| (today - *last).num_days().max(0) as u32)
        .unwrap_or(0);

    // Detect recurring subscriptions (2+ occurrences, <= $500 each)
    let mut vampires = Vec::new();
    for (merchant, charges) in by_merchant {
        if charges.len() < 2 {
            continue;
        }
        let avg = charges.iter().map(|c| c.1).sum::<f64>() / charges.len() as f64;
        if avg > 500.0 {
            continue;
        }
        let first = charges.first().map(|c| c.1).unwrap_or(avg);
        let last = charges.last().map(|c| c.1).unwrap_or(avg);
        let hike = if first > 0.0 && last > first * 1.05 {
            Some(round2(((last - first) / first) * 100.0))
        } else {
            None
        };
        let flag = if hike.is_some() {
            "Price Hike".to_string()
        } else if charges.len() >= 6 {
            "Frequent / Duplicate".to_string()
        } else {
            "Recurring".to_string()
        };
        vampires.push(SubscriptionVampire {
            merchant,
            monthly_cost: round2(last),
            annual_cost: round2(last * 12.0),
            occurrences: charges.len(),
            price_hike_pct: hike,
            flag,
        });
    }
    vampires.sort_by(|a, b| b.annual_cost.partial_cmp(&a.annual_cost).unwrap_or(std::cmp::Ordering::Equal));

    let total_monthly_subscriptions: f64 = round2(vampires.iter().map(|v| v.monthly_cost).sum());
    let total_annual_subscriptions: f64 = round2(vampires.iter().map(|v| v.annual_cost).sum());

    Ok(CashFlowRadarResult {
        liquid_cash: round2(liquid_cash),
        monthly_current_burn,
        monthly_lean_burn,
        runway_months_current,
        runway_months_lean,
        no_spend_streak_days,
        total_monthly_subscriptions,
        total_annual_subscriptions,
        vampires,
    })
}

fn normalize_merchant(desc: &str) -> String {
    desc.split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
