# MimirWell — Version `v1.1.7` Handoff & Context

## 1. Current State (`v1.1.7`)
* **Status:** Built and currently undergoing live desktop testing on Fedora (`mimirwell-v1.1.7/`).
* **Changes Included in `v1.1.7` (from `v1.1.6`):**
  * **Credit-Normal Display Sign Normalization (`crates/mimirwell-core/src/db.rs`, `ui/src/App.tsx`):** Added `Database::is_credit_normal()` and negated display signs for `Income`, `Liability`, and `Equity` accounts in `get_account_tree()` (`direct_balance`, `rolled_up_balance`, `usd_rolled_up_balance`), `get_account_register()` (`account_amount`, `running_balance`), and the **Reconcile** drawer while preserving raw `SUM(splits) == 0` storage in SQLite.
  * **Cycle-Safe Parent & Bulk Reparenting (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`):** Added circular-reference checks in `Database::upsert_account()` and added `Database::reparent_accounts()` + `reparent_accounts` Tauri command to move one or multiple accounts under a new parent (or top-level root).
  * **`+ Parent` & `Move` Rollup Controls (`ui/src/App.tsx`):** Added a **`+ Parent`** button and a bulk **`Move`** mode with checkboxes and destination parent selector in **2. Cash & Flow → Account Rollup**.
  * **Dark-Mode `<select>` Contrast Fix (`ui/src/styles.css`):** Added `color-scheme: dark` and explicit `<option>` background/foreground styling so dropdowns in **Edit Transaction & Splits** render clearly on WebKitGTK.
  * **Unit Tests:** Added `v117_tests::credit_normal_display_signs_and_reparenting` in `crates/mimirwell-core/src/db.rs`.
  * Bumped workspace and Tauri bundle versions to `1.1.7` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints
* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 12;` (no schema DDL changes in `v1.1.7`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Recommended Backlog for `v1.1.8`
1. **SimpleFIN Account Mapping UI:** Account-matching panel in **6. Vault & Data Hub** for users who opt into SimpleFIN Bridge syncing.
2. **Smart Rules Editor UI:** Create, test, and edit merchant auto-categorization rules in **2. Cash & Flow**.
3. **Recurring Bills & Budgets Editor:** Add/edit/delete recurring bills and monthly category budget limits directly in the UI.

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.1.7/`.
