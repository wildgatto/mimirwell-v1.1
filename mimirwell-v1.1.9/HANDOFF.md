# MimirWell — Version `v1.1.9` Handoff & Context

## 1. Current State (`v1.1.9`)
* **Status:** Compiles cleanly, `cargo test --workspace` passes (8/8), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest` passes.
* **Changes Included in `v1.1.9` (Tier 1 UI & Ledger Completions, from `v1.1.8`):**
  * **Schema Migration (`PRAGMA user_version = 14`, `crates/mimirwell-core/src/db.rs`):** Added idempotent `ensure_column()` migration for `goals.linked_account_id` plus new tables `transaction_tags` (indexed on `tag`), `spending_watchlists`, and `debt_items`.
  * **Recurring Bills, Budgets Editor & Subscription Scanner (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `upsert_budget`, `delete_budget`, `upsert_recurring_bill`, `delete_recurring_bill`, and offline `detect_subscriptions()` (scans register history for ~14/30/365-day recurring charges), wired into **2. Cash & Flow → Budgets & Bills** with inline CRUD and 1-click **+ Add Bill**.
  * **Cross-Cutting `#Tags` & Custom Spending Watchlists (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `set_transaction_tags`, `bulk_add_tag`, `list_tags`, `list_spending_watchlists`, `upsert_spending_watchlist`, and `delete_spending_watchlist`. Register rows now display clickable `#tag` chips, support `#tag` search/filtering, bulk tagging, and inline split-drawer tag editing. Added **2. Cash & Flow → Watchlists & #Tags** and **Pinned Spending Watchlists** cards on **1. Command Center**.
  * **Goals & Debt Editor UI (`db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `upsert_goal_full` (with optional linked Asset account live-balance sync), `delete_goal`, `list_debt_items`, `upsert_debt_item`, and `delete_debt_item`, wired into **4. Goals & Debt Lab** feeding persisted debts directly into the Snowball vs. Avalanche modeler.
  * **Unit Tests:** Added `v119_tests::bills_budgets_tags_watchlists_goals_and_debts_work_offline` in `crates/mimirwell-core/src/db.rs`.
  * Bumped workspace and Tauri bundle versions to `1.1.9` (`Cargo.toml` and `src-tauri/tauri.conf.json`).
* **Previously Shipped in `v1.1.8`:** `PRAGMA user_version = 13`, auto-flagged imports (`needs_review = true`), **Needs Review** triage inbox + bulk actions, and **Smart Rules & Payees** editor with live match preview and offline rule proposals.

## 2. Database & Migration Constraints
* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 14;` (in-place `ALTER TABLE` and `CREATE TABLE IF NOT EXISTS` migrations from `< 14`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Prioritized Product Backlog (`v1.2.0+`)

### Tier 2 — Portfolio Analytics, Tax Lots & Reporting (`v1.2.0` Targets)
1. **Tax-Lot Tracking & Realized Gains (`mimirwell-core` / `3. Portfolio & Alpha`):** Track acquisition date, shares, and cost basis per lot (FIFO / Specific ID) to compute realized short- vs. long-term capital gains and improve TLH swap accuracy.
2. **Time-Weighted (TWR) & Money-Weighted (MWR/IRR) Returns (`mimirwell-market`):** Compute true portfolio TWR and IRR alongside sector/asset-class allocation breakdown and target rebalancing deltas.
3. **Tax & Financial Statements Exporter (`6. Vault & Data Hub`):** Generate printable HTML/PDF and CSV reports for Net Worth Statement, Income & Expense P&L, and Annual Tax Summary (Dividends, Interest, Realized Gains).
4. **Automated Daily Net Worth Snapshots (`mimirwell-core` / `mimirwell-cli`):** Record an idempotent daily snapshot into `net_worth_snapshots` on app startup and via `mimirwell-cli --backup-dir` so historical trend charts populate automatically.
5. **Interactive Cash Flow Sankey & Period-over-Period Compare (`2. Cash & Flow`):** Zero-dependency SVG Sankey (Income → Expenses + Savings) and MoM/YoY category variance with click-to-drilldown.
6. **Historical Cohort Backtesting & Side-by-Side Retirement Scenarios (`5. Retirement & Tax Lab`):** Add historical rolling-sequence backtests alongside Monte Carlo, saved Plan A vs. Plan B comparison, configurable withdrawal sequencing, and dynamic spending guardrails.
7. **Zero-Based / Envelope Budget Mode Toggle (`2. Cash & Flow`):** Optional "Ready-to-Assign" envelope mode alongside flexible category limits.

### Tier 3 — Planning Calculators, Local Vault & Polish (`v1.2.x` Targets)
8. **SimpleFIN Account Mapping UI (`6. Vault & Data Hub`):** Account-matching table mapping external SimpleFIN accounts to local MimirWell accounts for opt-in Bridge users.
9. **365-Day Cash Flow Horizon & Custom Categories (`2. Cash & Flow`):** Extend the 90-day cash flow projection to selectable 30 / 90 / 180 / 365-day windows and allow custom asset/liability categories.
10. **Mortgage Refinance & Rent-vs.-Buy Calculator (`5. Retirement & Tax Lab`):** Compare current mortgage amortization vs. refinance break-even and rent-vs.-buy total wealth impact.
11. **Local Receipt Attachments & Ollama Extraction (`2. Cash & Flow`):** Attach local receipt PDFs/images to transactions (`~/.local/share/mimirwell/receipts/`) with optional local Ollama merchant/total extraction.
12. **Insurance Policy & Coverage Tracker (`6. Vault & Data Hub`):** Extend the Estate/ICE Binder with policy tracking (Term Life, Umbrella, Homeowners, Auto, LTC), renewal reminders, and coverage gap checks.
13. **Configurable Alerts, `.ics` Bill Calendar & Live FX Rates (`mimirwell-cli` / `mimirwell-core`):** Threshold alerts (low checking balance, spending spike, bill due within N days), `.ics` export for bills/dividends, and automatic FX rate updates.
14. **Optional Database Encryption (`SQLCipher` / Passphrase Lock):** Optional startup passphrase protection for `mimirwell.db`.
15. **PDF Statement Text/Table Extractor (`6. Vault & Data Hub`):** Local PDF-to-transactions parser feeding into the Statement Import Wizard for institutions that only offer PDF statements.
16. **Read-Only Spouse / Advisor HTML Snapshot (`6. Vault & Data Hub`):** Self-contained offline HTML net-worth & estate report paired with the ICE Binder.

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.1.9/`.
