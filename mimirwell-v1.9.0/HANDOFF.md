# MimirWell — Version `v1.9.0` Handoff & Context

## 1. Current State (`v1.9.0` — Dismissible Alerts, Calendar Bill Quick-Add, Split Templates, Rental Schedule E, Business AR Aging & Unified Tax Prep Packet)

* **Status:** Created `mimirwell-v1.9.0/` from `v1.8.0`, bumped workspace & Tauri version to `1.9.0`, upgraded SQLite schema to `PRAGMA user_version = 25`, and implemented all requested UX fixes and Option B features across `mimirwell-core`, `mimirwell-property`, `mimirwell-business`, `src-tauri`, and the React UI (`CommandCenterHub.tsx`, `CustomDashboardPanel.tsx`, `SpendingInsightsPanel.tsx`, `TransactionEditorPanel.tsx`, `PortfolioHub.tsx`, `PropertyHub.tsx`, `BusinessHub.tsx`, `RetirementTaxHub.tsx`).
* **Verification (Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **49 tests passed, 0 failed** (`2` in `mimirwell-ai`, `3` in `mimirwell-business`, `25` in `mimirwell-core` lib, `7` in `core_tests`, `4` in `mimirwell-market`, `4` in `mimirwell-planner`, `4` in `mimirwell-property`).
  * `npm --prefix ui run build`: `tsc && vite build` (`57` modules transformed) compiled cleanly (`dist/assets/index-CkzsAD37.js`, `dist/assets/index-bwmFYQnH.css`) with zero TypeScript errors.
  * `./target/release/mimirwell-cli --run-screener --digest`: ran cleanly.
  * Desktop bundle build (`build_v1.sh` / `cargo tauri build`): confirmed successful by user.
* **Schema Changes (`PRAGMA user_version = 25`):**
  * Added `dismissed_alerts (alert_key TEXT PRIMARY KEY, dismissed_at TEXT NOT NULL)`.
  * Added `property_rental_entries` (`id`, `property_id` FK -> `property_assets(id)`, `entry_date`, `kind`, `schedule_e_line`, `amount`, `description`, `created_at`).
  * Added `biz_invoice_payments` (`id`, `invoice_id` FK -> `biz_invoices(id)`, `payment_date`, `amount`, `method`, `notes`, `created_at`).
  * Added `chrono.workspace = true` to `crates/mimirwell-business/Cargo.toml`.

---

## 2. Implemented in `v1.9.0`

### 1. UX Fixes: Dismissible Action Inbox & Alerts + Direct Calendar Bill Creation
* **Dismissible Action Inbox (`dismissed_alerts`, `CommandCenterHub.tsx`, `CustomDashboardPanel.tsx`):**
  * Added `dismiss_action_alert`, `clear_dismissed_action_alerts`, and `list_dismissed_action_alerts` in `mimirwell-core` and `src-tauri`.
  * `command_center_summary` and `detect_anomalies_and_duplicates` filter out dismissed alerts by deterministic `action_alert_key`.
  * Added per-alert `Dismiss` buttons in `CommandCenterHub.tsx` and `CustomDashboardPanel.tsx` (`action_inbox` widget), plus `Restore Dismissed (N)` in `CommandCenterHub.tsx`.
* **Add Bill Directly from Visual Bill & Cash-Flow Calendar (`SpendingInsightsPanel.tsx`):**
  * Added `+ Add Bill` in the calendar header and `+ Add Bill on <date>` in the selected day detail panel, opening an inline bill/income scheduler pre-filled with the selected calendar date and refreshing calendar projections immediately.
  * Added `+ Add Bill` action button to each row in `Detected Subscriptions & Hikes`.

### 2. Cash & Flow Split Templates (`TransactionEditorPanel.tsx`)
* Added a **Split Template** bar inside `TransactionEditorPanel.tsx` that loads Smart Rules with `split_template_json`, lets the user enter a gross amount, and auto-populates balanced multi-split legs (`SUM(splits) == 0`).

### 3. Portfolio Realized vs. Unrealized Gains Summary (`PortfolioHub.tsx`)
* Added side-by-side **Unrealized (ST / LT)** and **Realized (ST / LT)** KPI cards in `PortfolioHub.tsx` (`taxlots` tab) alongside `Specific ID`, `FIFO`, `LIFO`, `HIFO`, `MinTax`, and `AvgCost` lot disposal.

### 4. Property Rental Income & IRS Schedule E (`mimirwell-property`, `property_db.rs`, `PropertyHub.tsx`)
* Added `PropertyRentalEntry`, `ScheduleEReport`, and `build_schedule_e_report` in `mimirwell-property`.
* Added `list_property_rental_entries`, `add_property_rental_entry`, `delete_property_rental_entry`, and `get_schedule_e_report` in `property_db.rs` and `src-tauri`.
* Added **Rental Income & Schedule E Log** per property and **IRS Schedule E Rental Summary** by tax year in `PropertyHub.tsx`.

### 5. Business Partial Payment History & AR Aging (`mimirwell-business`, `business_db.rs`, `BusinessHub.tsx`)
* Logged all invoice payments in `biz_invoice_payments` with `list_biz_invoice_payments` and `delete_biz_invoice_payment` (recalculating `amount_paid` and invoice `status`), surfaced inside the `Pay` panel in `BusinessHub.tsx`.
* Added `ArAgingReport` and `get_biz_ar_aging` bucketing unpaid/partial invoices into `Current`, `1-30 Days`, `31-60 Days`, `61-90 Days`, and `90+ Days` in a new **AR Aging** tab in `BusinessHub.tsx`.

### 6. Year-End Tax-Loss Harvesting Estimator & Unified Tax Prep Packet (`src-tauri/src/lib.rs`, `RetirementTaxHub.tsx`)
* Added interactive **Year-End Tax-Loss Harvesting & Capital Gains Estimator** (YTD ST/LT realized gains, simulated harvest input, \$3,000 ordinary income offset, and carryforward calculation) in `RetirementTaxHub.tsx`.
* Added `get_tax_prep_packet_html` and `export_tax_prep_packet_html` combining Form 8949 / Capital Gains, TLH Candidates, Business Schedule C P&L, Property Schedule E, and IRS Retirement Limits into a printable/exportable HTML packet.

---

## 3. Researched Backlog (`v1.10.0` / `v2.0.0` Candidates)

1. **Social Security Claiming Age & Spousal Coordination Optimizer (`mimirwell-planner`, `RetirementTaxHub.tsx`):** Compare claiming ages 62–70 for both spouses (break-even age, survivor benefit impact, lifetime PV, and interaction with the Roth conversion window / IRMAA cliffs).
2. **529 / Education Savings & SECURE 2.0 Roth Rollover Planner (`mimirwell-planner`, `GoalsDebtHub.tsx`):** Multi-child 529 college inflation modeling, state tax deduction estimator, and 15-year / \$35,000 lifetime 529-to-Roth IRA rollover eligibility tracker.
3. **Portfolio Sector Exposure, Overlap & Correlation Matrix (`mimirwell-market`, `PortfolioHub.tsx`):** Sector/geography breakdown, ETF/stock overlap warning (e.g., `VTI` vs. `VOO` concentration), and portfolio-level drawdown stress test (2008 GFC, 2022 Rate Shock).
4. **Beneficiary Matrix & Inherited IRA 10-Year Rule Modeling (`mimirwell-planner`, `VaultHub.tsx`):** Account-by-account primary/contingent beneficiary coverage matrix plus SECURE Act 10-year distribution tax-drag estimator for heirs.
5. **Paycheck-to-Envelope Auto-Allocator & Ledger Audit Log (`mimirwell-core`, `CashFlowHub.tsx`):** Auto-fund budget envelopes and sinking funds when paycheck splits are recorded/imported, plus a searchable Ledger Audit Trail for transaction/reconciliation/import history.

---

## 4. Next Actions
* Create `mimirwell-v1.10.0/` (or `mimirwell-v2.0.0/`) from `mimirwell-v1.9.0/` when starting the next release.
* Prioritize which of the 5 backlog items above to include in the next release scope.
