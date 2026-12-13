# MimirWell — Version `v1.2.11` Handoff & Context

## 1. Current State (`v1.2.11`)

* **Status:** Added account deletion directly from **3. Investment Portfolio → Holdings & Fees → 1. Investment Account Rollup**.
* **Enhancements Included in `v1.2.11` (from `v1.2.10`):**
  * **Inline Account Delete (`ui/src/components/HoldingsManagerPanel.tsx`):** Added a **Delete** button alongside **Edit** in the `Actions` column of **1. Investment Account Rollup (Parent & Sub-Accounts)**, invoking `api.deleteAccount(accountId, false)` with a confirmation prompt and refreshing the portfolio view.
  * Bumped workspace and Tauri bundle versions to `1.2.11` (`Cargo.toml`, `src-tauri/tauri.conf.json`, and root `AGENTS.md`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 19;` (no DDL changes from `v1.2.10`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.12+`)

* Live desktop QA on Fedora across `v1.2.8`–`v1.2.11` flows (Reconcile Finish & Lock, Cash & Flow Assets rollup, inline account position count editing, inline investment account delete, GnuCash investment import splitting, Import Statement shortcuts, QFX manual match, Receipts import, and Spending Insights).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.11/`.
