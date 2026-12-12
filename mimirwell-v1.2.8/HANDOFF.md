# MimirWell — Version `v1.2.8` Handoff & Context

## 1. Current State (`v1.2.8`)

* **Status:** Compiles cleanly with 0 warnings, `cargo test --workspace` passes (21/21), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Enhancements Included in `v1.2.8` (from `v1.2.7`):**
  * **Schema Migration (`PRAGMA user_version = 19`, `crates/mimirwell-core/src/db.rs`):** Added idempotent `subscription_trackers` and `sinking_funds` tables plus `budgets.period` (`Monthly`, `Biweekly`, `Semimonthly`).
  * **Navigation & Investment Account Split (`ui/src/App.tsx`):** Renamed **3. Portfolio & Alpha** to **3. Investment Portfolio** and filtered `Investments` accounts out of the **2. Cash & Flow** account sidebar so investment accounts are managed under **3. Investment Portfolio**.
  * **QFX Manual Match & AI Skip (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `list_account_match_candidates` so users can manually match QFX rows to existing ledger entries during review, and skipped AI category lookup on rows already flagged as matches.
  * **Receipts Import → Ledger (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/ReceiptsPanel.tsx`):** Added `import_receipt_to_ledger` (posting a balanced double-entry transaction `SUM(splits) == 0` and storing the image/PDF attachment) wired into **2. Cash & Flow → Receipts**.
  * **Safe-to-Spend, Bill Calendar, Subscriptions & Hikes, Sinking Funds, Top Merchants, Household View & Budget Health Audit (`crates/mimirwell-core/src/db.rs`, `crates/mimirwell-ai/src/lib.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/SpendingInsightsPanel.tsx`):**
    * **Safe-to-Spend & Age of Money / Cash Runway:** Live monthly/daily spending allowance with 90-day burn-rate runway and base-currency (`USD`) FX normalization.
    * **Visual Bill & Cash-Flow Calendar:** Monthly grid projecting recurring bills, income, and end-of-day checking balance.
    * **Subscription Price-Hike Detector & Cancellation Tracker:** Extended `detect_subscriptions()` with prior-cycle price-change percentages and added `subscription_trackers` (`Active`, `To Cancel`, `Canceled`, cancel URL/notes).
    * **Custom Budget Periods & Target-Date Sinking Funds:** Added `upsert_budget_with_period` and target-date sinking funds with auto-calculated monthly set-aside.
    * **Top Merchants Analytics:** 12-month spend, visit count, average ticket, top category, and click-to-filter register drilldown.
    * **Household Summary:** Side-by-side `Primary`, `Spouse`, and `Joint` assets, liabilities, net worth, monthly cash flow, and shared goals.
    * **1-Click Monthly Budget Health Audit:** Offline heuristic score + strengths/warnings/recommendations, optionally enhanced via `AiClient` (`run_budget_health_audit_with_config`).
  * **Unit Tests:** Added `v128_tests::v128_backlog_engines_work_offline_and_preserve_balance` in `crates/mimirwell-core/src/db.rs`.
  * Bumped workspace and Tauri bundle versions to `1.2.8` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 19;` (idempotent migrations from `< 19`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.9+`)

* Live desktop QA on Fedora across all `v1.2.8` flows (Investment Portfolio rename/split, QFX manual match & AI skip, Receipts image/PDF import, Safe-to-Spend & Audit, Bill Calendar, Subscription Hikes/Tracker, Sinking Funds, Top Merchants drilldown, Household View).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.8/`.
