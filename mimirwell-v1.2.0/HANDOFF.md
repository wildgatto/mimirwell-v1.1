# MimirWell — Version `v1.2.0` Handoff & Context

## 1. Current State (`v1.2.0`)

* **Status:** Compiles cleanly, `cargo test --workspace` passes (11/11), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest` passes.
* **Bug Fixes Included in `v1.2.0`:**
  * **Guided Statement & Book Import Wizard (`crates/mimirwell-core/src/io_ofx_csv.rs`, `db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Removed `Step 1 —`, `Step 2 —`, and `Step 3 —` prefixes in **6. Vault & Data Hub**. Added `preview_statement_import()` and `commit_statement_import()` across `.qfx`, `.ofx`, `.qif`, and `.csv` statements to detect exact `FITID` duplicates and potential matches (±4 days, exact amount on target account), presenting a **Review Statement Matches** modal with per-row actions (`Import as New`, `Accept Match & Clear (C)`, `Skip`) and quick presets before committing.
* **Tier 2 Features Shipped in `v1.2.0` (from `v1.1.9`):**
  * **Schema Migration (`PRAGMA user_version = 15`, `crates/mimirwell-core/src/db.rs`):** Added `tax_lots` table (in-place `CREATE TABLE IF NOT EXISTS` migration from `< 15`).
  * **Tax-Lot Tracking & Realized Gains (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `add_tax_lot`, `delete_tax_lot`, `list_tax_lots`, `dispose_tax_lots` (FIFO / LIFO / Specific ID with >365-day long-term vs. short-term gain classification), and `list_lot_disposals`, wired into **3. Portfolio & Alpha → Tax Lots & Gains**.
  * **Time-Weighted (TWR), Money-Weighted (MWR/IRR) & Sector Breakdown (`crates/mimirwell-market/src/analytics.rs`, `ui/src/App.tsx`):** Extended `PortfolioAnalytics` with sub-period chained `twr_pct`, XIRR bisection `mwr_irr_pct`, `sector_breakdown`, and exact `rebalance_delta_usd`.
  * **Tax & Financial Statements Exporter (`crates/mimirwell-core/src/reports.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `export_financial_report()` generating printable HTML and CSV exports for **Net Worth Statement**, **Income & Expense P&L**, and **Annual Tax Summary** (Dividends, Interest, Short-/Long-Term Realized Gains) in **6. Vault & Data Hub**.
  * **Automated Daily Net Worth Snapshots (`db.rs`, `src-tauri/src/lib.rs`, `crates/mimirwell-cli/src/main.rs`):** Added idempotent `record_daily_net_worth_snapshot()` invoked on desktop startup, during `mimirwell-cli --backup-dir`, and manually from **6. Vault & Data Hub**.
  * **Interactive Cash Flow Sankey & Period-over-Period Compare (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `get_cash_flow_sankey(months)` and `get_period_comparison(mode)` (`mom` / `yoy`), wired into **2. Cash & Flow → Sankey & Compare** with a zero-dependency SVG Sankey and click-to-drilldown register navigation.
  * **Historical Cohort Backtesting & Plan A vs. Plan B (`crates/mimirwell-planner/src/lib.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added 1928–2025 rolling 30-year 60/40 cohort backtesting, configurable withdrawal sequencing (`taxable_first`, `pro_rata`, `traditional_first`), dynamic spending guardrails (-10% / +5%), and side-by-side **Plan A vs. Plan B** comparison in **5. Retirement & Tax**.
  * **Zero-Based / Envelope Budget Mode (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `set_budget_mode("flexible" | "envelope")` and `get_envelope_budget_summary()` with **Ready to Assign**, rollover carry-forward, and per-envelope available balances in **2. Cash & Flow → Budgets & Bills**.
  * **Unit Tests:** Added `test_statement_preview_match_and_commit` (`io_ofx_csv.rs`), `v120_tests::tax_lots_snapshots_sankey_and_envelopes_work_offline` (`db.rs`), and `v120_planner_tests::historical_backtest_and_scenario_compare_run_cleanly` (`mimirwell-planner`).
  * Bumped workspace and Tauri bundle versions to `1.2.0` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 15;` (in-place `ALTER TABLE` and `CREATE TABLE IF NOT EXISTS` migrations from `< 15`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Prioritized Product Backlog (`v1.2.1+`)

**Bugs**

* *(None open — add newly discovered bugs here before starting Tier 3 work.)*

### Tier 3 — Planning Calculators, Local Vault & Polish (`v1.2.1+` Targets)

1. **SimpleFIN Account Mapping UI (`6. Vault & Data Hub`):** Account-matching table mapping external SimpleFIN accounts to local MimirWell accounts for opt-in Bridge users.
2. **365-Day Cash Flow Horizon & Custom Categories (`2. Cash & Flow`):** Extend the 90-day cash flow projection to selectable 30 / 90 / 180 / 365-day windows and allow custom asset/liability categories.
3. **Mortgage Refinance & Rent-vs.-Buy Calculator (`5. Retirement & Tax Lab`):** Compare current mortgage amortization vs. refinance break-even and rent-vs.-buy total wealth impact.
4. **Local Receipt Attachments & Ollama Extraction (`2. Cash & Flow`):** Attach local receipt PDFs/images to transactions (`~/.local/share/mimirwell/receipts/`) with optional local Ollama merchant/total extraction.
5. **Insurance Policy & Coverage Tracker (`6. Vault & Data Hub`):** Extend the Estate/ICE Binder with policy tracking (Term Life, Umbrella, Homeowners, Auto, LTC), renewal reminders, and coverage gap checks.
6. **Configurable Alerts, `.ics` Bill Calendar & Live FX Rates (`mimirwell-cli` / `mimirwell-core`):** Threshold alerts (low checking balance, spending spike, bill due within N days), `.ics` export for bills/dividends, and automatic FX rate updates.
7. **Optional Database Encryption (`SQLCipher` / Passphrase Lock):** Optional startup passphrase protection for `mimirwell.db`.
8. **PDF Statement Text/Table Extractor (`6. Vault & Data Hub`):** Local PDF-to-transactions parser feeding into the Statement Import Wizard for institutions that only offer PDF statements.
9. **Read-Only Spouse / Advisor HTML Snapshot (`6. Vault & Data Hub`):** Self-contained offline HTML net-worth & estate report paired with the ICE Binder.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.0/`.
