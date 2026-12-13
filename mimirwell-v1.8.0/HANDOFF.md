# MimirWell — Version `v1.8.0` Handoff & Context

## 1. Current State (`v1.8.0` — Market Comps, Business Print/Recurring/P&L, Regex & Split Rules, Dividend Calendar, Household Sync & Mobile Snapshot)

* **Status:** Created `mimirwell-v1.8.0/` from `v1.7.0`, upgraded SQLite schema to `PRAGMA user_version = 24`, and implemented all 5 `v1.8.0` backlog items across `mimirwell-property`, `mimirwell-business`, `mimirwell-core`, `mimirwell-market`, `src-tauri`, and the React UI (`PropertyHub.tsx`, `BusinessHub.tsx`, `CashFlowHub.tsx`, `StatementImportModal.tsx`, `PortfolioHub.tsx`, `VaultHub.tsx`).
* **Verification (All Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **48 tests passed, 0 failed** (`2` in `mimirwell-ai`, `3` in `mimirwell-business`, `25` in `mimirwell-core` lib, `6` in `core_tests`, `4` in `mimirwell-market`, `4` in `mimirwell-planner`, `4` in `mimirwell-property`).
  * `npm --prefix ui run build`: `tsc && vite build` (`57` modules transformed) compiled cleanly (`dist/assets/index-D5X6EyPE.js`, `dist/assets/index-bwmFYQnH.css`) with zero TypeScript errors.
  * `./target/release/mimirwell-cli --run-screener --digest`: ran cleanly.
  * Desktop bundle build (`build_v1.sh` / `cargo tauri build`): confirmed successful by user.
* **Schema & Dependencies:** `PRAGMA user_version = 24;` (added `is_regex`, `min_amount`, `max_amount`, `split_template_json` on `smart_rules`; added `property_market_cache` and `biz_recurring_invoices` tables; added `regex = "1"` to `mimirwell-core`).

---

## 2. Implemented in `v1.8.0`

### 1. Live Online Property & Vehicle Comps, Valuation Chart & Ledger Write-Back (`mimirwell-property`, `property_db.rs`, `PropertyHub.tsx`)
* **Market Comps & Benchmarks (`fetch_and_cache_property_benchmarks`, `parse_fred_hpi_csv`):** Optional live fetch of public FRED/FHFA `USSTHPI` House Price Index CSV (4s timeout) with local SQLite caching (`property_market_cache`) and 100% offline baseline fallback (`baseline_market_benchmarks`). Clickable benchmark chips apply YoY % directly to `Market Index Δ %`.
* **Per-Property Valuation History Chart:** Interactive SVG polyline chart in `PropertyHub.tsx` plotting chronological `property_valuations` with min/max bounds.
* **Ledger Balance Write-Back (`sync_property_value_to_ledger`):** Posts a balanced double-entry valuation adjustment (`SUM(splits) == 0`) between the property's linked `asset_account_id` and `Equity:Valuation Adjustments`.

### 2. Printable/PDF Invoices & Quotes, Recurring Invoices & Business P&L (`mimirwell-business`, `business_db.rs`, `BusinessHub.tsx`)
* **Printable HTML / Save-to-PDF (`render_biz_invoice_html`, `render_biz_quote_html`):** Print-styled, HTML-escaped invoice & quote templates with in-app preview modal (`Print / Save PDF` + `Download .html`).
* **Recurring Invoice Schedules (`biz_recurring_invoices`, `run_due_biz_recurring_invoices`):** Create, list, delete, and generate due recurring invoices, automatically advancing `next_issue_date` by `cadence_days`.
* **Business P&L & Schedule C Summary (`get_business_pnl_report`):** Summarizes annual invoiced revenue, collected cash, outstanding AR, business-tagged ledger expenses mapped to IRS Schedule C lines (`map_schedule_c_line`), and Net Business Profit.

### 3. Regex / Amount-Range Smart Rules, Paycheck Split Templates & Import Preview (`db.rs`, `io_ofx_csv.rs`, `CashFlowHub.tsx`, `StatementImportModal.tsx`)
* **Enhanced Smart Rules (`smart_rule_matches`, `upsert_smart_rule_full`):** Supports case-insensitive `regex` patterns, `min_amount` / `max_amount` range filters, and multi-split templates (`SplitTemplateLine` percentage or fixed-dollar legs with remainder routed to `target_account_id`, preserving `SUM(splits) == 0`).
* **Auto-Categorize Preview (`preview_statement_import_filtered`, `StatementImportModal.tsx`):** Matches Smart Rules during CSV/OFX preview and displays `Auto-Rule` suggestions (target account, normalized payee, split-template badge) prior to commit.

### 4. Portfolio Benchmarking & 12-Month Dividend Payout Calendar (`mimirwell-market/src/analytics.rs`, `PortfolioHub.tsx`)
* **12-Month Dividend Payout Calendar (`dividend_calendar`):** Groups projected annual dividends across Jan–Dec by ticker and cadence (`Monthly` vs. quarterly Mar/Jun/Sep/Dec) and renders a 12-month calendar grid in `PortfolioHub.tsx`.
* **TWR / MWR vs. SPY Benchmark:** Continues displaying `twr_pct`, `mwr_irr_pct`, and `PortfolioBenchmarkChart`.

### 5. Household Multi-Device Encrypted Sync & Mobile Companion Snapshot (`db.rs`, `VaultHub.tsx`)
* **Encrypted Snapshot Sync (`push_sync_snapshot`, `inspect_sync_snapshot`, `pull_sync_snapshot`):** Exports/imports HMAC-SHA256 authenticated `.mwbak` snapshots + `sync_manifest.json` via a user-chosen sync folder (Google Drive / Syncthing), automatically creating a local `VACUUM INTO` safety backup (`pre_sync_*.db`) before restoring.
* **Mobile Companion Read-Only HTML (`export_mobile_companion_html`):** Exports a self-contained, mobile-responsive, offline-readable HTML dashboard (Net Worth, Accounts, Property, Business AR, Recent 30 Transactions).

---

## 3. Next Actions
* **Linux Desktop Bundle:** Run `./build_v1.sh` inside `mimirwell-v1.8.0/` to generate `.deb` / `.rpm` / `.AppImage` bundles.
* **Windows Installers:** Run `.\build_windows.ps1` on Windows or trigger `.github/workflows/build.yml`.
