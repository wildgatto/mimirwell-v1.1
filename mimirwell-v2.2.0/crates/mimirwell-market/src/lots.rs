use chrono::{NaiveDate, Utc};
use mimirwell_core::{Database, Result, TaxBucket};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

pub const IRMAA_MFJ_TIER1_2026: f64 = 218_000.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreTradeRequest {
    pub account_id: String,
    pub ticker: String,
    pub action: String, // "BUY" or "SELL"
    pub shares: Decimal,
    pub price: Decimal,
    pub estimated_magi_before: f64,
    #[serde(default)]
    pub lot_method: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreTradeSimulation {
    pub ticker: String,
    pub action: String,
    pub trade_value: Decimal,
    pub target_bucket: String,
    pub tax_placement_advice: String,
    pub wash_sale_risk: bool,
    pub wash_sale_note: String,
    pub estimated_realized_gain: Decimal,
    pub projected_magi: f64,
    pub irmaa_headroom_after: f64,
    pub irmaa_breached: bool,
    pub post_trade_ticker_weight_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlhCandidate {
    pub lot_id: String,
    pub account_id: String,
    pub account_name: String,
    pub ticker: String,
    pub acquired_date: String,
    pub remaining_shares: Decimal,
    pub unrealized_loss: Decimal,
    pub est_tax_savings: Decimal,
    pub is_long_term: bool,
    pub wash_sale_conflict: bool,
    pub wash_sale_reason: String,
    pub replacement_etfs: Vec<String>,
}

pub fn replacement_etfs(ticker: &str) -> Vec<&'static str> {
    match ticker.trim().to_ascii_uppercase().as_str() {
        "VTI" => vec!["ITOT", "SCHB"],
        "ITOT" => vec!["VTI", "SCHB"],
        "SCHB" => vec!["VTI", "ITOT"],
        "VOO" => vec!["IVV", "SPLG"],
        "IVV" => vec!["VOO", "SPLG"],
        "SPLG" => vec!["VOO", "IVV"],
        "VXUS" => vec!["IXUS", "VEA"],
        "IXUS" => vec!["VXUS", "VEA"],
        "QQQ" => vec!["QQQM", "VUG"],
        "QQQM" => vec!["QQQ", "VUG"],
        "BND" => vec!["AGG", "SCHZ"],
        "AGG" => vec!["BND", "SCHZ"],
        "SCHD" => vec!["VYM", "HDV"],
        "VYM" => vec!["SCHD", "HDV"],
        "VNQ" => vec!["SCHH", "IYR"],
        _ => vec![],
    }
}

pub fn simulate_pre_trade(db: &Database, req: &PreTradeRequest) -> Result<PreTradeSimulation> {
    let holdings = db.list_holdings()?;
    let accounts = db.list_accounts()?;
    let lots = db.list_tax_lots().unwrap_or_default();
    let disposals = db.list_lot_disposals(None).unwrap_or_default();
    let target_acct = accounts.iter().find(|a| a.id == req.account_id);
    let bucket = target_acct.map(|a| a.tax_bucket).unwrap_or(TaxBucket::Taxable);
    let sym = req.ticker.trim().to_ascii_uppercase();
    let today = Utc::now().date_naive();

    let trade_value = (req.shares * req.price).round_dp(2);
    let total_portfolio: Decimal = holdings.iter().map(|h| h.market_value).sum();
    let current_ticker_val: Decimal = holdings
        .iter()
        .filter(|h| h.ticker.eq_ignore_ascii_case(&sym))
        .map(|h| h.market_value)
        .sum();

    let is_buy = req.action.eq_ignore_ascii_case("BUY");
    let new_ticker_val = if is_buy {
        current_ticker_val + trade_value
    } else {
        (current_ticker_val - trade_value).max(Decimal::ZERO)
    };
    let new_total = if is_buy {
        total_portfolio + trade_value
    } else {
        (total_portfolio - trade_value).max(Decimal::ONE)
    };
    let post_weight = if new_total.is_zero() {
        0.0
    } else {
        (new_ticker_val.to_f64().unwrap_or(0.0) / new_total.to_f64().unwrap_or(1.0)) * 100.0
    };

    let mut est_gain = Decimal::ZERO;
    let mut wash_sale_risk = false;
    let mut wash_sale_note = "No 30-day wash-sale conflict detected.".to_string();
    let alts = replacement_etfs(&sym);
    let alt_suffix = if alts.is_empty() {
        String::new()
    } else {
        format!(" Non-identical replacements: {}.", alts.join(", "))
    };

    // Recent acquisition within last 30 days across ANY account
    let recent_lot_buy = lots.iter().any(|l| {
        if !l.ticker.eq_ignore_ascii_case(&sym) {
            return false;
        }
        NaiveDate::parse_from_str(&l.acquired_date, "%Y-%m-%d")
            .map(|d| (today - d).num_days().abs() <= 30)
            .unwrap_or(false)
    });

    // Recent loss sale within last 30 days
    let recent_loss_sale = disposals.iter().any(|d| {
        if !d.ticker.eq_ignore_ascii_case(&sym) || d.realized_gain >= Decimal::ZERO {
            return false;
        }
        NaiveDate::parse_from_str(&d.disposed_date, "%Y-%m-%d")
            .map(|dt| (today - dt).num_days().abs() <= 30)
            .unwrap_or(false)
    });

    let held_in_sheltered = holdings.iter().any(|other| {
        other.ticker.eq_ignore_ascii_case(&sym)
            && matches!(other.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa)
    });

    if is_buy {
        if recent_loss_sale {
            wash_sale_risk = true;
            wash_sale_note = format!(
                "WASH-SALE ALERT: Buying {sym} within 30 days of a realized loss sale triggers IRS wash-sale disallowance.{alt_suffix}"
            );
        }
    } else {
        // Estimate realized gain using selected lot_method across tax_lots first, then holding average cost
        let mut acct_lots: Vec<_> = lots
            .iter()
            .filter(|l| l.account_id == req.account_id && l.ticker.eq_ignore_ascii_case(&sym))
            .collect();
        let method = req.lot_method.as_deref().unwrap_or("fifo").trim().to_ascii_lowercase();
        let avg_cb_opt = if method == "avgcost" && !acct_lots.is_empty() {
            let sh_sum: Decimal = acct_lots.iter().map(|l| l.remaining_shares).sum();
            let cb_sum: Decimal = acct_lots.iter().map(|l| l.remaining_shares * l.cost_basis_per_share).sum();
            if sh_sum > Decimal::ZERO { Some((cb_sum / sh_sum).round_dp(4)) } else { None }
        } else {
            None
        };
        match method.as_str() {
            "lifo" => acct_lots.sort_by(|a, b| b.acquired_date.cmp(&a.acquired_date)),
            "hifo" => acct_lots.sort_by(|a, b| b.cost_basis_per_share.cmp(&a.cost_basis_per_share)),
            "mintax" => acct_lots.sort_by(|a, b| {
                let la = req.price < a.cost_basis_per_share;
                let lb = req.price < b.cost_basis_per_share;
                let rk = |loss: bool, lt: bool| if loss { 0 } else if lt { 1 } else { 2 };
                rk(la, a.is_long_term).cmp(&rk(lb, b.is_long_term)).then_with(|| b.cost_basis_per_share.cmp(&a.cost_basis_per_share))
            }),
            _ => acct_lots.sort_by(|a, b| a.acquired_date.cmp(&b.acquired_date)),
        }
        if !acct_lots.is_empty() {
            let mut rem = req.shares;
            let mut basis_sum = Decimal::ZERO;
            let mut covered = Decimal::ZERO;
            for l in acct_lots {
                if rem <= Decimal::ZERO {
                    break;
                }
                let take = rem.min(l.remaining_shares);
                basis_sum += take * avg_cb_opt.unwrap_or(l.cost_basis_per_share);
                covered += take;
                rem -= take;
            }
            if covered > Decimal::ZERO {
                est_gain = (covered * req.price - basis_sum).round_dp(2);
            }
        } else if let Some(h) = holdings
            .iter()
            .find(|h| h.account_id == req.account_id && h.ticker.eq_ignore_ascii_case(&sym))
        {
            if h.shares > Decimal::ZERO {
                let avg_cost = h.cost_basis / h.shares;
                est_gain = ((req.price - avg_cost) * req.shares).round_dp(2);
            }
        }

        if est_gain < Decimal::ZERO && bucket == TaxBucket::Taxable {
            if held_in_sheltered || recent_lot_buy {
                wash_sale_risk = true;
                let reason = if held_in_sheltered && recent_lot_buy {
                    "recent lot purchase (<=30d) AND held in IRA/Roth/HSA"
                } else if held_in_sheltered {
                    "also held in IRA/Roth/HSA (disable DRIP)"
                } else {
                    "lot purchased within 30 days"
                };
                wash_sale_note = format!(
                    "WASH-SALE WARNING: {sym} has {reason}. Wait >30 days or swap instead.{alt_suffix}"
                );
            } else {
                wash_sale_note = format!(
                    "Taxable loss harvest eligible: avoid buying {sym} for 30 days.{alt_suffix}"
                );
            }
        }
    }

    let taxable_delta = if bucket == TaxBucket::Taxable {
        est_gain.to_f64().unwrap_or(0.0)
    } else {
        0.0
    };
    let projected_magi = (req.estimated_magi_before + taxable_delta).max(0.0);
    let irmaa_headroom = IRMAA_MFJ_TIER1_2026 - projected_magi;

    let tax_placement_advice = match bucket {
        TaxBucket::Taxable => "Taxable Brokerage: best for low-turnover index ETFs & qualified dividends; watch realized gains against 2026 IRMAA cliff.".into(),
        TaxBucket::Traditional => "Traditional 401(k)/IRA: tax-deferred growth; ideal for bonds, REITs, and high-turnover positions.".into(),
        TaxBucket::Roth => "Roth IRA: tax-free compounding; best reserved for highest long-term growth equities.".into(),
        TaxBucket::Hsa => "HSA: triple-tax-advantaged; prioritize broad equity growth.".into(),
        TaxBucket::Exempt => "Tax-exempt account.".into(),
    };

    Ok(PreTradeSimulation {
        ticker: sym,
        action: req.action.to_uppercase(),
        trade_value,
        target_bucket: bucket.as_str().into(),
        tax_placement_advice,
        wash_sale_risk,
        wash_sale_note,
        estimated_realized_gain: est_gain,
        projected_magi: (projected_magi * 100.0).round() / 100.0,
        irmaa_headroom_after: (irmaa_headroom * 100.0).round() / 100.0,
        irmaa_breached: projected_magi > IRMAA_MFJ_TIER1_2026,
        post_trade_ticker_weight_pct: (post_weight * 10.0).round() / 10.0,
    })
}

/// Scans open Taxable tax lots for unrealized losses and evaluates 30-day wash-sale safety.
pub fn find_tlh_candidates(db: &Database) -> Result<Vec<TlhCandidate>> {
    let accounts = db.list_accounts()?;
    let holdings = db.list_holdings()?;
    let lots = db.list_tax_lots()?;
    let today = Utc::now().date_naive();

    let bucket_by_acct: std::collections::HashMap<String, TaxBucket> = accounts
        .into_iter()
        .map(|a| (a.id, a.tax_bucket))
        .collect();

    let mut out = Vec::new();
    for l in &lots {
        if bucket_by_acct.get(&l.account_id).copied() != Some(TaxBucket::Taxable) {
            continue;
        }
        if l.unrealized_gain >= Decimal::from(-10) {
            continue;
        }
        let sym = l.ticker.to_ascii_uppercase();
        let sheltered = holdings.iter().any(|h| {
            h.ticker.eq_ignore_ascii_case(&sym)
                && matches!(h.tax_bucket, TaxBucket::Traditional | TaxBucket::Roth | TaxBucket::Hsa)
        });
        let recent_buy = lots.iter().any(|other| {
            other.id != l.id
                && other.ticker.eq_ignore_ascii_case(&sym)
                && NaiveDate::parse_from_str(&other.acquired_date, "%Y-%m-%d")
                    .map(|d| (today - d).num_days().abs() <= 30)
                    .unwrap_or(false)
        });
        let conflict = sheltered || recent_buy;
        let reason = if sheltered && recent_buy {
            "Held in IRA/Roth/HSA + recent purchase <=30d".into()
        } else if sheltered {
            "Also held in IRA/Roth/HSA (disable DRIP)".into()
        } else if recent_buy {
            "Recent purchase within 30 days".into()
        } else {
            "Clear for 30-day harvest".into()
        };
        let loss_abs = l.unrealized_gain.abs();
        let tax_rate = if l.is_long_term {
            Decimal::new(15, 2)
        } else {
            Decimal::new(24, 2)
        };
        out.push(TlhCandidate {
            lot_id: l.id.clone(),
            account_id: l.account_id.clone(),
            account_name: l.account_name.clone(),
            ticker: sym.clone(),
            acquired_date: l.acquired_date.clone(),
            remaining_shares: l.remaining_shares,
            unrealized_loss: l.unrealized_gain,
            est_tax_savings: (loss_abs * tax_rate).round_dp(2),
            is_long_term: l.is_long_term,
            wash_sale_conflict: conflict,
            wash_sale_reason: reason,
            replacement_etfs: replacement_etfs(&sym).into_iter().map(String::from).collect(),
        });
    }
    out.sort_by(|a, b| a.unrealized_loss.cmp(&b.unrealized_loss));
    Ok(out)
}

#[cfg(test)]
mod v140_wash_sale_tests {
    use super::*;
    use mimirwell_core::{Account, AccountType};

    #[test]
    fn wash_sale_30_day_window_and_tlh_candidates_work_offline() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_account(&Account {
            id: "tax_1".into(), parent_id: None, name: "Taxable".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Taxable,
            currency: "USD".into(), owner: "Joint".into(), is_liquid: true,
            asset_category: "Investments".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();
        db.upsert_account(&Account {
            id: "hsa_1".into(), parent_id: None, name: "HSA".into(),
            account_type: AccountType::Asset, tax_bucket: TaxBucket::Hsa,
            currency: "USD".into(), owner: "Primary".into(), is_liquid: true,
            asset_category: "Investments".into(), linked_asset_id: None,
            hidden: false, closed: false, beneficiary: String::new(),
        }).unwrap();

        let today_str = Utc::now().format("%Y-%m-%d").to_string();
        let old_str = (Utc::now().date_naive() - chrono::Duration::days(120)).format("%Y-%m-%d").to_string();
        db.upsert_holding("tax_1", "VTI", "US Equity", "Broad Market", Decimal::from(10), Decimal::from(3000), Decimal::from(250), 0.03, 1.4).unwrap();
        db.upsert_holding("hsa_1", "VTI", "US Equity", "Broad Market", Decimal::from(5), Decimal::from(1200), Decimal::from(250), 0.03, 1.4).unwrap();
        db.add_tax_lot("tax_1", "VTI", &old_str, Decimal::from(10), Decimal::from(300)).unwrap();

        let sim = simulate_pre_trade(&db, &PreTradeRequest {
            account_id: "tax_1".into(),
            ticker: "VTI".into(),
            action: "SELL".into(),
            shares: Decimal::from(5),
            price: Decimal::from(250),
            estimated_magi_before: 140_000.0,
            lot_method: Some("fifo".into()),
        }).unwrap();
        assert!(sim.wash_sale_risk);
        assert!(sim.wash_sale_note.contains("ITOT"));

        let tlh = find_tlh_candidates(&db).unwrap();
        assert_eq!(tlh.len(), 1);
        assert!(tlh[0].wash_sale_conflict);
        assert!(tlh[0].replacement_etfs.contains(&"ITOT".to_string()));

        // Dispose at a loss and test BUY within 30 days triggers wash-sale alert
        db.dispose_tax_lots("tax_1", "VTI", &today_str, Decimal::from(5), Decimal::from(250), "fifo", None).unwrap();
        let buy_sim = simulate_pre_trade(&db, &PreTradeRequest {
            account_id: "tax_1".into(),
            ticker: "VTI".into(),
            action: "BUY".into(),
            shares: Decimal::from(2),
            price: Decimal::from(252),
            estimated_magi_before: 140_000.0,
            lot_method: None,
        }).unwrap();
        assert!(buy_sim.wash_sale_risk);
    }
}
