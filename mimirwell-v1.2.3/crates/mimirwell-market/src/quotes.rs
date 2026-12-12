use mimirwell_core::{Database, Result};
use rust_decimal::Decimal;
use std::collections::HashSet;
use std::str::FromStr;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum QuoteProvider {
    Yahoo,
    Finnhub,
}

fn fetch_yahoo_price(ticker: &str) -> Option<Decimal> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=1d&range=5d",
        ticker
    );
    let resp = ureq::get(&url)
        .set("User-Agent", "MimirWell/1.0")
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let price = json["chart"]["result"][0]["meta"]["regularMarketPrice"].as_f64()?;
    Decimal::from_str(&format!("{price:.2}")).ok()
}

fn fetch_finnhub_price(ticker: &str, api_key: &str) -> Option<Decimal> {
    let url = format!(
        "https://finnhub.io/api/v1/quote?symbol={}&token={}",
        ticker, api_key
    );
    let resp = ureq::get(&url).call().ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let price = json["c"].as_f64()?;
    if price <= 0.0 {
        return None;
    }
    Decimal::from_str(&format!("{price:.2}")).ok()
}

pub fn refresh_portfolio_quotes(db: &Database, provider: QuoteProvider) -> Result<usize> {
    let mut tickers: HashSet<String> = HashSet::new();
    for h in db.list_holdings()? {
        tickers.insert(h.ticker);
    }
    for s in db.list_market_snapshots()? {
        tickers.insert(s.ticker);
    }

    let api_key = std::env::var("FINNHUB_API_KEY").unwrap_or_default();
    let mut updated = 0usize;

    for ticker in tickers {
        let price = match provider {
            QuoteProvider::Yahoo => fetch_yahoo_price(&ticker),
            QuoteProvider::Finnhub if !api_key.is_empty() => fetch_finnhub_price(&ticker, &api_key),
            QuoteProvider::Finnhub => fetch_yahoo_price(&ticker),
        };
        if let Some(p) = price {
            db.update_symbol_price(&ticker, p)?;
            updated += 1;
        }
        thread::sleep(Duration::from_millis(250));
    }
    Ok(updated)
}
