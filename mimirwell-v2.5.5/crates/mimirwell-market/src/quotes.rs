use mimirwell_core::{
    Database, QuoteFetchResult, QuoteRefreshReport, QuoteSettings, Result,
};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum QuoteProvider {
    Yahoo,
    Finnhub,
    Stooq,
    TwelveData,
    AlphaVantage,
    GoogleFinance,
    MarketWatch,
    YahooScrape,
    Auto,
}

impl QuoteProvider {
    pub fn from_str_opt(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "finnhub" => Self::Finnhub,
            "stooq" => Self::Stooq,
            "twelvedata" | "twelve_data" => Self::TwelveData,
            "alphavantage" | "alpha_vantage" => Self::AlphaVantage,
            "google" | "google_finance" => Self::GoogleFinance,
            "marketwatch" => Self::MarketWatch,
            "yahoo_scrape" => Self::YahooScrape,
            "auto" | "configured" => Self::Auto,
            _ => Self::Yahoo,
        }
    }
}

fn make_agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(timeout_secs.clamp(3, 60)))
        .timeout_read(Duration::from_secs(timeout_secs.clamp(3, 60)))
        .build()
}

fn parse_positive_decimal(raw: &str) -> Option<Decimal> {
    let cleaned: String = raw
        .trim()
        .replace('$', "")
        .replace(',', "")
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let d = Decimal::from_str(&cleaned).ok()?;
    if d > Decimal::ZERO {
        Some(d.round_dp(4))
    } else {
        None
    }
}

pub fn parse_stooq_csv(body: &str) -> Option<Decimal> {
    // Format: Symbol,Date,Time,Open,High,Low,Close,Volume
    for line in body.lines().skip(1) {
        let cols: Vec<&str> = line.split(',').collect();
        if cols.len() >= 7 {
            if let Some(px) = parse_positive_decimal(cols[6]) {
                return Some(px);
            }
        }
    }
    None
}

pub fn parse_google_finance_html(html: &str) -> Option<Decimal> {
    // Primary: data-last-price="123.45"
    for marker in ["data-last-price=\"", "data-last-price='"] {
        if let Some(idx) = html.find(marker) {
            let rest = &html[idx + marker.len()..];
            let quote_char = marker.chars().last().unwrap_or('"');
            if let Some(end) = rest.find(quote_char) {
                if let Some(px) = parse_positive_decimal(&rest[..end]) {
                    return Some(px);
                }
            }
        }
    }
    // Secondary: <div class="YMlKec fxKbKc">$123.45</div>
    if let Some(idx) = html.find("YMlKec fxKbKc") {
        let rest = &html[idx..];
        if let Some(gt) = rest.find('>') {
            let inner = &rest[gt + 1..];
            if let Some(lt) = inner.find('<') {
                if let Some(px) = parse_positive_decimal(&inner[..lt]) {
                    return Some(px);
                }
            }
        }
    }
    None
}

pub fn parse_marketwatch_html(html: &str) -> Option<Decimal> {
    // Primary: <meta name="price" content="123.45"> or content="$123.45"
    let lower = html.to_ascii_lowercase();
    if let Some(idx) = lower.find("name=\"price\"") {
        let window_end = (idx + 180).min(html.len());
        let window = &html[idx..window_end];
        let wlower = window.to_ascii_lowercase();
        if let Some(cidx) = wlower.find("content=\"") {
            let rest = &window[cidx + 9..];
            if let Some(end) = rest.find('"') {
                if let Some(px) = parse_positive_decimal(&rest[..end]) {
                    return Some(px);
                }
            }
        }
    }
    // Fallback: bg-quote ... >123.45<
    if let Some(idx) = html.find("class=\"value\"") {
        let rest = &html[idx..];
        if let Some(gt) = rest.find('>') {
            let inner = &rest[gt + 1..];
            if let Some(lt) = inner.find('<') {
                if let Some(px) = parse_positive_decimal(&inner[..lt]) {
                    return Some(px);
                }
            }
        }
    }
    None
}

pub fn parse_yahoo_html(html: &str) -> Option<Decimal> {
    // Embedded JSON regularMarketPrice":{"raw":123.45
    if let Some(idx) = html.find("\"regularMarketPrice\":{\"raw\":") {
        let rest = &html[idx + "\"regularMarketPrice\":{\"raw\":".len()..];
        if let Some(px) = parse_positive_decimal(rest) {
            return Some(px);
        }
    }
    // fin-streamer data-field="regularMarketPrice" ... data-value="123.45"
    if let Some(idx) = html.find("data-field=\"regularMarketPrice\"") {
        let window_end = (idx + 240).min(html.len());
        let window = &html[idx..window_end];
        if let Some(vidx) = window.find("data-value=\"") {
            let rest = &window[vidx + 12..];
            if let Some(end) = rest.find('"') {
                if let Some(px) = parse_positive_decimal(&rest[..end]) {
                    return Some(px);
                }
            }
        }
    }
    None
}

fn normalize_yahoo_symbol(ticker: &str) -> String {
    let up = ticker.trim().to_ascii_uppercase();
    match up.as_str() {
        "BTC" | "ETH" | "SOL" | "ADA" | "DOGE" | "XRP" | "AVAX" | "DOT" | "LINK" | "LTC" | "MATIC" => {
            format!("{up}-USD")
        }
        _ => up,
    }
}

fn fetch_yahoo_api(agent: &ureq::Agent, ticker: &str) -> Option<Decimal> {
    let sym = normalize_yahoo_symbol(ticker);
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=1d&range=5d",
        sym
    );
    let resp = agent
        .get(&url)
        .set("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) MimirWell/1.2.6")
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let price = json["chart"]["result"][0]["meta"]["regularMarketPrice"].as_f64()?;
    if price <= 0.0 {
        return None;
    }
    Decimal::from_str(&format!("{price:.4}")).ok()
}

pub struct ChartTechnicals {
    pub price: Decimal,
    pub rsi_14: f64,
    pub momentum_6m_pct: f64,
    pub sma_200_ratio: f64,
}

/// Computes pure-Rust technical indicators (14-day RSI, 6-month momentum %, 200-day SMA ratio)
/// from Yahoo Finance 1Y daily chart closes without requiring any paid fundamentals API key.
pub fn compute_technicals_from_closes(closes: &[f64]) -> Option<ChartTechnicals> {
    if closes.len() < 15 {
        return None;
    }
    let last = *closes.last()?;
    if last <= 0.0 {
        return None;
    }
    let px = Decimal::from_str(&format!("{last:.4}")).ok()?;

    // 14-day RSI (Wilder simple average over final 14 diffs)
    let start_rsi = closes.len().saturating_sub(15);
    let mut gains = 0.0_f64;
    let mut losses = 0.0_f64;
    for w in closes[start_rsi..].windows(2) {
        let diff = w[1] - w[0];
        if diff >= 0.0 { gains += diff; } else { losses += -diff; }
    }
    let avg_g = gains / 14.0;
    let avg_l = losses / 14.0;
    let rsi_14 = if avg_l < 1e-9 {
        100.0
    } else {
        let rs = avg_g / avg_l;
        ((100.0 - (100.0 / (1.0 + rs))) * 10.0).round() / 10.0
    };

    // 6-month (~126 trading days) momentum %
    let lookback_6m = closes.len().saturating_sub(126);
    let base_6m = closes[lookback_6m];
    let momentum_6m_pct = if base_6m > 0.0 {
        (((last - base_6m) / base_6m) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    // 200-day (or available history) SMA ratio
    let sma_slice = &closes[closes.len().saturating_sub(200)..];
    let sma = sma_slice.iter().sum::<f64>() / (sma_slice.len() as f64);
    let sma_200_ratio = if sma > 0.0 {
        ((last / sma) * 1000.0).round() / 1000.0
    } else {
        1.0
    };

    Some(ChartTechnicals {
        price: px,
        rsi_14,
        momentum_6m_pct,
        sma_200_ratio,
    })
}

pub fn fetch_yahoo_chart_technicals(ticker: &str, timeout_secs: u64) -> Option<ChartTechnicals> {
    let agent = make_agent(timeout_secs);
    let sym = normalize_yahoo_symbol(ticker);
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=1d&range=1y",
        sym
    );
    let resp = agent
        .get(&url)
        .set("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) MimirWell/1.5.0")
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let arr = json["chart"]["result"][0]["indicators"]["quote"][0]["close"].as_array()?;
    let closes: Vec<f64> = arr.iter().filter_map(|v| v.as_f64()).filter(|v| *v > 0.0).collect();
    compute_technicals_from_closes(&closes)
}

fn fetch_stooq_csv(agent: &ureq::Agent, ticker: &str) -> Option<Decimal> {
    let sym = ticker.trim().to_lowercase().replace('.', "-");
    for suffix in [".us", ""] {
        let url = format!("https://stooq.com/q/l/?s={sym}{suffix}&f=sd2t2ohlcv&h&e=csv");
        if let Ok(resp) = agent.get(&url).set("User-Agent", "MimirWell/1.2.6").call() {
            if let Ok(body) = resp.into_string() {
                if let Some(px) = parse_stooq_csv(&body) {
                    return Some(px);
                }
            }
        }
    }
    None
}

fn fetch_finnhub_api(agent: &ureq::Agent, ticker: &str, api_key: &str) -> Option<Decimal> {
    if api_key.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://finnhub.io/api/v1/quote?symbol={}&token={}",
        ticker,
        api_key.trim()
    );
    let resp = agent.get(&url).call().ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let price = json["c"].as_f64()?;
    if price <= 0.0 {
        return None;
    }
    Decimal::from_str(&format!("{price:.4}")).ok()
}

fn fetch_twelvedata_api(agent: &ureq::Agent, ticker: &str, api_key: &str) -> Option<Decimal> {
    if api_key.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://api.twelvedata.com/price?symbol={}&apikey={}",
        ticker,
        api_key.trim()
    );
    let resp = agent.get(&url).call().ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let price_str = json["price"].as_str()?;
    parse_positive_decimal(price_str)
}

fn fetch_alphavantage_api(agent: &ureq::Agent, ticker: &str, api_key: &str) -> Option<Decimal> {
    if api_key.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://www.alphavantage.co/query?function=GLOBAL_QUOTE&symbol={}&apikey={}",
        ticker,
        api_key.trim()
    );
    let resp = agent.get(&url).call().ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let price_str = json["Global Quote"]["05. price"].as_str()?;
    parse_positive_decimal(price_str)
}

fn fetch_google_finance_scrape(agent: &ureq::Agent, ticker: &str, exchange_hint: &str) -> Option<Decimal> {
    let mut exchanges: Vec<String> = Vec::new();
    let hint = exchange_hint.trim().to_uppercase();
    if !hint.is_empty() {
        exchanges.push(hint);
    }
    for ex in ["NYSEARCA", "NASDAQ", "NYSE", "BATS", "MUTF"] {
        if !exchanges.iter().any(|e| e == ex) {
            exchanges.push(ex.to_string());
        }
    }
    for ex in exchanges {
        let url = format!("https://www.google.com/finance/quote/{}:{}", ticker, ex);
        if let Ok(resp) = agent
            .get(&url)
            .set("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36")
            .set("Accept-Language", "en-US,en;q=0.9")
            .call()
        {
            if let Ok(html) = resp.into_string() {
                if let Some(px) = parse_google_finance_html(&html) {
                    return Some(px);
                }
            }
        }
    }
    None
}

fn fetch_marketwatch_scrape(agent: &ureq::Agent, ticker: &str) -> Option<Decimal> {
    let sym = ticker.trim().to_lowercase();
    for kind in ["stock", "fund"] {
        let url = format!("https://www.marketwatch.com/investing/{kind}/{sym}");
        if let Ok(resp) = agent
            .get(&url)
            .set("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36")
            .call()
        {
            if let Ok(html) = resp.into_string() {
                if let Some(px) = parse_marketwatch_html(&html) {
                    return Some(px);
                }
            }
        }
    }
    None
}

fn fetch_yahoo_scrape(agent: &ureq::Agent, ticker: &str) -> Option<Decimal> {
    let url = format!("https://finance.yahoo.com/quote/{}/", ticker);
    let resp = agent
        .get(&url)
        .set("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36")
        .call()
        .ok()?;
    let html = resp.into_string().ok()?;
    parse_yahoo_html(&html)
}

pub fn fetch_single_quote(
    symbol: &str,
    exchange_hint: &str,
    settings: &QuoteSettings,
) -> QuoteFetchResult {
    let sym = symbol.trim().to_uppercase();
    if sym.is_empty() {
        return QuoteFetchResult {
            symbol: sym,
            price: None,
            source: "none".into(),
            status: "failed".into(),
            error: Some("Empty symbol".into()),
        };
    }

    let agent = make_agent(settings.timeout_secs);
    let finnhub_key = if !settings.finnhub_api_key.trim().is_empty() {
        settings.finnhub_api_key.clone()
    } else {
        std::env::var("FINNHUB_API_KEY").unwrap_or_default()
    };
    let td_key = if !settings.twelve_data_api_key.trim().is_empty() {
        settings.twelve_data_api_key.clone()
    } else {
        std::env::var("TWELVE_DATA_API_KEY").unwrap_or_default()
    };
    let av_key = if !settings.alpha_vantage_api_key.trim().is_empty() {
        settings.alpha_vantage_api_key.clone()
    } else {
        std::env::var("ALPHA_VANTAGE_API_KEY").unwrap_or_default()
    };

    let chain = if settings.providers.is_empty() {
        QuoteSettings::default().providers
    } else {
        settings.providers.clone()
    };

    for prov in &chain {
        let p = prov.trim().to_lowercase();
        let is_scraper = matches!(p.as_str(), "google_finance" | "marketwatch" | "yahoo_scrape");
        if is_scraper && !settings.enable_scraping {
            continue;
        }
        let price = match p.as_str() {
            "yahoo" => fetch_yahoo_api(&agent, &sym),
            "stooq" => fetch_stooq_csv(&agent, &sym),
            "finnhub" => fetch_finnhub_api(&agent, &sym, &finnhub_key),
            "twelvedata" | "twelve_data" => fetch_twelvedata_api(&agent, &sym, &td_key),
            "alphavantage" | "alpha_vantage" => fetch_alphavantage_api(&agent, &sym, &av_key),
            "google_finance" | "google" => fetch_google_finance_scrape(&agent, &sym, exchange_hint),
            "marketwatch" => fetch_marketwatch_scrape(&agent, &sym),
            "yahoo_scrape" => fetch_yahoo_scrape(&agent, &sym),
            _ => None,
        };
        if let Some(px) = price {
            return QuoteFetchResult {
                symbol: sym,
                price: Some(px),
                source: p,
                status: "updated".into(),
                error: None,
            };
        }
    }

    QuoteFetchResult {
        symbol: sym,
        price: None,
        source: "none".into(),
        status: "failed".into(),
        error: Some("All configured quote providers failed or returned no price.".into()),
    }
}

pub fn refresh_portfolio_quotes_with_settings(
    db: &Database,
    settings: &QuoteSettings,
    respect_manual_override: bool,
) -> Result<QuoteRefreshReport> {
    let tickers = db.list_tickers()?;
    let mut targets: BTreeMap<String, (String, bool)> = BTreeMap::new();
    for t in tickers {
        targets.insert(t.symbol.to_uppercase(), (t.exchange, t.manual_override));
    }

    let mut report = QuoteRefreshReport {
        total_tickers: targets.len(),
        updated_count: 0,
        skipped_manual_count: 0,
        failed_count: 0,
        results: Vec::with_capacity(targets.len()),
    };

    for (sym, (exchange, is_manual)) in targets {
        if respect_manual_override && is_manual {
            report.skipped_manual_count += 1;
            report.results.push(QuoteFetchResult {
                symbol: sym,
                price: None,
                source: "manual".into(),
                status: "skipped_manual".into(),
                error: None,
            });
            continue;
        }
        let res = fetch_single_quote(&sym, &exchange, settings);
        if let Some(px) = res.price {
            db.update_symbol_price_with_source(&sym, px, &res.source, respect_manual_override)?;
            report.updated_count += 1;
        } else {
            report.failed_count += 1;
        }
        report.results.push(res);
        thread::sleep(Duration::from_millis(200));
    }

    Ok(report)
}

pub fn refresh_portfolio_quotes(db: &Database, provider: QuoteProvider) -> Result<usize> {
    let mut cfg = db.get_quote_settings()?;
    match provider {
        QuoteProvider::Auto => {}
        QuoteProvider::Yahoo => cfg.providers = vec!["yahoo".into(), "stooq".into()],
        QuoteProvider::Finnhub => cfg.providers = vec!["finnhub".into(), "yahoo".into()],
        QuoteProvider::Stooq => cfg.providers = vec!["stooq".into(), "yahoo".into()],
        QuoteProvider::TwelveData => cfg.providers = vec!["twelvedata".into(), "yahoo".into()],
        QuoteProvider::AlphaVantage => cfg.providers = vec!["alphavantage".into(), "yahoo".into()],
        QuoteProvider::GoogleFinance => {
            cfg.enable_scraping = true;
            cfg.providers = vec!["google_finance".into(), "yahoo".into()];
        }
        QuoteProvider::MarketWatch => {
            cfg.enable_scraping = true;
            cfg.providers = vec!["marketwatch".into(), "yahoo".into()];
        }
        QuoteProvider::YahooScrape => {
            cfg.enable_scraping = true;
            cfg.providers = vec!["yahoo_scrape".into(), "yahoo".into()];
        }
    }
    let report = refresh_portfolio_quotes_with_settings(db, &cfg, true)?;
    Ok(report.updated_count)
}

#[cfg(test)]
mod quote_parser_tests {
    use super::*;

    #[test]
    fn offline_parsers_extract_prices_cleanly() {
        let g_html = r#"<div data-last-price="284.72" class="YMlKec fxKbKc">$284.72</div>"#;
        assert_eq!(parse_google_finance_html(g_html), Some(Decimal::from_str("284.72").unwrap()));

        let g_fallback = r#"<div class="YMlKec fxKbKc">$1,042.50</div>"#;
        assert_eq!(parse_google_finance_html(g_fallback), Some(Decimal::from_str("1042.50").unwrap()));

        let stooq = "Symbol,Date,Time,Open,High,Low,Close,Volume\nVTI.US,2026-12-11,22:00:00,280.1,285.0,279.8,284.55,123456\n";
        assert_eq!(parse_stooq_csv(stooq), Some(Decimal::from_str("284.55").unwrap()));

        let mw_html = r#"<meta name="price" content="$512.34" />"#;
        assert_eq!(parse_marketwatch_html(mw_html), Some(Decimal::from_str("512.34").unwrap()));

        let y_html = r#"{"regularMarketPrice":{"raw":195.88,"fmt":"195.88"}}"#;
        assert_eq!(parse_yahoo_html(y_html), Some(Decimal::from_str("195.88").unwrap()));
    }

    #[test]
    fn chart_technicals_compute_rsi_momentum_sma_offline() {
        assert!(compute_technicals_from_closes(&[100.0; 10]).is_none());
        let closes: Vec<f64> = (0..220).map(|i| 100.0 + (i as f64) * 0.5).collect();
        let tech = compute_technicals_from_closes(&closes).expect("valid closes");
        assert_eq!(tech.rsi_14, 100.0);
        assert!(tech.momentum_6m_pct > 20.0);
        assert!(tech.sma_200_ratio > 1.0);
    }
}
