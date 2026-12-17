use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeInput {
    pub category: String,
    pub rollover_prev: f64,
    pub funded_this_month: f64,
    pub spent_this_month: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeRow {
    pub category: String,
    pub rollover_prev: f64,
    pub funded_this_month: f64,
    pub spent_this_month: f64,
    pub available_balance: f64,
    pub is_overspent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZeroBasedBudgetResult {
    pub monthly_income: f64,
    pub total_funded: f64,
    pub ready_to_assign: f64,
    pub total_available_rollover: f64,
    pub overspent_count: usize,
    pub envelopes: Vec<EnvelopeRow>,
}

pub fn compute_zero_based_envelopes(
    monthly_income: f64,
    items: &[EnvelopeInput],
) -> ZeroBasedBudgetResult {
    let mut total_funded = 0.0;
    let mut total_available = 0.0;
    let mut overspent_count = 0;

    let envelopes = items
        .iter()
        .map(|e| {
            let funded = e.funded_this_month.max(0.0);
            let spent = e.spent_this_month.max(0.0);
            let avail = e.rollover_prev + funded - spent;
            let is_over = avail < 0.0;
            if is_over {
                overspent_count += 1;
            }
            total_funded += funded;
            total_available += avail;
            EnvelopeRow {
                category: e.category.clone(),
                rollover_prev: e.rollover_prev,
                funded_this_month: funded,
                spent_this_month: spent,
                available_balance: avail,
                is_overspent: is_over,
            }
        })
        .collect();

    ZeroBasedBudgetResult {
        monthly_income,
        total_funded,
        ready_to_assign: monthly_income - total_funded,
        total_available_rollover: total_available,
        overspent_count,
        envelopes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_rollover_and_ready_to_assign() {
        let res = compute_zero_based_envelopes(
            8_000.0,
            &[
                EnvelopeInput {
                    category: "Groceries".into(),
                    rollover_prev: 120.0,
                    funded_this_month: 800.0,
                    spent_this_month: 650.0,
                },
                EnvelopeInput {
                    category: "Travel".into(),
                    rollover_prev: 1_000.0,
                    funded_this_month: 500.0,
                    spent_this_month: 0.0,
                },
            ],
        );
        assert!((res.ready_to_assign - 6_700.0).abs() < 1e-6);
        assert!((res.envelopes[0].available_balance - 270.0).abs() < 1e-6);
    }
}
