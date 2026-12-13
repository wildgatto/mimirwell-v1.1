# MimirWell — Version `v1.2.12` Handoff & Context

## 1. Current State (`v1.2.12`)

* **Status:** Fixed investment account deletion to cascade-delete transactions, and added an inline **Ledger** tab to **3. Investment Portfolio**.
* **Enhancements Included in `v1.2.12` (from `v1.2.11`):**
  * **Cascade Delete from Investment Portfolio (`ui/src/components/HoldingsManagerPanel.tsx`):** Updated the inline **Delete** button in **1. Investment Account Rollup (Parent & Sub-Accounts)** to call `api.deleteAccount(acctNode.account.id, true)`, automatically cleaning up associated transactions and splits while preserving double-entry balance.
  * **Investment Portfolio Ledger Tab (`ui/src/App.tsx`):** Added a **Ledger** subtab (`portTab === 'ledger'`) to **3. Investment Portfolio** with an investment account selector, transaction register table (`Date`, `Description`, `Counter-Account / Transfer`, `Status`, `Amount`, `Running Balance`), **Refresh**, and **Open Full Register** shortcut.
  * Bumped workspace and Tauri bundle versions to `1.2.12` (`Cargo.toml`, `src-tauri/tauri.conf.json`, and root `AGENTS.md`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 19;` (no DDL changes from `v1.2.11`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.13+`)

* Live desktop QA on Fedora across `v1.2.8`–`v1.2.12` flows (Reconcile Finish & Lock, Cash & Flow Assets rollup, inline account position count editing, inline investment account delete, Investment Portfolio Ledger tab, GnuCash investment import splitting, Import Statement shortcuts, QFX manual match, Receipts import, and Spending Insights).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.12/`.
