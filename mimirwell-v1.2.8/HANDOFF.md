# MimirWell — Version `v1.2.7` Handoff & Context

## 1. Current State (`v1.2.7`)

* **Status:** Compiles cleanly with 0 warnings, `cargo test --workspace` passes (20/20), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Enhancements Included in `v1.2.7` (from `v1.2.6`):**
  * **Collapsible Investment Account Rollup (`ui/src/components/HoldingsManagerPanel.tsx`, `ui/src/App.tsx`):** Added expand/collapse toggles (`▾` / `▸`) per parent account plus **Expand All / Collapse All** controls in **3. Portfolio & Alpha → Holdings & Fees**.
  * **Separated & Editable Investment Accounts vs. Security Positions (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/HoldingsManagerPanel.tsx`):** Clearly separated **1. Investment Account Rollup** (with inline **Edit Account** to set investment parent, `Investments` category, and tax bucket) from **2. Security Positions** (with **+ Add Security Position**, **Edit**, and **Delete** via `upsert_holding`, `update_holding`, and `delete_holding`).
  * **Stock / Mutual Fund Classification & Dynamic Shares × Ticker DB Valuation (`crates/mimirwell-core/src/db.rs`, `ui/src/components/HoldingsManagerPanel.tsx`):** Added explicit security types (`Stock`, `Mutual Fund`, `ETF`, `Bond`, `REIT`, `Cash / Core`, `Crypto`, `Other`), displayed **Shares Held** × **Price (DB)** = dynamic **Market Value**, and auto-synced edited holdings into the `tickers` table.
  * **Smart Account Organizer (`crates/mimirwell-core/src/models.rs`, `db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/AccountOrganizerModal.tsx`, `ui/src/App.tsx`):** Added `scan_account_issues()` and `merge_accounts()` (preserving `SUM(splits) == 0` in a single SQLite transaction) to detect and clean up duplicate accounts (including GnuCash import duplicates), `Imbalance`/`Orphan` placeholders, broken parents, and empty unused accounts from **2. Cash & Flow → Smart Account Organizer**.
  * **Screener & AI Dossier Fix (`crates/mimirwell-core/src/db.rs`, `crates/mimirwell-market/src/screener.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/ScreenerDossierPanel.tsx`, `ui/src/App.tsx`):** Added `upsert_market_snapshot`, `delete_market_snapshot`, and `sync_screener_from_tickers` (with automatic ticker fallback when `market_snapshots` is empty), wired **+ Add Stock**, **Sync from Ticker DB**, **Run Screener**, and **AI Thesis** loading/error feedback in **3. Portfolio & Alpha → Screener & AI Dossier**.
  * **Unit Tests:** Added `v127_tests::holding_crud_account_organizer_and_screener_sync_work_offline` in `crates/mimirwell-core/src/db.rs`.
  * Bumped workspace and Tauri bundle versions to `1.2.7` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 18;` (no DDL changes from `v1.2.6`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.8+`)

* Live desktop QA on Fedora across `v1.2.5`–`v1.2.7` flows:
  * **3. Portfolio & Alpha → Holdings & Fees:** Collapsible parent/sub-account rollup, inline account parent/category edits, Stock/Mutual Fund position CRUD, and dynamic `Shares × Ticker DB Price` recalculation.
  * **2. Cash & Flow → Smart Account Organizer:** Duplicate GnuCash account detection, 1-click merge preserving double-entry balance, and empty account cleanup.
  * **3. Portfolio & Alpha → Screener & AI Dossier:** Adding stocks, syncing from Ticker DB, running screener, and generating AI Thesis dossiers.
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.7/`.
