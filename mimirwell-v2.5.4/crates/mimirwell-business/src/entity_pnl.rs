use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityWorkspaceRow {
    pub entity_name: String,
    pub entity_type: String,
    pub gross_revenue: Decimal,
    pub deductible_expenses: Decimal,
    pub net_profit: Decimal,
    pub solo_401k_max_employer: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityPnlSummary {
    pub entities: Vec<EntityWorkspaceRow>,
    pub consolidated_net_profit: Decimal,
    pub total_solo_401k_headroom: Decimal,
}

pub fn compute_entity_pnl_summary(
    gross_1099_revenue: Decimal,
    deductible_expenses: Decimal,
) -> EntityPnlSummary {
    let net_profit = (gross_1099_revenue - deductible_expenses).max(Decimal::ZERO).round_dp(2);
    let solo_401k_max_employer = (net_profit * Decimal::new(20, 2)).min(Decimal::from(46_000)).round_dp(2);

    let entities = vec![
        EntityWorkspaceRow {
            entity_name: "Primary Consulting LLC".to_string(),
            entity_type: "Single-Member LLC / 1099-NEC".to_string(),
            gross_revenue: gross_1099_revenue,
            deductible_expenses,
            net_profit,
            solo_401k_max_employer,
        },
        EntityWorkspaceRow {
            entity_name: "Personal Household".to_string(),
            entity_type: "Personal".to_string(),
            gross_revenue: Decimal::ZERO,
            deductible_expenses: Decimal::ZERO,
            net_profit: Decimal::ZERO,
            solo_401k_max_employer: Decimal::ZERO,
        },
    ];

    EntityPnlSummary {
        entities,
        consolidated_net_profit: net_profit,
        total_solo_401k_headroom: solo_401k_max_employer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_solopreneur_pnl() {
        let res = compute_entity_pnl_summary(Decimal::from(150_000), Decimal::from(25_000));
        assert_eq!(res.consolidated_net_profit, Decimal::from(125_000));
        assert_eq!(res.total_solo_401k_headroom, Decimal::from(25_000));
    }
}
