use mimirwell_core::{Database, Result};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeographyExposure {
    pub region: String,
    pub market_value: Decimal,
    pub weight_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlapWarning {
    pub severity: String, // "high" | "medium" | "info"
    pub title: String,
    pub tickers: Vec<String>,
    pub combined_weight_pct: f64,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationMatrix {
    pub tickers: Vec<String>,
    pub matrix: Vec<Vec<f64>>,
    pub data_source: String, // "quote_history" | "asset_class_model"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawdownStressTest {
    pub scenario: String,
    pub description: String,
    pub estimated_drawdown_pct: f64,
    pub estimated_loss_usd: Decimal,
    pub post_shock_value: Decimal,
    pub worst_hit_ticker: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioRiskAnalysis {
    pub total_market_value: Decimal,
    pub top_5_concentration_pct: f64,
    pub effective_holdings_count: f64,
    pub geography_breakdown: Vec<GeographyExposure>,
    pub overlap_warnings: Vec<OverlapWarning>,
    pub correlation_matrix: CorrelationMatrix,
    pub stress_tests: Vec<DrawdownStressTest>,
}

fn classify_geography(ticker: &str, asset_class: &str, sector: &str) -> &'static str {
    let t = ticker.to_ascii_uppercase();
    let ac = asset_class.to_ascii_lowercase();
    let sec = sector.to_ascii_lowercase();
    if ac.contains("cash") || matches!(t.as_str(), "SPAXX" | "VMFXX" | "SWVXX" | "SGOV" | "BIL") {
        return "Cash & Equivalents";
    }
    if ac.contains("bond") || ac.contains("fixed") || matches!(t.as_str(), "BND" | "AGG" | "TLT" | "IEF" | "VCIT" | "LQD" | "BNDX" | "TIP" | "SCHZ") {
        return "Fixed Income";
    }
    if matches!(t.as_str(), "VWO" | "EEM" | "IEMG" | "SCHE") || sec.contains("emerging") {
        return "Emerging Markets";
    }
    if matches!(t.as_str(), "VXUS" | "VEA" | "IXUS" | "EFA" | "IEFA" | "SCHF" | "FSPSX" | "VTIAX") || sec.contains("international") || ac.contains("intl") {
        return "International Developed";
    }
    if t == "VT" {
        return "Global Blended";
    }
    if ac.contains("real") || sec.contains("real estate") || matches!(t.as_str(), "VNQ" | "SCHH" | "O") {
        return "Real Estate / Alternatives";
    }
    "US Equities"
}

fn bucket_for_shock(ticker: &str, asset_class: &str, sector: &str) -> &'static str {
    let t = ticker.to_ascii_uppercase();
    let ac = asset_class.to_ascii_lowercase();
    let sec = sector.to_ascii_lowercase();
    if ac.contains("cash") || matches!(t.as_str(), "SPAXX" | "VMFXX" | "SWVXX" | "SGOV" | "BIL") {
        return "cash";
    }
    if ac.contains("bond") || ac.contains("fixed") || matches!(t.as_str(), "BND" | "AGG" | "TLT" | "IEF" | "VCIT" | "LQD" | "BNDX" | "TIP" | "SCHZ") {
        return "bond";
    }
    if ac.contains("real") || sec.contains("real estate") || matches!(t.as_str(), "VNQ" | "SCHH" | "O") {
        return "reit";
    }
    if sec.contains("energy") || matches!(t.as_str(), "XLE" | "VDE" | "XOM" | "CVX") {
        return "energy";
    }
    if sec.contains("tech") || matches!(t.as_str(), "QQQ" | "QQQM" | "VGT" | "XLK" | "NVDA" | "AAPL" | "MSFT" | "AMZN" | "GOOGL" | "META") {
        return "tech";
    }
    if matches!(t.as_str(), "VWO" | "EEM" | "IEMG" | "SCHE") {
        return "em";
    }
    if matches!(t.as_str(), "VXUS" | "VEA" | "IXUS" | "EFA" | "IEFA" | "SCHF") {
        return "intl";
    }
    "us_eq"
}

fn modeled_correlation(b1: &str, b2: &str) -> f64 {
    if b1 == b2 {
        return 0.92;
    }
    match (b1, b2) {
        ("cash", _) | (_, "cash") => 0.02,
        ("bond", "us_eq") | ("us_eq", "bond") => 0.15,
        ("bond", "tech") | ("tech", "bond") => 0.18,
        ("bond", "intl") | ("intl", "bond") => 0.16,
        ("bond", "reit") | ("reit", "bond") => 0.35,
        ("us_eq", "tech") | ("tech", "us_eq") => 0.88,
        ("us_eq", "intl") | ("intl", "us_eq") => 0.78,
        ("us_eq", "em") | ("em", "us_eq") => 0.72,
        ("intl", "em") | ("em", "intl") => 0.80,
        ("us_eq", "reit") | ("reit", "us_eq") => 0.65,
        ("tech", "intl") | ("intl", "tech") => 0.70,
        ("energy", "tech") | ("tech", "energy") => 0.32,
        _ => 0.50,
    }
}

pub fn compute_portfolio_risk_analysis(db: &Database) -> Result<PortfolioRiskAnalysis> {
    let holdings = db.list_holdings()?;
    let mut by_ticker: BTreeMap<String, (Decimal, String, String)> = BTreeMap::new();
    let mut total_mv = Decimal::ZERO;

    for h in &holdings {
        let mv = h.shares * h.current_price;
        if mv <= Decimal::ZERO {
            continue;
        }
        total_mv += mv;
        let t = h.ticker.to_ascii_uppercase();
        let entry = by_ticker
            .entry(t)
            .or_insert((Decimal::ZERO, h.asset_class.clone(), h.sector.clone()));
        entry.0 += mv;
    }

    let total_f = total_mv.to_f64().unwrap_or(0.0).max(1.0);

    // 1. Geography breakdown
    let mut geo_map: BTreeMap<&'static str, Decimal> = BTreeMap::new();
    for (t, (mv, ac, sec)) in &by_ticker {
        let reg = classify_geography(t, ac, sec);
        *geo_map.entry(reg).or_insert(Decimal::ZERO) += *mv;
    }
    let mut geography_breakdown: Vec<GeographyExposure> = geo_map
        .into_iter()
        .map(|(region, mv)| {
            let w = if total_mv <= Decimal::ZERO {
                0.0
            } else {
                ((mv.to_f64().unwrap_or(0.0) / total_f) * 1000.0).round() / 10.0
            };
            GeographyExposure {
                region: region.to_string(),
                market_value: mv.round_dp(2),
                weight_pct: w,
            }
        })
        .collect();
    geography_breakdown.sort_by(|a, b| b.market_value.cmp(&a.market_value));

    // 2. Concentration & Overlap Warnings
    let mut sorted_tickers: Vec<(String, f64, String, String)> = by_ticker
        .iter()
        .map(|(t, (mv, ac, sec))| {
            let w = if total_mv <= Decimal::ZERO {
                0.0
            } else {
                (mv.to_f64().unwrap_or(0.0) / total_f) * 100.0
            };
            (t.clone(), w, ac.clone(), sec.clone())
        })
        .collect();
    sorted_tickers.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let top_5_concentration_pct = (sorted_tickers.iter().take(5).map(|x| x.1).sum::<f64>() * 10.0).round() / 10.0;
    let hhi: f64 = sorted_tickers.iter().map(|x| (x.1 / 100.0).powi(2)).sum();
    let effective_holdings_count = if hhi > 0.0 { ((1.0 / hhi) * 10.0).round() / 10.0 } else { 0.0 };

    let mut overlap_warnings = Vec::new();
    let weight_of = |t: &str| -> f64 {
        sorted_tickers.iter().find(|x| x.0 == t).map(|x| x.1).unwrap_or(0.0)
    };

    // US Broad Market ETF overlap check
    let us_core: Vec<String> = ["VTI", "VOO", "SPY", "IVV", "SCHB", "ITOT", "FXAIX", "FSKAX", "SWPPX", "VTSAX", "VFIAX"]
        .iter()
        .filter(|&&t| weight_of(t) > 0.5)
        .map(|s| (*s).to_string())
        .collect();
    if us_core.len() >= 2 {
        let comb: f64 = us_core.iter().map(|t| weight_of(t)).sum();
        overlap_warnings.push(OverlapWarning {
            severity: "medium".into(),
            title: "US Total Market / S&P 500 ETF Overlap".into(),
            tickers: us_core,
            combined_weight_pct: (comb * 10.0).round() / 10.0,
            detail: "These funds share ~85–99% identical top holdings (MSFT, AAPL, NVDA, AMZN). Consider consolidating for cleaner tax-loss harvesting and lower complexity.".into(),
        });
    }

    // Mega-cap Growth / Nasdaq overlap with S&P 500 / Total Market
    let growth_funds: Vec<String> = ["QQQ", "QQQM", "VGT", "XLK", "VUG", "SCHG"]
        .iter()
        .filter(|&&t| weight_of(t) > 0.5)
        .map(|s| (*s).to_string())
        .collect();
    if !growth_funds.is_empty() && sorted_tickers.iter().any(|x| matches!(x.0.as_str(), "VTI" | "VOO" | "SPY" | "IVV" | "FXAIX" | "VTSAX")) {
        let mut tks = growth_funds.clone();
        for core in ["VTI", "VOO", "SPY", "IVV", "FXAIX", "VTSAX"] {
            if weight_of(core) > 0.5 {
                tks.push(core.to_string());
            }
        }
        let comb: f64 = tks.iter().map(|t| weight_of(t)).sum();
        overlap_warnings.push(OverlapWarning {
            severity: "info".into(),
            title: "Mega-Cap Tech & Growth Overlap".into(),
            tickers: tks,
            combined_weight_pct: (comb * 10.0).round() / 10.0,
            detail: "Nasdaq/Tech ETFs heavily double-weight mega-cap tech already holding ~30% of S&P 500 / Total Market funds.".into(),
        });
    }

    // International overlap
    let intl_funds: Vec<String> = ["VXUS", "VEA", "IXUS", "EFA", "IEFA", "VTIAX", "FSPSX"]
        .iter()
        .filter(|&&t| weight_of(t) > 0.5)
        .map(|s| (*s).to_string())
        .collect();
    if intl_funds.len() >= 2 {
        let comb: f64 = intl_funds.iter().map(|t| weight_of(t)).sum();
        overlap_warnings.push(OverlapWarning {
            severity: "medium".into(),
            title: "International Equity ETF Overlap".into(),
            tickers: intl_funds,
            combined_weight_pct: (comb * 10.0).round() / 10.0,
            detail: "Multiple international equity funds hold overlapping European and Japanese large-cap exposure.".into(),
        });
    }

    // Single position concentration > 15%
    for (t, w, ac, _) in &sorted_tickers {
        if *w >= 15.0 && !ac.to_ascii_lowercase().contains("cash") {
            overlap_warnings.push(OverlapWarning {
                severity: if *w >= 25.0 { "high".into() } else { "medium".into() },
                title: format!("High Position Concentration: {t}"),
                tickers: vec![t.clone()],
                combined_weight_pct: (*w * 10.0).round() / 10.0,
                detail: format!("{t} represents {:.1}% of total portfolio value, increasing idiosyncratic risk.", w),
            });
        }
    }

    // 3. Correlation Matrix (top 8 holdings; uses quote_history returns if >=10 overlapping days, else asset-class model)
    let top_tickers: Vec<(String, String, String)> = sorted_tickers
        .iter()
        .take(8)
        .map(|(t, _, ac, sec)| (t.clone(), ac.clone(), sec.clone()))
        .collect();

    let mut returns_by_ticker: HashMap<String, Vec<f64>> = HashMap::new();
    for (t, _, _) in &top_tickers {
        if let Ok(hist) = db.list_ticker_price_history(t, 90) {
            if hist.len() >= 15 {
                let mut rets = Vec::with_capacity(hist.len() - 1);
                for w in hist.windows(2) {
                    let p0 = w[0].price.to_f64().unwrap_or(0.0);
                    let p1 = w[1].price.to_f64().unwrap_or(0.0);
                    if p0 > 0.0 {
                        rets.push((p1 - p0) / p0);
                    }
                }
                if rets.len() >= 10 {
                    returns_by_ticker.insert(t.clone(), rets);
                }
            }
        }
    }

    let n = top_tickers.len();
    let mut used_history = false;
    let mut matrix = vec![vec![1.0; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            let ti = &top_tickers[i].0;
            let tj = &top_tickers[j].0;
            let corr = if let (Some(ri), Some(rj)) = (returns_by_ticker.get(ti), returns_by_ticker.get(tj)) {
                let len = ri.len().min(rj.len());
                if len >= 10 {
                    used_history = true;
                    pearson(&ri[ri.len() - len..], &rj[rj.len() - len..])
                } else {
                    modeled_correlation(
                        bucket_for_shock(ti, &top_tickers[i].1, &top_tickers[i].2),
                        bucket_for_shock(tj, &top_tickers[j].1, &top_tickers[j].2),
                    )
                }
            } else {
                modeled_correlation(
                    bucket_for_shock(ti, &top_tickers[i].1, &top_tickers[i].2),
                    bucket_for_shock(tj, &top_tickers[j].1, &top_tickers[j].2),
                )
            };
            let rounded = (corr * 100.0).round() / 100.0;
            matrix[i][j] = rounded;
            matrix[j][i] = rounded;
        }
    }

    // 4. Drawdown Stress Tests
    let scenarios = [
        (
            "2008 Global Financial Crisis",
            "Severe equity & credit crunch (-50% US Eq, -56% Intl, -65% REIT, +5% IG Bond)",
            [("us_eq", -0.50), ("tech", -0.45), ("intl", -0.56), ("em", -0.60), ("reit", -0.65), ("energy", -0.42), ("bond", 0.05), ("cash", 0.0)],
        ),
        (
            "2020 COVID Liquidity Shock",
            "Rapid global equity selloff (-34% US Eq, -28% Tech, -33% Intl, +3% Bond)",
            [("us_eq", -0.34), ("tech", -0.28), ("intl", -0.33), ("em", -0.32), ("reit", -0.38), ("energy", -0.48), ("bond", 0.03), ("cash", 0.0)],
        ),
        (
            "2022 Inflation & Rate Shock",
            "Simultaneous stock & bond drawdown (-19% US Eq, -33% Tech, -13% Bond, -25% REIT)",
            [("us_eq", -0.19), ("tech", -0.33), ("intl", -0.16), ("em", -0.22), ("reit", -0.25), ("energy", 0.35), ("bond", -0.13), ("cash", 0.02)],
        ),
        (
            "Stagflation / +200bps Spike",
            "Persistent inflation & rate hike (-22% US Eq, -26% Tech, -18% Bond, +12% Energy)",
            [("us_eq", -0.22), ("tech", -0.26), ("intl", -0.20), ("em", -0.24), ("reit", -0.20), ("energy", 0.12), ("bond", -0.18), ("cash", 0.04)],
        ),
    ];

    let mut stress_tests = Vec::with_capacity(scenarios.len());
    for (name, desc, shocks) in scenarios {
        let mut total_delta = 0.0;
        let mut worst_ticker = String::from("—");
        let mut worst_loss = 0.0;

        for (t, (mv, ac, sec)) in &by_ticker {
            let bucket = bucket_for_shock(t, ac, sec);
            let shock = shocks.iter().find(|(b, _)| *b == bucket).map(|(_, s)| *s).unwrap_or(-0.20);
            let delta = mv.to_f64().unwrap_or(0.0) * shock;
            total_delta += delta;
            if delta < worst_loss {
                worst_loss = delta;
                worst_ticker = t.clone();
            }
        }

        let dd_pct = if total_mv > Decimal::ZERO {
            ((total_delta / total_f) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        let loss_dec = Decimal::from_f64_retain(total_delta).unwrap_or(Decimal::ZERO).round_dp(2);
        let post_val = (total_mv + loss_dec).max(Decimal::ZERO).round_dp(2);

        stress_tests.push(DrawdownStressTest {
            scenario: name.to_string(),
            description: desc.to_string(),
            estimated_drawdown_pct: dd_pct,
            estimated_loss_usd: loss_dec,
            post_shock_value: post_val,
            worst_hit_ticker: worst_ticker,
        });
    }

    Ok(PortfolioRiskAnalysis {
        total_market_value: total_mv.round_dp(2),
        top_5_concentration_pct,
        effective_holdings_count,
        geography_breakdown,
        overlap_warnings,
        correlation_matrix: CorrelationMatrix {
            tickers: top_tickers.into_iter().map(|x| x.0).collect(),
            matrix,
            data_source: if used_history { "quote_history".into() } else { "asset_class_model".into() },
        },
        stress_tests,
    })
}

fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len().min(y.len()) as f64;
    if n < 2.0 {
        return 0.0;
    }
    let mx = x.iter().sum::<f64>() / n;
    let my = y.iter().sum::<f64>() / n;
    let mut num = 0.0;
    let mut dx2 = 0.0;
    let mut dy2 = 0.0;
    for (a, b) in x.iter().zip(y.iter()) {
        let da = a - mx;
        let db = b - my;
        num += da * db;
        dx2 += da * da;
        dy2 += db * db;
    }
    let denom = (dx2 * dy2).sqrt();
    if denom < 1e-12 {
        0.0
    } else {
        (num / denom).clamp(-1.0, 1.0)
    }
}
