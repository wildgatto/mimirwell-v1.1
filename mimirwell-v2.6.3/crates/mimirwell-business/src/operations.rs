use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApAgingSummary {
    pub bucket_0_30: Decimal,
    pub bucket_31_60: Decimal,
    pub bucket_61_90: Decimal,
    pub bucket_90_plus: Decimal,
    pub total_ap: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nec1099Alert {
    pub vendor_name: String,
    pub ytd_paid: Decimal,
    pub w9_on_file: bool,
    pub requires_1099_nec: bool,
    pub alert_reason: String,
}

pub fn evaluate_1099_nec_alerts(vendors: &[(String, Decimal, bool, bool)]) -> Vec<Nec1099Alert> {
    let threshold = Decimal::from(600);
    vendors
        .iter()
        .filter(|(_, _, _, eligible)| *eligible)
        .map(|(name, ytd, w9, _)| {
            let requires = *ytd >= threshold;
            let alert_reason = if requires && !*w9 {
                "Exceeds $600 threshold — MISSING W-9".to_string()
            } else if requires {
                "1099-NEC required at year-end".to_string()
            } else {
                "Below $600 threshold".to_string()
            };
            Nec1099Alert {
                vendor_name: name.clone(),
                ytd_paid: ytd.round_dp(2),
                w9_on_file: *w9,
                requires_1099_nec: requires,
                alert_reason,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessCashRunway {
    pub starting_cash: Decimal,
    pub expected_ar_90d: Decimal,
    pub scheduled_ap_90d: Decimal,
    pub sales_tax_payable: Decimal,
    pub projected_90d_ending_cash: Decimal,
}

pub fn compute_90d_business_cash_runway(
    starting_cash: Decimal,
    expected_ar_90d: Decimal,
    scheduled_ap_90d: Decimal,
    sales_tax_payable: Decimal,
) -> BusinessCashRunway {
    let ending = (starting_cash + expected_ar_90d - scheduled_ap_90d - sales_tax_payable).round_dp(2);
    BusinessCashRunway {
        starting_cash: starting_cash.round_dp(2),
        expected_ar_90d: expected_ar_90d.round_dp(2),
        scheduled_ap_90d: scheduled_ap_90d.round_dp(2),
        sales_tax_payable: sales_tax_payable.round_dp(2),
        projected_90d_ending_cash: ending,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogMarginSummary {
    pub total_revenue: Decimal,
    pub total_cogs: Decimal,
    pub gross_profit: Decimal,
    pub gross_margin_pct: f64,
}

pub fn compute_catalog_gross_margin(items: &[(Decimal, Decimal, Decimal)]) -> CatalogMarginSummary {
    let mut rev = Decimal::ZERO;
    let mut cogs = Decimal::ZERO;
    for (qty, unit_price, unit_cogs) in items {
        rev += *qty * *unit_price;
        cogs += *qty * *unit_cogs;
    }
    let gp = (rev - cogs).round_dp(2);
    let rev_f = rev.to_string().parse::<f64>().unwrap_or(0.0);
    let gp_f = gp.to_string().parse::<f64>().unwrap_or(0.0);
    let margin_pct = if rev_f > 0.0 { ((gp_f / rev_f) * 10000.0).round() / 100.0 } else { 0.0 };
    CatalogMarginSummary {
        total_revenue: rev.round_dp(2),
        total_cogs: cogs.round_dp(2),
        gross_profit: gp,
        gross_margin_pct: margin_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations_1099_runway_and_margin_work_offline() {
        let alerts = evaluate_1099_nec_alerts(&[
            ("Contractor A".to_string(), Decimal::from(1200), false, true),
            ("Contractor B".to_string(), Decimal::from(400), true, true),
        ]);
        assert_eq!(alerts.len(), 2);
        assert!(alerts[0].requires_1099_nec);
        assert!(!alerts[1].requires_1099_nec);

        let runway = compute_90d_business_cash_runway(
            Decimal::from(25000),
            Decimal::from(15000),
            Decimal::from(8000),
            Decimal::from(1200),
        );
        assert_eq!(runway.projected_90d_ending_cash, Decimal::from(30800));

        let margin = compute_catalog_gross_margin(&[
            (Decimal::from(10), Decimal::from(100), Decimal::from(40)),
        ]);
        assert_eq!(margin.gross_profit, Decimal::from(600));
        assert_eq!(margin.gross_margin_pct, 60.0);
    }
}
