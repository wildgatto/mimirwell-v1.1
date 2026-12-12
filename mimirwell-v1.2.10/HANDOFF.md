# MimirWell — Version `v1.2.10` Handoff & Context

## 1. Current State (`v1.2.10`)

* **Status:** Compiles cleanly, `cargo test --workspace` passes (21/21), `npm --prefix ui run build` succeeds, and Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) built cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`.
* **Enhancements Included in `v1.2.10` (from `v1.2.9`):**
  * **Reconcile Statement Fix (`ui/src/App.tsx`):** Removed the `diffCents !== 0` lock on **Finish & Lock** so partial/paginated reconciles can always be committed when at least one split is checked, while still displaying any non-zero difference on the button label.
  * **Cash & Flow Assets Total Fix (`ui/src/App.tsx`):** Computed `cashRollupById` bottom-up from the filtered `cashNodes` (excluding `Investments` and retirement tax buckets) so parent `Assets` totals in **2. Cash & Flow → Account Rollup** match the sum of the displayed non-investment accounts.
  * **Inline Position Count Editing (`ui/src/components/HoldingsManagerPanel.tsx`):** Made the `Positions` count in **3. Investment Portfolio → 1. Investment Account Rollup** clickable to expand an inline position editor for that account, allowing direct `Shares` edits and `Save` via `api.updateHolding`.
  * **GnuCash Investment Import Splitting (`crates/mimirwell-core/src/gnucash_import.rs`):** Added `infer_asset_category()` to classify `STOCK`, `MUTUAL`, and investment/retirement-named accounts (`investment`, `brokerage`, `401k`, `ira`, `roth`, `hsa`, `529`) as `asset_category = "Investments"`, and automatically calls `db.sync_investment_portfolios()` after import.
  * **Import Statement Shortcuts (`ui/src/App.tsx`, `ui/src/components/HoldingsManagerPanel.tsx`):** Added **Import Statement** buttons directly on **2. Cash & Flow** and **3. Investment Portfolio** that jump straight to **6. Vault & Data Hub**.
  * Bumped workspace and Tauri bundle versions to `1.2.10` (`Cargo.toml`, `src-tauri/tauri.conf.json`, and root `AGENTS.md`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 19;` (no DDL changes from `v1.2.9`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.11+`)

* Live desktop QA on Fedora across `v1.2.8`–`v1.2.10` flows (Reconcile Finish & Lock, Cash & Flow Assets rollup, inline account position count editing, GnuCash investment import splitting, Import Statement shortcuts, QFX manual match, Receipts import, and Spending Insights).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.10/`.
