use mimirwell_core::{Database, TaxBucket};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QsbsPositionRow {
    pub ticker: String,
    pub account_name: String,
    pub market_value: Decimal,
    pub cost_basis: Decimal,
    pub potential_sec1202_exclusion: Decimal,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossAccountWashSaleRow {
    pub ticker: String,
    pub taxable_account: String,
    pub sheltered_account: String,
    pub unrealized_loss: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QsbsAndWashSaleSummary {
    pub qsbs_positions: Vec<QsbsPositionRow>,
    pub cross_account_wash_risks: Vec<CrossAccountWashSaleRow>,
}

pub fn compute_qsbs_and_wash_sale_summary(db: &Database) -> Result<QsbsAndWashSaleSummary, String> {
    let holdings = db.list_holdings().map_err(|e| e.to_string())?;
    let mut qsbs_positions = Vec::new();
    let mut sheltered_by_ticker: Vec<(String, String)> = Vec::new();

    for h in &holdings {
        let t = h.ticker.trim().to_ascii_uppercase();
        if matches!(h.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa) {
            sheltered_by_ticker.push((t.clone(), h.account_name.clone()));
        }
        let ac = h.asset_class.to_ascii_lowercase();
        if ac.contains("private") || ac.contains("qsbs") || ac.contains("venture") {
            let gain = (h.market_value - h.cost_basis).max(Decimal::ZERO);
            let exclusion = gain.min(Decimal::from(10_000_000).max(h.cost_basis * Decimal::from(10)));
            qsbs_positions.push(QsbsPositionRow {
                ticker: t,
                account_name: h.account_name.clone(),
                market_value: h.market_value,
                cost_basis: h.cost_basis,
                potential_sec1202_exclusion: exclusion.round_dp(2),
                status: "Track 5-Yr Holding Period".to_string(),
            });
        }
    }

    let mut seen = HashSet::new();
    let mut cross_account_wash_risks = Vec::new();
    for h in &holdings {
        if h.tax_bucket == TaxBucket::Taxable && h.unrealized_gain < Decimal::ZERO {
            let t = h.ticker.trim().to_ascii_uppercase();
            for (st, sacct) in &sheltered_by_ticker {
                if st == &t && seen.insert((t.clone(), h.account_name.clone(), sacct.clone())) {
                    cross_account_wash_risks.push(CrossAccountWashSaleRow {
                        ticker: t.clone(),
                        taxable_account: h.account_name.clone(),
                        sheltered_account: sacct.clone(),
                        unrealized_loss: h.unrealized_gain.abs(),
                    });
                }
            }
        }
    }

    Ok(QsbsAndWashSaleSummary {
        qsbs_positions,
        cross_account_wash_risks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qsbs_and_wash_sale_runs_offline() {
        let db = Database::open_in_memory().unwrap();
        let res = compute_qsbs_and_wash_sale_summary(&db).unwrap();
        assert!(res.qsbs_positions.is_empty());
        assert!(res.cross_account_wash_risks.is_empty());
    }
}
