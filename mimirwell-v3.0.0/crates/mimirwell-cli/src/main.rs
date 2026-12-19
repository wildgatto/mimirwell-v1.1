use clap::{Parser, Subcommand, ValueEnum};
use mimirwell_core::backend::{test_postgres_connection, TlsMode};
use mimirwell_core::{io_ofx_csv, simplefin, Database};
use mimirwell_market::{compute_portfolio_analytics, refresh_portfolio_quotes, run_quantitative_screener, QuoteProvider, ScreenerWeights};
use std::path::PathBuf;

#[derive(ValueEnum, Clone, Copy, Debug)]
enum CliTlsMode {
    Require,
    VerifyCa,
    VerifyFull,
}

impl From<CliTlsMode> for TlsMode {
    fn from(mode: CliTlsMode) -> Self {
        match mode {
            CliTlsMode::Require => TlsMode::Require,
            CliTlsMode::VerifyCa => TlsMode::VerifyCa,
            CliTlsMode::VerifyFull => TlsMode::VerifyFull,
        }
    }
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run a synchronous PostgreSQL TLS pre-flight connectivity and privilege check
    DbCheck {
        #[arg(long)]
        host: String,
        #[arg(long, default_value_t = 5432)]
        port: u16,
        #[arg(long)]
        database: String,
        #[arg(long)]
        username: String,
        #[arg(long, value_enum, default_value_t = CliTlsMode::VerifyFull)]
        tls_mode: CliTlsMode,
        #[arg(long)]
        ca_cert: Option<PathBuf>,
        #[arg(long, default_value_t = 10)]
        timeout: u64,
    },
    /// Migrate a MimirWell vault bidirectionally between SQLite and PostgreSQL
    MigrateDb {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        sqlite_path: Option<PathBuf>,
        #[arg(long)]
        host: Option<String>,
        #[arg(long, default_value_t = 5432)]
        port: u16,
        #[arg(long)]
        database: Option<String>,
        #[arg(long)]
        username: Option<String>,
        #[arg(long, value_enum, default_value_t = CliTlsMode::VerifyFull)]
        tls_mode: CliTlsMode,
        #[arg(long)]
        ca_cert: Option<PathBuf>,
        #[arg(long, default_value_t = 10)]
        timeout: u64,
        #[arg(long, default_value_t = false)]
        force_overwrite: bool,
    },
}

#[derive(Parser, Debug)]
#[command(name = "mimirwell-cli", about = "Headless CLI for MimirWell quotes, SimpleFIN sync, stock screening, digests & backups")]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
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
    #[arg(long)]
    tlh_report: bool,
    #[arg(long)]
    wash_check: bool,
    #[arg(long)]
    tax_reserve: bool,
    #[arg(long)]
    verify_ledger: bool,
}

fn default_db_path() -> PathBuf {
    mimirwell_core::default_db_path()
}

fn main() {
    let args = Args::parse();
    if let Some(Commands::MigrateDb {
        from,
        to,
        sqlite_path,
        host,
        port,
        database,
        username,
        tls_mode,
        ca_cert,
        timeout,
        force_overwrite,
    }) = args.command
    {
        let from_l = from.to_lowercase();
        let to_l = to.to_lowercase();
        if (from_l != "sqlite" && from_l != "postgres") || (to_l != "sqlite" && to_l != "postgres") {
            eprintln!("[mimirwell-cli] Error: --from and --to must be 'sqlite' or 'postgres'.");
            std::process::exit(1);
        }
        let sql_path = sqlite_path.unwrap_or_else(default_db_path);
        let open_side = |kind: &str| -> mimirwell_core::db_conn::DbConn {
            if kind == "sqlite" {
                let db = Database::open(&sql_path).unwrap_or_else(|e| {
                    eprintln!("[mimirwell-cli] Failed to open SQLite {}: {e}", sql_path.display());
                    std::process::exit(1);
                });
                mimirwell_core::db_conn::DbConn::Sqlite(db.conn)
            } else {
                let password = std::env::var("MIMIRWELL_DB_PASSWORD").unwrap_or_default();
                if password.is_empty() {
                    eprintln!("[mimirwell-cli] Error: MIMIRWELL_DB_PASSWORD must be set for PostgreSQL migration.");
                    std::process::exit(1);
                }
                let cfg = mimirwell_core::backend::BackendConfig::Postgres {
                    host: host.clone().unwrap_or_default(),
                    port,
                    database: database.clone().unwrap_or_default(),
                    username: username.clone().unwrap_or_default(),
                    tls_mode: tls_mode.into(),
                    ca_cert_path: ca_cert.clone(),
                    connect_timeout_secs: timeout,
                };
                let pg = mimirwell_core::db_conn::PgConnection::connect(cfg, password)
                    .unwrap_or_else(|e| {
                        eprintln!("[mimirwell-cli] PostgreSQL connect failed: {e}");
                        std::process::exit(1);
                    });
                mimirwell_core::db_conn::DbConn::Postgres(Box::new(pg))
            }
        };
        let mut src = open_side(&from_l);
        let mut dst = open_side(&to_l);
        let opts = mimirwell_core::migrate_db::MigrationOptions {
            force_overwrite,
            backup_dir: None,
        };
        match mimirwell_core::migrate_db::migrate_database(&mut src, &mut dst, &opts) {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_else(|_| format!("{report:?}"))
                );
                return;
            }
            Err(e) => {
                eprintln!("[mimirwell-cli] Migration failed: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Some(Commands::DbCheck {
        host,
        port,
        database,
        username,
        tls_mode,
        ca_cert,
        timeout,
    }) = args.command
    {
        let password = match std::env::var("MIMIRWELL_DB_PASSWORD") {
            Ok(p) if !p.is_empty() => p,
            _ => {
                eprintln!("[mimirwell-cli] Error: MIMIRWELL_DB_PASSWORD environment variable must be set and non-empty.");
                std::process::exit(1);
            }
        };
        match test_postgres_connection(
            &host,
            port,
            &database,
            &username,
            &password,
            tls_mode.into(),
            ca_cert.as_deref(),
            timeout,
        ) {
            Ok(report) => {
                let json = serde_json::to_string_pretty(&report)
                    .expect("Failed to serialize DbCheckReport");
                println!("{json}");
            }
            Err(e) => {
                eprintln!("[mimirwell-cli] PostgreSQL pre-flight check failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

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
        let prov = QuoteProvider::from_str_opt(&args.provider);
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

    if args.tlh_report {
        let cands = mimirwell_market::lots::find_tlh_candidates(&db).unwrap_or_default();
        println!("[mimirwell-cli] TLH Candidates: {}", cands.len());
        for c in cands {
            println!("  {} | loss={} | est_savings={} | wash_conflict={}", c.ticker, c.unrealized_loss, c.est_tax_savings, c.wash_sale_conflict);
        }
    }

    if args.wash_check {
        let lots = db.list_tax_lots().unwrap_or_default();
        let disposals = db.list_lot_disposals(None).unwrap_or_default();
        let mut trades = Vec::new();
        for l in &lots {
            trades.push(mimirwell_market::wash_sale::UnifiedTrade::from_lot(l));
        }
        for d in &disposals {
            trades.push(mimirwell_market::wash_sale::UnifiedTrade::from_disposal(d));
        }
        let ws = mimirwell_market::WashSaleEngine::new(30).detect_wash_sales(&trades);
        println!("[mimirwell-cli] Wash-Sale Conflicts Detected: {}", ws.len());
    }

    if args.tax_reserve {
        let summary = db.get_annual_tax_summary(2025).ok();
        println!("[mimirwell-cli] 2025 Tax Summary Available: {}", summary.is_some());
    }

    if args.verify_ledger {
        let imbalance: i64 = db.conn_query_imbalance_count().unwrap_or(0);
        println!("[mimirwell-cli] Ledger Integrity Audit (imbalanced_tx_count={})", imbalance);
        if imbalance > 0 {
            std::process::exit(2);
        }
    }
}
