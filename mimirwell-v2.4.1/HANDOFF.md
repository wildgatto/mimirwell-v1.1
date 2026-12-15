# MimirWell — Version `v2.4.1` Handoff & Context

## 1. Current State (`v2.4.1` — Empower QFX Matching, Hub Tab Scoping & Wash-Sale Wiring)

* **Status:** Created `mimirwell-v2.4.1/` from `v2.4.0/`, bumped workspace & Tauri version to `2.4.1`, and updated root `AGENTS.md`.
* **Completed in this release:**
  * **Wash-Sale Engine Wiring:** Wired `WashSaleEngine::evaluate_proposed_sale` into `simulate_pre_trade` (`crates/mimirwell-market/src/lots.rs`) on the `!is_buy` branch, replacing the `detected_wash_sales` loop so proposed loss sales are evaluated against recent purchases even without prior disposals.
  * **Empower QFX Account Auto-Matching:** Updated `inspect_statement_metadata` (`crates/mimirwell-core/src/io_ofx_csv.rs`) to normalize `ORG=GWRS` / `BROKERID=gwrs.com` to `"Empower"` and mask `ACCTID` using the last 4 alphanumeric characters (`****2802` instead of `****8-02`). Added `gwrs` -> `empower` alias in `ui/src/utils/accountMatch.ts`.
  * **Hub Tab Scoping:** Scoped bottom panels in `PortfolioHub.tsx` (`PortfolioRiskPanel` -> `allocation`, `EquityCompPanel` -> `holdings`, `AssetLocationAndAltsPanel` -> `taxlots`) and `CashFlowHub.tsx` (`PaycheckAuditPanel` -> `register`, `RewardsSweepPanel` -> `rules`, `CashFlowRadarPanel` -> `forecast`, `EnvelopesAndReimbursementsPanel` -> `budgets`) so each feature only renders on its designated tab.
  * **Holdings UI & Tax-Bucket Inheritance:** Removed the redundant `2. Security Positions` table from `HoldingsManagerPanel.tsx` (keeping the inline `Edit Position Counts` & `+ Add Position` form in Section 1), and added `Database::resolve_top_level_tax_bucket` in `crates/mimirwell-core/src/db.rs` so child accounts inherit `tax_bucket` from their top-level non-container parent account on `upsert_account`.
  * **Advanced Investment & Portfolio Analytics:** Added `crates/mimirwell-market/src/advanced_analytics.rs` (`compute_advanced_portfolio_analytics` for Dividend Reinvestment Schedule, Portfolio Correlation Matrix, and Tax-Loss Harvesting Alerts), exposed `get_advanced_portfolio_analytics` in `src-tauri/src/lib.rs` and `ui/src/api.ts`, and rendered `AdvancedAnalyticsPanel.tsx` in `PortfolioHub.tsx` (`allocation` tab).
  * **Remaining Section 4 Backlog Implemented:**
    * **Estate & Trust Management:** Added `crates/mimirwell-planner/src/estate_trust.rs` (`compute_estate_trust_summary`) and `get_estate_trust_projections` Tauri command.
    * **Business & Entity Management:** Added `crates/mimirwell-business/src/entity_pnl.rs` (`compute_entity_pnl_summary`) and `get_entity_pnl_summary` Tauri command.
    * **Predictive Modeling:** Added `crates/mimirwell-planner/src/predictive.rs` (`run_predictive_modeling` for 30-yr Monte Carlo P10/P50/P90 & What-If scenarios), `run_monte_carlo_and_what_if` Tauri command, and `PredictiveModelingPanel.tsx`.
    * **Advanced Tax Optimization (QSBS & Cross-Account Wash Sale):** Added `crates/mimirwell-market/src/qsbs.rs` (`compute_qsbs_and_wash_sale_summary`), `get_qsbs_and_wash_sale_summary` Tauri command, and `QsbsWashSalePanel.tsx`.
* **Verification:**
  * `cargo test --workspace` passed with 0 failures (69 tests across `mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-property`, `mimirwell-business`, `mimirwell-ai`).
  * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly.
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

## 4. Backlog for `v2.4.0` (Candidate Features)

### Advanced Investment & Portfolio Analytics
* **Dividend Reinvestment Tracker:** Automated tracking of dividend yields and reinvestment schedules across different asset classes (Stocks, Options, Private Equity).
* **Portfolio Correlation Matrix:** A tool to visualize how different assets in the \"Private Markets\" or \"Options Wheel\" portfolios correlate with each other.
* **Tax-Loss Harvesting Alerts:** Integration with the ledger to identify opportunities for tax-loss harvesting within taxable accounts.

### Estate & Trust Management (Vault Expansion)
* **Trust Fund Modeling:** Tools to model distributions and growth for various trust types (e.g., Spendthrift, Dynasty).
* **Inheritance Tax Projections:** A module to project estate tax liabilities based on current asset locations and projected growth.
* **Beneficiary Mapping:** A visual \"Vault\" map showing who inherits which assets/entities in the event of a \"Closing Binder\" trigger.

### Business & Entity Management
* **Multi-Entity Workspace:** The ability to manage multiple legal entities (e.g., Personal, LLC 1, S-Corp) within one workspace with separate ledgers but a consolidated \"Executive Wealth Memo.\"
* **P&L Reporting for Solopreneurs:** Automated Profit & Loss statements specifically designed for 1099-NEC contractors and Solo 401(k) contributors.

### Predictive Modeling (AI-Driven)
* **Monte Carlo Cash Flow Simulations:** Using the AI Ledger engine to run thousands of simulations on \"Net Worth\" growth over 20–30 years based on current spending habits and investment returns.
* **\"What-If\" Scenario Engine:** A sandbox mode where users can simulate a major purchase (e.g., \"Buying a $1M property\") or a market crash to see the immediate impact on their \"Vault Readiness.\"

### Advanced Tax Optimization
* **Wash Sale Tracker:** Automated detection of wash sales across linked investment accounts.
* **Qualified Small Business Stock (QSBS) Tracker:** Tracking eligibility and holding periods for QSBS investments, which is highly relevant to the \"Private Markets\" tracker.

---

## 5. Next Actions
* DONE 2026-12-15: wash-sale/TLH edit plan (Section 2 steps 1-4) executed and verified — `cargo test --workspace` = 72 passed / 0 failed vs the 69 baseline; clippy exits 0. Remaining decision: wire `evaluate_proposed_sale` into production + Tauri exposure if this pair is promoted beyond simulation.
* Then proceed with remaining v2.4.0 backlog Priority items once the pair is merged and registered end-to-end (engine -> lots.rs -> Tauri command @3573 list).
* REPO STATE 2026-12-15: `master` clean; three local commits (`9a4bd06`, `a67b14a`, docs commit on top) above prior history, NOT pushed — verify with `git status -sb` / `git log origin/master..master` and push if desired.
* DONE 2026-12-15: `WashSaleEngine::evaluate_proposed_sale` wired into `simulate_pre_trade` (`crates/mimirwell-market/src/lots.rs`) on the `!is_buy` branch, replacing the `detected_wash_sales` loop so proposed loss sales are evaluated against recent purchases even without prior disposals. Verified with `cargo test --workspace` (72 passed / 0 failed) and `cargo clippy --workspace --all-targets` (exit 0).
* REMAINING WORK: Remaining v2.4.0 Section-4 backlog priorities (Advanced Investment & Portfolio Analytics, Estate & Trust Management, Business & Entity Management, Predictive Modeling, Advanced Tax Optimization).
