# MimirWell — Version `v1.7.0` Handoff & Context

## 1. Current State (`v1.7.0` — Alignment Fix, Property Management & Dynamic Pricing, Business Management CRM)

* **Status:** Created `mimirwell-v1.7.0/` from `v1.6.2`, fixed the table header/cell right-alignment CSS bug, and implemented two new workspace crates (`mimirwell-property` and `mimirwell-business`) with SQLite persistence (`PRAGMA user_version = 23`), Tauri commands, and dedicated UI hubs (`PropertyHub.tsx` and `BusinessHub.tsx`).
* **Verification (All Observed Clean After Final Code Edits):**
  * `cargo test --workspace`: **44 tests passed, 0 failed** (`2` in `mimirwell-ai`, `2` in `mimirwell-business`, `25` in `mimirwell-core` lib, `4` in `core_tests`, `4` in `mimirwell-market`, `4` in `mimirwell-planner`, `3` in `mimirwell-property`).
  * `npm --prefix ui run build`: `tsc && vite build` (`56` modules transformed) compiled cleanly (`dist/assets/index-CFze9bmw.js`, `dist/assets/index-bwmFYQnH.css`) with zero TypeScript errors.
* **Schema & Dependencies:** `PRAGMA user_version = 23;` (added `property_assets`, `property_valuations`, `property_maintenance`, `biz_customers`, `biz_leads`, `biz_quotes`, `biz_quote_items`, `biz_invoices`, `biz_invoice_items`).

---

## 2. Implemented in `v1.7.0`

### Position Table Alignment Fix (`ui/src/styles.css`)
* Added `th.right, td.right, .right { text-align: right; }` alongside `th.num, td.num, .num, .tabular` so right-aligned table headers (`Shares`, `Price`, `Market Value`, `Action` in `HoldingsManagerPanel.tsx`, `TickerQuotesPanel.tsx`, `AccountOrganizerModal.tsx`, `ScreenerDossierPanel.tsx`) align directly over their right-aligned data cells.

### Property Management & Dynamic Pricing (`crates/mimirwell-property/`, `crates/mimirwell-core/src/property_db.rs`, `ui/src/components/hubs/PropertyHub.tsx`)
* **Property Portfolio Tracking:** Track `RealEstate`, `Vehicle`, `Equipment`, `Collectible`, and `Other` assets with purchase basis, current value, linked liability account (for net equity calculation), annual property tax, insurance, and maintenance budgets.
* **Dynamic Pricing Engine (`estimate_dynamic_value`):** Computes compound appreciation/depreciation over elapsed days with vehicle mileage-vs-age adjustments, 5% salvage floor protection, and optional market index delta percentage (`Run Dynamic Pricing (All)` or per-asset `Reprice`), recording full `property_valuations` history.
* **Maintenance & CapEx Log:** Track service history, vendors, costs, and capital improvements per property.
* **Ledger Account Sync (`sync_properties_from_ledger_accounts`):** Imports/syncs `Asset` accounts under `Property` / `Real Estate` / `Vehicles` (or matching `asset_category`) into `property_assets`, linking any Liability accounts via `linked_asset_id`. Accessible from both **Property & Assets** (`Sync from Ledger`) and **Cash & Flow** (`Sync to Property Hub`).

### Business Management CRM (`crates/mimirwell-business/`, `crates/mimirwell-core/src/business_db.rs`, `ui/src/components/hubs/BusinessHub.tsx`)
* **Customers & Leads Pipeline:** Manage customers (`Active`, `VIP`, `Inactive`) and sales leads (`New`, `Contacted`, `Qualified`, `Proposal`, `Won`, `Lost`) with weighted pipeline value and 1-click `Convert` from Lead to Customer.
* **Quotes & Invoices:** Multi-line quotes and invoices with automatic subtotal, discount, tax, and balance-due calculation, 1-click `To Invoice` conversion from quotes, and `Pay` recording with optional balanced double-entry posting (`SUM(splits) == 0`) into MimirWell's core ledger.

### CSV Import Fix, Brokerage/Bank Presets & AI/Predefined Rules (`crates/mimirwell-core/src/io_ofx_csv.rs`, `ui/src/components/hubs/VaultHub.tsx`)
* **BOM & Preamble Fix (`preprocess_csv_text`):** Fixed CSV previews/imports showing `1 columns` when files begin with a standalone UTF-8 BOM (`\u{feff}`) or blank/title lines (e.g. Fidelity exports), and skipped trailing disclaimer/footer lines.
* **Firm & Bank Presets (`detect_csv_preset`):** Auto-detects Fidelity Brokerage History, Fidelity Positions, Charles Schwab History & Positions, Vanguard History, Chase, Capital One, Citi, Discover, Bank of America, and American Express, plus a sample-row heuristic fallback.
* **Positions CSV Import (`import_positions_csv`):** Imports Fidelity/Schwab Positions CSVs directly into `holdings` (including `SPAXX**` money market cash at `$1.00`/share).
* **Predefined & AI CSV Rules:** Added `+ Firm/Bank Rules` (`install_predefined_firm_rules`) for common brokerage/bank descriptions and `AI Rules from CSV` (`generate_ai_rules_from_csv`) using `mimirwell-ai` with offline fallback.

---

## 3. Capability Comparison vs. Market Leaders & `v1.8.0` Backlog

### Where MimirWell Already Leads
* **Privacy & Double-Entry Integrity:** 100% local-first SQLite (`PRAGMA user_version = 23`), `rust_decimal::Decimal` double-entry (`SUM(splits) == 0`), encrypted backups, Vault passphrase lock, and optional Ollama/AI — unlike cloud-only apps (Monarch, Empower, Kubera, YNAB, Wave).
* **Unified Wealth + Property + Business OS:** Combines GnuCash-grade double-entry accounting, multi-currency FX, Form 8949 / HIFO / MinTax tax-lot accounting, quantitative stock screener, Monte Carlo retirement/tax planner, property & vehicle dynamic valuation, and CRM/quotes/invoices in one desktop app.

### Gaps vs. Market Leaders (Added to `v1.8.0` Backlog)
1. **Live Online Property & Vehicle Comps (vs. Kubera / Monarch / Zillow / KBB):**
   * *Gap:* `kbb_est`, `zillow_est`, and `fhfa_index` currently run local appreciation/depreciation + mileage models with manual Market Index Δ%.
   * *v1.8.0 Item:* Add optional online public index/proxy connectors (FHFA House Price Index CSV/API, real-estate/auto market benchmarks) with caching and offline fallback, plus per-property valuation history chart and ledger balance write-back (`Sync Value -> Ledger`).
2. **Printable / PDF Invoices & Quotes + Expense Tracking (vs. Wave / FreshBooks / QuickBooks Solopreneur):**
   * *Gap:* `mimirwell-business` tracks Customers, Leads, Quotes, Invoices, and AR payments, but lacks formatted PDF/HTML invoice & quote export, recurring invoices, and business expense/mileage-to-P&L reporting.
   * *v1.8.0 Item:* Add HTML/PDF invoice & quote print/export, recurring invoice schedules, and a Business P&L + Schedule C summary report.
3. **Rule-Based Auto-Tagging & Split Templates on CSV/OFX Import (vs. Monarch / Quicken Classic / YNAB):**
   * *Gap:* Smart Rules match a single pattern to a single target account; they don't yet support amount/regex conditions, multi-split paycheck templates (gross → tax + 401k + net), or auto-applying rules during CSV preview.
   * *v1.8.0 Item:* Add regex/amount-range Smart Rules, paycheck split templates, and auto-categorize preview inside the Import Wizard.
4. **Portfolio Benchmarking & Dividend Calendar (vs. Sharesight / Empower / Snowball Analytics):**
   * *Gap:* `mimirwell-market` has screener, technicals, TLH, and dividend projections, but lacks time-weighted / money-weighted return (TWR/MWR) vs. S&P 500 (`SPY`) benchmark chart and a monthly dividend payout calendar.
   * *v1.8.0 Item:* Add TWR/MWR benchmark comparison chart and dividend calendar in `PortfolioHub`.
5. **Collaborative / Household Multi-Device Sync & Mobile Companion Read-Only Snapshot (vs. Monarch / YNAB):**
   * *Gap:* Desktop-only local SQLite; no encrypted LAN/cloud-drive sync conflict resolution or mobile read-only HTML/PWA export.
   * *v1.8.0 Item:* Add encrypted SQLite snapshot sync via user-chosen folder (e.g., Google Drive / Syncthing) with safe backup-before-merge.

---

## 4. Next Actions
* **Linux Desktop Bundle:** Run `./build_v1.sh` inside `mimirwell-v1.7.0/` to generate `.deb` / `.rpm` / `.AppImage` bundles.
* **Windows Installers:** Run `.\build_windows.ps1` on Windows or trigger `.github/workflows/build.yml`.
* **Next Version (`v1.8.0`):** Copy `mimirwell-v1.7.0/` (excluding `target/`, `ui/node_modules/`, and `ui/dist/`) to `mimirwell-v1.8.0/`, bump version in `Cargo.toml`, `src-tauri/tauri.conf.json`, `ui/src/App.tsx`, and root `AGENTS.md`, and start on the `v1.8.0` backlog items above.
