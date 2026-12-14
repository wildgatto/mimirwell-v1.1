use mimirwell_core::db::Database;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapHolding {
    pub symbol: String,
    pub name: String,
    pub asset_class: String,
    pub tax_bucket: String,
    pub market_value: f64,
    pub cost_basis: f64,
    pub unrealized_gain: f64,
    pub gain_pct: f64,
    pub weight_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalanceOrder {
    pub symbol: String,
    pub asset_class: String,
    pub tax_bucket: String,
    pub action: String,
    pub amount: f64,
    pub estimated_tax_impact: f64,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioXRayResult {
    pub total_value: f64,
    pub total_unrealized_gain: f64,
    pub holdings: Vec<TreemapHolding>,
    pub rebalance_orders: Vec<RebalanceOrder>,
    pub estimated_total_tax_drag: f64,
}

pub fn compute_portfolio_xray(
    holdings_in: &[TreemapHolding],
    target_class_weights_pct: &[(String, f64)],
) -> PortfolioXRayResult {
    let total_value: f64 = holdings_in.iter().map(|h| h.market_value.max(0.0)).sum();
    let total_unrealized_gain: f64 = holdings_in.iter().map(|h| h.unrealized_gain).sum();

    let mut holdings: Vec<TreemapHolding> = holdings_in
        .iter()
        .cloned()
        .map(|mut h| {
            h.weight_pct = if total_value > 0.0 {
                round2((h.market_value / total_value) * 100.0)
            } else {
                0.0
            };
            h
        })
        .collect();
    holdings.sort_by(|a, b| b.market_value.partial_cmp(&a.market_value).unwrap_or(std::cmp::Ordering::Equal));

    // Aggregate current value by asset_class
    let mut class_values: HashMap<String, f64> = HashMap::new();
    for h in &holdings {
        *class_values.entry(h.asset_class.clone()).or_insert(0.0) += h.market_value;
    }

    let mut rebalance_orders = Vec::new();
    let mut estimated_total_tax_drag = 0.0;

    if total_value > 0.0 {
        for (asset_class, target_pct) in target_class_weights_pct {
            let current_val = *class_values.get(asset_class).unwrap_or(&0.0);
            let target_val = total_value * (target_pct / 100.0);
            let diff = target_val - current_val;

            if diff.abs() < 250.0 {
                continue;
            }

            if diff < 0.0 {
                // Need to SELL: prefer TaxFree/TaxDeferred first, then Taxable losses, then lowest gain%
                let mut candidates: Vec<&TreemapHolding> = holdings
                    .iter()
                    .filter(|h| &h.asset_class == asset_class && h.market_value > 0.0)
                    .collect();
                candidates.sort_by(|a, b| {
                    let rank = |bkt: &str, gain: f64| -> (u8, f64) {
                        if bkt == "TaxFree" || bkt == "TaxDeferred" {
                            (0, 0.0)
                        } else if gain < 0.0 {
                            (1, gain)
                        } else {
                            (2, gain)
                        }
                    };
                    let ra = rank(&a.tax_bucket, a.gain_pct);
                    let rb = rank(&b.tax_bucket, b.gain_pct);
                    ra.0.cmp(&rb.0)
                        .then_with(|| ra.1.partial_cmp(&rb.1).unwrap_or(std::cmp::Ordering::Equal))
                });

                let mut remaining_sell = diff.abs();
                for c in candidates {
                    if remaining_sell < 100.0 {
                        break;
                    }
                    let sell_amt = remaining_sell.min(c.market_value);
                    let tax_impact = if c.tax_bucket == "Taxable" && c.unrealized_gain > 0.0 && c.market_value > 0.0 {
                        let gain_ratio = (c.unrealized_gain / c.market_value).clamp(0.0, 1.0);
                        round2(sell_amt * gain_ratio * 0.15)
                    } else {
                        0.0
                    };
                    estimated_total_tax_drag += tax_impact;
                    let rationale = if c.tax_bucket != "Taxable" {
                        format!("Tax-sheltered trim in {} (0% tax drag)", c.tax_bucket)
                    } else if c.unrealized_gain < 0.0 {
                        "Tax-loss harvest trim in Taxable".to_string()
                    } else {
                        "Lowest-gain Taxable trim".to_string()
                    };
                    rebalance_orders.push(RebalanceOrder {
                        symbol: c.symbol.clone(),
                        asset_class: c.asset_class.clone(),
                        tax_bucket: c.tax_bucket.clone(),
                        action: "SELL".to_string(),
                        amount: round2(sell_amt),
                        estimated_tax_impact: tax_impact,
                        rationale,
                    });
                    remaining_sell -= sell_amt;
                }
            } else {
                // Need to BUY: pick largest holding in that class or placeholder ETF
                let target_sym = holdings
                    .iter()
                    .find(|h| &h.asset_class == asset_class)
                    .map(|h| (h.symbol.clone(), h.tax_bucket.clone()))
                    .unwrap_or_else(|| (format!("{}_ETF", asset_class.to_uppercase()), "Taxable".to_string()));
                rebalance_orders.push(RebalanceOrder {
                    symbol: target_sym.0,
                    asset_class: asset_class.clone(),
                    tax_bucket: target_sym.1,
                    action: "BUY".to_string(),
                    amount: round2(diff),
                    estimated_tax_impact: 0.0,
                    rationale: format!("Rebalance underweight {} toward {:.1}% target", asset_class, target_pct),
                });
            }
        }
    }

    PortfolioXRayResult {
        total_value: round2(total_value),
        total_unrealized_gain: round2(total_unrealized_gain),
        holdings,
        rebalance_orders,
        estimated_total_tax_drag: round2(estimated_total_tax_drag),
    }
}

pub fn compute_portfolio_xray_from_db(db: &Database) -> mimirwell_core::Result<PortfolioXRayResult> {
    let mut stmt = db.conn.prepare(
        "SELECT h.symbol, COALESCE(h.name, ''), h.asset_class, COALESCE(a.name, ''),
                CAST(h.quantity AS REAL), CAST(h.cost_basis AS REAL), CAST(h.last_price AS REAL)
         FROM holdings h
         LEFT JOIN accounts a ON h.account_id = a.id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, f64>(4)?,
            r.get::<_, f64>(5)?,
            r.get::<_, Option<f64>>(6)?,
        ))
    })?;
    let mut holdings = Vec::new();
    for row in rows {
        let Ok((symbol, name, asset_class, acc_name, qty, cost, last_price)) = row else {
            continue;
        };
        let price = last_price.unwrap_or_else(|| if qty > 0.0 { cost / qty } else { 0.0 });
        let mkt = qty * price;
        let gain = mkt - cost;
        let gain_pct = if cost > 0.0 { (gain / cost) * 100.0 } else { 0.0 };
        let lower_acc = acc_name.to_lowercase();
        let tax_bucket = if lower_acc.contains("roth") || lower_acc.contains("hsa") {
            "TaxFree".to_string()
        } else if lower_acc.contains("401k") || lower_acc.contains("ira") || lower_acc.contains("trad") {
            "TaxDeferred".to_string()
        } else {
            "Taxable".to_string()
        };
        holdings.push(TreemapHolding {
            symbol,
            name,
            asset_class,
            tax_bucket,
            market_value: round2(mkt),
            cost_basis: round2(cost),
            unrealized_gain: round2(gain),
            gain_pct: round2(gain_pct),
            weight_pct: 0.0,
        });
    }

    let targets = vec![
        ("US Equity".to_string(), 55.0),
        ("Intl Equity".to_string(), 20.0),
        ("Fixed Income".to_string(), 15.0),
        ("Cash".to_string(), 10.0),
    ];
    Ok(compute_portfolio_xray(&holdings, &targets))
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xray_prefers_tax_sheltered_sells_first() {
        let holdings = vec![
            TreemapHolding {
                symbol: "VTI".into(),
                name: "Vanguard Total Stock".into(),
                asset_class: "US Equity".into(),
                tax_bucket: "Taxable".into(),
                market_value: 80_000.0,
                cost_basis: 40_000.0,
                unrealized_gain: 40_000.0,
                gain_pct: 100.0,
                weight_pct: 0.0,
            },
            TreemapHolding {
                symbol: "FXAIX".into(),
                name: "Fidelity 500".into(),
                asset_class: "US Equity".into(),
                tax_bucket: "TaxDeferred".into(),
                market_value: 20_000.0,
                cost_basis: 15_000.0,
                unrealized_gain: 5_000.0,
                gain_pct: 33.3,
                weight_pct: 0.0,
            },
        ];
        let targets = vec![("US Equity".to_string(), 85.0), ("Fixed Income".to_string(), 15.0)];
        let res = compute_portfolio_xray(&holdings, &targets);
        assert_eq!(res.total_value, 100_000.0);
        let sell = res.rebalance_orders.iter().find(|o| o.action == "SELL").unwrap();
        assert_eq!(sell.symbol, "FXAIX");
        assert_eq!(sell.estimated_tax_impact, 0.0);
    }
}
