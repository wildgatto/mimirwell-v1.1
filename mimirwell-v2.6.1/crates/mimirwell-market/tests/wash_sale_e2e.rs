// End-to-end verification of the wash-sale chain used by the
// `simulate_trade` Tauri command:
//   lots::simulate_pre_trade -> WashSaleEngine::detect_wash_sales ->
//   PreTradeSimulation { wash_sale_risk, wash_sale_note }
// Uses an in-memory Database (no new dev-dependencies).
use mimirwell_core::{Database, InvestmentTradeRequest};
use mimirwell_market::{simulate_pre_trade, PreTradeRequest};
use rust_decimal::Decimal;

fn dec(s: &str) -> Decimal {
    s.parse::<Decimal>().expect("valid decimal")
}

fn today_str() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

/// Seed starter accounts and return the first account id.
fn first_account_id(db: &Database) -> String {
    db.create_starter_accounts().expect("starter accounts");
    let accts = db.list_accounts().expect("list accounts");
    assert!(!accts.is_empty(), "expected at least one starter account");
    accts.first().map(|a| a.id.clone()).unwrap_or_default()
}

fn req(account_id: &str, action: &str, ticker: &str, shares: i64, price: f64) -> PreTradeRequest {
    let r = PreTradeRequest {
        account_id: account_id.to_string(),
        ticker: ticker.to_string(),
        action: action.to_string(),
        shares: dec(&shares.to_string()),
        price: dec(&price.to_string()),
        estimated_magi_before: 0.0,
        lot_method: None,
    };
    // Keep the request round-trippable through serde (the same path the
    // Tauri IPC layer uses); `#[serde(default)]` fields are exercised here.
    let json = serde_json::to_string(&r).expect("serialize");
    serde_json::from_str(&json).expect("deserialize")
}

fn trade(acct: &str, action: &str, ticker: &str, date: &str, shares: i64, price: f64) -> InvestmentTradeRequest {
    InvestmentTradeRequest {
        account_id: acct.to_string(),
        cash_account_id: None,
        offset_account_id: None,
        ticker: ticker.to_string(),
        asset_class: "US Equity".to_string(),
        action: action.to_string(),
        date: date.to_string(),
        shares: dec(&shares.to_string()),
        price: dec(&price.to_string()),
        fee: dec("0"),
        lot_method: None,
        specific_lot_id: None,
        memo: String::new(),
    }
}

#[test]
fn simulate_sell_flags_wash_sale_after_lossful_history() {
    let db = Database::open_in_memory().expect("in-memory db");
    let acct = first_account_id(&db);
    let today = today_str();

    // History: buy VTI at 150, sell at a loss today -> realized loss.
    db.record_investment_trade(&trade(&acct, "BUY", "VTI", &today, 10, 150.0))
        .expect("seed BUY");
    db.record_investment_trade(&trade(&acct, "SELL", "VTI", &today, 6, 120.0))
        .expect("seed SELL at loss");

    // Now simulate another VTI sale: the wash-sale engine should flag it.
    let sim = simulate_pre_trade(&db, &req(&acct, "SELL", "VTI", 5, 125.0))
        .expect("simulate_pre_trade");

    assert!(sim.wash_sale_risk, "expected wash-sale risk to be flagged: {:?}", sim);
    let note = sim.wash_sale_note.to_ascii_uppercase();
    assert!(note.contains("WASH-SALE ALERT"), "unexpected note: {}", sim.wash_sale_note);
    assert!(note.contains("VTI"), "note should name the ticker: {}", sim.wash_sale_note);
    // Realized gain on a sale at 125 vs cost basis 150 is negative.
    assert!(sim.estimated_realized_gain.is_sign_negative(), "expected loss, got {}", sim.estimated_realized_gain);
}

#[test]
fn simulate_clean_trade_reports_no_conflict() {
    let db = Database::open_in_memory().expect("in-memory db");
    let acct = first_account_id(&db);

    // No history: selling a brand-new ticker must not be flagged.
    let sim = simulate_pre_trade(&db, &req(&acct, "SELL", "ZZZ", 10, 50.0))
        .expect("simulate_pre_trade");

    assert!(!sim.wash_sale_risk, "clean trade must not be flagged: {:?}", sim);
    let note = sim.wash_sale_note.to_ascii_uppercase();
    assert!(note.contains("NO 30-DAY WASH-SALE CONFLICT"), "unexpected note: {}", sim.wash_sale_note);
}

#[test]
fn pre_trade_simulation_serializes_wash_sale_fields() {
    let db = Database::open_in_memory().expect("in-memory db");
    let acct = first_account_id(&db);
    let today = today_str();

    db.record_investment_trade(&trade(&acct, "BUY", "VOO", &today, 4, 400.0))
        .expect("seed BUY");
    db.record_investment_trade(&trade(&acct, "SELL", "VOO", &today, 2, 380.0))
        .expect("seed SELL at loss");

    let sim = simulate_pre_trade(&db, &req(&acct, "BUY", "VOO", 1, 375.0))
        .expect("simulate_pre_trade");

    // The Tauri layer returns this struct over IPC; confirm serde carries the
    // wash-sale fields intact.
    let json = serde_json::to_string(&sim).expect("serialize sim");
    let value: serde_json::Value = serde_json::from_str(&json).expect("parse json");
    assert_eq!(value["wash_sale_risk"].as_bool(), Some(true));
    let note = value["wash_sale_note"].as_str().unwrap_or_default().to_ascii_uppercase();
    assert!(note.contains("WASH-SALE ALERT"), "unexpected note: {}", value["wash_sale_note"]);
}
