# MimirWell — Version `v1.6.0` Handoff & Context

## 1. Current State (`v1.6.0` — Complete Platform Hardening, Institutional Analytics & 5-Theme Modular Studio UI)

* **Status:** Completed and verified `v1.6.0` on top of `v1.5.0`. Performed a full end-to-end backend, security, tax, market analytics, retirement planning, AI tool-calling, and UI/UX upgrade, plus a complete 5-theme Theme Studio and modular decomposition of `App.tsx` (from `4,507` lines down to a `~500`-line shell + 6 dedicated hub modules).
* **Verification (All Observed Clean After Final Edits):**
  * `cargo test --workspace`: **36 tests passed, 0 failed** (`2` in `mimirwell-ai`, `24` in `mimirwell-core` lib, `2` in `core_tests`, `4` in `mimirwell-market`, `4` in `mimirwell-planner`).
  * `npm --prefix ui run build`: `tsc && vite build` (`53` modules transformed) compiled cleanly (`dist/assets/index-Rm1cUwhp.js`, `dist/assets/index-C7uzvAWG.css`) with zero TypeScript errors.
  * `cargo build --release -p mimirwell-cli`: compiled cleanly in release profile (`57.15s`), and `./target/release/mimirwell-cli --db /tmp/mw_v160_smoke.db --run-screener --digest` executed cleanly.
* **Database Path & Schema:** `~/.local/share/mimirwell/mimirwell.db`, `PRAGMA user_version = 22;` (extends `tax_lots`/`lot_disposals` for Form 8949 columns `acquired_date`, `lot_id`, `wash_sale_disallowed`, `form_8949_box`, extends `budgets.period`, and persists sealed `.vault.key` secrets for AI/quote/SimpleFIN tokens).
* **Pure-Rust Offline Guarantee:** Zero native `sqlcipher` or `keyring` system dependencies introduced (`ring`, `sha2`, `subtle`, `rusqlite`, `flate2`, `rust_decimal` remain self-contained in the offline Cargo cache).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading packages or restoring backups.
* **Demo Data Policy:** Strictly opt-in via Command Center Welcome Checklist or **6. Vault & Estate → Book Management → Load Demo Book**.

---

## 2. Implemented in `v1.6.0`

### Security, Crypto & Ledger Atomicity (`mimirwell-core`, `mimirwell-ai`, `src-tauri`)
* **Sealing Local Secrets (`db.rs`, `src-tauri/src/lib.rs`):** Per-install `.vault.key` (`0600` Unix perms via `restrict_file_perms` / `restrict_dir_perms`) seals SimpleFIN claim tokens, API keys, and AI bearer keys in SQLite (`v1:` prefix) and returns masked `••••` previews to the frontend via `get_ai_config` / `get_quote_settings`.
* **Hardened Vault Passphrase (`db.rs`):** Upgraded passphrase hashing to `PBKDF2-HMAC-SHA256` with legacy fallback migration and constant-time equality (`subtle::ConstantTimeEq`), plus `require_unlocked` enforcement across sensitive Tauri IPC handlers and synchronized `vault_unlocked` state on backup restores.
* **Private Staging & `MWBAK2` Archives (`db.rs`):** Replaced `/tmp` backup staging with private `0700` `.tmp_stage` directory inside the backup parent; upgraded `.mwbak` format to `MWBAK2` encapsulating both SQLite DB and receipt attachments cleanly, plus schema migrations & FX seeding after `restore_from_backup` / `clear_all_data`.
* **SimpleFIN Basic Auth & HTTP Guard (`simplefin.rs`):** Extracts embedded `https://user:pass@...` credentials into `Authorization: Basic` header while refusing non-HTTPS claim URLs and scrubbing credentials from `body["errors"]`.
* **Cloud AI PII Redactor (`mimirwell-ai/provider.rs`):** Fixed regex word-boundary preservation for `$100k+` dollar amounts and strengthened `http://` + authority scrubbing.
* **Transactional Savepoints & Validation (`db.rs`, `io_ofx_csv.rs`, `gnucash_import.rs`):** Wrapped multi-step trades/disposals/inserts in `with_savepoint`, unified `validate_split_currencies` across insert/update/statement commit paths, fixed CSV mapped parsing with `csv::ReaderBuilder`, fixed UTF-8 date slicing & QIF trailing flush, and preserved 6-decimal GnuCash quantities & tax-lot creation on security buys.

### Tax Engine, Portfolio Risk & Market Analytics (`mimirwell-core`, `mimirwell-market`)
* **AvgCost Method, Multi-Year Carryforward, NIIT & Form 8949 (`db.rs`, `lots.rs`, `reports.rs`):**
  * Added `avgcost` lot disposal plus `lot_method` support inside `simulate_pre_trade`.
  * Added `acquired_date`, `lot_id`, `wash_sale_disallowed`, and `form_8949_box` (`A`/`B`/`D`/`E`) on `LotDisposalRecord`.
  * Added IRS Form 8949 Part I/II exporter (`export_form_8949` CSV/HTML) and multi-year `$3,000` ordinary-income loss carryforward + `3.8%` Net Investment Income Tax estimation on `AnnualTaxSummary`.
* **Portfolio Risk, Benchmark & Attribution (`analytics.rs`, `db.rs`):**
  * Removed fake `14.8%` SPY fallback (`benchmark_has_live_data` flag), eliminated `0/0` NaN edge cases, and added `PortfolioAnalytics` concentration metrics (`top1_weight_pct`, `top3_weight_pct`, `hhi_score`, `concentration_warnings`), annualized `volatility_pct`, `sharpe_ratio`, `max_drawdown_pct`, `beta_vs_spy`, and `benchmark_series`.
  * Added new backend endpoints exposed via Tauri IPC and wired in UI: `get_monthly_cashflow_bars`, `get_net_worth_attribution`, `project_dividends`, `list_fx_rate_history`, `export_form_8949`, `refresh_screener_technicals`, and `get_budget_mode`.

### 50-State Retirement Planner & Tool-Calling AI CFO (`mimirwell-planner`, `mimirwell-ai`, `src-tauri`)
* **Retirement Planner Depth (`mimirwell-planner`):** Added 50-state+DC retirement tax estimator (`state_code`, `est_state_tax_yr1`), full `10%–37%` federal brackets + NIIT, Multi-Year Roth Conversion Ladder (`roth_ladder` + `target_roth_bracket_pct`), FIRE 25x & Coast FIRE target/reached check, Guyton-Klinger guardrails in Monte Carlo, 3 deterministic SoRR stress tests (`stress_tests`), After-Tax Estate Legacy summary (`estate_legacy`), and month-by-month `DebtAmortizationPoint` schedules on Snowball vs Avalanche.
* **Live Read-Only Finance Tool Host (`mimirwell-ai` + `src-tauri`):** Added `ReadOnlyFinanceToolHost` and 4-step `ask_wealth_assistant_with_tools` orchestration backed by `TauriToolHost` querying accounts/net worth, category spend, monthly cashflow, tax lots, and quotes directly during AI Q&A.

### Theme Studio, Fancy Charts & 6-Hub Modular Frontend (`ui/src/`)
* **5 Curated Themes & Cozy/Compact Density (`styles.css`, `ThemeStudioModal.tsx`):** Added `obsidian`, `midnight-emerald`, `nordic-slate`, `ivory-editorial` (`light` alias), and `warm-parchment`; eradicated hardcoded dark hex/rgba overrides so light themes render crisp high-contrast ink; added collapsible sidebar icon rail, sticky backdrop-blur topbar, Privacy Mode (`$•••••` mask via `fmtUsd`), Cozy/Compact density toggle, `:focus-visible` outlines, responsive `.subtabs` wrapping, and ARIA dialog/tablist/status attributes.
* **Upgraded Interactive SVG Visualizations (`Charts.tsx`):** Added hover tooltips/crosshairs and theme-variable stroke/fill styling across `DonutChart`, `MonthlyCashflowBarChart`, `SankeyFlowChart` (hover stream highlight & % share), `DebtAmortizationChart`, `PortfolioBenchmarkChart`, `RetirementTaxStackChart` (MAGI/RMD/Tax + IRMAA cliff), `CohortHeatmapStrip` (1928–2025 interactive strip), `RadialScoreGauge`, `MiniTrendSparkline`, and `TickerHistorySparkline`.
* **Modular Hub Architecture (`ui/src/components/hubs/`):** Split monolithic `App.tsx` into `CommandCenterHub.tsx` (with `CustomDashboardPanel` multi-widget views and on-demand `detectAnomalies` spike/duplicate scanning), `CashFlowHub.tsx`, `PortfolioHub.tsx` (with `findTlhOpportunities` Tax-Loss Harvesting Radar), `GoalsDebtHub.tsx`, `RetirementTaxHub.tsx`, and `VaultHub.tsx`, plus reusable `StatementImportModal.tsx`, `SearchableAccountCombobox.tsx`, and `ConfirmDialog.tsx` (eliminating all `window.confirm` popups across hubs and panels, fixing negative return `+`/`pos` badge bug, fixing `simAcct` hardcoded default, removing dead state, and wiring `deleteAllocationTarget`, `attachReceipt`, `upsertFxRate`, `listFxRateHistory`, `listReconciliationSessions`, and `upsertBudgetWithPeriod`).

---

## 3. Verification & Remaining Future Ideas

* Verified offline with zero skipped tests (`36` Rust tests passed, `53`-module `tsc && vite build` clean, release CLI smoke run clean).
* Future optional enhancements: full desktop Linux AppImage/RPM build on release host (`APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`) + manual GUI QA pass across all 5 themes and light/dark print sheets.
* **Planned for Next Version (`v1.6.1` / `v1.7.0`) — Windows Desktop & CLI Build Support:**
  1. **Cross-Platform Data Dir (`mimirwell_core::default_data_dir`):** Replace `std::env::var("HOME")` (`src-tauri/src/lib.rs:199`, `crates/mimirwell-cli/src/main.rs:39`, and `crates/mimirwell-core/src/db.rs` lines `4474, 4526, 4603, 4696, 4766, 4851`) with `%LOCALAPPDATA%\mimirwell` on `#[cfg(windows)]` (`$HOME/.local/share/mimirwell` on Unix).
  2. **Windows Icon & Bundle Config:** Add `src-tauri/icons/icon.ico` to `src-tauri/tauri.conf.json` (`bundle.icon`) and enable Windows `nsis` / `msi` bundling + add `build_windows.ps1` (or Linux `cargo-xwin` + `makensis` / GitHub Actions workflow). Host `ai` currently only has `x86_64-unknown-linux-gnu` installed (`x86_64-pc-windows-msvc` / `makensis` / `cargo-xwin` not installed yet).

---

## 4. Build Host & Drive Sync
* **Repo Root README:** Updated `/mnt/ssd/source/mimirwell-v1.1/README.md` to point to `mimirwell-v1.6.0/`.
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs (`HANDOFF.md`, `AGENTS.md`, `README.md`, `ROOT_AGENTS.md`) synced directly to `/home/greg/GoogleDrive/mimirwell/v1.6.0/`.
