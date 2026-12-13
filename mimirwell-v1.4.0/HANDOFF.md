# MimirWell — Version `v1.4.0` Handoff & Context

## 1. Current State (`v1.4.0` — Phase 3 Complete: Wealth, Tax, AI & UI Modernization)

* **Status:** Completed and verified **Phase 3 (`v1.4.0`)** on top of `v1.2.13` (P0 correctness) and `v1.3.0` (security, concurrency & unified ledger).
* **Verification:**
  * `cargo test --workspace`: **28 tests passed, 0 failed** (`mimirwell-ai`, `mimirwell-core`, `mimirwell-market`, `mimirwell-planner`).
  * `npm --prefix ui run build`: `tsc && vite build` (`43` modules) succeeded cleanly.
  * `mimirwell-cli --run-screener --digest`: built in release mode and executed cleanly.
* **Database Path & Schema:** `~/.local/share/mimirwell/mimirwell.db`, `PRAGMA user_version = 20;` (no DDL changes from `v1.3.0`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

---

## 2. Implemented in `v1.4.0` (Phase 3)

### Portfolio, Wash-Sale & Tax-Lot Intelligence (`mimirwell-market`, `mimirwell-core`)
* **True 30-Day Wash-Sale Engine & TLH Workbench (`crates/mimirwell-market/src/lots.rs`):** Upgraded `simulate_pre_trade` to compute gain/loss using open `tax_lots`, check the actual `±30`-day window across `tax_lots.acquired_date`, `lot_disposals.disposed_date`, and sheltered buckets (`Traditional`, `Roth`, `Hsa`) for both `SELL` and `BUY`, and suggest non-identical replacement ETFs (`VTI ↔ ITOT/SCHB`, `VOO ↔ IVV/SPLG`, `VXUS ↔ IXUS/VEA`, `BND ↔ AGG`, `QQQ ↔ QQQM`, etc.). Added `find_tlh_candidates` (`find_tlh_opportunities` Tauri command) + **Tax-Loss Harvesting (TLH) Radar** and **Annual Tax Summary** panels in **3. Investment Portfolio → Tax Lots & Gains**.
* **HIFO & MinTax Lot Disposal + Editable Allocation Targets (`db.rs`, `App.tsx`):** Added `"hifo"` (Highest-In, First-Out) and `"mintax"` (tax-minimizing loss/LT/ST order) to `dispose_tax_lots`, and added `upsert_allocation_target` / `delete_allocation_target` with inline target editing in **Portfolio → Allocation & Rebalance**.
* **XIRR, Zero-Basis Fix, Dynamic SPY Benchmark & Crypto Quotes (`analytics.rs`, `quotes.rs`):** Fixed `total_return_pct` zero-basis distortion, included closed `lot_disposals` cashflows inside XIRR (`solve_xirr`), read live YTD `SPY` return from `ticker_price_history` when available, and normalized bare crypto symbols (`BTC`, `ETH`, `SOL`, etc.) to `{SYM}-USD` for Yahoo Finance quotes.

### Bucket-Separated, Tax-Aware Retirement & RMD Engine (`mimirwell-planner`)
* **Tax-Aware Monte Carlo (`crates/mimirwell-planner/src/lib.rs`):** Modeled separate `Taxable`, `Traditional`, and `Roth` buckets inside each Monte Carlo path with SECURE 2.0 RMDs (age `73` / `75` IRS Uniform Lifetime Table divisors), progressive MFJ federal & LTCG tax drag, Social Security provisional income taxability (`0%` / `50%` / `85%`), distinct `22%` bracket headroom (`roth_conversion_headroom_22pct`) vs `irmaa_headroom`, `recommended_annual_roth_conversion`, and `ss_claiming_notes` (Age `62` / FRA `67` / Age `70`).
* **Full Planner UI Wiring (`App.tsx`):** Exposed all 17 `RetirementInput` parameters, added one-click **Sync Ledger Balances** from live `TaxBucket` accounts, exposed all 11 `RentVsBuyInput` fields, and replaced the 3-bar fan with a true interactive 33-year **Monte Carlo Wealth Trajectory Cone (`MonteCarloConeChart`)**.

### Next-Gen AI ("Mimir CFO"), Receipt Extraction & Consumer UX (`mimirwell-ai`, `ui/src/`)
* **Conversational Mimir CFO & Audit Parser Fix (`mimirwell-ai/src/lib.rs`, `src-tauri/src/lib.rs`, `App.tsx`):** Upgraded `ask_ai` to pass rich household context (categories, budgets, bills, holdings, YTD realized gains, TLH count) + conversation history, built a multi-turn **Mimir CFO Wealth Assistant** chat card in Command Center, fixed `run_budget_health_audit_with_config` to parse via `extract_json_object()`, and added `pdftotext`/`tesseract` receipt extraction support inside `attach_receipt`.
* **Interactive Charts, Themes, Command Palette & Estate CRUD (`ui/src/components/Charts.tsx`, `styles.css`, `TickerQuotesPanel.tsx`, `App.tsx`):**
  * Added reusable interactive SVG `DonutChart` (Spending Breakdown & Portfolio Allocation), `MonteCarloConeChart`, and `TickerHistorySparkline` (plus `prev_close` % change in `TickerQuotesPanel.tsx`).
  * Added Light / Dark theme toggle (`[data-theme="light"]`, responsive `@media (max-width: 960px)` breakpoints), global `Cmd/Ctrl+K` **Quick Jump Command Palette**, `+ Quick Add` header shortcut, and full **Estate Document CRUD** (`upsert_estate_doc`, `delete_estate_doc`).

---

## 3. Future Roadmap (`v1.5.0+` Carry-Overs)
* Optional **SQLCipher** file-level SQLite encryption + OS keyring (`keyring` crate) for SimpleFIN/API keys + receipt folder archiving inside backups.
* First-class multi-currency split quantities & historical `fx_rates(currency, as_of_date)` plus OFX `<INVSTMTMSGSRSV1>` and GnuCash `split:quantity`/`pricedb` investment imports.
* Full modularization of `App.tsx` into per-hub feature folders + table virtualization for 10k+ rows.
* Live desktop QA on Fedora across `v1.2.12`–`v1.4.0` workflows and RPM/DEB/AppImage packaging (`APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`).

---

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.4.0/`.
