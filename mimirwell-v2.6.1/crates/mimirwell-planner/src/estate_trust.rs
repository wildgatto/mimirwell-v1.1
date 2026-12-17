use mimirwell_core::{AccountType, Database};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustModelRow {
    pub trust_name: String,
    pub trust_type: String,
    pub initial_principal: Decimal,
    pub annual_distribution_pct: f64,
    pub projected_10yr_value: Decimal,
    pub projected_annual_distribution: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeneficiaryMapRow {
    pub account_name: String,
    pub tax_bucket: String,
    pub beneficiary: String,
    pub estimated_value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstateTrustSummary {
    pub total_gross_estate: Decimal,
    pub federal_exemption: Decimal,
    pub taxable_estate: Decimal,
    pub estimated_estate_tax: Decimal,
    pub trust_models: Vec<TrustModelRow>,
    pub beneficiary_map: Vec<BeneficiaryMapRow>,
}

pub fn compute_estate_trust_summary(db: &Database) -> Result<EstateTrustSummary, String> {
    let accounts = db.list_accounts().map_err(|e| e.to_string())?;
    let holdings = db.list_holdings().map_err(|e| e.to_string())?;

    let mut total_gross_estate = Decimal::ZERO;
    let mut beneficiary_map = Vec::new();

    for a in &accounts {
        if a.account_type == AccountType::Asset && !a.hidden && !a.closed {
            let acct_val: Decimal = holdings
                .iter()
                .filter(|h| h.account_id == a.id)
                .map(|h| h.market_value)
                .sum();
            if acct_val > Decimal::ZERO {
                total_gross_estate += acct_val;
                beneficiary_map.push(BeneficiaryMapRow {
                    account_name: a.name.clone(),
                    tax_bucket: a.tax_bucket.as_str().to_string(),
                    beneficiary: if a.beneficiary.trim().is_empty() {
                        "Unassigned".to_string()
                    } else {
                        a.beneficiary.clone()
                    },
                    estimated_value: acct_val,
                });
            }
        }
    }

    let federal_exemption = Decimal::from(13_610_000);
    let taxable_estate = (total_gross_estate - federal_exemption).max(Decimal::ZERO);
    let estimated_estate_tax = (taxable_estate * Decimal::new(40, 2)).round_dp(2);

    let principal = (total_gross_estate * Decimal::new(25, 2)).round_dp(2);
    let trust_models = vec![
        TrustModelRow {
            trust_name: "Family Spendthrift Trust".to_string(),
            trust_type: "Spendthrift".to_string(),
            initial_principal: principal,
            annual_distribution_pct: 4.0,
            projected_10yr_value: (principal * Decimal::new(134, 2)).round_dp(2),
            projected_annual_distribution: (principal * Decimal::new(4, 2)).round_dp(2),
        },
        TrustModelRow {
            trust_name: "Legacy Dynasty Trust".to_string(),
            trust_type: "Dynasty".to_string(),
            initial_principal: principal,
            annual_distribution_pct: 3.0,
            projected_10yr_value: (principal * Decimal::new(148, 2)).round_dp(2),
            projected_annual_distribution: (principal * Decimal::new(3, 2)).round_dp(2),
        },
    ];

    Ok(EstateTrustSummary {
        total_gross_estate,
        federal_exemption,
        taxable_estate,
        estimated_estate_tax,
        trust_models,
        beneficiary_map,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estate_trust_runs_offline() {
        let db = Database::open_in_memory().unwrap();
        let res = compute_estate_trust_summary(&db).unwrap();
        assert_eq!(res.total_gross_estate, Decimal::ZERO);
        assert_eq!(res.trust_models.len(), 2);
    }
}
