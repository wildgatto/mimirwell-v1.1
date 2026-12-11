# MimirWell — Version `v1.1.8` Handoff & Context

## 1. Current State (`v1.1.8`)
* **Status:** Compiles cleanly, `cargo test --workspace` passes (7/7), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest` passes.
* **Changes Included in `v1.1.8` (Bundle A — Daily Workflow Power-Up, from `v1.1.7`):**
  * **Schema Migration (`PRAGMA user_version = 13`, `crates/mimirwell-core/src/db.rs`):** Added idempotent `ensure_column()` migrations for `transactions.needs_review`, `smart_rules.normalized_payee`, and `smart_rules.priority`.
  * **Auto-Flagged Imports (`crates/mimirwell-core/src/io_ofx_csv.rs`, `simplefin.rs`):** Added `Database::insert_transaction_with_review()` so newly imported OFX/QFX/QIF/CSV and SimpleFIN transactions land in the review queue (`needs_review = true`).
  * **"Needs Review" Triage Inbox & Bulk Editor (`db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `bulk_set_needs_review`, `bulk_recategorize_transactions`, and `bulk_normalize_payees` (preserving `SUM(splits) == 0`), plus a **Needs Review** filter toggle, row checkboxes, and bulk triage bar (**Approve**, **Flag Review**, **Recategorize**, **Rename**) in **2. Cash & Flow → Register & Splits**.
  * **Smart Rules & Payee Normalizer UI (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `list_smart_rules`, `upsert_smart_rule`, `delete_smart_rule`, `preview_smart_rule`, `apply_smart_rules`, and `propose_smart_rules`, wired to a new **Smart Rules & Payees** subtab in **2. Cash & Flow** with priority ordering, live match preview, batch rule execution, and 1-click **Scan & Propose Rules** (100% offline-safe).
  * **Unit Tests:** Added `v118_tests::smart_rules_and_bulk_triage_preserve_double_entry` in `crates/mimirwell-core/src/db.rs` and updated `v116_tests` user_version check (`>= 12`).
  * Bumped workspace and Tauri bundle versions to `1.1.8` (`Cargo.toml` and `src-tauri/tauri.conf.json`).
* **Previously Shipped in `v1.1.7`:** Credit-normal display sign normalization (`Income`, `Liability`, `Equity`), cycle-safe `+ Parent` creation and bulk `Move` reparenting (`TaxBucket::Exempt` default + valid enum options), and dark-mode `<select>` contrast fix.

## 2. Database & Migration Constraints
* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 13;` (in-place `ALTER TABLE` migrations from `< 13`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Prioritized Product Backlog (`v1.1.9+`)

### Tier 1 — Immediate UI & Core Ledger Completions (`v1.1.9` Targets)
1. **Recurring Bills & Budgets Editor (`2. Cash & Flow`):** Add/edit/delete recurring bills and monthly category budget limits directly in the UI, plus a **Detect Subscriptions** scanner that flags recurring monthly charges from register history.
2. **Cross-Cutting `#Tags` & Custom Spending Watchlists (`2. Cash & Flow`):** Tag transactions across accounts (`#remodel`, `#travel`, `#tax-deductible`) and pin Watchlist spending cards on the dashboard.
3. **Goals & Debt Editor UI (`4. Goals & Debt Lab`):** Create/edit savings goals (target amount, target date, priority rank, linked account) and debt payoff parameters directly in the UI.
4. **SimpleFIN Account Mapping UI (`6. Vault & Data Hub`):** Account-matching table mapping external SimpleFIN accounts to local MimirWell accounts for opt-in Bridge users.

### Tier 2 — Portfolio Analytics, Tax Lots & Reporting (`v1.2.0` Targets)
5. **Tax-Lot Tracking & Realized Gains (`mimirwell-core` / `3. Portfolio & Alpha`):** Track acquisition date, shares, and cost basis per lot (FIFO / Specific ID) to compute realized short- vs. long-term capital gains and improve TLH swap accuracy.
6. **Time-Weighted (TWR) & Money-Weighted (MWR/IRR) Returns (`mimirwell-market`):** Compute true portfolio TWR and IRR alongside sector/asset-class allocation breakdown and target rebalancing deltas.
7. **Tax & Financial Statements Exporter (`6. Vault & Data Hub`):** Generate printable HTML/PDF and CSV reports for Net Worth Statement, Income & Expense P&L, and Annual Tax Summary (Dividends, Interest, Realized Gains).
8. **Automated Daily Net Worth Snapshots (`mimirwell-core` / `mimirwell-cli`):** Record an idempotent daily snapshot into `net_worth_snapshots` on app startup and via `mimirwell-cli --backup-dir` so historical trend charts populate automatically.
9. **Interactive Cash Flow Sankey & Period-over-Period Compare (`2. Cash & Flow`):** Zero-dependency SVG Sankey (Income → Expenses + Savings) and MoM/YoY category variance with click-to-drilldown.
10. **Historical Cohort Backtesting & Side-by-Side Retirement Scenarios (`5. Retirement & Tax Lab`):** Add historical rolling-sequence backtests alongside Monte Carlo, saved Plan A vs. Plan B comparison, configurable withdrawal sequencing, and dynamic spending guardrails.
11. **Zero-Based / Envelope Budget Mode Toggle (`2. Cash & Flow`):** Optional "Ready-to-Assign" envelope mode alongside flexible category limits.

### Tier 3 — Planning Calculators, Local Vault & Polish (`v1.2.x` Targets)
12. **365-Day Cash Flow Horizon & Custom Categories (`2. Cash & Flow`):** Extend the 90-day cash flow projection to selectable 30 / 90 / 180 / 365-day windows and allow custom asset/liability categories.
13. **Mortgage Refinance & Rent-vs.-Buy Calculator (`5. Retirement & Tax Lab`):** Compare current mortgage amortization vs. refinance break-even and rent-vs.-buy total wealth impact.
14. **Local Receipt Attachments & Ollama Extraction (`2. Cash & Flow`):** Attach local receipt PDFs/images to transactions (`~/.local/share/mimirwell/receipts/`) with optional local Ollama merchant/total extraction.
15. **Insurance Policy & Coverage Tracker (`6. Vault & Data Hub`):** Extend the Estate/ICE Binder with policy tracking (Term Life, Umbrella, Homeowners, Auto, LTC), renewal reminders, and coverage gap checks.
16. **Configurable Alerts, `.ics` Bill Calendar & Live FX Rates (`mimirwell-cli` / `mimirwell-core`):** Threshold alerts (low checking balance, spending spike, bill due within N days), `.ics` export for bills/dividends, and automatic FX rate updates.
17. **Optional Database Encryption (`SQLCipher` / Passphrase Lock):** Optional startup passphrase protection for `mimirwell.db`.
18. **PDF Statement Text/Table Extractor (`6. Vault & Data Hub`):** Local PDF-to-transactions parser feeding into the Statement Import Wizard for institutions that only offer PDF statements.
19. **Read-Only Spouse / Advisor HTML Snapshot (`6. Vault & Data Hub`):** Self-contained offline HTML net-worth & estate report paired with the ICE Binder.

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.1.8/`.
