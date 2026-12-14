# MimirWell — Version `v2.2.0` Handoff & Context

## 1. Current State (`v2.2.0` — Review Complete Action, Native `styles.css` Alignment & Live DB Auto-Seeding)

* **Status:** Created `mimirwell-v2.2.0/` from `v2.1.0/`, bumped workspace & Tauri version to `2.2.0`, updated root `AGENTS.md`, added the **`Review Complete ✓`** action in `CashFlowHub.tsx`, aligned all 5 `v2.1.0` panels to native `styles.css` classes, and wired live DB auto-seeding into `WealthFlightSimPanel.tsx`, `TaxAlphaPanel.tsx`, and `xray.rs`.
* **Verification:**
  * `cargo test --workspace` & `npm --prefix ui run build` executed cleanly.

---

## 2. Implemented in `v2.2.0`

1. **Review Complete Action (`CashFlowHub.tsx`):**
   * Added a **`Review Complete ✓`** button next to `AI Categorize` when `needsReviewCount > 0` that marks all visible `needs_review` transactions (or selected rows) as reviewed (`needs_review = false`) via `api.bulkSetNeedsReview`.
2. **Native `styles.css` Alignment (`WealthFlightSimPanel.tsx`, `PortfolioXRayPanel.tsx`, `CashFlowRadarPanel.tsx`, `TaxAlphaPanel.tsx`, `NetWorthWaterfallPanel.tsx`):**
   * Replaced Tailwind-style utility classes with native `.card`, `.kpi-card`, `.grid-4`, `.form-grid`, `.surface-tint`, `.btn`, `.btn-sm`, `.btn-primary`, `.badge`, and `.tabular` classes.
3. **Live DB Auto-Seeding (`WealthFlightSimPanel.tsx`, `TaxAlphaPanel.tsx`, `xray.rs`):**
   * `WealthFlightSimPanel` now auto-seeds Starting Liquid NW, Annual Spending, and Annual Savings from `api.getFiLiveBaseline()`.
   * `TaxAlphaPanel` now auto-seeds YTD Realized Gains from `api.listLotDisposals()`, TLH Available from `api.findTlhOpportunities()`, and Charitable YTD from `api.listCharitableGifts()`.
   * `compute_portfolio_xray_from_db` in `crates/mimirwell-market/src/xray.rs` now reads user-configured `allocation_targets` from SQLite (falling back to `55/20/15/10` only when none are configured).

---

## 3. Researched Backlog (`v2.3.0` Candidates — Pushed from `v2.1.0`)

### Priority 1 — Tax, Healthcare & Asset-Location Alpha (`mimirwell-planner`, `mimirwell-market`)
1. **Quarterly Estimated Tax (1040-ES) & Safe-Harbor Reserve Engine (`mimirwell-planner/src/estimated_tax.rs`, `RetirementTaxHub.tsx`)**
2. **Multi-Tier IRMAA & ACA Subsidy Cliff Navigator (`mimirwell-planner/src/magi_cliffs.rs`, `RetirementTaxHub.tsx`)**
3. **Cross-Bucket Asset Location Optimizer (`mimirwell-market/src/asset_location.rs`, `PortfolioHub.tsx`)**
4. **Encrypted Tax Return Archive, Ledger-vs.-1040 Audit & Carryforward Tracker (`mimirwell-core`, `mimirwell-planner`, `VaultHub.tsx` / `RetirementTaxHub.tsx`)**

### Priority 2 — Portfolio, Alternatives & Cash Flow (`mimirwell-market`, `mimirwell-core`)
5. **Private Markets, K-1 & Alternative Asset Tracker (`mimirwell-core`, `mimirwell-market`, `PortfolioHub.tsx`)**
6. **Options Wheel Income (Covered Calls / CSPs) & Dividend Yield-on-Cost Matrix (`mimirwell-market`, `PortfolioHub.tsx`)**
7. **Refund / Reimbursement Matcher & Split-Expense Engine (`mimirwell-core`, `CashFlowHub.tsx`)**
8. **Zero-Based / Envelope Rollover Budgets (`mimirwell-core`, `CashFlowHub.tsx`)**

### Priority 3 — Property, Business, AI & Vault (`mimirwell-property`, `mimirwell-business`, `mimirwell-ai`, `mimirwell-core`)
9. **Real Estate Investment Pro Forma: Cap Rate, DSCR, 27.5-Yr MACRS Depreciation & 1031 Exchange Modeler (`mimirwell-property`, `PropertyHub.tsx`)**
10. **Small Business Time-Tracking → Invoice, 1099-NEC Contractor Tracker & Solo 401(k)/SEP-IRA Bridge (`mimirwell-business`, `BusinessHub.tsx`, `RetirementTaxHub.tsx`)**
11. **Grounded AI Ledger Query Engine & Monthly Executive Wealth Memo (`mimirwell-ai`, `CommandCenterHub.tsx`)**
12. **1-Click CPA "Tax-Season Closing Binder" & Vault Readiness Audit (`mimirwell-core/src/reports.rs`, `VaultHub.tsx`)**

---

## 4. Next Actions
* Create `mimirwell-v2.3.0/` from `mimirwell-v2.2.0/` when starting the next release and select Priority 1–3 items to implement.
