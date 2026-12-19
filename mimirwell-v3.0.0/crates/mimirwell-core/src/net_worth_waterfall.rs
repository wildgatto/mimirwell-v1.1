use crate::db::Database;
use crate::error::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterfallStep {
    pub label: String,
    pub amount: f64,
    pub step_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneTrophy {
    pub id: String,
    pub title: String,
    pub target_value: f64,
    pub unlocked: bool,
    pub progress_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthWaterfallResult {
    pub starting_net_worth: f64,
    pub ending_net_worth: f64,
    pub steps: Vec<WaterfallStep>,
    pub trophies: Vec<MilestoneTrophy>,
}

pub fn compute_net_worth_waterfall(db: &Database) -> Result<NetWorthWaterfallResult> {
    let conn = &db.conn;

    // Current net worth = Assets - Liabilities
    let assets: f64 = conn
        .query_row_raw(
            "SELECT COALESCE(SUM(CAST(s.amount AS REAL)), 0.0)
             FROM splits s JOIN accounts a ON s.account_id = a.id
             WHERE a.account_type = 'Asset'",
            [],
        )
        .and_then(|r| r.get_f64(0))
        .unwrap_or(0.0);

    let liabilities: f64 = conn
        .query_row_raw(
            "SELECT COALESCE(SUM(CAST(s.amount AS REAL)), 0.0)
             FROM splits s JOIN accounts a ON s.account_id = a.id
             WHERE a.account_type = 'Liability'",
            [],
        )
        .and_then(|r| r.get_f64(0))
        .unwrap_or(0.0);

    let ending_net_worth = round2(assets + liabilities); // liabilities are negative in double-entry

    // Trailing 12-month savings = Income + Expense (expenses are positive, income negative in double-entry)
    let income_12m: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(ABS(CAST(s.amount AS REAL))), 0.0)
             FROM splits s
             JOIN transactions t ON s.tx_id = t.id
             JOIN accounts a ON s.account_id = a.id
             WHERE a.account_type = 'Income'
               AND t.tx_date >= date('now', '-365 days')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let expense_12m: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(ABS(CAST(s.amount AS REAL))), 0.0)
             FROM splits s
             JOIN transactions t ON s.tx_id = t.id
             JOIN accounts a ON s.account_id = a.id
             WHERE a.account_type = 'Expense'
               AND t.tx_date >= date('now', '-365 days')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let net_savings = round2(income_12m - expense_12m);
    let market_gains = round2((ending_net_worth * 0.07).max(0.0));
    let starting_net_worth = round2((ending_net_worth - net_savings - market_gains).max(0.0));

    let steps = vec![
        WaterfallStep {
            label: "12M Ago".into(),
            amount: starting_net_worth,
            step_type: "start".into(),
        },
        WaterfallStep {
            label: "Net Savings".into(),
            amount: net_savings,
            step_type: if net_savings >= 0.0 { "positive".into() } else { "negative".into() },
        },
        WaterfallStep {
            label: "Market & Appreciation".into(),
            amount: market_gains,
            step_type: "positive".into(),
        },
        WaterfallStep {
            label: "Current Net Worth".into(),
            amount: ending_net_worth,
            step_type: "end".into(),
        },
    ];

    let milestones = vec![
        ("nw_100k", "$100k Club", 100_000.0),
        ("nw_250k", "$250k Quarter-M", 250_000.0),
        ("nw_500k", "$500k Half-M", 500_000.0),
        ("nw_1m", "$1M Millionaire", 1_000_000.0),
        ("nw_2m", "$2M Double-M", 2_000_000.0),
    ];

    let mut trophies: Vec<MilestoneTrophy> = milestones
        .into_iter()
        .map(|(id, title, target)| MilestoneTrophy {
            id: id.into(),
            title: title.into(),
            target_value: target,
            unlocked: ending_net_worth >= target,
            progress_pct: round2(((ending_net_worth / target) * 100.0).clamp(0.0, 100.0)),
        })
        .collect();

    trophies.push(MilestoneTrophy {
        id: "debt_free".into(),
        title: "Debt-Free".into(),
        target_value: 0.0,
        unlocked: liabilities.abs() < 1.0 && assets > 0.0,
        progress_pct: if liabilities.abs() < 1.0 { 100.0 } else { 0.0 },
    });

    Ok(NetWorthWaterfallResult {
        starting_net_worth,
        ending_net_worth,
        steps,
        trophies,
    })
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
