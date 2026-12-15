# MimirWell — Version `v2.5.0` Handoff & Context

## 1. Current State (`v2.5.0` — Backlog Expansion, Deep-Dive Roadmap & Hub Wiring)

* **Status:** Created `mimirwell-v2.5.0/` from `v2.4.1/`, bumped workspace & Tauri version to `2.5.0`, updated root `AGENTS.md`, and completed deep-dive feature research.
* **Completed in `v2.5.0`:**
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

## 4. Backlog for `v2.5.0+` (Deep-Dive Researched Features)

### Priority 1 — UI Completion & Live Ledger Hydration (High-Leverage Quick Wins)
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

---

## 5. Next Actions
* Start `v2.5.0` implementation with **Priority 1** (wire `EstateTrustPanel` in `VaultHub.tsx`, `EntityPnlPanel` in `BusinessHub.tsx`, add `sync_subaccount_tax_buckets` backfill, and hydrate `V23BacklogPanels.tsx` from live DB).
* Proceed sequentially through Priorities 2–5 (including the Priority 5 Business & CRM Operations Suite), keeping `SUM(splits) == 0`, `rust_decimal::Decimal` for balances, generic/opt-in seed data, and 100% offline testability.
