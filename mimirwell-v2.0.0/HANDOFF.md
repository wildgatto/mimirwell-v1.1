# MimirWell — Version `v2.0.0` Handoff & Context

## 1. Current State (`v2.0.0` — Statement Reconciliation Across All Areas + Equity Comp, HSA Shoebox, Charitable/DAF/QCD, FI/Coast-FI, Credit Card ROI & Automated Sweeps)

* **Status:** Created `mimirwell-v2.0.0/` from `v1.10.0/`, bumped workspace & Tauri version to `2.0.0`, upgraded SQLite schema to `PRAGMA user_version = 27`, implemented statement-based reconciliation across all hubs (including Fidelity/Schwab/Vanguard Positions CSV reconciliation and QFX/OFX/QIF/CSV/PDF transaction reconciliation), and implemented all 5 researched backlog items from `v1.10.0`.
* **Verification (Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **55 tests passed, 0 failed** (`2` in `mimirwell-ai`, `3` in `mimirwell-business`, `25` in `mimirwell-core` lib, `8` in `core_tests`, `4` in `mimirwell-market`, `9` in `mimirwell-planner`, `4` in `mimirwell-property`).
  * `npm --prefix ui run build`: `tsc && vite build` (`69` modules transformed) compiled cleanly with zero TypeScript errors.
  * Desktop build: **confirmed successful by user**.
* **Schema Changes (`PRAGMA user_version = 27`):**
  * Added `equity_grants` (`id`, `account_id`, `company`, `ticker`, `grant_type`, `grant_date`, `total_shares`, `vested_shares`, `strike_price`, `current_fmv`, `vest_cadence_months`, `next_vest_date`, `shares_per_vest`, `supplemental_withholding_pct`, `marginal_tax_pct`, `notes`).
  * Added `hsa_receipts` (`id`, `service_date`, `provider`, `category`, `amount`, `reimbursed`, `reimbursed_date`, `receipt_ref`, `notes`, `created_at`).
  * Added `charitable_gifts` (`id`, `gift_date`, `recipient`, `vehicle`, `ticker`, `shares`, `fair_market_value`, `cost_basis`, `tax_year`, `notes`).
  * Added `credit_card_profiles` (`id`, `account_id`, `card_name`, `issuer`, `annual_fee`, `statement_credits_used`, `base_rate_pct`, `dining_rate_pct`, `travel_rate_pct`, `grocery_rate_pct`, `point_value_cents`, `notes`).
  * Added `sweep_rules` (`id`, `name`, `source_account_id`, `target_account_id`, `threshold_balance`, `sweep_pct`, `min_sweep_amount`, `active`, `last_run_at`).

---

## 2. Implemented in `v2.0.0`

### 1. Statement Reconciliation Across All Areas (`io_ofx_csv.rs`, `db.rs`, `StatementReconcileModal.tsx`, `HoldingsManagerPanel.tsx`, `CashFlowHub.tsx`, `VaultHub.tsx`)
* **Brokerage Positions Reconciliation (`preview_positions_reconcile`, `apply_positions_reconcile`):** Parses Fidelity/Schwab/Vanguard Positions CSVs (handling BOM, `--` placeholders, `$`/`%`/commas, `SPAXX**` money market funds, CUSIPs, and trailing disclaimers). Automatically resolves descendant sub-accounts under parent investment rollups (`db.get_descendant_ids`), prompts to create or map new child sub-accounts when a statement position has no matching sub-account, diffs `NEW` / `CHANGED` / `MATCHED` / `MISSING_ON_STATEMENT` positions, and applies selected updates/removals while logging `reconciliation_sessions` + `ledger_audit_log`.
* **Transaction Statement Reconciliation (`reconcile_transactions_for_account`):** Reconciles bank/credit-card/brokerage statements (QFX, OFX, QIF, CSV, PDF) by importing new rows, marking matched/imported splits `R`, and recording a reconciliation session.
* **UI Entry Points & Inline Cleanup:** Added `Reconcile Statement` + per-account `Reconcile` buttons and an inline `Del` holding button in `HoldingsManagerPanel.tsx`'s `Edit Position Counts` drawer, `Reconcile Statement` in `CashFlowHub.tsx`, and `Reconcile from Statement` in `VaultHub.tsx`, with inline error banners and preserved account selection in `StatementReconcileModal.tsx`.

### 2. Equity Compensation & RSU / ISO / ESPP Vesting & AMT Tracker (`mimirwell-planner/src/equity_comp.rs`, `EquityCompPanel.tsx`, `PortfolioHub.tsx`)
* Tracks RSU/ISO/NSO/ESPP grants, 12-month vest calendar, supplemental withholding vs. marginal bracket tax gap, ISO AMT exemption headroom (`$137k` MFJ / `$88.1k` Single), and single-company concentration alerts (>15%).

### 3. HSA "Shoebox" Medical Receipt Vault & Tax-Free Growth Optimizer (`mimirwell-planner/src/hsa_vault.rs`, `HsaVaultPanel.tsx`, `VaultHub.tsx`)
* Logs unreimbursed qualified medical receipts (`Banked` vs. `Reimbursed`), reads live HSA account balances, and projects multi-year tax-free compounding + triple-tax alpha saved.

### 4. Charitable Giving, Donor-Advised Fund (DAF) & QCD Planner (`mimirwell-planner/src/charitable.rs`, `CharitableDafPanel.tsx`, `RetirementTaxHub.tsx`)
* Compares standard deduction vs. multi-year DAF bunching, calculates LTCG avoided on appreciated low-basis stock donations, and models age 70½+ Qualified Charitable Distributions (QCD) offsetting RMDs.

### 5. Financial Independence (FI) & Coast-FI Live Milestone Tracker (`mimirwell-planner/src/fi_tracker.rs`, `db.rs`, `FiTrackerPanel.tsx`, `GoalsDebtHub.tsx`)
* Live-seeded from trailing 12-month ledger spending, income, and liquid investable net worth (`get_fi_live_baseline`), computing Coast-FI, Lean-FI, Regular-FI, Fat-FI, and savings-rate sensitivity across 3.25%–4.5% SWRs.

### 6. Credit Card Rewards / Annual Fee ROI & Automated Sweep Rules (`db.rs`, `RewardsSweepPanel.tsx`, `CashFlowHub.tsx`)
* Evaluates card annual fees vs. statement credits and 12-month ledger category rewards (Dining, Travel, Grocery, Base) with a Keep/Downgrade verdict, plus automated checking-floor cash sweep rules that execute balanced double-entry transfers (`SUM(splits) == 0`).

---

## 3. Researched Flashy Backlog (`v2.1.0` Candidates)

1. **Interactive "Wealth Flight Simulator" — Life-Event What-If Timeline (`mimirwell-planner`, `CommandCenterHub.tsx` / `RetirementTaxHub.tsx`):** Toggle/stack life events (*Vacation Home Purchase, Sabbatical Year, Business Launch, Early Retirement, Market Crash*) on an interactive SVG trajectory comparing Baseline vs. Scenario P10/P50/P90 net worth and FI-date delta.
2. **Portfolio X-Ray Treemap Heatmap & 1-Click Tax-Smart Rebalance Cart (`mimirwell-market`, `PortfolioHub.tsx`):** Interactive value-sized/gain-colored treemap of all holdings plus a multi-bucket (Taxable/Trad/Roth) rebalance order generator minimizing tax drag.
3. **"Subscription Vampire" Radar & Cash-Flow Runway Burn Gauge (`mimirwell-core`, `CashFlowHub.tsx`):** Emergency runway gauge (current vs. lean burn months), automatic recurring price-hike & duplicate-subscription detector, and no-spend streak tracker.
4. **"Tax Alpha" Year-End Harvest & Bracket-Fill Command Center (`mimirwell-planner`, `RetirementTaxHub.tsx`):** Unified year-end tax checklist combining YTD realized gains (`lot_disposals`), TLH candidates, 0%/15% LTCG headroom, Roth conversion headroom, and 401k/HSA/IRA/DAF deadlines with dollar-impact badges.
5. **Net Worth "Time Machine" Waterfall & Milestone Trophy Room (`mimirwell-core`, `CommandCenterHub.tsx`):** Animated/interactive attribution waterfall (Market Gains vs. Savings vs. Debt Paydown vs. Property Appreciation) and unlockable milestone badges (*Coast-FI, 1-Yr Runway, \$100k/\$500k/\$1M/\$2M, Debt-Free*).

---

## 4. Next Actions
* Create `mimirwell-v2.1.0/` from `mimirwell-v2.0.0/` when starting the next release.
* Select which of the 5 flashy `v2.1.0` candidates above to build.
