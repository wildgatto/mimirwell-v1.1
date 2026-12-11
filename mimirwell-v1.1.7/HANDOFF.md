# MimirWell — Version `v1.1.6` Handoff & Context

## 1. Current State (`v1.1.6`)
* **Status:** Compiles cleanly, `cargo test --workspace` passes, `npm --prefix ui run build` succeeds, CLI smoke test passes, and Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly.
* **Changes Included in `v1.1.6` (from `v1.1.5`):**
  * **Overflow Fix (`ui/src/styles.css`, `ui/src/App.tsx`):** Constrained the Cash & Flow register layout (`minmax(0, 1fr)`), added `min-width: 0` / `box-sizing: border-box` guards, and added `.split-editor-row` so **Edit Transaction & Splits** never clips off the right edge.
  * **Interactive SVG Charts (`ui/src/App.tsx`):** Added zero-dependency inline SVG charts for **Net Worth Trend (Total vs. Liquid)** on **1. Command Center** and **90-Day Cash Flow & Projected Liquid Balance** on **2. Cash & Flow → 90-Day Forecast**.
  * **Account Creation & Editing (`src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Exposed `upsert_account` and added **+ Acct** / **Edit Acct** inline editor in Cash & Flow (name, parent, type, owner, tax bucket, asset category, liquid/hidden/closed flags).
  * **Statement Reconciliation Drawer (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `Database::reconcile_splits()` + `reconcile_splits` command and a **Reconcile** panel in Cash & Flow with target ending balance, live `$0.00` difference counter, split checkboxes, and bulk **Finish & Lock (`R`)**.
  * **CSV Statement Importer Wizard (`crates/mimirwell-core/src/io_ofx_csv.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/App.tsx`):** Added `preview_csv_file()` and `import_csv_mapped()` with auto-detected `.csv` preview, Date/Description/Amount (or separate Debit/Credit)/Memo column mapping, sign flip, and header toggle in **6. Vault & Data Hub**.
  * **Automated Schema Migration Runner (`crates/mimirwell-core/src/db.rs`):** Added `ensure_column()` and `run_migrations(prior_version)` checking `PRAGMA user_version` before updating to `12`, applying idempotent `ALTER TABLE` additions cleanly in place.
  * **Unit Tests:** Added `v116_tests` (`db.rs`) and `csv_import_tests` (`io_ofx_csv.rs`).
  * Bumped workspace and Tauri bundle versions to `1.1.6` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints
* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 12;` (in-place `ALTER TABLE` migrations from `< 12`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Recommended Backlog for `v1.1.7`
1. **SimpleFIN Account Mapping UI:** Account-matching panel in **6. Vault & Data Hub** for users who opt into SimpleFIN Bridge syncing.
2. **Smart Rules Editor UI:** Create, test, and edit merchant auto-categorization rules in **2. Cash & Flow**.
3. **Recurring Bills & Budgets Editor:** Add/edit/delete recurring bills and monthly category budget limits directly in the UI.

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.1.6/`.
