# MimirWell — Version `v2.1.0` Handoff & Context

## 1. Current State (`v2.1.0` — Wealth Flight Simulator, Portfolio X-Ray & Tax-Smart Rebalance Cart, Subscription Vampire Radar & Runway Gauge, Tax Alpha Command Center, Net Worth Time Machine Waterfall & Trophy Room)

* **Status:** Created `mimirwell-v2.1.0/` from `v2.0.0/`, bumped workspace & Tauri version to `2.1.0`, updated root `AGENTS.md`, and implemented all 5 `v2.1.0` backlog features across `mimirwell-planner`, `mimirwell-market`, `mimirwell-core`, `src-tauri`, and `ui/`.
* **Verification (Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **58 tests passed, 0 failed** (`2` in `mimirwell-ai`, `3` in `mimirwell-business`, `25` in `mimirwell-core` lib, `8` in `core_tests`, `5` in `mimirwell-market`, `11` in `mimirwell-planner`, `4` in `mimirwell-property`).
  * `npm --prefix ui run build`: `tsc && vite build` (`74` modules transformed) compiled cleanly with zero TypeScript errors.
* **Known Constraints / Observations for `v2.2.0`:**
  * `ui/package.json` does **not** include Tailwind CSS; the app styles components via `ui/src/styles.css` (`.card`, `.kpi-grid`, `.kpi`, `.btn`, `.btn-primary`, `.tabular`). The 5 new `v2.1.0` UI panels currently use utility class names and should be aligned to `styles.css` classes in `v2.2.0`.
  * `WealthFlightSimPanel.tsx` and `TaxAlphaPanel.tsx` currently initialize with static defaults rather than auto-seeding from `get_fi_live_baseline`, `lot_disposals`, `find_tlh_opportunities`, `equity_grants`, `charitable_gifts`, and `hsa_receipts`.
  * `compute_portfolio_xray_from_db` in `xray.rs` currently uses default `55/20/15/10` target weights instead of reading user-configured rows from `allocation_targets`.

---

## 2. Implemented in `v2.1.0`

1. **Interactive "Wealth Flight Simulator" (`mimirwell-planner/src/flight_sim.rs`, `WealthFlightSimPanel.tsx`, `RetirementTaxHub.tsx`)**
   * Toggleable life events (*Vacation Home Purchase, Sabbatical Year, Business Launch, Market Crash (-30%)*) with interactive SVG trajectory comparing Baseline vs. Scenario P10/P50/P90 net worth and FI-date delta.
2. **Portfolio X-Ray Treemap Heatmap & Tax-Smart Rebalance Cart (`mimirwell-market/src/xray.rs`, `PortfolioXRayPanel.tsx`, `PortfolioHub.tsx`)**
   * Value-sized, gain-colored treemap of holdings plus a multi-bucket (`Taxable` / `TaxDeferred` / `TaxFree`) rebalance order generator that prioritizes tax-sheltered and loss trims first to minimize tax drag.
3. **"Subscription Vampire" Radar & Cash-Flow Runway Burn Gauge (`mimirwell-core/src/cashflow_radar.rs`, `CashFlowRadarPanel.tsx`, `CashFlowHub.tsx`)**
   * Emergency runway gauge (current vs. lean burn months), no-spend streak tracker, and automatic recurring charge & price-hike detector over trailing 180-day expenses.
4. **"Tax Alpha" Year-End Harvest & Bracket-Fill Command Center (`mimirwell-planner/src/tax_alpha.rs`, `TaxAlphaPanel.tsx`, `RetirementTaxHub.tsx`)**
   * Unified year-end tax checklist combining TLH candidates, 0%/15% LTCG headroom, 24% Roth conversion headroom, and 401(k)/HSA/IRA limits with dollar-impact badges.
5. **Net Worth "Time Machine" Waterfall & Milestone Trophy Room (`mimirwell-core/src/net_worth_waterfall.rs`, `NetWorthWaterfallPanel.tsx`, `CommandCenterHub.tsx`)**
   * 12-month net worth attribution waterfall (Net Savings vs. Market & Appreciation) and unlockable milestone badges (*\$100k, \$250k, \$500k, \$1M, \$2M, Debt-Free*).

---

## 3. Researched Backlog (`v2.2.0` Candidates)

### Priority 0 — `v2.1.0` Styling Alignment & Live DB Integration
1. **Native `styles.css` Alignment & Live Auto-Seeding (`ui/src/components/*Panel.tsx`, `xray.rs`):**
   * Convert the 5 `v2.1.0` panels to native `.card` / `.kpi-grid` / `.btn` / `.tabular` design tokens.
   * Persist custom `life_events` in SQLite and auto-seed `WealthFlightSimPanel` from `get_fi_live_baseline`.
   * Auto-seed `TaxAlphaPanel` from YTD `lot_disposals`, `find_tlh_opportunities`, `equity_grants`, `hsa_receipts`, and `charitable_gifts`.
   * Read `allocation_targets` in `compute_portfolio_xray_from_db` and add 1-click staging from Rebalance Cart orders into `simulate_trade` / `commit_trade`.

### Priority 1 — Tax, Healthcare & Asset-Location Alpha (`mimirwell-planner`, `mimirwell-market`)
2. **Quarterly Estimated Tax (1040-ES) & Safe-Harbor Reserve Engine (`mimirwell-planner/src/estimated_tax.rs`, `RetirementTaxHub.tsx`):**
   * Aggregates YTD W-2/RSU withholding, realized ST/LT gains (`lot_disposals`), Schedule E net rental income, and Business P&L against 100%/110% prior-year safe-harbor rules; calculates exact Q1–Q4 federal/state payment targets & deadlines and stages automated sweep transfers.
3. **Multi-Tier IRMAA & ACA Subsidy Cliff Navigator (`mimirwell-planner/src/magi_cliffs.rs`, `RetirementTaxHub.tsx`):**
   * Interactive MAGI curve mapping all 5 federal IRMAA surcharge tiers (2-year lookback, Single/MFJ) and ACA 100%–400%+ FPL subsidy phase-outs so early retirees and Roth converters see exact marginal cost per \$1,000 of incremental income.
4. **Cross-Bucket Asset Location Optimizer (`mimirwell-market/src/asset_location.rs`, `PortfolioHub.tsx`):**
   * Evaluates every holding's yield, turnover, and tax character across `Taxable`, `TaxDeferred`, and `TaxFree` accounts, recommending tax-efficient placement swaps (e.g., REITs/High-Yield Bonds in Roth/Trad, broad index ETFs in Taxable) with 10-year after-tax drag savings.
5. **Encrypted Tax Return Archive, Ledger-vs.-1040 Audit & Carryforward Tracker (`mimirwell-core`, `mimirwell-planner`, `VaultHub.tsx` / `RetirementTaxHub.tsx`):**
   * **Encrypted Tax Return Vault (`tax_returns`, `tax_return_docs`):** Stores filed Federal/State 1040, W-2, 1099-B/DIV/INT/NEC/R, K-1, and IRS transcript PDFs encrypted at rest using the existing `MWBAK2` stream/HMAC pipeline (`export_encrypted_backup`), automatically included in `.mwbak` backups plus a standalone 7-year `.mwtaxbak` archive export.
   * **Ledger-vs.-1040 Cross-Check (CP2000 Prevention):** Reconciles entered/parsed 1040 lines against `lot_disposals`, ledger income/withholding, Schedule E (`property_rental_entries`), Business P&L, and `charitable_gifts` to catch reporting mismatches.
   * **Audit Substantiation & Statute Countdown:** Verifies proof coverage (`receipt_attachments`, `hsa_receipts`, $\ge\$250$ charitable letters) and tracks the 3-year / 6-year IRS audit window per tax year.
   * **Multi-Year Carryforward Ledger:** Persists and rolls Capital Loss (\$3k/yr cap), ISO AMT Credit, Charitable 5-year, and Passive Activity Loss (PAL) carryforwards across years.

### Priority 2 — Portfolio, Alternatives & Cash Flow (`mimirwell-market`, `mimirwell-core`)
6. **Private Markets, K-1 & Alternative Asset Tracker (`mimirwell-core`, `mimirwell-market`, `PortfolioHub.tsx`):**
   * Tracks angel/PE/VC/real-estate syndicate commitments (`committed_capital`, `called_capital`, `unfunded_commitment`, `distributions`), DPI/TVPI/IRR metrics, and K-1 tax-form arrival checklists.
7. **Options Wheel Income (Covered Calls / CSPs) & Dividend Yield-on-Cost Matrix (`mimirwell-market`, `PortfolioHub.tsx`):**
   * Tracks option premium harvested, collateral utilization, annualized yield, assignment cost-basis adjustments, and per-lot Dividend Yield-on-Cost vs. current yield.
8. **Refund / Reimbursement Matcher & Split-Expense Engine (`mimirwell-core`, `CashFlowHub.tsx`):**
   * Links incoming refunds, employer reimbursements, and shared-bill repayments directly to original Expense transactions so budgets, cash-flow radar burn rates, and FI spending reflect true net spend; adds 1-click "Dismiss / Ignore Merchant" actions in `CashFlowRadarPanel`.
9. **Zero-Based / Envelope Rollover Budgets (`mimirwell-core`, `CashFlowHub.tsx`):**
   * Extends `budgets` with `rollover_mode` (`Reset` | `CarryForward` | `Cap`) and rollover balance tracking so monthly category surpluses/deficits carry across periods alongside `sinking_funds`.

### Priority 3 — Property, Business, AI & Vault (`mimirwell-property`, `mimirwell-business`, `mimirwell-ai`, `mimirwell-core`)
10. **Real Estate Investment Pro Forma: Cap Rate, DSCR, 27.5-Yr MACRS Depreciation & 1031 Exchange Modeler (`mimirwell-property`, `PropertyHub.tsx`):**
    * Computes Cap Rate, Cash-on-Cash Return, DSCR, automated 27.5-year residential / 39-year commercial MACRS depreciation from land/building basis, and "Hold vs. Sell & 1031 Exchange vs. Cash-Out Refi" comparisons.
11. **Small Business Time-Tracking -> Invoice, 1099-NEC Contractor Tracker & Solo 401(k)/SEP-IRA Bridge (`mimirwell-business`, `BusinessHub.tsx`, `RetirementTaxHub.tsx`):**
    * Logs billable hours that convert 1-click into `biz_invoices`, tracks contractor YTD payouts against the \$600 1099-NEC threshold, and pipes Business P&L net profit into a Solo 401(k) / SEP-IRA max-contribution calculator.
12. **Grounded AI Ledger Query Engine & Monthly Executive Wealth Memo (`mimirwell-ai`, `CommandCenterHub.tsx`):**
    * Equips `ask_ai` with deterministic read-only ledger/lot/budget query tools prior to PII-redacted synthesis, plus a 1-click printable Monthly Executive Wealth Memo summarizing net worth drivers, anomalies, and upcoming deadlines.
13. **1-Click CPA "Tax-Season Closing Binder" & Vault Readiness Audit (`mimirwell-core/src/reports.rs`, `VaultHub.tsx`):**
    * Generates a unified accountant-ready HTML/ZIP packet (Form 8949 disposals, Schedule E summary, Business P&L, Charitable/DAF/QCD log, HSA unreimbursed ledger, RSU/ISO AMT summary) alongside an automated Vault Readiness Score (missing beneficiaries, stale valuations > 90d, unreconciled accounts > 30d, backup age).

---

## 4. Next Actions
* Run `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build` if packaging a desktop release of `v2.1.0`.
* When starting `v2.2.0`, copy `mimirwell-v2.1.0/` into `mimirwell-v2.2.0/`, bump versions, start with **Priority 0** (`v2.1.0` styling alignment + live DB seeding), and select Priority 1–3 items to implement.
