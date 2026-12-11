# MimirWell — Version `v1.1.5` Handoff & Context

## 1. Current State (`v1.1.5`)
* **Status:** Compiles cleanly, `cargo test --workspace` passes, `npm --prefix ui run build` succeeds, and Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly.
* **Changes Included in `v1.1.5` (from `v1.1.4`):**
  * Added `RegisterRow` and `SplitInput` models (`crates/mimirwell-core/src/models.rs`).
  * Added `Database::get_account_register()` (`crates/mimirwell-core/src/db.rs`) with SQL-level account filtering (removing premature `LIMIT 300` truncation) and exact `rust_decimal::Decimal` running balances.
  * Added atomic `create_transaction_from_inputs()`, `update_transaction_from_inputs()`, and `delete_transaction()` enforcing `SUM(splits) == 0` and at least 2 splits, plus unit tests (`register_tests`).
  * Wired `get_account_register`, `create_transaction`, `update_transaction`, and `delete_transaction` Tauri commands (`src-tauri/src/lib.rs`) and TypeScript bindings (`ui/src/api.ts`).
  * Upgraded **Cash & Flow → Register & Splits** (`ui/src/App.tsx`) with full register history, running balance column, Newest/Oldest sort toggle, expandable split drawer with delete confirmation, and an inline **Transaction & Splits Editor** with live imbalance guard and **Auto-Balance Last Split**.
  * Bumped workspace and Tauri bundle versions to `1.1.5` (`Cargo.toml` and `src-tauri/tauri.conf.json`).
