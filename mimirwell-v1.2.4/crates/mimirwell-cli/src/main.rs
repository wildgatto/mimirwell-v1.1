use clap::Parser;
use mimirwell_core::{io_ofx_csv, simplefin, Database};
use mimirwell_market::{compute_portfolio_analytics, refresh_portfolio_quotes, run_quantitative_screener, QuoteProvider, ScreenerWeights};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "mimirwell-cli", about = "Headless CLI for MimirWell quotes, SimpleFIN sync, stock screening, digests & backups")]
struct Args {
    #[arg(long, default_value = "")]
    db: String,
    #[arg(long)]
    update_quotes: bool,
    #[arg(long, default_value = "yahoo")]
    provider: String,
    #[arg(long)]
    run_screener: bool,
    #[arg(long)]
    simplefin_claim: Option<String>,
    #[arg(long)]
    simplefin_sync: bool,
    #[arg(long)]
    digest: bool,
    #[arg(long)]
    ice_binder: Option<PathBuf>,
    #[arg(long)]
    export_ics: Option<PathBuf>,
    #[arg(long)]
    advisor_snapshot: Option<PathBuf>,
    #[arg(long)]
    update_fx: bool,
    #[arg(long)]
    check_alerts: bool,
    #[arg(long)]
    backup_dir: Option<PathBuf>,
    #[arg(long, default_value_t = 14)]
    keep_backups: usize,
}

fn default_db_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/mimirwell/mimirwell.db")
}

fn main() {
    let args = Args::parse();
    let db_path = if args.db.trim().is_empty() { default_db_path() } else { PathBuf::from(args.db) };
    let db = Database::open(&db_path).expect("Failed to open MimirWell database");
    // let _ = db.seed_demo_data();

    if let Some(tok) = args.simplefin_claim {
        let access = simplefin::claim_setup_token(&tok).expect("SimpleFIN claim failed");
        db.set_setting("simplefin_access_url", &access).expect("Failed saving access URL");
        println!("[mimirwell-cli] SimpleFIN Access URL claimed and stored locally.");
    }

    if args.simplefin_sync {
        let access = db.get_setting("simplefin_access_url").ok().flatten()
            .or_else(|| std::env::var("SIMPLEFIN_ACCESS_URL").ok())
            .expect("No SimpleFIN Access URL configured. Run --simplefin-claim <TOKEN> first.");
        let res = simplefin::sync_simplefin(&db, &access, 30).expect("SimpleFIN sync failed");
        println!("[mimirwell-cli] {}", res.message);
    }

    if args.update_quotes {
        let prov = if args.provider.eq_ignore_ascii_case("finnhub") { QuoteProvider::Finnhub } else { QuoteProvider::Yahoo };
        let n = refresh_portfolio_quotes(&db, prov).expect("Quote update failed");
        println!("[mimirwell-cli] Updated {n} live quote(s).");
    }

    if args.run_screener {
        let ranked = run_quantitative_screener(&db, ScreenerWeights::default()).expect("Screener failed");
        println!("[mimirwell-cli] Screened {} tickers.", ranked.len());
    }

    if args.digest {
        let s = db.get_command_center_summary(None).expect("Summary error");
        let p = compute_portfolio_analytics(&db).expect("Portfolio error");
        println!("# MimirWell Weekly Wealth Digest");
        println!("- Net Worth: ${} (Liquid: ${} | Illiquid: ${})", s.net_worth, s.liquid_net_worth, s.illiquid_net_worth);
        println!("- Savings Rate: {:.1}% | Emergency Runway: {:.1} mo | Debt/Asset: {:.1}%", s.savings_rate_pct, s.emergency_runway_months, s.debt_to_asset_pct);
        println!("- Portfolio: ${} (Est. Dividends: ${}/yr | Weighted ER: {:.3}%)", p.total_market_value, p.est_annual_dividends, p.weighted_expense_ratio_pct);
        println!("- Action Alerts: {}", s.action_inbox.len());
        for a in &s.action_inbox {
            println!("  * [{}] {}", a.category, a.title);
        }
    }


    if args.update_fx {
        match db.refresh_fx_rates_online() {
            Ok(n) => println!("[mimirwell-cli] Updated {n} FX rate(s)."),
            Err(e) => eprintln!("[mimirwell-cli] FX refresh skipped: {e}"),
        }
    }

    if args.check_alerts {
        let alerts = db.evaluate_alerts().expect("Alert evaluation failed");
        println!("[mimirwell-cli] Active threshold alerts: {}", alerts.len());
        for a in alerts {
            println!("  * [{}] {} — {}", a.category, a.title, a.detail);
        }
    }

    if let Some(ics_path) = args.export_ics {
        let msg = io_ofx_csv::export_bills_ics(&db, &ics_path).expect("ICS export failed");
        println!("[mimirwell-cli] {msg}");
    }

    if let Some(snap_path) = args.advisor_snapshot {
        let msg = mimirwell_core::reports::export_advisor_html_snapshot(&db, &snap_path).expect("Advisor snapshot failed");
        println!("[mimirwell-cli] {msg}");
    }

    if let Some(ice_path) = args.ice_binder {
        let msg = io_ofx_csv::export_ice_binder_markdown(&db, &ice_path).expect("ICE export failed");
        println!("[mimirwell-cli] {msg}");
    }

    if let Some(dir) = args.backup_dir {
        let _ = db.record_daily_net_worth_snapshot();
        let dest = db.backup_to_directory(dir, args.keep_backups).expect("Backup failed");
        println!("[mimirwell-cli] Atomic backup written to {}", dest.display());
    }
}
