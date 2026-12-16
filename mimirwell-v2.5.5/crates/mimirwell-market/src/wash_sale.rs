use rust_decimal::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Serialize, Deserialize};
use mimirwell_core::{TaxLot, LotDisposalRecord};

/// Parse a bare `%Y-%m-%d` date string into a start-of-day UTC timestamp.
/// Malformed dates fall back to now instead of panicking, mirroring the
/// lenient handling in core (dispose_tax_lots falls back to today).
fn parse_start_of_day_utc(date_str: &str) -> DateTime<Utc> {
    NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d")
        .ok()
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc))
        .unwrap_or_else(Utc::now)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum WashSaleStatus {
    None,
    Flagged,
    Adjusted,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WashSale {
    pub trade_id: String,
    pub ticker: String,
    pub sale_date: DateTime<Utc>,
    pub purchase_date: Option<DateTime<Utc>>,
    pub loss_amount: Decimal,
    pub status: WashSaleStatus,
}

/// Internal helper to unify different sources of trade data for the engine.
#[derive(Debug, Clone)]
pub struct UnifiedTrade {
    pub id: String,
    pub ticker: String,
    pub is_buy: bool,
    pub timestamp: DateTime<Utc>,
    pub realized_gain: Decimal,
}

impl UnifiedTrade {
    pub fn from_lot(lot: &TaxLot) -> Self {
        Self {
            id: lot.id.clone(),
            ticker: lot.ticker.clone(),
            is_buy: true, // Lots are acquisitions (buys)
            timestamp: parse_start_of_day_utc(&lot.acquired_date),
            realized_gain: Decimal::ZERO,
        }
    }

    pub fn from_disposal(disposal: &LotDisposalRecord) -> Self {
        Self {
            id: disposal.id.clone(),
            ticker: disposal.ticker.clone(),
            is_buy: false, // Disposals are sales
            timestamp: parse_start_of_day_utc(&disposal.disposed_date),
            realized_gain: disposal.realized_gain,
        }
    }
}

pub struct WashSaleEngine {
    pub window_days: i64,
}

impl WashSaleEngine {
    pub fn new(window_days: i64) -> Self {
        Self { window_days }
    }

    /// Identifies wash sales in a list of trades.
    /// A wash sale is defined as a sale at a loss where a substantially 
    /// identical security was purchased within the window_days before or after.
    pub fn detect_wash_sales(&self, trades: &[UnifiedTrade]) -> Vec<WashSale> {
        let mut detected = Vec::new();
        
        for trade in trades {
            if trade.is_buy {
                continue;
            }

            // Check if it's a sale at a loss
            if trade.realized_gain < Decimal::ZERO {
                // Check for purchases within the window
                if let Some(purchase) = self.find_matching_purchase(trade, trades) {
                    detected.push(WashSale {
                        trade_id: trade.id.clone(),
                        ticker: trade.ticker.clone(),
                        sale_date: trade.timestamp,
                        purchase_date: Some(purchase),
                        loss_amount: trade.realized_gain.abs(),
                        status: WashSaleStatus::Flagged,
                    });
                }
            }
        }
        
        detected
    }

    /// Evaluates whether executing a proposed trade would trigger a wash sale.
    /// `proposed_sale` is the hypothetical loss-sale under consideration; `history`
    /// holds already-executed unified trades used to locate a qualifying purchase.
    pub fn evaluate_proposed_sale(&self, proposed_sale: &UnifiedTrade, history: &[UnifiedTrade]) -> Option<WashSale> {
        if !proposed_sale.is_buy && proposed_sale.realized_gain < Decimal::ZERO {
            if let Some(purchase) = self.find_matching_purchase(proposed_sale, history) {
                return Some(WashSale {
                    trade_id: proposed_sale.id.clone(),
                    ticker: proposed_sale.ticker.clone(),
                    sale_date: proposed_sale.timestamp,
                    purchase_date: Some(purchase),
                    loss_amount: proposed_sale.realized_gain.abs(),
                    status: WashSaleStatus::Flagged,
                });
            }
        }
        None
    }
    fn find_matching_purchase(&self, sale_trade: &UnifiedTrade, all_trades: &[UnifiedTrade]) -> Option<DateTime<Utc>> {
        let sale_ticker = sale_trade.ticker.trim();
        for trade in all_trades {
            if trade.is_buy && trade.ticker.trim().eq_ignore_ascii_case(sale_ticker) {
                let diff = (trade.timestamp - sale_trade.timestamp).num_days().abs();
                if diff <= self.window_days {
                    return Some(trade.timestamp);
                }
            }
        }
        None
    }
}
