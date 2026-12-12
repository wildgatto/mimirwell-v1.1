# MimirWell — Version `v1.2.4` Handoff & Context

## 1. Current State (`v1.2.4`)

* **Status:** Compiles cleanly, `cargo test --workspace` passes (16/16), `npm --prefix ui run build` succeeds, Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`, and `./target/release/mimirwell-cli --run-screener --digest --check-alerts` passes.
* **Enhancements Included in `v1.2.4` (from `v1.2.3`):**
  * **Schema Migration (`PRAGMA user_version = 17`, `crates/mimirwell-core/src/db.rs`):** Added idempotent `ai_settings`, `dashboards`, and `dashboard_widgets` tables.
  * **Common AI Provider Configuration & Test Area (`crates/mimirwell-ai/src/provider.rs`, `db.rs`, `src-tauri/src/lib.rs`, `ui/src/api.ts`, `ui/src/components/AiSettingsPanel.tsx`, `ui/src/App.tsx`):** Unified `AiClient` (`ureq 2.10`) supporting **Ollama (Local/LAN)**, **OpenAI-Compatible**, **Anthropic Claude**, and **Google Gemini** behind `get_ai_config`, `save_ai_config`, `test_ai_connection`, and `list_ai_models`, wired into **6. Vault & Data Hub** with live latency test and model fetching. Strictly optional (offline by default).
  * **AI Smart Categorization — QFX Import & Existing Accounts (`crates/mimirwell-ai/src/categorizer.rs`, `db.rs`, `models.rs`, `src-tauri/src/lib.rs`, `ui/src/components/AiCategorizeModal.tsx`, `ui/src/App.tsx`):** Added `suggest_ai_categories` (with 100% offline keyword heuristic fallback) and `apply_ai_categories` + `find_or_create_category_account()` preserving `SUM(splits) == 0`. Wired into both **Review Statement Matches** (**AI Suggest Categories** with per-row category overrides & auto-account creation during `commit_statement_decisions_batch`) and **2. Cash & Flow → Register & Splits** (**AI Categorize** modal with payee normalization, auto-create toggle, and optional Smart Rule saving).
  * **Custom Command Center Dashboards & Widgets (`db.rs`, `src-tauri/src/lib.rs`, `ui/src/components/CustomDashboardPanel.tsx`, `ui/src/App.tsx`):** Added multi-dashboard CRUD (`list_dashboards`, `upsert_dashboard`, `delete_dashboard`, `upsert_dashboard_widget`, `delete_dashboard_widget`, `reset_dashboard_widgets`) with 8 seeded default widgets (Net Worth Trend, Asset & Liability Mix, Cash Flow Forecast, Key Wealth Ratios, Top Spending Categories, Pinned Spending Watchlists, Upcoming Recurring Bills, Portfolio Holdings Rollup) plus Action Inbox and Custom Notes widgets, 1-col/2-col toggles, reordering, and JSON config editing in **1. Command Center**.
  * **Unit Tests:** Added `v124_tests::ai_config_auto_category_and_dashboards_work_offline` in `crates/mimirwell-core/src/db.rs`.
  * Bumped workspace and Tauri bundle versions to `1.2.4` (`Cargo.toml` and `src-tauri/tauri.conf.json`).

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db`
* **Schema Version:** `PRAGMA user_version = 17;` (idempotent `CREATE TABLE IF NOT EXISTS` migrations from `< 17`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

## 3. Next Release Candidates (`v1.2.5+`)

* Live desktop QA on Fedora across `v1.2.4` flows (AI Settings test against local Ollama & cloud providers, QFX AI Suggest + auto-category creation, Register AI Categorize modal, and Custom Command Center dashboards/widgets).
* Refactor remaining legacy Ollama calls in `crates/mimirwell-ai/src/lib.rs` (`generate_stock_thesis`, `ask_wealth_assistant`, `extract_receipt_details`) to route through `AiClient` and persisted `ai_settings`.
* Optional `SQLCipher` file-level SQLite encryption toggle if full at-rest DB encryption is desired beyond the startup passphrase lock.

## 4. Build Host & Drive Sync

* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.4/`.
