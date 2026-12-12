# MimirWell — Version `v1.2.9` Handoff & Context

## 1. Current State (`v1.2.9`)

* **Status:** Compiles cleanly with 0 warnings, `cargo test --workspace` passes (21/21), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Enhancements Included in `v1.2.9` (from `v1.2.8`):**
  * **Reconcile Statement "Select All" (`ui/src/App.tsx`):** Added **Select All (N)**, **Clear All**, and a header master checkbox in **2. Cash & Flow → Reconcile Statement** so all open splits can be toggled in one click.
  * **Complete Investment vs. Cash Account Split (`crates/mimirwell-core/src/db.rs`, `ui/src/App.tsx`, `ui/src/components/HoldingsManagerPanel.tsx`):**
    * Filtered the entire `Investments` subtree (matching `asset_category === 'Investments'`, `name === 'Investments'`, retirement tax buckets `Traditional`/`Roth`/`Hsa`, or any descendant of an investment parent) out of the **2. Cash & Flow** account sidebar while keeping all accounts available in transfer/split pickers.
    * Updated `get_investment_rollups()` in `db.rs` so newly created / empty investment accounts appear immediately in **3. Investment Portfolio → 1. Investment Account Rollup**.
    * Added **+ New Investment Account** directly inside **3. Investment Portfolio → 1. Investment Account Rollup** (defaulting to `Asset` + `Investments` category with selectable parent and tax bucket).
  * **Holdings Valuation & Reconciliation Workflow (`ui/src/components/HoldingsManagerPanel.tsx`):**
    * Added an **Account Filter** dropdown to **2. Security Positions** to isolate and reconcile one investment account at a time.
    * Added a live **`Shares × Current Price = Market Value`** readout and a **Target Market Value → `Calc Shares = MV ÷ Price`** helper inside the position editor to resolve mismatched holdings cleanly.
  * Bumped workspace and Tauri bundle versions to `1.2.9` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 19;` (no DDL changes from `v1.2.8`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.10+`)

* Live desktop QA on Fedora across `v1.2.8`–`v1.2.9` flows (Reconcile Select All, Investment vs. Cash & Flow split + cross-transfers, `+ New Investment Account`, Holdings `Shares × Price = MV` reconciliation, QFX manual match, Receipts import, and Spending Insights).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.9/`.
