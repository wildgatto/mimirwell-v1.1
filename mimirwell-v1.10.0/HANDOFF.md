# MimirWell — Version `v1.10.0` Handoff & Context

## 1. Current State (`v1.10.0` — Import Target Auto-Match, Social Security Optimizer, 529 & SECURE 2.0 Roth Rollover, Portfolio Risk/Stress Tests, Beneficiary Matrix & Inherited IRA, Paycheck Allocator & Audit Log)

* **Status:** Created `mimirwell-v1.10.0/` from `v1.9.0`, bumped workspace & Tauri version to `1.10.0`, upgraded SQLite schema to `PRAGMA user_version = 26`, fixed Statement Import Target Account auto-matching & Default Offset fallback, and implemented all 5 researched backlog items across `mimirwell-core`, `mimirwell-planner`, `mimirwell-market`, `src-tauri`, and the React UI (`VaultHub.tsx`, `RetirementTaxHub.tsx`, `GoalsDebtHub.tsx`, `PortfolioHub.tsx`, `CashFlowHub.tsx`).
* **Verification (Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **54 tests passed, 0 failed** (`2` in `mimirwell-ai`, `3` in `mimirwell-business`, `25` in `mimirwell-core` lib, `7` in `core_tests`, `4` in `mimirwell-market`, `9` in `mimirwell-planner`, `4` in `mimirwell-property`).
  * `npm --prefix ui run build`: `tsc && vite build` (`63` modules transformed) compiled cleanly (`dist/assets/index-Fc_N-uUj.js`, `dist/assets/index-bwmFYQnH.css`) with zero TypeScript errors.
  * `./build_windows_cross.sh`: **succeeded** (`mimirwell-cli.exe`, `mimirwell.exe`, and `MimirWell_1.10.0_x64-setup.exe` NSIS installer `5.37 MiB` built cleanly from Linux).
  * Linux desktop bundle build: confirmed successful by user.
* **Schema Changes (`PRAGMA user_version = 26`):**
  * Added `beneficiary_designations` (`account_id` PK/FK -> `accounts(id)`, `primary_beneficiary`, `primary_pct`, `contingent_beneficiary`, `contingent_pct`, `per_stirpes`, `notes`, `updated_at`).
  * Added `paycheck_allocations` (`id`, `name`, `match_pattern`, `target_kind`, `target_id`, `target_label`, `pct_or_fixed`, `amount_or_pct`, `active`).
  * Added `ledger_audit_log` (`id`, `created_at`, `action`, `entity_type`, `entity_id`, `summary`, `details_json`) with indexes `idx_audit_created` and `idx_audit_action`.

---

## 2. Implemented in `v1.10.0`

### 1. Statement Import Target Account Auto-Match & Offset Fix (`ui/src/utils/accountMatch.ts`, `VaultHub.tsx`)
* Added `autoMatchTargetAccount()` scoring accounts in `tree` by exact/masked account number tokens (e.g. `Z35662034`, `****7766`), CSV `Account` column values, institution/preset names, word overlap, and `account_type`/`asset_category` alignment, while preferring leaf accounts over root category placeholders (`Assets`, `Liabilities`).
* Automatically selects the matched Target Account when browsing/inspecting `.QFX`, `.OFX`, `.QIF`, `.CSV`, or `.PDF` statements.
* Fixed `activeOffset` fallback so it prefers `Expense` (`Uncategorized`/`Misc`) accounts instead of matching `Income` substrings inside `Asset` investment fund names.

### 2. Social Security Claiming Age & Spousal Coordination Optimizer (`mimirwell-planner/src/social_security.rs`, `SocialSecurityPanel.tsx`, `RetirementTaxHub.tsx`)
* Models 81 claiming-age pairs (ages 62–70 for Spouse A & Spouse B) with SSA early-reduction / delayed-credit rules, 50% spousal top-up, survivor benefit step-up, break-even ages (62 vs 67, 67 vs 70), Roth conversion window, provisional income SS taxability estimate, and MFJ IRMAA Tier 1 (`$218k`) headroom.

### 3. 529 / Education Savings & SECURE 2.0 Roth Rollover Planner (`mimirwell-planner/src/education_529.rs`, `Education529Panel.tsx`, `GoalsDebtHub.tsx`)
* Multi-child 529 college tuition inflation model, state tax deduction savings estimator, funding coverage %, and SECURE 2.0 15-year seasoning / `$35,000` lifetime 529-to-Roth IRA rollover capacity tracker.

### 4. Portfolio Geography, ETF Overlap, Correlation Matrix & Drawdown Stress Tests (`mimirwell-market/src/risk.rs`, `PortfolioRiskPanel.tsx`, `PortfolioHub.tsx`)
* Computes geography/asset-class exposure, ETF/index overlap & single-position concentration alerts (e.g., `VTI` + `VOO`, `QQQ` + `VOO`, >15% position concentration), top-8 holdings correlation matrix (using `ticker_price_history` when available, with asset-class correlation fallback), and 4 macro drawdown stress tests (2008 GFC, 2020 COVID, 2022 Rate Shock, Stagflation +200bps).

### 5. Beneficiary Matrix & Inherited IRA 10-Year Rule Modeling (`mimirwell-planner/src/estate_ira.rs`, `db.rs`, `BeneficiaryEstatePanel.tsx`, `VaultHub.tsx`)
* Account-by-account Primary & Contingent Beneficiary Matrix with `per stirpes` flag, percentage splits, and sync to `accounts.beneficiary`.
* SECURE Act 10-Year Rule Modeler comparing Level `1/N`, Year-10 Cliff, and Smart Bracket-Aware distributions for Traditional vs. Roth inherited IRAs.

### 6. Paycheck-to-Envelope Auto-Allocator & Ledger Audit Log (`db.rs`, `PaycheckAuditPanel.tsx`, `CashFlowHub.tsx`)
* Configurable percentage or fixed-dollar rules routing paycheck amounts into Budget Envelopes (`budgets`) or Savings Goals (`goals`).
* Automatic `ledger_audit_log` recording across transaction creates/updates/deletes, reconciliations, account updates, beneficiary changes, and paycheck allocations, with a searchable/filterable Ledger Audit Trail in `CashFlowHub.tsx`.

### 7. Windows Cross-Compile Fix (`build_windows_cross.sh`)
* Exported `PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"` so `cargo-xwin` is found in non-interactive shells, and fixed Tauri CLI v2 bundle flag from `--targets nsis` to `--bundles nsis`.

---

## 3. Researched Backlog (`v1.11.0` / `v2.0.0` Candidates)

1. **Equity Compensation & RSU / ISO / ESPP Vesting & AMT Tracker (`mimirwell-planner`, `PortfolioHub.tsx`):** Track grant schedules, upcoming vest calendar, supplemental withholding vs. marginal bracket tax gap, ISO AMT crossover estimator, and single-company stock concentration alerts.
2. **HSA "Shoebox" Medical Receipt Vault & Tax-Free Growth Optimizer (`mimirwell-core`, `mimirwell-planner`, `VaultHub.tsx`):** Log unreimbursed qualified medical receipts over time, track HSA invested growth, and project future tax-free retirement reimbursement capacity.
3. **Charitable Giving, Donor-Advised Fund (DAF) & QCD Planner (`mimirwell-planner`, `RetirementTaxHub.tsx`):** Compare standard deduction vs. DAF bunching with appreciated low-basis tax lots (capital gains avoided), plus age 70½+ Qualified Charitable Distribution (QCD) RMD offset modeling.
4. **Financial Independence (FI) & Coast-FI Live Milestone Tracker (`mimirwell-planner`, `CommandCenterHub.tsx` / `GoalsDebtHub.tsx`):** Compute Coast-FI, Lean-FI, Regular-FI, and Fat-FI numbers live from trailing 12-month spending, customizable SWR (3.25%–4.5%), and liquid investable net worth with savings-rate sensitivity.
5. **Credit Card Rewards / Annual Fee ROI & Automated Sweep Rules (`mimirwell-core`, `CashFlowHub.tsx` / `VaultHub.tsx`):** Evaluate card annual fees against statement credits and category rewards from ledger spending, plus scheduled internal transfer sweep rules (checking → HYSA/brokerage).

---

## 4. Next Actions
* Create `mimirwell-v1.11.0/` (or `mimirwell-v2.0.0/`) from `mimirwell-v1.10.0/` when starting the next release.
* Prioritize which of the 5 researched backlog items above to include in the next release scope.
