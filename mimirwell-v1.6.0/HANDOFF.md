# MimirWell — Version `v1.5.0` Handoff & Context

## 1. Current State (`v1.5.0` — Backlog Completion Release)

* **Status:** Completed and verified `v1.5.0` on top of `v1.4.0` (wealth, tax, AI & UI modernization), completing the remaining non-native-dependency backlog across security/backups, multi-currency FX history, OFX & GnuCash investment imports, market technicals/TWR, anomaly detection, multimodal receipt extraction, and frontend UX polish.
* **Verification:**
  * `cargo test --workspace`: **32 tests passed, 0 failed** (`1` in `mimirwell-ai`, `22` in `mimirwell-core` lib, `2` in `core_tests`, `3` in `mimirwell-market`, `4` in `mimirwell-planner`).
  * `npm --prefix ui run build`: `tsc && vite build` (`43` modules) compiled cleanly (`dist/assets/index-2mCtT0-g.js`, `dist/assets/index-C3Pi0oLV.css`).
  * `cargo build --release -p mimirwell-cli` + `./target/release/mimirwell-cli --db /tmp/mw_v150_smoke.db --run-screener --digest`: compiled and executed cleanly.
* **Database Path & Schema:** `~/.local/share/mimirwell/mimirwell.db`, `PRAGMA user_version = 21;` (adds `fx_rate_history` table plus `splits.currency` and `splits.base_amount` columns).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading packages or restoring backups.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

---

## 2. Implemented in `v1.5.0`

### Security, Encrypted Backups & Complete Archives (`mimirwell-core/src/db.rs`, `src-tauri/src/lib.rs`)
* **Authenticated `.mwbak` Encrypted Export & Restore:** Added `export_encrypted_backup` and `restore_encrypted_backup` using pure-Rust `MWBAK1` authenticated format (100k-round key derivation + SHA-256 CTR encryption + HMAC-SHA256 verification + `flate2` gzip compression) bundling the live SQLite backup plus receipt files without external C dependencies (`SQLCipher`/`keyring`). Wrong passphrases fail MAC verification cleanly.
* **Receipt Bundle Archiving:** Updated `backup_to_directory` and `restore_from_backup` to pack and restore `mimirwell_receipts_{stamp}.tar.gz` alongside `.db` backups.

### Multi-Currency Double-Entry & Historical FX (`mimirwell-core/src/db.rs`)
* **Schema v21 (`fx_rate_history` & Split Base Amounts):** Added `fx_rate_history`, `splits.currency`, `splits.base_amount`, `convert_to_base_currency_on_date`, and historical rate snapshotting inside `upsert_fx_rate`.
* **Cross-Currency Ledger Validation & Date-Aware Reports:** Upgraded `insert_transaction_with_review` for cross-currency double-entry validation (`<= $0.05` USD tolerance) and updated `get_cash_flow_sankey` + `get_period_comparison` for date-aware FX conversion and **Other Income** bucketing.

### OFX & GnuCash Investment Imports (`io_ofx_csv.rs`, `gnucash_import.rs`)
* **OFX Investment Parsing:** Added case-insensitive OFX `<STMTTRN>` plus `<BUYSTOCK>`, `<SELLSTOCK>`, `<BUYMF>`, `<SELLMF>`, and `<INCOME>` parsing inside `parse_ofx_rows`.
* **GnuCash Quantities, PriceDB & Closed Account Preservation:** Added `split:quantity`, `cmdty:id`, and `pricedb`/`prices` parsing to populate real GnuCash security holdings/prices, and routed skipped closed/hidden legs through a `gnc_closed_equity` placeholder so multi-leg books remain balanced.

### Market Technicals, TWR & Anomaly Detection (`mimirwell-market`, `db.rs`)
* **Holding-Weighted Portfolio TWR (`analytics.rs`):** Replaced household net-worth approximation with `ticker_price_history`-weighted portfolio `twr_pct`.
* **Yahoo 1Y Technicals (`quotes.rs`):** Added `compute_technicals_from_closes` and `fetch_yahoo_chart_technicals` computing `rsi_14`, `momentum_6m_pct`, and `sma_200_ratio` purely from chart closes (removed an accidental duplicate block in `quotes.rs` and added offline unit coverage).
* **Watchlist Deletion & Anomaly Engine (`db.rs`, `src-tauri`):** Added `delete_watchlist_item` and `detect_anomalies_and_duplicates` (duplicate charges within 3 days + merchant spending spikes) wired into `action_inbox` and Tauri commands.

### Multimodal Vision Receipts & Frontend Completion (`mimirwell-ai`, `src-tauri`, `ui/src/`)
* **Multimodal Receipt Vision (`mimirwell-ai`, `src-tauri/src/lib.rs`):** Added `complete_json_with_image` (Ollama, OpenAI, Anthropic, Gemini), `extract_receipt_details_with_image`, shared `extract_receipt_blocking` helper, and `extract_receipt_preview` command; wired **AI / OCR Extract** button in `ReceiptsPanel.tsx`.
* **Full Register Batching, Print & Vault Polish (`AiCategorizeModal.tsx`, `styles.css`, `api.ts`, `App.tsx`):**
  * Removed `.slice(0, 75)` cap in `AiCategorizeModal.tsx` with toggleable full-list or 100-row batch pagination.
  * Added `@media print` rules in `styles.css`.
  * Wired Watchlist `Del` buttons, Cash Register 50-row pagination + sortable `Date`/`Description`/`Amount` column headers + `Export CSV`/`Print` toolbar actions, Vault section filter pills (`All`, `Imports`, `Backups/.mwbak/Tax`, `Estate/ICE/Insurance`, `System/AI/Alerts/FX/Categories`), `.mwbak` encrypted backup Export/Restore UI, Custom Asset & Liability Categories CRUD, and delete confirmations across ledger/rules/budgets/bills/watchlists/lots/goals/debts/SimpleFIN/alerts/insurance.

---

## 3. Remaining / Future Considerations

* Optional native **SQLCipher** encryption + OS **keyring** credential storage (deferred to keep pure-Rust cross-platform offline builds clean; portable `.mwbak` encrypted backups cover offline backup security).
* Breaking up `ui/src/App.tsx` into per-hub React components and optional virtualized scrolling for 10k+ row tables (50/page pagination now handles large ledgers cleanly).
* Live Fedora desktop QA across `v1.4.0`–`v1.5.0` flows and full desktop packaging (`APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build`).

---

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.5.0/`.
