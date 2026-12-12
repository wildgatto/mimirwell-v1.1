# MimirWell — Version `v1.2.1` Handoff & Context

## 1. Current State (`v1.2.1`)

* **Status:** Focused bug-fix release on top of `v1.2.0`. Compiles cleanly, `cargo test --workspace` passes (11/11), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest` passes.
* **Bug Fixes Included in `v1.2.1` (from `v1.2.0`):**
  * **Unbounded Statement Match Detection (`crates/mimirwell-core/src/db.rs`, `io_ofx_csv.rs`):** Added `Database::list_account_transactions_for_matching()` and `Database::list_all_fitids()` so `preview_statement_import()` checks all historical transactions on the target account and all global `FITID`s (fixing the `LIMIT 300` cap in `list_transactions()` that caused missed matches on large `.ofx`/`.qfx`/`.csv` statements).
  * **Batched Single-Transaction Statement Commit & Error Surfacing (`db.rs`, `io_ofx_csv.rs`, `models.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Replaced per-row commits and silent `.is_ok()` swallowing with `Database::commit_statement_decisions_batch()`, executing 1,000+ row imports inside a single SQLite transaction, preserving explicit user `Import as New` overrides cleanly, and returning `failed` + `first_error` directly to the UI.
  * **OFX XML Entity Unescaping (`io_ofx_csv.rs`):** Added `unescape_ofx_xml()` for `NAME` and `MEMO` fields (fixing `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`, `&#39;` in bank statements).
  * **Review Modal UX & Toast Layering (`ui/src/App.tsx`, `ui/src/styles.css`):** Clarified **Set Row Actions** presets (`Recommended`, `New Only`, `Mark All as New`, `Skip All`) with inline status feedback inside the modal, added busy state (`Importing...`) on **Confirm & Apply**, and raised `.toast` `z-index` to `2000` so notifications never hide behind modals.
  * Bumped workspace and Tauri bundle versions to `1.2.1` (`Cargo.toml` and `src-tauri/tauri.conf.json`).
* **Previously Shipped in `v1.2.0`:** Guided Statement Import Wizard match-review dialog + all 7 Tier 2 features (`PRAGMA user_version = 15`, Tax-Lot Tracking & Realized Gains, TWR/MWR IRR & Sector Breakdown, Printable HTML/CSV Financial & Tax Exporters, Automated Daily Net Worth Snapshots, Interactive Cash Flow Sankey & MoM/YoY Compare, Historical 1928–2025 Cohort Backtester & Plan A vs. Plan B, and Zero-Based/Envelope Budget Mode).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 15;` (no DDL changes from `v1.2.0`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Prioritized Product Backlog (`v1.2.2+`)

**Bugs**

* *(None open — log any findings from `v1.2.1` live testing here before starting Tier 3 work.)*

### Tier 3 — Planning Calculators, Local Vault & Polish (`v1.2.2+` Targets)

1. **SimpleFIN Account Mapping UI (`6. Vault & Data Hub`):** Account-matching table mapping external SimpleFIN accounts to local MimirWell accounts for opt-in Bridge users.
2. **365-Day Cash Flow Horizon & Custom Categories (`2. Cash & Flow`):** Extend the 90-day cash flow projection to selectable 30 / 90 / 180 / 365-day windows and allow custom asset/liability categories.
3. **Mortgage Refinance & Rent-vs.-Buy Calculator (`5. Retirement & Tax Lab`):** Compare current mortgage amortization vs. refinance break-even and rent-vs.-buy total wealth impact.
4. **Local Receipt Attachments & Ollama Extraction (`2. Cash & Flow`):** Attach local receipt PDFs/images to transactions (`~/.local/share/mimirwell/receipts/`) with optional local Ollama merchant/total extraction.
5. **Insurance Policy & Coverage Tracker (`6. Vault & Data Hub`):** Extend the Estate/ICE Binder with policy tracking (Term Life, Umbrella, Homeowners, Auto, LTC), renewal reminders, and coverage gap checks.
6. **Configurable Alerts, `.ics` Bill Calendar & Live FX Rates (`mimirwell-cli` / `mimirwell-core`):** Threshold alerts (low checking balance, spending spike, bill due within N days), `.ics` export for bills/dividends, and automatic FX rate updates.
7. **Optional Database Encryption (`SQLCipher` / Passphrase Lock):** Optional startup passphrase protection for `mimirwell.db`.
8. **PDF Statement Text/Table Extractor (`6. Vault & Data Hub`):** Local PDF-to-transactions parser feeding into the Statement Import Wizard for institutions that only offer PDF statements.
9. **Read-Only Spouse / Advisor HTML Snapshot (`6. Vault & Data Hub`):** Self-contained offline HTML net-worth & estate report paired with the ICE Binder.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.1/`.
