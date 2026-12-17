use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxReturnAuditInput {
    pub tax_year: u32,
    pub filing_status: String,
    pub form_1040_wages: f64,
    pub form_1040_dividends: f64,
    pub form_1040_interest: f64,
    pub form_1040_net_cap_gains: f64,
    pub form_1040_agi: f64,
    pub form_1040_total_tax: f64,
    pub ledger_wages: f64,
    pub ledger_dividends: f64,
    pub ledger_interest: f64,
    pub ledger_net_cap_gains: f64,
    pub capital_loss_carryforward: f64,
    pub charitable_carryforward: f64,
    pub passive_loss_carryforward: f64,
    pub archive_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLineItem {
    pub line: String,
    pub form_1040_amount: f64,
    pub ledger_amount: f64,
    pub variance: f64,
    pub status: String, // "ok" | "warn" | "mismatch"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxReturnAuditResult {
    pub tax_year: u32,
    pub effective_tax_rate_pct: f64,
    pub total_carryforwards: f64,
    pub line_items: Vec<AuditLineItem>,
    pub overall_status: String,
}

pub fn audit_tax_return_vs_ledger(input: &TaxReturnAuditInput) -> TaxReturnAuditResult {
    let pairs = [
        ("W-2 Wages", input.form_1040_wages, input.ledger_wages),
        ("1099-DIV Dividends", input.form_1040_dividends, input.ledger_dividends),
        ("1099-INT Interest", input.form_1040_interest, input.ledger_interest),
        ("Schedule D Net Gains", input.form_1040_net_cap_gains, input.ledger_net_cap_gains),
    ];

    let mut worst = "ok";
    let line_items = pairs
        .iter()
        .map(|(name, f1040, ledger)| {
            let var = f1040 - ledger;
            let abs_var = var.abs();
            let status = if abs_var <= 5.0 {
                "ok"
            } else if abs_var <= 100.0 {
                if worst == "ok" {
                    worst = "warn";
                }
                "warn"
            } else {
                worst = "mismatch";
                "mismatch"
            };
            AuditLineItem {
                line: (*name).to_string(),
                form_1040_amount: *f1040,
                ledger_amount: *ledger,
                variance: var,
                status: status.to_string(),
            }
        })
        .collect();

    let eff_rate = if input.form_1040_agi > 0.0 {
        (input.form_1040_total_tax / input.form_1040_agi) * 100.0
    } else {
        0.0
    };

    let total_cf = input.capital_loss_carryforward.max(0.0)
        + input.charitable_carryforward.max(0.0)
        + input.passive_loss_carryforward.max(0.0);

    TaxReturnAuditResult {
        tax_year: input.tax_year,
        effective_tax_rate_pct: eff_rate,
        total_carryforwards: total_cf,
        line_items,
        overall_status: worst.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_dividend_mismatch_and_carryforwards() {
        let res = audit_tax_return_vs_ledger(&TaxReturnAuditInput {
            tax_year: 2025,
            filing_status: "mfj".into(),
            form_1040_wages: 180_000.0,
            form_1040_dividends: 4_500.0,
            form_1040_interest: 1_200.0,
            form_1040_net_cap_gains: -3_000.0,
            form_1040_agi: 182_700.0,
            form_1040_total_tax: 26_500.0,
            ledger_wages: 180_000.0,
            ledger_dividends: 4_100.0,
            ledger_interest: 1_200.0,
            ledger_net_cap_gains: -3_000.0,
            capital_loss_carryforward: 12_000.0,
            charitable_carryforward: 0.0,
            passive_loss_carryforward: 2_500.0,
            archive_notes: "Filed on time".into(),
        });
        assert_eq!(res.overall_status, "mismatch");
        assert!((res.total_carryforwards - 14_500.0).abs() < 1e-6);
    }
}
