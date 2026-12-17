use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosingBinderInput {
    pub tax_year: u32,
    pub has_w2_or_income_summary: bool,
    pub has_1099_div_int: bool,
    pub has_schedule_d_lots: bool,
    pub has_charitable_receipts: bool,
    pub has_k1_packages: bool,
    pub unreviewed_transactions_count: usize,
    pub vault_documents_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinderChecklistItem {
    pub item: String,
    pub ready: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosingBinderResult {
    pub tax_year: u32,
    pub readiness_score_pct: f64,
    pub ready_for_cpa: bool,
    pub checklist: Vec<BinderChecklistItem>,
}

pub fn build_cpa_closing_binder(input: &ClosingBinderInput) -> ClosingBinderResult {
    let checklist = vec![
        BinderChecklistItem {
            item: "W-2 / Income Summary".into(),
            ready: input.has_w2_or_income_summary,
            note: if input.has_w2_or_income_summary { "Verified".into() } else { "Missing W-2/income summary".into() },
        },
        BinderChecklistItem {
            item: "1099-DIV / 1099-INT".into(),
            ready: input.has_1099_div_int,
            note: if input.has_1099_div_int { "Reconciled".into() } else { "Pending 1099s".into() },
        },
        BinderChecklistItem {
            item: "Schedule D / Capital Gains Lots".into(),
            ready: input.has_schedule_d_lots,
            note: if input.has_schedule_d_lots { "Lot disposals exported".into() } else { "Review lot disposals".into() },
        },
        BinderChecklistItem {
            item: "Charitable & DAF Receipts".into(),
            ready: input.has_charitable_receipts,
            note: if input.has_charitable_receipts { "Receipts archived".into() } else { "Missing receipts".into() },
        },
        BinderChecklistItem {
            item: "K-1 Packages".into(),
            ready: input.has_k1_packages,
            note: if input.has_k1_packages { "All K-1s received".into() } else { "K-1s pending".into() },
        },
        BinderChecklistItem {
            item: "Ledger Review Queue".into(),
            ready: input.unreviewed_transactions_count == 0,
            note: format!("{} unreviewed transactions", input.unreviewed_transactions_count),
        },
        BinderChecklistItem {
            item: "Encrypted Vault Documents".into(),
            ready: input.vault_documents_count > 0,
            note: format!("{} documents in vault", input.vault_documents_count),
        },
    ];

    let ready_count = checklist.iter().filter(|c| c.ready).count();
    let score = (ready_count as f64 / checklist.len() as f64) * 100.0;

    ClosingBinderResult {
        tax_year: input.tax_year,
        readiness_score_pct: score,
        ready_for_cpa: ready_count == checklist.len(),
        checklist,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_cpa_readiness_score() {
        let res = build_cpa_closing_binder(&ClosingBinderInput {
            tax_year: 2026,
            has_w2_or_income_summary: true,
            has_1099_div_int: true,
            has_schedule_d_lots: true,
            has_charitable_receipts: true,
            has_k1_packages: true,
            unreviewed_transactions_count: 0,
            vault_documents_count: 5,
        });
        assert!(res.ready_for_cpa);
        assert!((res.readiness_score_pct - 100.0).abs() < 1e-6);
    }
}
