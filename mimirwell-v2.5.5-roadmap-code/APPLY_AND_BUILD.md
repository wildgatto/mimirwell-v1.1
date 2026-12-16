# MimirWell v2.5.5 → v2.7.0 Property, Rental & Tangible Assets Upgrade Bundle

This archive contains complete, drop-in Rust + SQLite + Tauri + React/TypeScript code for all three roadmap phases:

- **`mimirwell-v2.5.5/` (Phase 1 — `PRAGMA user_version = 28`, Ready to Apply Directly):**
  - Bumps `Cargo.toml` and `src-tauri/tauri.conf.json` to `2.5.5`.
  - Fixes all 5 audited v2.5.4 flaws: pure `rust_decimal::Decimal` compound math & Pro Forma engine, IRS mid-month MACRS (27.5/39-yr), clamped Sec. 1250 recapture + NIIT + selling costs, lock-free FRED HPI HTTP fetch outside `state.db.lock()`, `kbb_est` `days == 0` guard, `manual` pricing skip, `model` provider fix, `Option<Decimal>` DSCR, and `PropertyHub.tsx` delete confirmations / `asset_account_id` picker / `rentalEntries` clear / inline edit.
  - Adds Phase 1 Quick Wins: additive schema columns (`ensure_column`), CapEx-adjusted cost basis rollup, 1-click **"Post to Ledger"** (`SUM(splits) == 0`) for maintenance and rental entries, **Unified Schedule E** + CPA CSV export, **Mortgage LTV & PMI Drop-Off** badge, and live-hydrated `PropertyProFormaPanel`.
- **`phase2-v2.6.0/` (Phase 2 — `PRAGMA user_version = 29`):**
  - `crates/mimirwell-property/src/phase2_engines.rs` — Preventive Maintenance, Home Systems & CapEx Reserve Forecast, Units/Leases/Rent Roll/Late Fees, Multi-Lien Loans/Escrow/CLTV, Vehicle Fuel/EV Efficiency & Cost-Per-Mile, Home Inventory & Coverage C Gap.
  - `crates/mimirwell-core/src/property_phase2_db.rs` — `migrate_property_phase2()` (7 SQLite tables) + CRUD + double-entry Security Deposit Liability posting.
  - `src-tauri/src/property_phase2_commands.rs` — 25 Tauri commands.
  - `ui/src/components/PropertyPhase2Panel.tsx` — 6-tab Operations Suite UI.
- **`phase3-v2.7.0/` (Phase 3 — `PRAGMA user_version = 30`):**
  - `crates/mimirwell-property/src/phase3_engines.rs` — Multi-Asset MACRS (27.5/39/5/7/15-yr IRS GDS tables), Form 4797 & 1031 Carryover Basis, Property Tax Appeal & 3% Homestead Cap Analyzer, Collectibles 28% IRS LTCG, Equipment Hour-Meter / Sec. 179, and Offline HTML Insurance Claim & Vehicle Provenance Binders.
  - `crates/mimirwell-core/src/property_phase3_db.rs` — `migrate_property_phase3()` (4 SQLite tables) + CRUD + Action Inbox alert aggregator.
  - `src-tauri/src/property_phase3_commands.rs` — 16 Tauri commands.
  - `ui/src/components/PropertyPhase3Panel.tsx` — 5-tab Tax-Grade & Binders UI.

## How to Apply & Build on `ai` (Ubuntu Build Host)

1. Extract this archive next to your `mimirwell-v2.5.4` checkout:
   ```bash
   tar -xzf mimirwell-v2.5.5-all-phases.tar.gz
   ```
2. Apply Phase 1 (`mimirwell-v2.5.5`) directly into a fresh copy of `mimirwell-v2.5.4`:
   ```bash
   cp -r mimirwell-v2.5.4 mimirwell-v2.5.5
   bash apply_v255.sh ./mimirwell-v2.5.5
   ```
3. Compile and run all offline Rust unit tests + frontend build on `ai`:
   ```bash
   cd mimirwell-v2.5.5
   cargo test --workspace
   npm --prefix ui run build
   ```
4. To enable Phase 2 (`v2.6.0`) and Phase 3 (`v2.7.0`) in the same repo:
   - Copy `phase2-v2.6.0/` and `phase3-v2.7.0/` files into the matching crate/UI paths (`apply_v255.sh --all-phases ./mimirwell-v2.5.5` copies them automatically).
   - Expose `pub mod phase2_engines;` and `pub mod phase3_engines;` in `crates/mimirwell-property/src/lib.rs`.
   - Expose `pub mod property_phase2_db;` and `pub mod property_phase3_db;` in `crates/mimirwell-core/src/lib.rs` and call `self.migrate_property_phase2()?; self.migrate_property_phase3()?;` at the end of `Database::init_schema` in `db.rs`.
   - Register the commands from `property_phase2_commands.rs` and `property_phase3_commands.rs` in `src-tauri/src/lib.rs` (`tauri::generate_handler![...]`) and mount `<PropertyPhase2Panel />` and `<PropertyPhase3Panel />` inside `PropertyHub.tsx`.
