# MimirWell — Version `v1.2.13` Handoff, Deep-Dive Audit & Master Roadmap

## 1. Current State (`v1.2.13` — P0 Correctness & UI Fixes Complete)

* **Status:** Completed and verified Phase 1 (`v1.2.13`) P0 calculation, data-integrity, security, and UI fixes across Rust & TypeScript, and documented the full `v1.3.0`–`v1.4.0` roadmap below.
* **Verification:** `cargo test --workspace` (`23` tests passed, `0` failed) and `npm --prefix ui run build` (`tsc && vite build`) both passed.
* **Database Path & Schema:** `~/.local/share/mimirwell/mimirwell.db`, `PRAGMA user_version = 19;` (`budgets.period` now included in fresh `CREATE TABLE budgets` DDL).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages.
* **Demo Data Policy:** Strictly opt-in via **6. Vault & Data Hub → Book Management → Load Demo Book**.

---

## 2. Full-Stack Deep-Dive Audit & Master Roadmap

### Phase 1 — `v1.2.13`: P0 Correctness, Data Integrity & Quick UX Fixes (Implemented & Verified)
**Backend (`mimirwell-core`, `mimirwell-planner`):**
1. **`list_budgets` Month Filtering & `budgets.period` Schema (`db.rs`):** Add `period` directly to `CREATE TABLE budgets`; scope `list_budgets` to the active month (`YYYY-MM-%`), aggregate child categories via `get_descendant_ids`, and preserve sign for refunds instead of summing all-time `.abs()`.
2. **`simulate_debt_strategy` Rollover Fix (`mimirwell-planner/src/lib.rs`):** Roll `min_payment` of already paid-off debts into `pool` every subsequent month so Snowball/Avalanche compounding works as designed.
3. **`get_ytd_realized_gains` Year & Tax-Bucket Filter (`db.rs`):** Filter `lot_disposals` by current year prefix (`YYYY-%`) and exclude tax-advantaged (`Traditional`/`Roth`/`Hsa`) accounts from taxable realized gains.
4. **`get_safe_to_spend` Bill Window & Sign Fix (`db.rs`):** Count upcoming bills within `today <= dt <= horizon` (stop counting stale overdue bills indefinitely) and compute net spend/income properly.
5. **Brokerage Cash Preservation & Safe Portfolio Sync (`db.rs`):** Ensure `get_account_tree` does not wipe out brokerage cash splits when `holdings` exist, and stop read queries (`list_holdings`, `list_tickers`) from mutating the DB with `$1.00` synthetic holdings from dollar balances.
6. **`export_advisor_html_snapshot` XSS Escape (`reports.rs`):** Escape all interpolated fields with `html_escape()`.
7. **`export_splits_csv` Uncapped Export (`io_ofx_csv.rs` / `db.rs`):** Export all transactions rather than truncating at 300 rows via `list_transactions`.
8. **`gnucash_import.rs` Reconciled Flag & Precision:** Map GnuCash `'y'`/`'Y'` reconciled state to `'R'` consistently and preserve fractional precision before zero-sum checks.

**Frontend (`ui/src/`):**
9. **Register Date Filter Reactivity (`App.tsx`):** Include `regDateFrom` and `regDateTo` in the `loadRegister` `useEffect` dependencies.
10. **Retirement Percentile Fan Chart Fix (`App.tsx`):** Read `p10_balance`, `p50_balance`, `p90_balance` from `retOut.projections` instead of non-existent `(retOut as any)` fields.
11. **Command Center Action Inbox Routing (`App.tsx`):** Route each card using `item.target_hub` (and `target_id`) instead of hardcoding `portfolio -> screener`.
12. **Toast Positioning & Broken CSS Tokens (`styles.css`, `App.tsx`, `SpendingInsightsPanel.tsx`, `AccountOrganizerModal.tsx`):** Fix `.toast` to `position: fixed` (with timer clearing on rapid updates), define `--rose`, `.kpi-card`, `.badge-warn`, and `.badge-sell`.
13. **Bill Calendar Alignment (`SpendingInsightsPanel.tsx`):** Add `Sun`–`Sat` headers and leading day-of-week offset cells.
14. **Decouple Tax Lot Disposal Form (`App.tsx`):** Give `Record Sale / Lot Disposal` its own Account and Ticker inputs independent of `Add Tax Lot`.
15. **Show Hidden Accounts Toggle (`App.tsx`):** Add an `Include Hidden` toggle in Cash & Flow so hidden accounts can always be unhidden/edited.

---

### Phase 2 — `v1.3.0`: Security, Concurrency & Unified Financial Graph
**Security & Reliability:**
* **Real At-Rest Encryption (`SQLCipher` + Argon2id):** Replace the UI-only SHA-256 hash gate (`vault_passphrase_hash`) with optional full database encryption (`SQLCipher`) and enforce session unlock inside Tauri `AppState` on all sensitive IPC commands (including `clear_vault_passphrase`).
* **OS Keyring for Secrets (`keyring` crate):** Move `simplefin_access_url`, `ai_settings.api_key`, and market quote API keys out of plaintext SQLite/backups into the OS keyring; scrub `ureq::Error` messages in `simplefin.rs` to prevent Basic Auth URL leaks.
* **PII Redaction for External LLMs:** Redact raw account names, card/account numbers, counterparty names, and exact household net worth before sending prompts to OpenAI/Anthropic/Gemini.
* **Unblock `state.db` Mutex:** Move `sync_simplefin_now`, `refresh_fx_rates`, `pdftotext`, heavy imports, and `VACUUM INTO` off the synchronous mutex onto async/pooled DB execution with `PRAGMA busy_timeout`.
* **Receipt Lifecycle & Backup Restore:** Clean up receipt files on disk when transactions/accounts are deleted, bundle `receipts/` into backup archives, and build a full **Restore Backup** workflow.
* **Fix CSV/PDF Import Robustness:** Use `csv` crate for multiline/BOM/delimiter support, content-hash synthetic CSV `fitid` (not `line_no`), avoid picking Running Balance in PDF parsing, and prevent intra-file duplicate imports.

**Unified Financial Graph & Performance:**
* **Unified Investment Ledger (`transactions` ↔ `holdings` ↔ `tax_lots`):** Support first-class investment actions (`BUY`, `SELL`, `DIV`, `DRIP`, `SPLIT`, `FEE`, `ROC`, `TRANSFER`) that atomically update cash/security splits, `holdings`, and `tax_lots` + `lot_disposals`. Support OFX `<INVSTMTMSGSRSV1>` and GnuCash share quantities/`pricedb`.
* **True Scheduled & Auto-Matching Recurring Transactions:** Add `from_account_id`, `category_account_id`, calendar-day rules (`1st & 15th`, `last day`), `auto_post`, and auto-matching when imported transactions clear upcoming bills.
* **True Reconciliation & Transfer Detection:** Add `reconciliation_sessions` (opening/ending statement validation), enforce hard locks on `'R'` splits (with explicit unlock/void), and detect cross-account transfers during import.
* **Connected Budgets/Goals/Debts & Smart Rules:** Sync `debt_items` from `linked_account_id`; support shared-account allocation splits across goals/sinking funds; auto-apply `smart_rules` during OFX/QIF/CSV preview; upgrade `propose_smart_rules` to infer target categories from ledger history/categorizer instead of the first Expense account.
* **Multi-Currency & Indexing:** Add historical `fx_rates(currency, as_of_date)`, per-split currency + base value, and secondary indexes (`transactions(date)`, `transactions(needs_review)`, `accounts(parent_id)`, `holdings(account_id)`, `tax_lots(account_id, ticker)`).

---

### Phase 3 — `v1.4.0`: Wealth, Tax & AI Depth + Consumer-Grade UX
**Portfolio, Tax & Planner Engines:**
* **True Performance Attribution & Benchmarks:** Implement cash-flow-adjusted **TWR** and complete **XIRR** (all cashflows, dividends, and sales), fetch/chart historical `ticker_price_history` + live `SPY`/`QQQ`/`BND` benchmarks, and populate real fundamentals (`market_snapshots`) instead of hardcoded placeholders.
* **Full Wash-Sale & TLH Workbench:** Enforce real `T-30` to `T+30` wash-sale rules across Taxable, Traditional, Roth, and HSA accounts; support `HIFO`/`MinTax`/`AvgCost`; recommend replacement ETFs (`VTI ↔ ITOT/SCHB`, `VOO ↔ IVV/SPLG`); add UI for **Allocation Targets** and **Annual Tax Summary** (Form 8949, qualified vs. ordinary dividends, `$3k` loss carryforward, NIIT).
* **Tax-Aware Retirement & RMD/Roth Optimizer:** Model separate `Taxable`/`Traditional`/`Roth`/`HSA` buckets inside Monte Carlo with federal/state brackets, LTCG `0%/15%/20%`, NIIT, Social Security `0%/50%/85%` taxability, SECURE 2.0 RMDs (`73`/`75`), multi-year Roth conversion ladders (fix `roth_conversion_headroom_22pct`), IRMAA 2-year lookback, and SS `62–70` claiming optimization. Wire all 17 `RetirementInput` and 11 `RentVsBuyInput` fields in UI.

**Next-Gen AI ("Mimir CFO") & Modern UI:**
* **Tool-Using Conversational CFO & Receipt Vision/OCR:** Upgrade `ask_ai` from 1-turn KPI text to a multi-turn assistant with read-only ledger/planner tools; fix `AiSettingsPanel` sync; add Vision/OCR extraction for PNG/JPG/PDF receipts and 1099s; add anomaly/duplicate-charge detection and fix `run_budget_health_audit` JSON parsing (`extract_json_object`).
* **Modular Frontend & Interactive Charts:** Refactor `3,834`-line `App.tsx` (`192` `useState`s) into per-hub modules + TanStack Query; add interactive charts (Income vs. Expense bars, Spending Donut, Portfolio vs. Benchmark, Allocation Donut, Debt Amortization, true P10/P50/P90 Cone); paginate/virtualize 10k+ row tables; add `Cmd/Ctrl+K` command palette, global `+ Quick Add`, searchable account comboboxes, responsive breakpoints, Light/Dark themes, confirmation on all deletes, Estate Docs CRUD, Vault subtabs, and ARIA/keyboard support.

---

## 3. Build Host & Drive Sync
* **Google Drive Mount (`ai`):** Mounted locally at `/home/greg/GoogleDrive`. Release handoff docs live in `/home/greg/GoogleDrive/mimirwell/v1.2.13/`.
