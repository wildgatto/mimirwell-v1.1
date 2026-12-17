use mimirwell_core::{Database, TaxBucket};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DividendReinvestmentEntry {
    pub ticker: String,
    pub asset_class: String,
    pub market_value: Decimal,
    pub yield_pct: f64,
    pub annual_dividend: Decimal,
    pub frequency: String,
    pub drip_enabled: bool,
    pub est_reinvested_shares: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationCell {
    pub asset_a: String,
    pub asset_b: String,
    pub correlation: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlhAlert {
    pub ticker: String,
    pub account_name: String,
    pub unrealized_loss: Decimal,
    pub est_tax_savings: Decimal,
    pub wash_sale_risk: bool,
    pub suggested_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedPortfolioAnalytics {
    pub dividend_schedule: Vec<DividendReinvestmentEntry>,
    pub total_annual_dividends: Decimal,
    pub correlation_assets: Vec<String>,
    pub correlation_matrix: Vec<CorrelationCell>,
    pub tlh_alerts: Vec<TlhAlert>,
}

fn asset_correlation(a_class: &str, a_sector: &str, b_class: &str, b_sector: &str) -> f64 {
    let ac = a_class.to_ascii_lowercase();
    let bc = b_class.to_ascii_lowercase();
    let as_ = a_sector.to_ascii_lowercase();
    let bs = b_sector.to_ascii_lowercase();

    if ac == bc && !as_.is_empty() && as_ == bs {
        0.78
    } else if ac == bc {
        0.54
    } else if (ac.contains("bond") || ac.contains("fixed")) && (bc.contains("equity") || bc.contains("stock") || bc.contains("etf"))
        || (bc.contains("bond") || bc.contains("fixed")) && (ac.contains("equity") || ac.contains("stock") || ac.contains("etf"))
    {
        -0.18
    } else if ac.contains("private") || bc.contains("private") || ac.contains("alt") || bc.contains("alt") {
        0.24
    } else {
        0.35
    }
}

fn empirical_pearson_correlation(db: &Database, sym_a: &str, sym_b: &str) -> Option<f64> {
    let hist_a = db.list_ticker_price_history(sym_a, 120).ok()?;
    let hist_b = db.list_ticker_price_history(sym_b, 120).ok()?;
    if hist_a.len() < 30 || hist_b.len() < 30 {
        return None;
    }
    let map_a: std::collections::HashMap<String, f64> = hist_a
        .iter()
        .filter_map(|p| p.price.to_string().parse::<f64>().ok().map(|v| (p.as_of_date.clone(), v)))
        .collect();
    let pairs: Vec<(f64, f64)> = hist_b
        .iter()
        .filter_map(|p| {
            let vb = p.price.to_string().parse::<f64>().ok()?;
            let va = *map_a.get(&p.as_of_date)?;
            Some((p.as_of_date.clone(), va, vb))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|(_, va, vb)| (va, vb))
        .collect();
    if pairs.len() < 20 {
        return None;
    }
    // Compute simple returns from consecutive aligned closes
    let mut rets_a = Vec::with_capacity(pairs.len() - 1);
    let mut rets_b = Vec::with_capacity(pairs.len() - 1);
    for w in pairs.windows(2) {
        if w[0].0 > 0.0 && w[0].1 > 0.0 {
            rets_a.push((w[1].0 - w[0].0) / w[0].0);
            rets_b.push((w[1].1 - w[0].1) / w[0].1);
        }
    }
    let n = rets_a.len() as f64;
    if n < 10.0 {
        return None;
    }
    let mean_a = rets_a.iter().sum::<f64>() / n;
    let mean_b = rets_b.iter().sum::<f64>() / n;
    let mut cov = 0.0;
    let mut var_a = 0.0;
    let mut var_b = 0.0;
    for (ra, rb) in rets_a.iter().zip(rets_b.iter()) {
        let da = ra - mean_a;
        let db_v = rb - mean_b;
        cov += da * db_v;
        var_a += da * da;
        var_b += db_v * db_v;
    }
    let denom = (var_a * var_b).sqrt();
    if denom <= 1e-12 {
        return None;
    }
    Some((cov / denom).clamp(-1.0, 1.0))
}

pub fn compute_advanced_portfolio_analytics(db: &Database) -> Result<AdvancedPortfolioAnalytics, String> {
    let holdings = db.list_holdings().map_err(|e| e.to_string())?;

    let mut dividend_schedule = Vec::new();
    let mut total_annual_dividends = Decimal::ZERO;

    let mut sheltered_tickers: HashSet<String> = HashSet::new();
    for h in &holdings {
        if matches!(h.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa) {
            sheltered_tickers.insert(h.ticker.trim().to_ascii_uppercase());
        }
    }

    let mut unique_assets: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut tlh_alerts = Vec::new();

    for h in &holdings {
        let ticker_upper = h.ticker.trim().to_ascii_uppercase();
        unique_assets
            .entry(ticker_upper.clone())
            .or_insert_with(|| (h.asset_class.clone(), h.sector.clone()));

        if h.dividend_yield_pct > 0.0 && h.market_value > Decimal::ZERO {
            let yield_dec = Decimal::from_f64_retain(h.dividend_yield_pct / 100.0).unwrap_or(Decimal::ZERO);
            let annual_div = (h.market_value * yield_dec).round_dp(2);
            total_annual_dividends += annual_div;
            let est_shares = if h.current_price > Decimal::ZERO {
                (annual_div / h.current_price).round_dp(4)
            } else {
                Decimal::ZERO
            };
            let freq = if h.asset_class.to_ascii_lowercase().contains("bond") {
                "Monthly"
            } else {
                "Quarterly"
            };
            dividend_schedule.push(DividendReinvestmentEntry {
                ticker: ticker_upper.clone(),
                asset_class: h.asset_class.clone(),
                market_value: h.market_value,
                yield_pct: h.dividend_yield_pct,
                annual_dividend: annual_div,
                frequency: freq.to_string(),
                drip_enabled: true,
                est_reinvested_shares: est_shares,
            });
        }

        if h.tax_bucket == TaxBucket::Taxable && h.unrealized_gain < Decimal::from(-500) {
            let loss = h.unrealized_gain.abs();
            let est_tax_savings = (loss * Decimal::new(24, 2)).round_dp(2);
            let wash_risk = sheltered_tickers.contains(&ticker_upper);
            let action = if wash_risk {
                format!("Avoid 30-day wash sale: {} is also held in a tax-sheltered account.", ticker_upper)
            } else {
                format!("Harvest ${} loss in {}; replace with a non-identical peer ETF.", loss, ticker_upper)
            };
            tlh_alerts.push(TlhAlert {
                ticker: ticker_upper,
                account_name: h.account_name.clone(),
                unrealized_loss: loss,
                est_tax_savings,
                wash_sale_risk: wash_risk,
                suggested_action: action,
            });
        }
    }

    dividend_schedule.sort_by(|a, b| b.annual_dividend.cmp(&a.annual_dividend));
    tlh_alerts.sort_by(|a, b| b.unrealized_loss.cmp(&a.unrealized_loss));

    let correlation_assets: Vec<String> = unique_assets.keys().take(8).cloned().collect();
    let mut correlation_matrix = Vec::new();
    for a in &correlation_assets {
        for b in &correlation_assets {
            let corr = if a == b {
                1.0
            } else if let Some(emp) = empirical_pearson_correlation(db, a, b) {
                (emp * 100.0).round() / 100.0
            } else {
                let (ac, as_) = &unique_assets[a];
                let (bc, bs) = &unique_assets[b];
                asset_correlation(ac, as_, bc, bs)
            };
            correlation_matrix.push(CorrelationCell {
                asset_a: a.clone(),
                asset_b: b.clone(),
                correlation: corr,
            });
        }
    }

    Ok(AdvancedPortfolioAnalytics {
        dividend_schedule,
        total_annual_dividends,
        correlation_assets,
        correlation_matrix,
        tlh_alerts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_analytics_offline_on_empty_db() {
        let db = Database::open_in_memory().unwrap();
        let res = compute_advanced_portfolio_analytics(&db).unwrap();
        assert_eq!(res.total_annual_dividends, Decimal::ZERO);
        assert!(res.dividend_schedule.is_empty());
        assert!(res.tlh_alerts.is_empty());
    }
}
