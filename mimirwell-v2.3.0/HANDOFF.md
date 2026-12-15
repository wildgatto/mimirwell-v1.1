# MimirWell — Version `v2.3.0` Handoff & Context

## 1. Current State (`v2.3.0` — Complete Priority 1–3 Backlog Suite)

* **Status:** Created `mimirwell-v2.3.0/` from `v2.2.0/`, bumped workspace & Tauri version to `2.3.0`, updated root `AGENTS.md`, and implemented all 12 Priority 1–3 backlog items across Rust crates, Tauri IPC commands, and React UI hubs.
* **Verification:**
  * `cargo test --workspace` passed with 0 failures (all 70 tests across `mimirwell-core`, `mimirwell-market`, `mimirwell-planner`, `mimirwell-property`, `mimirwell-business`, `mimirwell-ai`).
  * `npm --prefix ui run build` (`tsc && vite build`) compiled cleanly.
  * Scoped `<PortfolioXRayPanel />` in `PortfolioHub.tsx` to `portTab === 'screener'` (Screener & AI Dossier).

---

## 2. Implemented in `v2.3.0`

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
12. **1-Click CPA "Tax-Season Closing Binder" & Vault Readiness Audit** (`crates/mimirwell-core/src/closing_binder.rs`, `VaultHub.tsx`)

---

## 3. Next Actions
* Create `mimirwell-v2.4.0/` from `mimirwell-v2.3.0/` when starting the next release.
