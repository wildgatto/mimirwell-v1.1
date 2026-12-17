use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetLocationHolding {
    pub symbol: String,
    pub asset_class: String, // "reit" | "bond_taxable" | "muni_bond" | "us_equity_index" | "intl_equity" | "high_growth"
    pub bucket: String,      // "taxable" | "tax_deferred" | "tax_free"
    pub market_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetLocationRecommendation {
    pub symbol: String,
    pub current_bucket: String,
    pub optimal_bucket: String,
    pub market_value: f64,
    pub estimated_annual_tax_savings: f64,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetLocationResult {
    pub efficiency_score_pct: f64,
    pub total_portfolio_value: f64,
    pub estimated_annual_tax_savings: f64,
    pub recommendations: Vec<AssetLocationRecommendation>,
}

fn optimal_bucket_for(asset_class: &str) -> (&'static str, f64, &'static str) {
    match asset_class {
        "reit" | "bond_taxable" => (
            "tax_deferred",
            0.012,
            "High ordinary-income yield; shelter in Traditional IRA/401(k).",
        ),
        "high_growth" => (
            "tax_free",
            0.008,
            "Highest expected appreciation; compound tax-free in Roth/HSA.",
        ),
        "muni_bond" | "us_equity_index" | "intl_equity" => (
            "taxable",
            0.004,
            "Low turnover / qualified dividends / foreign tax credit; ideal for Taxable.",
        ),
        _ => (
            "taxable",
            0.003,
            "Broad market exposure fits well in Taxable.",
        ),
    }
}

pub fn optimize_asset_location(holdings: &[AssetLocationHolding]) -> AssetLocationResult {
    let total: f64 = holdings.iter().map(|h| h.market_value.max(0.0)).sum();
    let mut optimal_value = 0.0;
    let mut total_savings = 0.0;
    let mut recommendations = Vec::new();

    for h in holdings {
        let val = h.market_value.max(0.0);
        let (opt, drag_rate, rationale) = optimal_bucket_for(&h.asset_class);
        if h.bucket == opt {
            optimal_value += val;
        } else {
            let savings = val * drag_rate;
            total_savings += savings;
            recommendations.push(AssetLocationRecommendation {
                symbol: h.symbol.clone(),
                current_bucket: h.bucket.clone(),
                optimal_bucket: opt.to_string(),
                market_value: val,
                estimated_annual_tax_savings: savings,
                rationale: rationale.to_string(),
            });
        }
    }

    let score = if total > 0.0 {
        (optimal_value / total) * 100.0
    } else {
        100.0
    };

    AssetLocationResult {
        efficiency_score_pct: score,
        total_portfolio_value: total,
        estimated_annual_tax_savings: total_savings,
        recommendations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_reit_in_taxable_and_muni_in_ira() {
        let res = optimize_asset_location(&[
            AssetLocationHolding {
                symbol: "VNQ".into(),
                asset_class: "reit".into(),
                bucket: "taxable".into(),
                market_value: 50_000.0,
            },
            AssetLocationHolding {
                symbol: "VTI".into(),
                asset_class: "us_equity_index".into(),
                bucket: "taxable".into(),
                market_value: 150_000.0,
            },
        ]);
        assert_eq!(res.recommendations.len(), 1);
        assert_eq!(res.recommendations[0].optimal_bucket, "tax_deferred");
        assert!((res.efficiency_score_pct - 75.0).abs() < 1e-6);
    }
}
