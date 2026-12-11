# MimirWell — Version `v1.1.1` Handoff & Context

Use this document to bring any developer or AI coding assistant immediately up to speed on the exact state of `v1.1.1` before making changes.

---

## 1. Current State (`v1.1.1`)

* **Status:** Compiles cleanly, all workspace tests pass (`cargo test --workspace`), headless CLI verified (`mimirwell-cli --run-screener --digest`), and Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build cleanly via `cargo tauri build`.
* **Changes Included in `v1.1.1` (from `v1.1.0`):**
  * Replaced all personalized placeholder seed data, internal demo account IDs, smart rules, and UI labels with generic demo data (`Primary`, `Spouse`, `Joint`, `main_chk`, `hy_sav`, `primary_401k`, `primary_home`, `veh_truck`, `inc_parttime`).
  * Renamed retirement planner fields `prn_income_annual` / `prn_years` to `part_time_income_annual` / `part_time_years` across Rust (`mimirwell-planner`) and TypeScript (`ui/src/api.ts`, `ui/src/App.tsx`).
  * Fixed `db.rs` SQL quote escaping in `VACUUM INTO` and borrow-after-move (`E0382`) in backup rotation.
  * Added missing `v1.1` `Account` fields (`owner`, `is_liquid`, `asset_category`, `linked_asset_id`) to the GnuCash orphan-account fallback in `gnucash_import.rs`.
  * Generated missing PNG icons under `src-tauri/icons/` (`32x32.png`, `128x128.png`, `icon.png`).
  * Fixed `src-tauri/tauri.conf.json` `beforeBuildCommand` (`npm run build` instead of `npm --prefix ui run build` because `cargo-tauri` executes inside `ui/`).
  * Cleaned up compiler warnings in `mimirwell-core` and `mimirwell-cli`.

---

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db` (overridable via `--db <PATH>` in CLI).
* **Schema Compatibility:** Upgrading from legacy `v0.7.x` (iced) databases causes `no such column` SQLite errors because `v1.1.x` adds new columns (`owner`, `is_liquid`, `asset_category`, `linked_asset_id`, `expense_ratio_pct`, etc.) without an automated `ALTER TABLE` migration yet. Always back up and remove legacy `v0.7.x` DB files (`mimirwell.db*`) before launching `v1.1.x`.
* **Auto-Seeding Behavior:** `seed_demo_data()` runs automatically on startup if the `accounts` table is empty.
* **Optional Dependencies:**
  * **SimpleFIN Bridge** is 100% optional and never called unless a user explicitly claims a Setup Token and triggers a sync.
  * **Ollama** defaults to `http://localhost:11434` and falls back gracefully offline if unreachable.

---

## 3. Repository Versioning Convention

This GitHub repository uses **one folder per version** at the repo root:

```text
<repo-root>/
├── .gitignore
├── README.md
├── mimirwell-v1.1.0/
└── mimirwell-v1.1.1/
    ├── README.md
    ├── HANDOFF.md
    ├── AGENTS.md
    └── ...
```

When starting `v1.1.2` (or any next release):
1. Copy the latest version folder to a new folder (`mimirwell-v1.1.2/`), excluding `target/` and `ui/node_modules/`.
2. Increment the version string in **both** `Cargo.toml` (`[workspace.package] version`) and `src-tauri/tauri.conf.json` (`version`).
3. Update `README.md` and `HANDOFF.md` inside the new version folder before committing.

---

## 4. Recommended Backlog for `v1.1.2`

1. **"Start Empty Book" / Clean-Slate Import Toggle:** Allow users to clear demo seed data or disable auto-seeding from **Vault & Data Hub** before importing a real `.gnucash` book.
2. **Schema Migration Guard:** Add `PRAGMA user_version` checks and safe `ALTER TABLE` migrations so future upgrades never require deleting `mimirwell.db`.
3. **Interactive Charts:** Wire up real interactive charts (Net Worth history, Portfolio vs. benchmark, and Monte Carlo P10/P50/P90 fan chart) in the React UI using existing backend payloads.
4. **SimpleFIN Account Mapping UI:** Add an account-matching screen for users who opt into SimpleFIN Bridge syncing.
