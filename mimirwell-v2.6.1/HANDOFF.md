# MimirWell — Version `v2.6.1` Handoff & Context

## 0. `v2.6.1` Release Bump, Backlog Completion & Full QA Verification (2026-12-17)

* **Status:** Created `mimirwell-v2.6.1/` from `mimirwell-v2.6.0/`, bumped workspace & Tauri version to `2.6.1` (`Cargo.toml`, `src-tauri/tauri.conf.json`), and updated root `AGENTS.md` to point to `mimirwell-v2.6.1/`.
* **Completed `v2.6` Backlog Items:**
  * **Tauri `thiserror` Error Taxonomy:** Added `src-tauri/src/error.rs` (`AppError` implementing `thiserror::Error`, `serde::Serialize`, and `From` conversions + `AppResult<T>`), replacing `Result<_, String>` Tauri command signatures across `src-tauri/src/lib.rs`, `property_phase2_commands.rs`, and `property_phase3_commands.rs`.
  * **`f64` → `Decimal` Sweep:** Enabled `serde-with-float` on `rust_decimal` in `Cargo.toml` and converted money/share fields in `crates/mimirwell-business/src/solo_retirement.rs` and `crates/mimirwell-market/src/options_wheel.rs` to `rust_decimal::Decimal` while preserving JSON `number` wire format for the React UI. Confirmed `property_phase2_db.rs`, `property_phase3_db.rs`, `phase2_engines.rs`, `phase3_engines.rs`, `property_db.rs`, `biz_ops_db.rs`, and `db.rs` already use `Decimal` for accounting balances.
  * **Wash-Sale Engine Production Wiring:** Verified `WashSaleEngine::evaluate_proposed_sale` is wired into `simulate_pre_trade` (`crates/mimirwell-market/src/lots.rs`) and `generate_rebalance_basket` (`crates/mimirwell-market/src/xray.rs`), and enriched `lots.rs` to include `ws.purchase_date` in `wash_sale_reason`.
  * **Non-Test `.unwrap()` Triage & Clippy Cleanup:** Audited non-test `.unwrap()`/`.expect()` calls across `crates/*/src/` and `src-tauri/src/` (29 total outside `#[cfg(test)]`), replaced remaining non-test `.unwrap()` calls in `db.rs`, `io_ofx_csv.rs`, and `phase2_engines.rs` with safe pattern matching, and ran `cargo clippy --fix --workspace --all-targets`.
  * **Frontend Vitest Suite:** Added `vitest`, `jsdom`, `@testing-library/react`, and `@testing-library/jest-dom` to `ui/package.json` (`npm --prefix ui test`), added `ui/vitest.config.ts`, created `ui/src/__tests__/api.mock.test.ts` (mocked `@tauri-apps/api/core`) and `ui/src/__tests__/charts.test.tsx` (6 tests), and wired `npm --prefix ui test` into `scripts/run_release_qa.sh`.
  * **Property Phase-2/3 Crate Split & DB Guard Notes:** Confirmed `mimirwell-property` holds pure-Rust domain models/engines while `mimirwell-core` (`property_db.rs`, `property_phase2_db.rs`, `property_phase3_db.rs`) holds `impl Database` persistence (matching `mimirwell-business` / `biz_ops_db.rs`), and `property_maint_tasks` / `property_systems` are already implemented. Double-entry `SUM(splits) == 0` is enforced at import/mutation time via `LedgerError::UnbalancedTransaction` and audited via `get_ledger_imbalance_count()`.
* **Verification (`./scripts/run_release_qa.sh` on `qa-vm`, `/tmp/qa_report.log`):**
  * `cargo test --workspace`: **92 passed / 0 failed**.
  * `npm --prefix ui run build`: compiled cleanly (`built in 1.69s`).
  * Headless E2E (`wdio` + `tauri-driver` under `xvfb-run`): **2/2 spec files passed** (`hubs.e2e.js` 2 passing, `smoke.e2e.js` 1 passing).
  * Ollama Visual QA (`qwen3-vl:8b`): **10/10 screenshots passed** (`01-command.png` through `10-portfolio-subtabs.png`), `=== ALL QA CHECKS PASSED for mimirwell-v2.6.1 ===`.

## 1. Automated Linux QA & Release E2E Pipeline (`chore/setup-qa-pipeline`)

* **QA VM:** `qa-vm` (`greg@192.168.0.116`, Proxmox VMID `102`, Ubuntu 26.04) provisioned via `scripts/setup_qa_vm.sh` (`tauri-driver`, `WebKitWebDriver` / `webkitgtk-webdriver`, `xvfb-run`, `dbus-x11`, `sccache`, `nodejs` v22.22.1).
* **Ollama Server:** `http://ai.home.fam-lee.net:11434` (`qwen3-vl:8b` for visual QA, `qwen2.5-coder:7b` for `aider` auto-fix).
* **Pipeline Files:**
  * `scripts/setup_qa_vm.sh` — idempotent QA VM provisioning script.
  * `e2e/wdio.conf.js` & `e2e/specs/smoke.e2e.js` — WebdriverIO + `tauri-driver` headless E2E suite (`data-testid="nav-*"` added to primary nav in `ui/src/App.tsx`).
  * `scripts/ai_review.py` — sends captured screenshots + `/tmp/e2e.log` to `qwen3-vl:8b` for strict JSON pass/fail review.
  * `scripts/build_test_fix.sh` — local `MAX_RETRIES=3` build → E2E → Ollama visual QA → `aider` auto-fix loop on an isolated `ai-autofix/*` branch.
  * `scripts/run_release_qa.sh` — one-command remote runner from `ai`: syncs the current release folder to `qa-vm`, runs `cargo test --workspace`, `npm --prefix ui run build`, `cargo build`, starts Vite (`:1420`) + `xvfb-run` + `wdio`, and runs `scripts/ai_review.py`.
* **Running QA for Any New Release:**
  ```bash
  cd mimirwell-v<VERSION> && ./scripts/run_release_qa.sh 2>&1 | tee /tmp/qa_report.log
  ```
* **Feeding QA Results Back to an Agent:**
  * Share `/tmp/qa_report.log` (which includes `cargo test`, `clippy`, `wdio` results, and `ai_review.py` JSON defects) with your coding agent. **Agents should automatically fix any QA issues, test failures, or visual defects reported in `/tmp/qa_report.log` and re-run `./scripts/run_release_qa.sh` to verify**, or run `./scripts/build_test_fix.sh` on `qa-vm` to auto-patch with `aider` (`MAX_RETRIES=3` on an isolated `ai-autofix/*` branch).

## 1a. Current State (`v2.5.4`, history below)

* **Status:** Created `mimirwell-v2.5.4/` from `v2.5.3/`, bumped workspace & Tauri version to `2.5.4` (`Cargo.toml`, `src-tauri/tauri.conf.json`), and confirmed root `AGENTS.md` points to `mimirwell-v2.5.4/`.

* **Completed in `v2.5.4`:**

  * **Merchant Velocity, Period-over-Period Spend Explorer & Household Partner Settlement (`CashFlowHub.tsx` & `SpendingInsightsPanel.tsx`):**
    * Added `CategoryVelocityRow`, `MerchantYtdRow`, `SpendExplorerSummary`, and `PartnerSettlementResult` in `crates/mimirwell-core/src/models.rs`.
    * Added `Database::get_spend_explorer_summary` and `Database::compute_household_settlement` in `crates/mimirwell-core/src/db.rs` (using `rust_decimal::Decimal` exclusively, with unit test `v254_spend_explorer_and_household_settlement_work_offline`).
    * Exposed `get_spend_explorer_summary` and `compute_household_settlement` in `src-tauri/src/lib.rs` and `ui/src/api.ts`.
    * Wired MoM/YoY 6-month category velocity sparklines, one-off tag exclusion (`one-off, non-recurring`), and merchant-level YTD rollups + velocity % into `SpendingInsightsPanel.tsx` (`Merchants & Spend Explorer` tab) and `CashFlowHub.tsx` (`Sankey & Variance` tab), plus the Joint/Personal Split Settlement calculator in `SpendingInsightsPanel.tsx` (`Household & Settlement` tab).
  * **Ledger Audit Trail, Integrity Health Check & Beancount/CSV Archival Export (`VaultHub.tsx`):**
    * Added `export_beancount` and `export_ledger_audit_csv` in `crates/mimirwell-core/src/io_ofx_csv.rs` (with unit test `test_export_beancount_and_audit_csv`), exposed in `src-tauri/src/lib.rs` and `ui/src/api.ts`.
    * Wired `api.getLedgerImbalanceCount()` (`SUM(splits) == 0` health badge + **Re-Verify Ledger**), `api.listLedgerAuditLog()` (searchable/filterable append-only audit log table), **Export Beancount (.beancount)**, and **Export Audit Log (.csv)** into `ui/src/components/hubs/VaultHub.tsx`.
  * **Subscription Creep & Price-Hike Detector Fix (`db.rs`, `CashFlowHub.tsx`, `SpendingInsightsPanel.tsx`, `V25EnginesPanel.tsx`):**
    * Moved `<SubscriptionPriceHikePanel />` from the global bottom of `CashFlowHub.tsx` into `SpendingInsightsPanel.tsx` (`Subscriptions & Hikes` sub-tab) so it no longer renders on every Cash & Flow tab.
    * Fixed `Database::detect_subscription_price_hikes` in `crates/mimirwell-core/src/db.rs` to query `recurring_bills.description`/`is_income = 0` and `transactions.description`/`date`, plus fall back to `detect_subscriptions()` for recurring ledger payees.
  * **Verification (2026-12-16):**
    * `cargo test --workspace` passed: **88 passed / 0 failed** (`mimirwell-ai` 3, `mimirwell-business` 6, `mimirwell-core` 33 unit + 8 integration, `mimirwell-market` 13 unit + 3 e2e, `mimirwell-planner` 17, `mimirwell-property` 5).
    * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly.

* **Next Steps (`v2.5.5+` — Scoped Property Maintenance & CapEx Suite):**

  * **Preventive Maintenance Schedule & Reminders (`property_maint_tasks`):** Recurring per-property/vehicle tasks (`cadence_days` or mileage interval, `last_completed_date`, `next_due_date`, `estimated_cost`, `On Track`/`Due Soon`/`Overdue` status) with 1-click **"Mark Complete & Log Cost"** that updates `next_due_date` and inserts a `property_maintenance` record.
  * **Home Systems, Appliances & Warranty Registry (`property_systems`):** Track major systems (`Roof`, `HVAC`, `Water Heater`, `Electrical`, `Appliances`, `Plumbing`) with `installed_year`, `expected_lifespan_yrs`, `replacement_cost`, `warranty_expires`, `model_serial`, and `installer_vendor`, computing Remaining Useful Life (RUL) and Annual CapEx Reserve Needed.
  * **CapEx vs. Repair Tax-Basis Rollup & Ledger Posting:** Separate Schedule E Repairs from Capital Improvements (adjusted basis), add a YTD spend vs. `annual_maintenance_budget` + 1%–2% home-value benchmark bar, and add optional **"Post to Ledger"** (`SUM(splits) == 0`).
  * **Contractor / Vendor Directory & Receipt Linking:** Filter maintenance history by `category`, `vendor`, `CapEx only`, or `year`, and link receipts/invoices.

* **Completed in `v2.5.3`:**

  * **Status:** Created `mimirwell-v2.5.3/` from `v2.5.2/`, bumped workspace & Tauri version to `2.5.3`, and updated root `AGENTS.md`.

* **Completed in `v2.5.3`:**

  * **Lifetime Cash-Flow, Tax-Bracket & SoRR Timeline UI:** Created `ui/src/components/LifetimeTimelinePanel.tsx` and wired it into `ui/src/components/hubs/RetirementTaxHub.tsx`, calling `api.simulateLifetimeTimeline` with interactive parameters, milestone editor, SVG age-to-95 stacked cash-flow/tax chart, 1929/1966/1973/2000/2008 historical sequence-of-returns stress tests, and state relocation tax arbitrage summary.
  * **ETF Look-Through Overlap & 20-Year Fee Drag UI:** Wired `api.analyzeEtfOverlapAndFees` into `ui/src/components/PortfolioXRayPanel.tsx` to display weighted expense ratio (bps), annual fee, 20-year compounded fee drag, top underlying single-stock overlap, and per-ETF fee drag breakdown.
  * **TLH Replacement Pairs & Cash-Sweep Rules UI:** Created `ui/src/components/TlhPairsAndCashSweepPanel.tsx` and wired it into the `taxlots` tab of `ui/src/components/hubs/PortfolioHub.tsx`, calling `api.getTlhReplacementPairs` and `api.evaluateCashSweepRules` against live liquid `Asset` accounts from `api.getAccountTree()`.
  * **One-Click "Repair $0.00 Brokerage Splits":** Added `Database::repair_self_canceling_brokerage_splits` in `crates/mimirwell-core/src/db.rs` (with unit test `repair_self_canceling_brokerage_splits_preserves_zero_sum`), exposed `repair_self_canceling_brokerage_splits` in `src-tauri/src/lib.rs` and `api.repairSelfCancelingBrokerageSplits()` in `ui/src/api.ts`, and added the **Repair $0.00 Brokerage Splits** button in `PortfolioHub.tsx` to retroactively re-point historical self-canceling `Security Purchase`/`Security Sale` splits to `Investment Funding & Equity` while preserving `SUM(splits) == 0`.
  * **Live Portfolio & Cash Flow Hydration for Retirement & Tax:** Hydrated initial `taxable_balance`, `traditional_balance`, `roth_balance`, and `annual_spending` in `App.tsx` (on initial load) and `LifetimeTimelinePanel.tsx` from live `listHoldings()`, `getAccountTree()`, and `getMonthlyCashflowBars(12)`, plus added a **Sync Portfolio & Cash Flow** button in `RetirementTaxHub.tsx`.
  * **Verification (2026-12-15):**
    * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly.
    * `cargo test --workspace` passed: **86 passed / 0 failed** (`mimirwell-ai` 3, `mimirwell-business` 6, `mimirwell-core` 31 unit + 8 integration, `mimirwell-market` 13 unit + 3 e2e, `mimirwell-planner` 17, `mimirwell-property` 5).

* **Next Steps (`v2.5.4+`):**

  * **Merchant Velocity, Period-over-Period Spend Explorer & Household Partner Settlement** in `CashFlowHub.tsx`.
  * **Ledger Audit Trail & Beancount/CSV Archival Export** in `VaultHub.tsx` (surfacing `get_ledger_imbalance_count()`).

## 1a. Current State (`v2.5.4`/`v2.5.5` — Property Phase-2/3 Engines, Wash-Sale Fix, Repo Hygiene) & `v2.6.0` Prep (2026-12-16)

* **Git milestone:** Commit `cb38579` ("feat: release v2.5.3, v2.5.4, v2.5.5 with property phase-2/3 engines and wash-sale fixes"; 353 files changed, +49499/-2458) with annotated tags `v2.5.4` and `v2.5.5`. Tags for `v2.5.0`–`v2.5.3` were NOT backfilled (open question).

* **Verified:** `cargo test --workspace` on v2.5.5 → EXIT 0, **92 passed / 0 failed** (`/tmp/mw_cargo_test_v255.log`); UI production build passed. Wash-sale fix verified: `simulate_trade` → `mimirwell-market/src/lots.rs::simulate_pre_trade`, lenient date parsing (`parse_start_of_day_utc`), case-insensitive ticker matching, `WashSaleEngine::evaluate_proposed_sale` (exposed but **not yet wired to a production caller**), 3 e2e tests in `crates/mimirwell-market/tests/wash_sale_e2e.rs`.

* **v2.6.0 tree created:** copied from v2.5.5 excluding `target/`, `ui/node_modules/`, `ui/dist/`; workspace `Cargo.toml` and `src-tauri/tauri.conf.json` bumped to `2.6.0`; root `AGENTS.md` now points to `mimirwell-v2.6.0/`.

* **Architecture assessment findings (measured, 2026-12-16):**

  * Money types mixed: **643 `f64`** vs **2103 `Decimal`** annotations across v2.5.5 Rust sources — violates the "Decimal only, never f64" constraint; needs a sweep of balance/money paths.
  * No DB-level double-entry enforcement: the only `CHECK` guards in `mimirwell-core/src/db.rs` are singleton-table constraints (~lines 558, ~880). The ledger invariant `SUM(splits) == 0` rests entirely on app code + runtime `get_ledger_imbalance_count()`; a trigger/constraint should enforce it.
  * Error handling: **35 `Result<_, String>`**, **0 thiserror types** — no error taxonomy across the Tauri boundary.
  * Panic surface: **478 `.unwrap()` + 35 `.expect(`** in crate/src + src-tauri/src (wash_sale.rs improved by the fix, but total still large).
  * Crate placement inconsistent: property phase-2/3 DB tables live in `mimirwell-core` (`property_phase2_db.rs`, `property_phase3_db.rs`) while engines live in `mimirwell-property` (`phase2_engines.rs`, `phase3_engines.rs`).
  * **Zero frontend tests** (`ui/src/**/*.test.*` empty) — plan a vitest layer with mocked `ui/src/api.ts`.
  * Repo pattern: whole-project-per-release trees duplicate the full app each release (drift risk); consider tags on one evolving tree instead.

* **v2.6 backlog status:** (1) DB-level ledger trigger enforcing balanced splits - DONE in v2.6.0 (see progress note below); (2) f64-to-Decimal sweep on money paths; (3) thiserror taxonomy replacing `Result<_, String>`; (4) `.unwrap()` triage + clippy gate; (5) wire `WashSaleEngine::evaluate_proposed_sale` into production flow; (6) vitest UI tests with mocked `api.ts`; (7) resolve property phase-2/3 crate split.

* **Roadmap-dir naming RESOLVED (user decision, 2026-12-16):** Property phases 2 and 3 were delivered 1-shot and shipped inside v2.5.5 - the `phase2-v2.6.0/` / `phase3-v2.7.0/` directory names in `mimirwell-v2.5.5-roadmap-code/` are stale labels, NOT a version roadmap; ignore their naming.

* **v2.6.0 progress (2026-12-16):** Implemented fall-gap #1 - import-time double-entry guard in `crates/mimirwell-core/src/db.rs` (~line 1923, inside the CSV-import split-apply loop): after splits are applied, sums the imported transaction's splits (tolerance 1e-9 same-currency / 0.05 cross-currency); on imbalance beyond tolerance it increments failed, records first_error (Unbalanced double-entry transaction ...), deletes the rejected tx, and continues. Pre-existing latent unused-mut warning at crates/mimirwell-core/tests/core_tests.rs:596 also fixed so warning delta vs baseline = 0. Verified: cargo test --workspace -> EXIT 0, 92 passed / 0 failed, 0 warnings - identical to v2.5.5 baseline.

* **Completed in `v2.5.2`:**

* **Completed in `v2.5.2`:**

  * **Interactive Lifetime Cash-Flow & Tax-Bracket Timeline + Sequence-of-Returns & State Tax Arbitrage:** Added `crates/mimirwell-planner/src/lifetime_timeline.rs` (`simulate_lifetime_timeline`, `LifetimeTimelineInput`, `LifetimeTimelineResult`, `CohortStressResult` for 1929/1966/1973/2000/2008, and `StateTaxArbitrage` for state-to-state relocation savings), exposed `simulate_lifetime_timeline` in `src-tauri/src/lib.rs` and `ui/src/api.ts`.
  * **ETF Look-Through Overlap, Fee Drag Analyzer, TLH Pairs & Cash-Sweep Rules:** Added `crates/mimirwell-market/src/etf_overlap.rs` (`analyze_etf_overlap_and_fees`, `get_tlh_replacement_pairs` for `VTI`/`ITOT`/`SCHB` and `VXUS`/`IXUS`, `evaluate_cash_sweep_rules`), exposed `analyze_etf_overlap_and_fees`, `get_tlh_replacement_pairs`, and `evaluate_cash_sweep_rules` in `src-tauri/src/lib.rs` and `ui/src/api.ts`.
  * **Unified Portfolio ↔ Holdings ↔ Ledger ↔ Ticker DB Architecture:**
    * Added `Database::ensure_ticker_in_db` and `Database::resolve_holding_account` in `crates/mimirwell-core/src/db.rs` so `upsert_holding`, `record_investment_trade`, and CSV imports auto-register missing tickers, inherit prices from `tickers`, and route updates to matching security sub-accounts.
    * Guarded `sync_investment_portfolios()` against corporate suffixes (`INC`, `COM`, `CORP`, `LTD`, `LLC`, `PLC`, `NV`, `ADS`, `SHS`, `CL`, `NEW`, `ADR`, `LP`).
    * Upgraded `import_csv_mapped` (`crates/mimirwell-core/src/io_ofx_csv.rs`) to parse brokerage `Symbol`/`Quantity`/`Price`/`Description` columns, auto-add new tickers to `tickers`, update `holdings` and `tax_lots`, and prevent `offset_account_id == target_account_id` `$0.00` splits; updated `install_predefined_firm_rules` so `YOU BOUGHT`/`YOU SOLD` map to `Equity` rather than brokerage `transfer_acct`.
    * Added `Database::sync_account_ledger_to_holdings` (`db.rs`), exposed `sync_account_ledger_to_holdings` in `src-tauri/src/lib.rs` and `ui/src/api.ts`, and added **Sync Ledger to Holdings** + `Holdings Market Value` vs `Ledger Flow Balance` bar in `PortfolioHub.tsx`.
    * Enhanced `HoldingsManagerPanel.tsx` (`1. Investment Account Rollup`) with live `TICKER · shares @ price` pills and inline **Shares**, **Cost Basis ($)**, and **Price ($)** editing that syncs `holdings` and `tickers`.
  * **Verification (2026-12-15):**
    * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly.
    * `cargo test --workspace` passed: **85 passed / 0 failed** (`mimirwell-ai` 3, `mimirwell-business` 6, `mimirwell-core` 30 unit + 8 integration, `mimirwell-market` 13 unit + 3 e2e, `mimirwell-planner` 17, `mimirwell-property` 5).

* **Next Steps (`v2.5.3`):**

  * Wire dedicated UI panels for `simulateLifetimeTimeline` (in `RetirementTaxHub.tsx`), `analyzeEtfOverlapAndFees` (in `PortfolioXRayPanel`), and `getTlhReplacementPairs` / `evaluateCashSweepRules` (in `PortfolioHub.tsx`).
  * Add a bulk **"Repair $0.00 Self-Canceling Brokerage Splits"** utility in `db.rs` / `PortfolioHub.tsx` to retroactively fix historical `Security Purchase`/`Security Sale` transactions whose counter-account was previously mapped to the brokerage account itself.

* **Completed in `v2.5.1`:**

* **Status:** Created `mimirwell-v2.5.1/` from `v2.5.0/`, bumped workspace & Tauri version to `2.5.1`, and updated root `AGENTS.md`.

* **Completed in `v2.5.1`:**

  * **Entities, Trust Models & QSBS Lots CRUD:** Added `crates/mimirwell-core/src/entity_db.rs` (`EntityRecord`, `TrustModelRecord`, `QsbsLotRecord`, `assign_account_entity`), exposed Tauri commands in `src-tauri/src/lib.rs` and `ui/src/api.ts`, and wired CRUD UI into `ui/src/components/EstateTrustPanel.tsx` (`VaultHub.tsx`).
  * **Business & CRM Operations Suite CRUD:** Added `crates/mimirwell-core/src/biz_ops_db.rs` for all 9 `biz_*` tables (`biz_vendors`, `biz_bills`, `biz_bill_payments`, `biz_projects`, `biz_time_entries`, `biz_mileage_logs`, `biz_contacts`, `biz_interactions`, `biz_catalog_items`), wired `get_biz_operations_summary` (`mimirwell-business::operations`: 1099-NEC alerts, 90-day cash runway, catalog gross margin) in `src-tauri/src/lib.rs` and `ui/src/api.ts`, and created `ui/src/components/BizOperationsPanel.tsx` wired into `BusinessHub.tsx`.
  * **Priority 6 — TWR/XIRR Benchmarking & 12-Month Dividend Forecast:** Added `crates/mimirwell-market/src/benchmarking.rs` (`compute_twr`, `compute_xirr`, `compute_portfolio_benchmark` vs. `SPY` and `60/40`), exposed `get_portfolio_benchmark` in `src-tauri/src/lib.rs` and `ui/src/api.ts`, and created `ui/src/components/BenchmarkAndDividendPanel.tsx` (combining TWR/XIRR benchmarking with `api.projectDividends()` 12-month forecast) wired into `PortfolioHub.tsx`.
  * **Verification (2026-12-15):**
    * `cargo test --workspace` passed: **82 passed / 0 failed** (`mimirwell-ai` 3, `mimirwell-business` 6, `mimirwell-core` 30 unit + 8 integration, `mimirwell-market` 11 unit + 3 e2e, `mimirwell-planner` 16, `mimirwell-property` 5).
    * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly.

* **Completed in `v2.5.0`:**

* **Status:** Created `mimirwell-v2.5.0/` from `v2.4.1/`, bumped workspace & Tauri version to `2.5.0`, updated root `AGENTS.md`, and completed deep-dive feature research.

* **Completed in `v2.5.0`:**

  * **Spending Breakdown Fix & Drill-Down:** Updated `Database::get_command_center_summary` in `crates/mimirwell-core/src/db.rs` so `category_breakdown` aggregates only `AccountType::Expense` splits for the current month (falling back to 90 days), rather than `AccountType::Asset` categories. Added `onSliceClick` to `DonutChart` (`ui/src/components/Charts.tsx`) and transaction drill-down in `ui/src/components/hubs/CommandCenterHub.tsx`.
  * **Priority 2–5 Tauri & UI Wiring:** Re-exported `optimize_tax_lots_spec_id`, `SpecIdLotRecommendation`, `generate_rebalance_basket`, and `RebalanceLeg` in `crates/mimirwell-market/src/lib.rs`; exposed `optimize_tax_lots_spec_id`, `generate_rebalance_basket`, `import_brokerage_1099b_lots_csv`, `optimize_multi_year_roth_ladder`, `compare_debt_vs_invest`, `detect_subscription_price_hikes`, and `get_ledger_imbalance_count` in `src-tauri/src/lib.rs` and `ui/src/api.ts`; created `ui/src/components/V25EnginesPanel.tsx` and wired its panels into `PortfolioHub.tsx`, `RetirementTaxHub.tsx`, `GoalsDebtHub.tsx`, and `CashFlowHub.tsx`.
  * **Priority 4 & 5 — Multi-Year Tax/Debt, Subscription Detector, Headless CLI & Business/CRM Suite:**
    * Added `optimize_multi_year_roth_ladder` and `compare_debt_vs_invest` in `crates/mimirwell-planner/src/tax_alpha.rs`.
    * Added `detect_subscription_price_hikes` and `conn_query_imbalance_count` in `crates/mimirwell-core/src/db.rs`.
    * Added `--tlh-report`, `--wash-check`, `--tax-reserve`, and `--verify-ledger` flags to `crates/mimirwell-cli/src/main.rs`.
    * Added Business & CRM Operations SQLite tables (`biz_vendors`, `biz_bills`, `biz_bill_payments`, `biz_projects`, `biz_time_entries`, `biz_mileage_logs`, `biz_contacts`, `biz_interactions`, `biz_catalog_items`) in `db.rs` and `crates/mimirwell-business/src/operations.rs` (`evaluate_1099_nec_alerts`, `compute_90d_business_cash_runway`, `compute_catalog_gross_margin`).
  * **Priority 2 & 3 — SQLite Persistence, Empirical Correlation, Tax-Lot SpecID, Rebalance Basket & 1099-B CSV:**
    * Added `entities`, `trust_models`, `qsbs_lots` tables and `entity_id` columns on `accounts`, `transactions`, `holdings` in `crates/mimirwell-core/src/db.rs`.
    * Upgraded `crates/mimirwell-market/src/advanced_analytics.rs` with `empirical_pearson_correlation` from `ticker_price_history` when ≥ 30 daily closes exist (falling back to offline heuristics when sparse).
    * Added `optimize_tax_lots_spec_id` (`crates/mimirwell-market/src/lots.rs`) and `generate_rebalance_basket` (`crates/mimirwell-market/src/xray.rs`) with `WashSaleEngine::evaluate_proposed_sale` validation.
    * Added `import_brokerage_1099b_lots_csv` in `crates/mimirwell-core/src/io_ofx_csv.rs` for Fidelity/Schwab cost-basis & 1099-B CSVs.
  * **Priority 1 — UI Completion & Live Ledger Hydration:**
    * Created `ui/src/components/EstateTrustPanel.tsx` and wired it into `VaultHub.tsx`; created `ui/src/components/EntityPnlPanel.tsx` and wired it into `BusinessHub.tsx`.
    * Added `Database::sync_subaccount_tax_buckets` in `crates/mimirwell-core/src/db.rs`, exposed `sync_subaccount_tax_buckets` in `src-tauri/src/lib.rs` and `ui/src/api.ts`, and added the **Sync Tax Buckets** button in `HoldingsManagerPanel.tsx`.
    * Hydrated `EstimatedTaxAndMagiPanel` and `AssetLocationAndAltsPanel` in `ui/src/components/V23BacklogPanels.tsx` from live `api.getAnnualTaxSummary(2025)` and `api.listHoldings()`.
  * **Portfolio Hub Panel Wiring:** Wired `PredictiveModelingPanel` (on `screener` tab) and `QsbsWashSalePanel` (on `taxlots` tab) into `ui/src/components/hubs/PortfolioHub.tsx`.
  * **Deep-Dive Codebase Audit & Roadmap:** Audited all 7 hubs (`CommandCenterHub`, `CashFlowHub`, `PortfolioHub`, `PropertyHub`, `BusinessHub`, `GoalsDebtHub`, `RetirementTaxHub`, `VaultHub`) and all 7 Rust crates (`core`, `market`, `planner`, `property`, `business`, `ai`, `cli`) to document unwired gaps and high-value next features in Section 4.

* **Carried over from `v2.4.1`:**

  * **Wash-Sale Engine Wiring:** `WashSaleEngine::evaluate_proposed_sale` wired into `simulate_pre_trade` (`crates/mimirwell-market/src/lots.rs`).
  * **Empower QFX Account Auto-Matching:** `ORG=GWRS` / `BROKERID=gwrs.com` -> `"Empower"` + last-4 alphanumeric masking in `io_ofx_csv.rs` and `accountMatch.ts`.
  * **Holdings UI & Tax-Bucket Inheritance:** Removed redundant `2. Security Positions` table from `HoldingsManagerPanel.tsx`; added `Database::resolve_top_level_tax_bucket` in `db.rs` so child accounts inherit `tax_bucket` from their top-level non-container parent account on `upsert_account`.
  * **v2.4.1 Section 4 Features:** Added `advanced_analytics.rs` (`AdvancedAnalyticsPanel.tsx`), `estate_trust.rs`, `entity_pnl.rs`, `predictive.rs` (`PredictiveModelingPanel.tsx`), and `qsbs.rs` (`QsbsWashSalePanel.tsx`).

* **Verification (2026-12-15):**

  * `cargo test --workspace` passed with 0 failures across all crates (`mimirwell-ai` 3, `mimirwell-business` 6, `mimirwell-core` 28 unit + 8 integration, `mimirwell-market` 9 unit + 3 e2e, `mimirwell-planner` 16, `mimirwell-property` 5 = **78 passed / 0 failed**).
  * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly (`V25EnginesPanel` + all 8 hubs bundled).
  * Scoped `<PortfolioXRayPanel />` in `PortfolioHub.tsx` to `portTab === 'screener'` (Screener & AI Dossier).
  * Restored `tax_audit.rs`, `db.rs`, and `models.rs` from `v2.3.0` and repaired `lots.rs` (`req.action.clone()` + `find_tlh_candidates`) after a hung Open WebUI agent session corrupted them.

* **Git state (2026-12-15):** branch `master`, working tree clean; remote `origin` = https://github.com/wildgatto/mimirwell-v1.1.git. Two local commits, not pushed this session:

  * `9a4bd06` v2.4.0: fix wash-sale parser panics, add e2e coverage, document simulate_trade chain — first commit of the full v2.4.0 tree (138 files, +68,757); the `ui/node_modules` symlink was untracked (`git rm --cached`) and ignored via amend in the same commit.
  * `a67b14a` Track root AGENTS.md + v2.3.0 HANDOFF updates; ignore build logs — adds root `AGENTS.md`, `mimirwell-v2.3.0/HANDOFF.md`, plus `.gitignore` rules (bare `node_modules`, `build_log.txt`).

* **Ignore hygiene:** trailing-slash gitignore patterns (`node_modules/`) never match a symlink, which is how it got tracked; a bare `node_modules` rule was required. Redundant duplicates remain in `.gitignore` — harmless, keep at least the bare rule. The on-disk symlink (`ui/node_modules -> ../mimirwell-v2.2.0/ui/node_modules`) still works for local builds.

---

## 2. Work-in-Progress in `v2.4.0` — Wash-Sale Tracker + TLH Alerts Pair (FIXED & VERIFIED 2026-12-15)

* **Baseline verified 2026-12-14:** `cargo test --workspace` = **69 passed / 0 failed** (`/tmp/v240_test.log`); `cargo clippy --workspace --all-targets` = **0 errors**, warnings only (`/tmp/v240_clippy.log`). Warning profile: mimirwell-core 45, mimirwell (src-tauri lib+test) 15 each, mimirwell-market 11, mimirwell-planner 4, mimirwell-business 2, mimirwell-property 1. Dominant lints: `sort_by_key` x16, too-many-arguments x~30, very-complex-type x9. Clippy also confirms the known dead code in `lots.rs`: unused vars `window`, `today`, `current_trade_unified`.

* **Investigation findings (line numbers are absolute):**

  * `crates/mimirwell-market/src/wash_sale.rs` (107 lines): `WashSaleEngine { window_days }` @55, `detect_wash_sales` @67-92, private `find_matching_purchase` @94-106 with unused `window` var @95 and **exact-string ticker match** @98 (case/whitespace-sensitive). `UnifiedTrade::from_disposal` returns `Self`, not a Result. Engine has **no method to evaluate a proposed (not-yet-executed) trade**.

  * `crates/mimirwell-market/src/lib.rs:37` re-exports `WashSale, WashSaleEngine, WashSaleStatus` but **not** `UnifiedTrade`.

  * `crates/mimirwell-market/src/lots.rs`: broken/panicking block @121-171 in `simulate_pre_trade` (`current_trade_unified` dead code @134-138 with bogus `find(|l| l.id == req.ticker)` lookups — `PreTradeRequest` has no `lot_id`; `ws.purchase_date.unwrap()` panic risk @158). Duplicate older heuristic @173-189 (`held_in_sheltered`) whose guard checks `est_gain` before it is computed (@191+), so it can never fire. CRLF line endings throughout.

  * `src-tauri/src/lib.rs`: no wash-sale command exists; TLH commands at @973 (`find_tlh_opportunities`) / @991 (`simulate_trade`); registration list @3573.

* **Authorized next edit plan:**

  1. Rewrite `lots.rs` ~121-189: build unified trades once, detect against history without `.unwrap()`, delete dead @134-138 + panic @158, remove/merge duplicate heuristic @173-189 after `est_gain` is computed.

  2. Add engine method (e.g. `evaluate_proposed_sale`) for proposed trades; make `find_matching_purchase` case-insensitive and drop unused `window` @95.

  3. Decide Tauri exposure: optional wash-sale-alerts command next to @973, registered in list @3573; re-export `UnifiedTrade` at `lib.rs:37` if needed by the command layer.

  4. Re-run `cargo test --workspace` + clippy after edits (baseline must stay green).

* **Fix APPLIED + VERIFIED 2026-12-15 — the `simulate_trade` -> `PreTradeSimulation` chain (line numbers confirmed against current tree):**

  1. **Tauri command:** `src-tauri/src/lib.rs:991` — `fn simulate_trade(state, req: PreTradeRequest) -> Result<PreTradeSimulation, String>` delegates to `simulate_pre_trade(&db, &req)` (imported from mimirwell-market at lib.rs:12; registered in the invoke-handler list @3573). Downstream flag consumers: TLH summary formats `c.wash_sale_conflict` (@859); report HTML escapes `escape_html_tax(&c.wash_sale_reason)` (@2926).

  2. **Engine integration:** `crates/mimirwell-market/src/lots.rs` — `PreTradeRequest` @12, `PreTradeSimulation` @24, `pub fn simulate_pre_trade(db: &Database, req: &PreTradeRequest)` @76. It builds one `Vec<UnifiedTrade>` from all tax lots (`UnifiedTrade::from_lot`) and disposals (`from_disposal`), then runs `WashSaleEngine::new(30).detect_wash_sales(&unified_trades)` (~@120-130) before constructing the simulation @247. The former panic-prone block (@121-171: `ws.purchase_date.unwrap()`; dead `find(|l| l.id == req.ticker)` lookups; duplicate heuristic ~@173-189) is gone — all trade unification now flows through the safe constructors in wash_sale.rs.

  3. **Panic fix + hardening:** `crates/mimirwell-market/src/wash_sale.rs` (107 -> 135 lines). New lenient helper `parse_start_of_day_utc` @9-15: `NaiveDate::parse_from_str(.., "%Y-%m-%d")` -> `.and_then(|d| d.and_hms_opt(0, 0, 0))` -> UTC conversion; falls back to `Utc::now()` on malformed input instead of panicking. Used by both `UnifiedTrade::from_lot` @50 and `from_disposal` @60 — eliminating both former unwrap panic sites. Ticker matching in `find_matching_purchase` @123 is now case/whitespace-insensitive: `trade.ticker.trim().eq_ignore_ascii_case(sale_ticker)` @126. New public method `WashSaleEngine::evaluate_proposed_sale(&self, proposed_sale, history) -> Option<WashSale>` @108 — exposed but NOT yet wired to any production caller (intentional under the Option 1 constraint: no new Tauri command, no market lib.rs export change).

  4. **New e2e coverage:** `crates/mimirwell-market/tests/wash_sale_e2e.rs` — 3 tests (clean trade -> no conflict; lossful sale after loss history flags wash-sale; `PreTradeSimulation` serializes wash-sale fields), all passing.

  5. **Verification run after fix:** `cargo test --workspace` = **72 passed / 0 failed** across all suites (`/tmp/v240_test_step3.log`) vs the 69 baseline (+3 from the new e2e file). Clippy exits 0, no errors; warning counts are NOT apples-to-apples against the Step-1 baseline (Step 3b ran `-p mimirwell-market`, baseline was full workspace) — treat as lint-shape change only.

---

## 3. Implemented in `v2.3.0`

### Priority 1 — Tax, Healthcare & Asset-Location Alpha

1. **Quarterly Estimated Tax (1040-ES) & Safe-Harbor Reserve Engine** (`crates/mimirwell-planner/src/estimated_tax.rs`, `RetirementTaxHub.tsx`)
2. **Multi-Tier IRMAA & ACA Subsidy Cliff Navigator** (`crates/mimirwell-planner/src/magi_cliffs.rs`, `RetirementTaxHub.tsx`)
3. **Cross-Bucket Asset Location Optimizer** (`crates/mimirwell-market/src/asset_location.rs`, `PortfolioHub.tsx`)
4. **Encrypted Tax Return Archive, Ledger-vs.-1040 Audit & Carryforward Tracker** (`crates/mimirwell-planner/src/tax_audit.rs`, `RetirementTaxHub.tsx`)

### Priority 2 — Portfolio, Alternatives & Cash Flow

5. **Private Markets, K-1 & Alternative Asset Tracker** (`crates/mimirwell-market/src/alternatives.rs`, `PortfolioHub.tsx`)
6. **Options Wheel Income (Covered Calls / CSPs) & Dividend Yield-on-Cost Matrix** (`crates/mimirwell-market/src/options_wheel.rs`, `PortfolioHub.tsx`)
7. **Refund / Reimbursement Matcher & Split-Expense Engine** (`crates/mimirwell-core/src/reimbursements.rs`, `CashFlowHub.tsx`)
8. **Zero-Based / Envelope Rollover Budgets** (`crates/mimirwell-core/src/envelopes.rs`, `CashFlowHub.tsx`)

### Priority 3 — Property, Business, AI & Vault

9. **Real Estate Investment Pro Forma: Cap Rate, DSCR, 27.5-Yr MACRS Depreciation & 1031 Exchange Modeler** (`crates/mimirwell-property/src/pro_forma.rs`, `PropertyHub.tsx`)
10. **Small Business Time-Tracking → Invoice, 1099-NEC Contractor Tracker & Solo 401(k)/SEP-IRA Bridge** (`crates/mimirwell-business/src/solo_retirement.rs`, `BusinessHub.tsx`)
11. **Grounded AI Ledger Query Engine & Monthly Executive Wealth Memo** (`crates/mimirwell-ai/src/wealth_memo.rs`, `CommandCenterHub.tsx`)
12. **1-Click CPA \"Tax-Season Closing Binder\" & Vault Readiness Audit** (`crates/mimirwell-core/src/closing_binder.rs`, `VaultHub.tsx`)

---

## 4. Backlog for `v2.5.0+` (Deep-Dive Researched Features)

### Priority 1 — UI Completion & Live Ledger Hydration (High-Leverage Quick Wins)

* Retirement & Tax: Household Parameters, State Tax & Roth Ladder Controls need to be persistent
* **Wire Remaining v2.4.1 Panels into Hubs:** Add `EstateTrustPanel.tsx` (calling `api.getEstateTrustProjections()`) inside `VaultHub.tsx` and `EntityPnlPanel.tsx` (calling `api.getEntityPnlSummary()`) inside `BusinessHub.tsx` so every backend command has a first-class UI.
* **Sub-Account Tax-Bucket Backfill:** Add a one-click `sync_subaccount_tax_buckets` migration/repair command in `db.rs` (and button in `HoldingsManagerPanel.tsx`) so existing imported sub-accounts immediately inherit their top-level parent's `tax_bucket` without re-editing each account.
* **Hydrate `V23BacklogPanels.tsx` from Live DB:** Replace hardcoded sample arrays in `AssetLocationAndAltsPanel` (`VNQ/VTI/QQQ`) and `EstimatedTaxAndMagiPanel` (`2025 1040 Archived`) with live queries against `db.list_holdings()`, `db.list_tax_lots()`, and `db.get_annual_tax_summary()`.

### Priority 2 — SQLite Persistence & Empirical Market Modeling

* **SQLite-Backed Multi-Entity, Trust & QSBS Tables:** Add `entities` (`entity_id` FK on `accounts` / `transactions` / `holdings`), `trust_models`, and `qsbs_lots` (recording `acquired_date`, `issuer`, `cost_basis`, and 5-year Sec. 1202 eligibility countdown) in `crates/mimirwell-core/src/db.rs`.
* **Empirical Correlation & Volatility Engine:** Upgrade `advanced_analytics.rs` and `predictive.rs` to compute empirical Pearson correlations and annualized return/volatility from `ticker_price_history` when >= 30 daily closes exist, falling back cleanly to offline heuristics when sparse.

### Priority 3 — Tax-Aware Trading & Brokerage Cost-Basis Import

* **Tax-Lot SpecID Optimizer:** When selling partial positions in `PortfolioHub.tsx`, rank candidate `tax_lots` (Loss -> Long-Term Gain -> Short-Term Gain, HIFO/MinTax) with live wash-sale and IRMAA cliff impact via `simulate_pre_trade`.
* **Multi-Leg Rebalance Basket Generator:** Convert `PortfolioXRayPanel` drift targets into an executable multi-leg rebalance order ticket (taxable cash deployment first, tax-sheltered trims second) validated leg-by-leg against `WashSaleEngine::evaluate_proposed_sale`.
* **Brokerage 1099-B / Cost-Basis Lot CSV Importer:** Extend `io_ofx_csv.rs` to parse Fidelity/Schwab realized/unrealized cost-basis lot CSVs (`acquired_date`, `cost_basis`, `wash_disallowed`) directly into `tax_lots` and `lot_disposals`.

### Priority 4 — Cash Flow, Debt, Multi-Year Tax & Headless CLI

* **Multi-Year Roth Conversion Ladder vs. ACA/IRMAA Optimizer:** Combine `tax_alpha.rs` and `magi_cliffs.rs` to project optimal multi-year Roth conversions up to target brackets (12%/22%/24%) without breaching ACA subsidy or IRMAA Tier 1 cliffs.
* **Debt-vs-Invest Marginal Return Allocator:** Compare extra principal paydown across `debt_items` against after-tax expected portfolio return and mortgage interest deductibility in `GoalsDebtHub.tsx`.
* **Subscription Creep & Recurring Bill Price-Hike Detector:** Scan `recurring_bills` and `transactions` by normalized payee in `CashFlowHub.tsx` to flag silent subscription price increases and duplicate recurring charges.
* **Headless CLI Expansion (`mimirwell-cli`):** Add `--tlh-report`, `--wash-check`, `--tax-reserve`, and `--verify-ledger` (`SUM(splits) == 0` integrity audit) flags for automated cron reporting.

### Priority 5 — Complete Business & CRM Operations Suite (Run a Business End-to-End)

Audit of `BusinessHub.tsx`, `business_db.rs`, and `mimirwell-business`: MimirWell currently covers Customers, Leads (basic), Quotes, Invoices + Payments (AR), AR Aging, Recurring Invoices, and Schedule C P&L. To run a full consultancy, LLC, or S-Corp end-to-end, add:

* **Accounts Payable (AP), Vendors & 1099-NEC Compliance:** `biz_vendors` (W-9 status, masked TIN/EIN, `is_1099_eligible`), `biz_bills` & `biz_bill_payments` posting to double-entry ledger, AP Aging (`0-30`/`31-60`/`61-90`/`90+`), and automated year-end **1099-NEC threshold alerts** (>= $600/yr + missing W-9 flags).
* **Projects, Retainers, Time Tracking & IRS Mileage:** `biz_projects` (hourly, fixed-fee, or monthly retainer burn-down), `biz_time_entries` (live timer + billable/non-billable hours), 1-click **"Convert Unbilled Time & Expenses → Draft Invoice"**, and `biz_mileage_logs` mapped to Schedule C Car/Truck deductions.
* **Full CRM Activity Log, Contacts & Pipeline Analytics:** `biz_contacts` (multiple contacts/roles per customer), `biz_interactions` (calls, emails, meetings, follow-up due dates surfaced in Command Center Action Inbox), Kanban/weighted pipeline (`estimated_value * probability_pct`), and Win/Loss reason tracking.
* **Product/Service Catalog & Basic Inventory/COGS:** `biz_catalog_items` (SKU, description, unit price, taxable flag, optional COGS & stock qty) for 1-click Quote/Invoice line-item insertion and Gross Margin reporting.
* **Sales Tax Payable, Owner Draws & S-Corp Compensation:** Route `tax_amount` on paid invoices to a `Sales Tax Payable` liability account for quarterly remittance; track Owner Draws vs. S-Corp W-2 Reasonable Compensation; auto-calculate Profit-First / Quarterly Tax Reserve transfers.
* **Client/Project Profitability & Business Cash Runway:** Per-client margin report (collected revenue minus tracked labor cost & direct expenses) and 90-day Business Cash Forecast combining AR expected collections + AP scheduled bills.

### Priority 6 — High-Value Competitive Backlog (vs. Monarch, Kubera, Sharesight, ProjectionLab, Boldin & QBO)

1. **True Time-Weighted (TWR) & Money-Weighted (IRR/XIRR) Portfolio Benchmarking (vs. Sharesight / Empower):**
   * Compute cashflow-adjusted TWR and XIRR from ledger investment splits + `net_worth_snapshots` / `ticker_price_history`, plotted against `SPY` or a 60/40 benchmark across `1M / YTD / 1Y / 3Y / 5Y / All`.
2. **ETF Look-Through Overlap & Expense-Ratio Fee Drag Analyzer (vs. Morningstar X-Ray / Kubera):**
   * Store optional ETF constituent weights & expense ratios locally so `PortfolioXRayPanel` surfaces true underlying single-stock overlap (e.g., `VTI` + `QQQ` + direct `AAPL`) and 20-year compounded fee drag.
3. **Dividend Calendar, DRIP Tracker & 12-Month Forward Income Forecast (vs. Sharesight / Snowball):**
   * Track ex-div dates, payout cadence, and DRIP status per holding to project monthly passive dividend cashflow alongside Yield-on-Cost.
4. **Interactive Lifetime Cash-Flow & Tax-Bracket Timeline + Historical Sequence-of-Returns (vs. ProjectionLab / Boldin):**
   * Year-by-year age-to-95 stacked income/withdrawal/tax-bracket chart with milestone events (home purchase, sabbatical, SS start, RMD start), Guyton-Klinger guardrails, rolling historical cohort stress tests (1929/1966/1973/2000/2008), and **State Income Tax Relocation Arbitrage** (`CA/NY` vs. `FL/TX/WA`).
5. **Direct-Indexing / TLH Replacement Pair Map & Cash-Sweep Rules (vs. Wealthfront / YNAB):**
   * Built-in IRS-safe replacement ETF pairs (`VTI` ↔ `ITOT` ↔ `SCHB`, `VXUS` ↔ `IXUS`) inside `SpecIdAnd1099bPanel`, plus checking-buffer auto-sweep proposals (excess cash → T-bills / brokerage / high-APR debt).
6. **Merchant Velocity, Period-over-Period Spend Explorer & Household Partner Settlement (vs. Copilot / Monarch):**
   * Add MoM/YoY category velocity sparklines, merchant-level YTD rollups, one-off exclusion tags in `CashFlowHub`, and a Household Joint/Personal Split Settlement calculator.
7. **Complete UI & Tauri CRUD Wiring for Existing `v2.5.0` SQLite Tables + Ledger Audit Trail (vs. QBO / Beancount):**
   * Wire CRUD Tauri commands & UI for `entities`/`trust_models`/`qsbs_lots` (entity assignment on accounts/txns) and all 9 `biz_*` tables + `mimirwell-business::operations` (AP Bills, W-9/1099-NEC alerts, Time-Tracking → Draft Invoice, Mileage, CRM Interactions, Catalog, 90-day Business Cash Runway) in `BusinessHub.tsx` and `VaultHub.tsx`.
   * Surface `get_ledger_imbalance_count()` in Command Center / Vault health checks, add an append-only Transaction Audit Log, and add Beancount/CSV archival export.

---

## 5. Next Actions (v2.6.0)

* **Versioning & Sync:** When the v2.6 batch ships, tag `v2.6.0`; next implementation tree is copied from `mimirwell-v2.6.0/` → `mimirwell-v2.7.0/` (exclude `target/`, `node_modules/`, `dist/`) with `Cargo.toml` + `tauri.conf.json` bumped; sync docs to `/home/greg/GoogleDrive/mimirwell/v2.6.0/`.
* **Immediate Next Dev Focus:** work the v2.6 gap list in §1a priority order: (1) DB-level balanced-split enforcement DONE in v2.6.0 (import-time guard), (2) f64→Decimal sweep, (3) thiserror taxonomy, (4) unwrap/clippy gate, (5) wire wash-sale engine into production flow. Then the Priority 5/6 backlog above (entity/trust/QSBS + biz_* CRUD wiring, TWR/XIRR benchmarking).
* **Open questions:** backfill tags for v2.5.0-v2.5.3? Phase-naming question RESOLVED (user, 2026-12-16): phases were 1-shot and shipped in v2.5.5; v2.6.0 is the next version; roadmap-dir names are stale labels. Keep `SUM(splits) == 0`, Decimal balances, opt-in seed data, 100% offline testability.
