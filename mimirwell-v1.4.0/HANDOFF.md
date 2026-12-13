# MimirWell — Version `v1.3.0` Handoff & Master Roadmap

## 1. Current State (`v1.3.0` — Phase 2 Complete: Security, Concurrency & Unified Financial Graph)

* **Status:** Completed and verified **Phase 2 (`v1.3.0`)** on top of `v1.2.13` P0 fixes.
* **Verification:**
  * `cargo test --workspace`: **25 tests passed, 0 failed** (`mimirwell-ai`, `mimirwell-core`, `mimirwell-market`, `mimirwell-planner`).
  * `npm --prefix ui run build`: `tsc && vite build` succeeded cleanly.
  * `mimirwell-cli --run-screener --digest` built in release mode and executed cleanly.
* **Database Path & Schema:** `~/.local/share/mimirwell/mimirwell.db`, `PRAGMA user_version = 20;` (`PRAGMA busy_timeout = 5000`).
  * Added `reconciliation_sessions` table, `recurring_bills` scheduling columns (`from_account_id`, `category_account_id`, `auto_post`, `last_posted_date`), and 7 secondary indexes (`transactions(date)`, `transactions(needs_review)`, `accounts(parent_id)`, `holdings(account_id)`, `tax_lots(account_id, ticker)`, `lot_disposals(account_id, disposed_date)`, `receipt_attachments(transaction_id)`).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

---

## 2. Implemented in `v1.3.0` (Phase 2)

### Security, Privacy & Concurrency
* **Session-Enforced Vault Lock & Hardened KDF (`src-tauri/src/lib.rs`, `db.rs`):** Added `vault_unlocked: AtomicBool` enforcement (`require_unlocked`) across sensitive IPC commands (`clear_database`, `export_csv`, `run_backup`, `restore_backup`, `clear_vault_passphrase`, `delete_account`, `delete_transaction`, `claim_simplefin`, `sync_simplefin_now`, `record_investment_trade`, exports), added `lock_vault`, required current passphrase validation before clearing, and upgraded passphrase hashing to `"v2:"` with `100,000` SHA-256 rounds (auto-upgrading legacy `2,048`-round hashes on verify).
* **Cloud LLM PII Redaction (`crates/mimirwell-ai/src/provider.rs`):** Added `redact_pii_for_cloud()` on all non-Ollama providers (`openai`, `anthropic`, `gemini`), stripping URL Basic Auth credentials, email addresses, SSN-like tokens, and 6+ digit account/card numbers while preserving dates and dollar amounts.
* **SimpleFIN Credential Scrubbing & Async Network I/O (`simplefin.rs`, `src-tauri/src/lib.rs`):** Scrubbed Basic Auth credentials from `ureq::Error` strings, filtered `pending` transactions, surfaced SimpleFIN `errors` warnings, applied `normalized_payee` from smart rules, and wrapped `state.db` in `Arc<Mutex<Database>>` so `sync_simplefin_now`, `refresh_fx_rates`, `claim_simplefin`, `import_gnucash`, `preview_statement_import`, `commit_statement_import`, `run_backup`, and `restore_backup` run in `spawn_blocking` (releasing the DB lock during HTTP calls).
* **Tauri CSP & Backup Restore (`src-tauri/tauri.conf.json`, `db.rs`, `App.tsx`):** Enabled a strict Tauri CSP, implemented `restore_from_backup()` via SQLite's online `Backup` API (`rusqlite::backup::Backup`) + **Restore Backup...** UI button, and added disk file cleanup for `receipt_attachments` on `delete_transaction` and `delete_account_cascade`.

### Unified Financial Graph & Data Integrity
* **Atomic Investment Trade Engine (`db.rs`, `src-tauri/src/lib.rs`, `App.tsx`):** Added `record_investment_trade` (`BUY`, `SELL`, `DIVIDEND`, `REINVEST`, `FEE`) and updated `commit_trade` so trades atomically post balanced double-entry ledger splits, update `holdings`, and create/dispose `tax_lots` + `lot_disposals`. Wired an inline **Record Investment Trade / Dividend** panel into **3. Investment Portfolio → Ledger**.
* **Hard Reconciliation Lock & Sessions (`db.rs`, `src-tauri/src/lib.rs`, `App.tsx`):** Prevented editing or deleting transactions with `'R'` reconciled splits until explicitly unlocked via `unreconcile_transaction` / **Unlock** button in the Register, and logged `reconciliation_sessions`.
* **Scheduled Recurring Bills Auto-Posting & Matching (`db.rs`, `simplefin.rs`, `App.tsx`):** Extended `recurring_bills` with `from_account_id`, `category_account_id`, `auto_post`, and `last_posted_date`; auto-posts due bills on startup and via **Post Due Bills**; and auto-advances `next_due_date` when matching transactions arrive via SimpleFIN or statement imports.
* **CSV/PDF Deduplication, Smart Rules & Linked Debt Sync (`io_ofx_csv.rs`, `db.rs`):** Switched CSV parsing to `csv::ReaderBuilder` with occurrence-based synthetic FITIDs (preventing line-shift duplicates) and intra-file dedup, improved PDF parsing to avoid picking trailing Running Balance columns, synced `debt_items` balances dynamically from `linked_account_id`, auto-applied `smart_rules` during statement commits, and upgraded `suggest_smart_rules_heuristic` to infer target categories from historical ledger patterns.

---

## 3. Next Release Candidates — Phase 3 (`v1.4.0+`: Wealth, Tax & UX Modernization)

### Security & Platform Carry-Overs
* Optional **SQLCipher** full database file encryption at rest + OS keyring (`keyring` crate) storage for `simplefin_access_url` and API keys + receipt directory archiving inside backup bundles.
* First-class multi-currency (`fx_rates(currency, as_of_date)` history + per-split currency/base value) and OFX `<INVSTMTMSGSRSV1>` / GnuCash `split:quantity` & `pricedb` import support.

### Portfolio, Tax & Planner Depth (`mimirwell-market`, `mimirwell-planner`)
* **True Performance Attribution & Benchmarks:** Cash-flow-adjusted **TWR** and complete **XIRR** (including buys, sells, dividends, and fees); fetch and chart `ticker_price_history` + live `SPY`/`QQQ`/`BND` benchmarks instead of hardcoded `benchmark_spy_ytd_pct: 14.8`; populate real fundamentals in `market_snapshots`; normalize crypto tickers (`BTC` → `BTC-USD`); add UI for **Allocation Targets** and **Annual Tax Summary** (Form 8949 / NIIT / `$3k` loss carryforward).
* **Full 30-Day Wash-Sale & TLH Workbench:** Enforce `T-30` to `T+30` wash-sale rules across Taxable, Traditional, Roth, and HSA accounts; support `HIFO`/`MinTax`/`AvgCost`; recommend non-identical replacement ETFs (`VTI ↔ ITOT/SCHB`).
* **Tax-Aware Retirement & RMD/Roth Optimizer:** Separate `Taxable`/`Traditional`/`Roth`/`HSA` compounding in Monte Carlo with federal/state brackets, LTCG `0%/15%/20%` stacking, NIIT, SS `0%/50%/85%` taxability, SECURE 2.0 RMDs (`73`/`75`), multi-year Roth conversion ladders (fix `roth_conversion_headroom_22pct`), IRMAA 2-year lookback, and SS `62–70` claiming optimizer. Wire all 17 `RetirementInput` and 11 `RentVsBuyInput` fields in Hub 5.

### Next-Gen AI ("Mimir CFO") & Consumer-Grade UI (`mimirwell-ai`, `ui/src/`)
* **Conversational CFO & Receipt Vision/OCR:** Upgrade `ask_ai` to a multi-turn assistant with read-only ledger/planner tools; remove legacy `ollamaUrl`/`ollamaModel` overrides in `App.tsx`; add Vision/OCR extraction for PNG/JPG/PDF receipts & 1099s; add anomaly/duplicate-charge detection; fix `run_budget_health_audit` JSON extraction (`extract_json_object`).
* **Modular Frontend & Interactive Charts:** Break up monolithic `App.tsx` (`~4,000` lines) into per-hub modules + TanStack Query; add interactive charts (Income vs. Expense bars, Spending Donut, Portfolio vs. Benchmark, Allocation Donut, Debt Amortization, P10/P50/P90 cone); paginate/virtualize 10k+ row tables; add `Cmd/Ctrl+K` command palette, global `+ Quick Add`, searchable account comboboxes, responsive breakpoints, Light/Dark themes, confirmation on all deletes, Estate Docs CRUD, Vault subtabs, and ARIA/keyboard navigation.

---

## 4. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.3.0/`.
