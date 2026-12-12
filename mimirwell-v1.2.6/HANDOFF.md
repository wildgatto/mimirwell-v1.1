# MimirWell — Version `v1.2.6` Handoff & Context

## 1. Current State (`v1.2.6`)

* **Status:** Compiles cleanly with 0 warnings, `cargo test --workspace` passes (19/19), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Enhancements Included in `v1.2.6` (from `v1.2.5`):**
  * **Schema Migration (`PRAGMA user_version = 18`, `crates/mimirwell-core/src/db.rs`):** Added idempotent `tickers`, `ticker_price_history`, and `quote_settings` tables.
  * **QFX / Statement Importer Date Filter (`crates/mimirwell-core/src/io_ofx_csv.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `preview_statement_import_filtered()` with optional `date_from` / `date_to` filtering (reporting `filtered_out_count` before match/dedupe) and **All Dates / Last 3M / Last 6M / Last 9M / Custom** date-range controls in the Statement Import Wizard.
  * **Cash Flow Register (All Accounts & Account View) Date Filter (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `get_account_register_filtered()` (preserving accurate running balances on single accounts while filtering emitted rows by `date_from` / `date_to`) and **All Dates / Last 3M / Last 6M / Last 9M / Custom** filter controls in **2. Cash & Flow**.
  * **Holdings Ticker Database & Manual Pricing (`crates/mimirwell-core/src/db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/TickerQuotesPanel.tsx`, `ui/src/App.tsx`):** Added `list_tickers`, `upsert_ticker`, `set_ticker_manual_price`, `delete_ticker`, and `list_ticker_price_history` with per-ticker `manual_override` locks and auto-sync from existing holdings/snapshots, wired into **3. Portfolio & Alpha → Ticker DB & Quotes**.
  * **Dynamic Investment Account Valuation (`crates/mimirwell-core/src/db.rs`):** Upgraded `get_account_tree()` and `list_holdings()` to join `tickers` dynamically (`shares * tickers.last_price` via `rust_decimal::Decimal`, falling back to `holdings.current_price`), keeping investment account rollups and net worth synchronized without mutating ledger splits (`SUM(splits) == 0`).
  * **Multi-Provider API & Web-Scraping Quote Engine (`crates/mimirwell-market/src/quotes.rs`, `src-tauri/src/lib.rs`, `crates/mimirwell-cli/src/main.rs`, `ui/src/components/TickerQuotesPanel.tsx`):** Added persisted `quote_settings` (ordered provider fallback chain, optional API keys, timeout, and web-scraping toggle) supporting **Yahoo Finance API**, **Stooq CSV API**, **Finnhub**, **Twelve Data**, **Alpha Vantage**, and HTML scrapers for **Google Finance**, **MarketWatch**, and **Yahoo Finance**, plus live single-ticker **Test Quote** and async `refresh_quotes_report` (100% offline-safe).
  * **Unit Tests:** Added `v126_tests::ticker_db_dynamic_valuation_and_date_filters_work_offline` (`db.rs`) and `quote_parser_tests::offline_parsers_extract_prices_cleanly` (`mimirwell-market/src/quotes.rs`).
  * Bumped workspace and Tauri bundle versions to `1.2.6` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 18;` (idempotent `CREATE TABLE IF NOT EXISTS` migrations from `< 18`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.7+`)

* Live desktop QA on Fedora across `v1.2.5`–`v1.2.6` flows:
  * QFX importer date presets (`Last 3M`, `6M`, `9M`, custom range) + `filtered_out_count` reporting.
  * Cash Flow All Accounts register date presets and custom date range.
  * **3. Portfolio & Alpha → Ticker DB & Quotes**: manual price edits, Manual Lock protection, dynamic investment account rollup recalculation, provider fallback ordering, and Google Finance / API quote refreshes.
  * `v1.2.5` AI settings persistence, QFX categorization progress/cancel/offline fallback, and parent-bucket rollups.
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.6/`.
