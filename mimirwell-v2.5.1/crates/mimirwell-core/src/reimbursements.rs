use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReimbursableExpense {
    pub id: String,
    pub description: String,
    pub gross_amount: f64,
    pub reimbursed_amount: f64,
    pub counterparty: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReimbursementSummary {
    pub total_gross: f64,
    pub total_reimbursed: f64,
    pub total_pending: f64,
    pub net_out_of_pocket: f64,
    pub settled_count: usize,
    pub pending_count: usize,
}

pub fn summarize_reimbursements(items: &[ReimbursableExpense]) -> ReimbursementSummary {
    let mut total_gross = 0.0;
    let mut total_reimbursed = 0.0;
    let mut settled_count = 0;
    let mut pending_count = 0;

    for item in items {
        let g = item.gross_amount.max(0.0);
        let r = item.reimbursed_amount.max(0.0).min(g);
        total_gross += g;
        total_reimbursed += r;
        if (g - r).abs() <= 0.01 {
            settled_count += 1;
        } else {
            pending_count += 1;
        }
    }

    let pending = (total_gross - total_reimbursed).max(0.0);
    ReimbursementSummary {
        total_gross,
        total_reimbursed,
        total_pending: pending,
        net_out_of_pocket: pending,
        settled_count,
        pending_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_pending_and_settled_reimbursements() {
        let res = summarize_reimbursements(&[
            ReimbursableExpense {
                id: "1".into(),
                description: "Team Dinner".into(),
                gross_amount: 240.0,
                reimbursed_amount: 240.0,
                counterparty: "Employer".into(),
            },
            ReimbursableExpense {
                id: "2".into(),
                description: "Group Trip".into(),
                gross_amount: 500.0,
                reimbursed_amount: 250.0,
                counterparty: "Friends".into(),
            },
        ]);
        assert!((res.total_pending - 250.0).abs() < 1e-6);
        assert_eq!(res.settled_count, 1);
        assert_eq!(res.pending_count, 1);
    }
}
