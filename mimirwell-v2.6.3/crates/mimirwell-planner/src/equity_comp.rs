use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityGrantPlanInput {
    pub company: String,
    pub ticker: String,
    pub grant_type: String, // "RSU" | "ISO" | "NSO" | "ESPP"
    pub total_shares: f64,
    pub vested_shares: f64,
    pub strike_price: f64,
    pub current_fmv: f64,
    pub vest_cadence_months: i32,
    pub next_vest_date: String,
    pub shares_per_vest: f64,
    pub supplemental_withholding_pct: f64,
    pub marginal_tax_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityVestEvent {
    pub company: String,
    pub ticker: String,
    pub grant_type: String,
    pub vest_date: String,
    pub shares: f64,
    pub gross_value: f64,
    pub supplemental_withheld: f64,
    pub est_marginal_tax: f64,
    pub tax_gap: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityCompAnalysis {
    pub total_vested_value: f64,
    pub total_unvested_value: f64,
    pub total_equity_value: f64,
    pub next_12m_vest_value: f64,
    pub next_12m_tax_gap: f64,
    pub iso_amt_spread_total: f64,
    pub iso_amt_exemption_mfj: f64,
    pub iso_amt_headroom_mfj: f64,
    pub concentration_pct: f64,
    pub concentration_alert: Option<String>,
    pub upcoming_vests: Vec<EquityVestEvent>,
}

fn add_months_ym(date_str: &str, add_m: i32) -> String {
    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() == 3 {
        if let (Ok(y), Ok(m), Ok(d)) = (
            parts[0].parse::<i32>(),
            parts[1].parse::<i32>(),
            parts[2].parse::<i32>(),
        ) {
            let total_m = (y * 12) + (m - 1) + add_m;
            let ny = total_m / 12;
            let nm = (total_m % 12) + 1;
            let nd = d.min(28);
            return format!("{:04}-{:02}-{:02}", ny, nm, nd);
        }
    }
    date_str.to_string()
}

pub fn analyze_equity_comp(
    grants: &[EquityGrantPlanInput],
    total_investable_net_worth: f64,
    filing_status: &str,
) -> EquityCompAnalysis {
    let mut total_vested_value = 0.0;
    let mut total_unvested_value = 0.0;
    let mut next_12m_vest_value = 0.0;
    let mut next_12m_tax_gap = 0.0;
    let mut iso_amt_spread_total = 0.0;
    let mut upcoming_vests = Vec::new();
    let mut by_ticker: std::collections::HashMap<String, f64> = std::collections::HashMap::new();

    for g in grants {
        let unvested = (g.total_shares - g.vested_shares).max(0.0);
        let spread = if g.grant_type == "ISO" || g.grant_type == "NSO" {
            (g.current_fmv - g.strike_price).max(0.0)
        } else {
            g.current_fmv.max(0.0)
        };
        let vested_val = g.vested_shares.max(0.0) * spread;
        let unvested_val = unvested * spread;
        total_vested_value += vested_val;
        total_unvested_value += unvested_val;
        *by_ticker.entry(g.ticker.to_ascii_uppercase()).or_insert(0.0) += vested_val + unvested_val;

        if g.grant_type == "ISO" {
            iso_amt_spread_total += unvested_val;
        }

        let cadence = g.vest_cadence_months.max(1);
        let mut rem_shares = unvested;
        let step_shares = if g.shares_per_vest > 0.0 {
            g.shares_per_vest
        } else {
            unvested
        };
        let mut m_elapsed = 0;
        let mut idx = 0;
        while rem_shares > 0.0001 && m_elapsed < 12 && idx < 12 {
            let sh = rem_shares.min(step_shares);
            let gross = sh * spread;
            let supp = gross * (g.supplemental_withholding_pct / 100.0);
            let marg = gross * (g.marginal_tax_pct / 100.0);
            let gap = (marg - supp).max(0.0);
            next_12m_vest_value += gross;
            next_12m_tax_gap += gap;
            upcoming_vests.push(EquityVestEvent {
                company: g.company.clone(),
                ticker: g.ticker.clone(),
                grant_type: g.grant_type.clone(),
                vest_date: if g.next_vest_date.is_empty() {
                    format!("+{}m", m_elapsed)
                } else {
                    add_months_ym(&g.next_vest_date, m_elapsed)
                },
                shares: (sh * 1000.0).round() / 1000.0,
                gross_value: gross.round(),
                supplemental_withheld: supp.round(),
                est_marginal_tax: marg.round(),
                tax_gap: gap.round(),
            });
            rem_shares -= sh;
            m_elapsed += cadence;
            idx += 1;
        }
    }

    upcoming_vests.sort_by(|a, b| a.vest_date.cmp(&b.vest_date));
    let total_equity_value = total_vested_value + total_unvested_value;
    let denom = (total_investable_net_worth + total_unvested_value).max(1.0);
    let (top_ticker, top_val) = by_ticker
        .into_iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap_or((String::new(), 0.0));
    let concentration_pct = ((top_val / denom) * 1000.0).round() / 10.0;
    let concentration_alert = if concentration_pct > 15.0 && !top_ticker.is_empty() {
        Some(format!(
            "Single-company concentration: {} represents {:.1}% of total investable + unvested wealth (>15% threshold).",
            top_ticker, concentration_pct
        ))
    } else {
        None
    };

    let exemption = if filing_status.eq_ignore_ascii_case("SINGLE") {
        88_100.0
    } else {
        137_000.0
    };

    EquityCompAnalysis {
        total_vested_value: total_vested_value.round(),
        total_unvested_value: total_unvested_value.round(),
        total_equity_value: total_equity_value.round(),
        next_12m_vest_value: next_12m_vest_value.round(),
        next_12m_tax_gap: next_12m_tax_gap.round(),
        iso_amt_spread_total: iso_amt_spread_total.round(),
        iso_amt_exemption_mfj: exemption,
        iso_amt_headroom_mfj: (exemption - iso_amt_spread_total).max(0.0).round(),
        concentration_pct,
        concentration_alert,
        upcoming_vests,
    }
}
