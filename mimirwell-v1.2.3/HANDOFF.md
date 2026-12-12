# MimirWell — Version `v1.2.3` Handoff & Context

## 1. Current State (`v1.2.3`)

* **Status:** Focused bug-fix release on top of `v1.2.2`. Compiles cleanly, `cargo test --workspace` passes (15/15), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Bug Fixes Included in `v1.2.3` (from `v1.2.2`):**
  * **Cascade Account Deletion (`crates/mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `Database::delete_account_cascade(account_id, delete_transactions)` (preserving `delete_account()` as the safe default). When `delete_transactions = true`, deletes all transactions touching the account (including counter-splits, `transaction_tags`, and `receipt_attachments`) plus account-linked rows (`holdings`, `tax_lots`, `budgets`, `smart_rules`, `simplefin_mappings`) and clears `goals`, `spending_watchlists`, and `debt_items` links inside a single SQLite transaction while preserving `SUM(splits) == 0`. Still blocks deleting parent accounts that have sub-accounts.
  * **Account Delete Confirmation UI (`ui/src/App.tsx`):** Replaced the inline Confirm button in **2. Cash & Flow** with an explicit confirmation banner offering **Delete Empty Account Only** and **Delete Account & All Transactions** with a clear double-entry warning.
* **Unit Tests:** Added `v123_tests::delete_account_cascade_removes_transactions_and_preserves_balance` in `crates/mimirwell-core/src/db.rs`.
* Bumped workspace and Tauri bundle versions to `1.2.3` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 16;` (no DDL changes from `v1.2.2`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.4+`)

* Live desktop QA on Fedora across `v1.2.2`–`v1.2.3` flows (cascade account deletion, QFX account creation & balance alignment, investment parent rollups, PDF statement preview, and passphrase lock).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.3/`.
