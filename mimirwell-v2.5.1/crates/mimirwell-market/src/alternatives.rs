use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeAssetInput {
    pub name: String,
    pub asset_type: String, // "pe" | "vc" | "syndication" | "angel" | "private_credit"
    pub commitment: f64,
    pub called_capital: f64,
    pub distributions: f64,
    pub current_nav: f64,
    pub k1_status: String, // "pending" | "received" | "filed"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeAssetMetrics {
    pub name: String,
    pub asset_type: String,
    pub commitment: f64,
    pub called_capital: f64,
    pub unfunded_commitment: f64,
    pub distributions: f64,
    pub current_nav: f64,
    pub dpi: f64,
    pub rvpi: f64,
    pub tvpi: f64,
    pub k1_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativesSummary {
    pub total_commitment: f64,
    pub total_called: f64,
    pub total_unfunded: f64,
    pub total_distributions: f64,
    pub total_nav: f64,
    pub portfolio_tvpi: f64,
    pub portfolio_dpi: f64,
    pub pending_k1_count: usize,
    pub assets: Vec<AlternativeAssetMetrics>,
}

pub fn analyze_alternative_assets(items: &[AlternativeAssetInput]) -> AlternativesSummary {
    let mut total_commitment = 0.0;
    let mut total_called = 0.0;
    let mut total_distributions = 0.0;
    let mut total_nav = 0.0;
    let mut pending_k1_count = 0;

    let assets = items
        .iter()
        .map(|a| {
            let comm = a.commitment.max(0.0);
            let called = a.called_capital.max(0.0);
            let unfunded = (comm - called).max(0.0);
            let dist = a.distributions.max(0.0);
            let nav = a.current_nav.max(0.0);
            let dpi = if called > 0.0 { dist / called } else { 0.0 };
            let rvpi = if called > 0.0 { nav / called } else { 0.0 };
            let tvpi = dpi + rvpi;

            total_commitment += comm;
            total_called += called;
            total_distributions += dist;
            total_nav += nav;
            if a.k1_status.eq_ignore_ascii_case("pending") {
                pending_k1_count += 1;
            }

            AlternativeAssetMetrics {
                name: a.name.clone(),
                asset_type: a.asset_type.clone(),
                commitment: comm,
                called_capital: called,
                unfunded_commitment: unfunded,
                distributions: dist,
                current_nav: nav,
                dpi,
                rvpi,
                tvpi,
                k1_status: a.k1_status.clone(),
            }
        })
        .collect();

    let portfolio_dpi = if total_called > 0.0 {
        total_distributions / total_called
    } else {
        0.0
    };
    let portfolio_tvpi = if total_called > 0.0 {
        (total_distributions + total_nav) / total_called
    } else {
        0.0
    };

    AlternativesSummary {
        total_commitment,
        total_called,
        total_unfunded: (total_commitment - total_called).max(0.0),
        total_distributions,
        total_nav,
        portfolio_tvpi,
        portfolio_dpi,
        pending_k1_count,
        assets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_tvpi_and_unfunded() {
        let res = analyze_alternative_assets(&[AlternativeAssetInput {
            name: "Fund IV".into(),
            asset_type: "pe".into(),
            commitment: 100_000.0,
            called_capital: 60_000.0,
            distributions: 18_000.0,
            current_nav: 72_000.0,
            k1_status: "pending".into(),
        }]);
        assert!((res.total_unfunded - 40_000.0).abs() < 1e-6);
        assert!((res.portfolio_tvpi - 1.5).abs() < 1e-6);
        assert_eq!(res.pending_k1_count, 1);
    }
}
