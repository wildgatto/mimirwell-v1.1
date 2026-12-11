# MimirWell — Version `v1.1.4` Handoff & Context

Use this document to bring any developer or AI coding assistant immediately up to speed on the exact state of `v1.1.4` before making changes.

---

## 1. Current State (`v1.1.4`)

* **Status:** Compiles cleanly, all workspace tests pass (`cargo test --workspace`), frontend builds cleanly (`npm --prefix ui run build`), and Linux desktop bundles (`.deb`, `.rpm`, `.AppImage`) build and install cleanly on Fedora. Verified that deleted accounts stay deleted across restarts and upgrades.
* **Changes Included in `v1.1.4` (from `v1.1.3`):**
  * Added `meta` table creation directly inside `Database::init_schema()` in `crates/mimirwell-core/src/db.rs` so `auto_seed_disabled` persists reliably for both file and in-memory SQLite databases.
  * Added `PRAGMA wal_checkpoint(TRUNCATE); VACUUM;` to `Database::clear_all_data()` so **Start Empty Book** flushes and compacts the SQLite WAL immediately to disk.
  * Removed silent startup `seed_demo_data()` from `src-tauri/src/lib.rs` so upgrades or restarts can never resurrect deleted accounts.
  * Added opt-in `load_demo_data` Tauri command (`src-tauri/src/lib.rs`), `api.loadDemoData()` (`ui/src/api.ts`), and **Load Demo Book** button alongside **Start Empty Book** in **6. Vault & Data Hub** (`ui/src/App.tsx`).
  * Bumped workspace and Tauri bundle versions to `1.1.4` (`Cargo.toml` and `src-tauri/tauri.conf.json`).
* **Changes Included in `v1.1.3` (from `v1.1.2`):**
  * Added `Database::create_starter_accounts()` (`Checking`, `Credit Card`, `Uncategorized Expenses`, `Deposits & Income`), `create_starter_accounts` Tauri command, and `api.createStarterAccounts()`.
  * Replaced the plain statement importer in **6. Vault & Data Hub** with a **3-Step Guided Statement & Book Import Wizard** (account status check + one-click starter accounts, plain-English target/offset mapping with `[Type]` labels and auto-defaults, and direct jump to Cash & Flow).
  * Added an inline SVG **Monte Carlo Percentile Fan (P10 / P50 / P90)** chart to **5. Retirement & Tax Lab**.
* **Changes Included in `v1.1.2` (from `v1.1.1`):**
  * Added `Database::clear_all_data()` (`Start Empty Book`), `import_statement` (`.qfx` / `.ofx` / `.qif`), and initial Vault UI wiring.

---

## 2. Database & Migration Constraints

* **Default DB Path:** `~/.local/share/mimirwell/mimirwell.db` (overridable via `--db <PATH>` in CLI).
* **SQLite WAL Safety:** Close any running `mimirwell` process (`pkill -x mimirwell`) before upgrading RPM/DEB packages so no stale process holds the `.db-wal` lock.
* **Schema Version:** `init_schema()` sets `PRAGMA user_version = 11;`. Legacy `v0.7.x` (iced) databases require backing up and removing `mimirwell.db*` before launching `v1.1.x`.
* **Demo Data Policy:** Demo data is strictly opt-in via **6. Vault & Data Hub -> Book Management -> Load Demo Book**. Startup never auto-seeds.
* **Optional Dependencies:**
  * **SimpleFIN Bridge** is 100% optional and never called unless a user explicitly claims a Setup Token and triggers a sync.
  * **Ollama** defaults to `http://localhost:11434` and falls back gracefully offline if unreachable.

---

## 3. Repository Versioning Convention

This GitHub repository uses **one folder per version** at the repo root:

```text
<repo-root>/
├── .gitignore
├── AGENTS.md
├── README.md
├── mimirwell-v1.1.0/
├── mimirwell-v1.1.1/
├── mimirwell-v1.1.2/
├── mimirwell-v1.1.3/
└── mimirwell-v1.1.4/
    ├── README.md
    ├── HANDOFF.md
    ├── AGENTS.md
    └── ...
```

When starting `v1.1.5` (or `v1.2.0`):
1. Copy `mimirwell-v1.1.4/` into the new versioned folder (excluding `target/`, `ui/node_modules/`, and `ui/dist/`).
2. Increment the version string in **both** `Cargo.toml` (`[workspace.package] version`) and `src-tauri/tauri.conf.json` (`version`).
3. Update root `AGENTS.md` and the new folder's `README.md` and `HANDOFF.md` before committing.

---

## 4. Recommended Backlog for `v1.1.5`

1. **Interactive Net Worth & Cash Flow Charts:** Add zero-dependency SVG charts for Net Worth breakdown/trend on **Command Center** and 90-day cash flow projection on **Cash & Flow**.
2. **SimpleFIN Account Mapping UI:** Add an account-matching panel in **6. Vault & Data Hub** for users who opt into SimpleFIN Bridge syncing.
3. **CSV Statement Importer Wizard Step:** Extend the Guided Statement Import Wizard to support bank CSV column mapping alongside `.qfx` / `.ofx` / `.qif`.
4. **Automated `ALTER TABLE` Migration Runner:** Check `PRAGMA user_version` before `init_schema()` overwrites it so future schema additions migrate seamlessly in-place.
