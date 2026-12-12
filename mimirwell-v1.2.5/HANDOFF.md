# MimirWell — Version `v1.2.5` Handoff & Context

## 1. Current State (`v1.2.5`)

* **Status:** Compiles cleanly, `cargo test --workspace` passes (17/17), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Bug Fixes & Enhancements Included in `v1.2.5` (from `v1.2.4`):**
  * **AI Settings Persistence Fix (`crates/mimirwell-core/src/db.rs`, `ui/src/components/AiSettingsPanel.tsx`):** Added `PRAGMA wal_checkpoint(PASSIVE)` to `Database::save_ai_config()`, surfaced load/save errors instead of swallowing them, added an `Unsaved Changes` indicator, verified round-trip persistence via `getAiConfig()` after save, and wired **Save & Test Connection** to persist settings before testing so configurations survive restarts.
  * **QFX Categorization Progress, Timeout Protection & Confirm Lock (`crates/mimirwell-ai/src/provider.rs`, `crates/mimirwell-ai/src/categorizer.rs`, `ui/src/App.tsx`):** Added `AiClient::complete_json()` (passing `"format": "json"` and `"think": false` for Ollama reasoning models), added an automatic circuit breaker on LLM errors/timeouts to prevent multi-chunk stalls, chunked statement categorization (15 rows/batch on `import` rows only) with a live progress bar + **Cancel** button, and disabled **Confirm & Apply** while categorization is running.
  * **Robust Offline Categorization & Standard Category Catalog (`crates/mimirwell-ai/src/categorizer.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/App.tsx`):** Added `STANDARD_CATEGORIES` (33 curated Expense, Income, Investment, Asset, and Liability categories) exposed via `list_standard_categories`, expanded offline keyword heuristics, and added a 1-click **Offline Categorize** button (`force_offline = true`) in the **Review Statement Matches** modal.
  * **Manual Category / Transfer Picker & Inline Account Creation in QFX Review (`ui/src/api.ts`, `ui/src/App.tsx`):** Added the missing category/override fields to `StatementImportDecision` in `api.ts`, added a per-row **Category / Transfer Account** selector in **Review Statement Matches** (existing categories, Asset/Liability transfers, standard categories), and added an inline **+ Create New Account / Transfer...** flow for creating target transfer accounts on apply.
  * **Automatic Parent-Bucket Rollups (`crates/mimirwell-core/src/db.rs`):** Added `Database::ensure_parent_bucket()` and upgraded `find_or_create_category_account()` so auto-created categories/accounts automatically roll up under root parent buckets (`Expenses`, `Income`, `Investments`, `Assets`, `Liabilities`) while preserving `SUM(splits) == 0`.
  * **Legacy Ollama Helper Refactor (`crates/mimirwell-ai/src/lib.rs`, `src-tauri/src/lib.rs`):** Routed `generate_stock_thesis`, `ask_wealth_assistant`, and `extract_receipt_details` through unified `AiClient` + persisted `ai_settings` (with `spawn_blocking` so SQLite mutex locks are never held across HTTP calls), retaining offline fallbacks and CLI-compatible wrapper signatures.
  * **Unit Tests:** Added `v125_tests::auto_bucket_parent_rollups_and_transfer_creation_preserve_balance` in `crates/mimirwell-core/src/db.rs`.
  * Bumped workspace and Tauri bundle versions to `1.2.5` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 17;` (no DDL changes from `v1.2.4`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.6+`)

* Live desktop QA on Fedora across `v1.2.5` fixes:
  * AI settings persistence across close/reopen (`Save AI Settings` and `Save & Test Connection`).
  * QFX import progress bar, **Cancel** button, **Confirm & Apply** lock during categorization, **Offline Categorize**, manual category/transfer dropdown, and inline **+ Create New Account / Transfer...**.
  * Auto-bucketed parent rollups (`Expenses`, `Income`, `Investments`, `Assets`, `Liabilities`) in **2. Cash & Flow → Account Rollup**.
  * Stock Thesis, Wealth Assistant, and Receipt Extraction routing through the configured `AiClient` provider (and falling back cleanly when offline).
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.5/`.
