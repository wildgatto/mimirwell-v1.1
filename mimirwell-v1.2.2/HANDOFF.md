# MimirWell — Version `v1.2.2` Handoff & Context

## 1. Current State (`v1.2.2`)

* **Status:** All 3 `v1.2.1` bugs fixed and all 9 Tier 3 features shipped. Compiles cleanly, `cargo test --workspace` passes (14/14), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Bug Fixes Included in `v1.2.2` (from `v1.2.1`):**
  * **Statement Account Creation & Balance Alignment (`io_ofx_csv.rs`, `db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `inspect_statement_metadata()` (extracts `<ORG>`, `<ACCTID>`, `<ACCTTYPE>`/`<CCACCTFROM>`/`<INVACCTFROM>`, `<CURDEF>`, `<LEDGERBAL>`) and `Database::set_account_ending_balance()` (posts a balanced `Opening Balances` equity adjustment maintaining `SUM(splits) == 0`). The Statement Import Wizard now supports 1-click **+ Create Account from Statement** and setting the ending balance from QFX or user input.
  * **Auto-Built Investment Portfolios & Parent Rollup (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `Database::sync_investment_portfolios()` (auto-builds holdings for leaf investment accounts with balances), updated `get_account_tree()` so holdings market values roll up cleanly to parent accounts without double-counting, and added `Database::get_investment_rollups()` + the **Investment Account Rollup** table in **3. Portfolio & Alpha → Holdings**.
  * **Dynamic Header Version (`src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `get_app_version` command and replaced hardcoded `Wealth OS v1.1` with dynamic `Wealth OS v{appVersion}`.
* **Tier 3 Features Shipped in `v1.2.2`:**
  * **Schema Migration (`PRAGMA user_version = 16`, `db.rs`):** Added idempotent tables `simplefin_mappings`, `custom_categories`, `receipt_attachments`, `insurance_policies`, and `alert_rules`.
  * **SimpleFIN Account Mapping UI (`simplefin.rs`, `db.rs`, `App.tsx`):** Persists external-to-local account mappings and routes SimpleFIN syncs into mapped local accounts.
  * **30 / 90 / 180 / 365-Day Cash Flow Horizon & Custom Categories (`db.rs`, `App.tsx`):** Selectable forecast horizon buttons plus custom Asset/Liability category CRUD in **2. Cash & Flow**.
  * **Mortgage Refinance & Rent-vs.-Buy Calculator (`mimirwell-planner/src/lib.rs`, `App.tsx`):** Amortization break-even, net lifetime savings, and multi-year Rent-vs.-Buy wealth comparison in **5. Retirement & Tax**.
  * **Local Receipt Attachments & Optional Ollama Extraction (`db.rs`, `mimirwell-ai/src/lib.rs`, `App.tsx`):** Stores local PDF/image receipts under `~/.local/share/mimirwell/receipts/` with offline-safe optional Ollama merchant/total extraction.
  * **Insurance Policy & Coverage Gap Tracker (`db.rs`, `App.tsx`):** Policy CRUD (Homeowners, Auto, Umbrella, Term Life, LTC, Health) with automated coverage gap and 60-day renewal warnings in **6. Vault & Data Hub**.
  * **Configurable Alerts, `.ics` Bill Calendar & Live FX Rates (`db.rs`, `io_ofx_csv.rs`, `mimirwell-cli`, `App.tsx`):** Threshold alerts (low cash, bill due within N days, MoM spending spike) feeding Command Center Action Inbox, RFC 5545 `.ics` bill export (`--export-ics`), and optional live FX refresh (`--update-fx`).
  * **Optional Vault Passphrase Lock (`db.rs`, `App.tsx`):** Pure-Rust salted iterated SHA-256 startup passphrase lock gate in **6. Vault & Data Hub** (preserves standard SQLite WAL portability).
  * **Local PDF Statement Extractor (`io_ofx_csv.rs`):** Pure-Rust `FlateDecode` PDF text/table parser (with `pdftotext` fallback when installed) wired directly into `preview_statement_import()`.
  * **Read-Only Spouse / Advisor HTML Snapshot (`reports.rs`, `mimirwell-cli`, `App.tsx`):** Self-contained offline HTML net-worth, holdings rollup, insurance, bills, and ICE Binder report (`--advisor-snapshot`).
* **Unit Tests:** Added `v122_bugfix_tests`, `v122_tier3_tests` (`db.rs`), and `v122_planner_tests` (`mimirwell-planner`).
* Bumped workspace and Tauri bundle versions to `1.2.2` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 16;` (idempotent `CREATE TABLE IF NOT EXISTS` migrations from `< 16`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.3+`)

* Live desktop QA on Fedora across all new `v1.2.2` panels (QFX account creation & balance alignment, investment parent rollups, PDF statement preview, and passphrase lock).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.2/`.
