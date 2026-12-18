# MimirWell — Version `v2.6.4` Handoff & Context

## 0. `v2.6.4` Release State (2026-12-18)

* **Security & Hygiene Completed (on top of `v2.6.3`):**
  * Enforced `require_unlocked(&state)?;` across all 173 remaining stateful Tauri IPC commands (`0` stateful unguarded commands left).
  * Capped `GzDecoder` decompression sizes (256 MiB receipts/GnuCash, 512 MiB encrypted backup).
  * Added `--` CLI argument separator and `is_file()` checks for `pdftotext` / `tesseract`.
  * Added `validate_simplefin_host()` SSRF check rejecting loopback/private/link-local/unspecified hosts.
  * Scrubbed personal paths, usernames, LAN IPs, and internal hostnames to env-var defaults (`QA_HOST`, `OLLAMA_HOST`, `GDRIVE_MOUNT`).
  * Activated root `.github/workflows/build.yml` for `mimirwell-v2.6.3` with `npm --prefix ui test` and removed archived `v2.6.0`/`v2.6.1` folders.
* **Remaining Architectural Items:** See root `ROADMAP.md` (audited crypto crate migration + SQLCipher vs. OS FDE decision + `mimirwell-core` `f64` boundary audit).

## 0b. `v2.6.3` Baseline (2026-12-17)

* **Status:** Created `mimirwell-v2.6.3/` from `mimirwell-v2.6.1/`, bumped workspace & Tauri version to `2.6.3` (`Cargo.toml`, `src-tauri/tauri.conf.json`), and updated root `AGENTS.md` to point to `mimirwell-v2.6.3/`.
* **Branch Audit (`chore/setup-qa-pipeline`):** Verified that the two unmerged commits on `chore/setup-qa-pipeline` (`57ef16d` for `db.rs` `Decimal` dashboard/runway math and `b3f543e` for `mimirwell-planner/src/lib.rs` `Decimal` amortization math) are already present in `v2.6.1`/`v2.6.3`.
* **Handoff Cleanup:** Removed superseded `v2.5.x` / `v2.6.0` history and completed backlog items so this document reflects the current `v2.6.3` baseline.
* **Verification:**
  * `npm --prefix ui test`: **6 passed / 0 failed** (`api.mock.test.ts` 4, `charts.test.tsx` 2).
  * `npm --prefix ui run build`: compiled cleanly (`tsc && vite build`).
  * `cargo test --workspace`: pending final run in `v2.6.3` (see below).

## 1. `v2.6.1` Completed Baseline

* **Tauri `thiserror` Error Taxonomy:** Added `src-tauri/src/error.rs` (`AppError` implementing `thiserror::Error`, `serde::Serialize`, and `From` conversions + `AppResult<T>`), replacing `Result<_, String>` Tauri command signatures across `src-tauri/src/lib.rs`, `property_phase2_commands.rs`, and `property_phase3_commands.rs`.
* **`f64` → `Decimal` Sweep:** Enabled `serde-with-float` on `rust_decimal` in `Cargo.toml` and converted money/share fields in `crates/mimirwell-business/src/solo_retirement.rs` and `crates/mimirwell-market/src/options_wheel.rs` to `rust_decimal::Decimal` while preserving JSON `number` wire format for the React UI.
* **Wash-Sale Engine Production Wiring:** Wired `WashSaleEngine::evaluate_proposed_sale` into `simulate_pre_trade` (`crates/mimirwell-market/src/lots.rs`) and `generate_rebalance_basket` (`crates/mimirwell-market/src/xray.rs`).
* **Non-Test `.unwrap()` Triage & Clippy Cleanup:** Replaced remaining non-test `.unwrap()` calls in `db.rs`, `io_ofx_csv.rs`, and `phase2_engines.rs` with safe pattern matching, and ran `cargo clippy --fix --workspace --all-targets`.
* **Frontend Vitest Suite:** Added `vitest`, `jsdom`, `@testing-library/react`, and `@testing-library/jest-dom` to `ui/package.json` (`npm --prefix ui test`), wired into `scripts/run_release_qa.sh`.
* **Double-Entry Ledger Guard:** Import-time and mutation-time `SUM(splits) == 0` enforcement via `LedgerError::UnbalancedTransaction`, audited via `get_ledger_imbalance_count()`.

## 2. Automated Linux QA & Release E2E Pipeline

* **QA VM:** Configure `QA_HOST` (e.g., `user@qa-host`, Ubuntu 26.04) provisioned via `scripts/setup_qa_vm.sh`.
* **Ollama Server:** Configure `OLLAMA_HOST` (default: `http://localhost:11434`; `qwen3-vl:8b` for visual QA, `qwen2.5-coder:7b` for `aider` auto-fix).
* **Running QA for a Release:**
  ```bash
  cd mimirwell-v2.6.3 && ./scripts/run_release_qa.sh 2>&1 | tee /tmp/qa_report.log
  ```

## 3. Core Constraints & Next Steps

* **Hard Rules:** Maintain `SUM(splits) == 0` with `rust_decimal::Decimal` (never `f64` for accounting balances), keep `seed_demo_data()` generic and opt-in, keep cloud/network services (SimpleFIN, Yahoo/Finnhub, Ollama) strictly optional, and keep `beforeBuildCommand` as `npm run build` in `src-tauri/tauri.conf.json`.
* **Next Steps:**
  * Run `./scripts/run_release_qa.sh` for `mimirwell-v2.6.3` if full E2E + Ollama visual QA is needed.
  * Retire or fast-forward `chore/setup-qa-pipeline` if no longer needed.

## 4. Backlog (`v2.6.4+` / `v2.7.0`)

* *No open backlog items from `v2.6.1` remain.* Add new feature requests, bug fixes, or technical debt items here as they are scoped.

## 5. Licensing and Risk Disclaimer

* Added the GNU General Public License v3.0 or later as the repository-root `LICENSE`.
* Added prominent personal-project, financial-advice, and use-at-your-own-risk disclaimers to the root README and active `v2.6.4` README.

