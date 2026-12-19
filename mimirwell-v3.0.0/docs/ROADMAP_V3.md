# MimirWell v3.0.0 Roadmap — Dual-Backend Storage (Local SQLite & Hosted PostgreSQL)

## Vision & Goals

MimirWell v3.0.0 introduces **optional hosted PostgreSQL support** alongside the existing zero-setup **local SQLite** backend so users can run MimirWell across multiple machines (Linux, macOS, Windows) with optional high availability, while preserving a 100% offline, single-file local experience as the default.

Core v3.0.0 deliverables:
1. **Storage Backend Abstraction:** Cleanly separate SQLite and PostgreSQL execution inside `mimirwell-core` so all domain engines (ledger, holdings, tax lots, planner, business, property, AI) work identically on either backend.
2. **First-Run Setup Wizard:** Let users choose **Local SQLite** or **Hosted PostgreSQL** (LAN/Proxmox or Cloud) on initial launch, test connectivity/TLS/permissions, and bootstrap the schema automatically.
3. **Bidirectional Migration Wizard (Local SQLite <-> Hosted PostgreSQL):** Safely migrate an entire vault in either direction with pre-flight checks, automatic backups, double-entry balance verification, and rollback on error.
4. **Hosted DB Prerequisites & Operations Guide:** Document security, TLS, HA/quorum, backup/PITR, and cloud/LAN setup requirements in `docs/HOSTED_DB_PREREQS.md`.

## Architectural Decisions

| Area | Local SQLite (Default) | Hosted PostgreSQL (New in v3.0.0) |
| :--- | :--- | :--- |
| **Target use case** | Single-machine, offline-first, zero infrastructure | Multi-machine desktop access, LAN/Proxmox HA, or Cloud DB |
| **Rust driver** | `rusqlite` (`bundled`) | `postgres` + `r2d2_postgres` (sync) or `sqlx` (async — finalized in Phase 1) |
| **Vault encryption** | Existing `crypto_v2` (`argon2id` + `xchacha20poly1305`) | Same `crypto_v2` app-level encryption + mandatory TLS (`sslmode=require` / `verify-full`) |
| **Config storage** | Local app data dir (`mimirwell.db`) | Connection profile in local config (`backend.json`); DB password stored in OS keychain (or prompted on unlock) |
| **Concurrency** | Single host, local SSD only (no SMB/NFS) | Native multi-client ACID concurrency + reconnect on HA failover |

## Phased Implementation Plan

### Phase 0 — v3.0.0 Scaffolding & Documentation (Current)
- Duplicate `mimirwell-v2.6.4/` to `mimirwell-v3.0.0/` and bump version pointers (`Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, `AGENTS.md`, `.github/workflows/build.yml`).
- Add `docs/ROADMAP_V3.md` (this document) and `docs/HOSTED_DB_PREREQS.md`.
- Define the `BackendConfig` schema (`sqlite` vs. `postgres` with host, port, database, user, `sslmode`, optional CA cert path, and pool/timeout settings).

### Phase 1 — Database Abstraction & PostgreSQL Core (`mimirwell-core`)
- Introduce a backend-neutral storage layer / `DbHandle` in `mimirwell-core` (keeping `rusqlite` as the default feature and enabling `postgres` support).
- Translate SQLite-specific DDL/DML for PostgreSQL:
  - Placeholders (`?` / `?1` -> `$1`, `$2`, ...).
  - Identity columns (`INTEGER PRIMARY KEY AUTOINCREMENT` -> `BIGSERIAL` / `GENERATED ALWAYS AS IDENTITY`).
  - Upserts (`INSERT OR REPLACE` / `INSERT OR IGNORE` -> `INSERT ... ON CONFLICT (...) DO UPDATE / DO NOTHING`).
  - Date/time and strict type compatibility (`strftime`/`datetime` -> Postgres native functions; explicit `BOOLEAN`/`BIGINT`/`DOUBLE PRECISION`/`NUMERIC` casting).
  - Replace SQLite `PRAGMA` calls with backend-appropriate session setup (`SET search_path`, `statement_timeout`, `application_name = 'mimirwell'`).
- Add versioned PostgreSQL schema migrations (matching the existing SQLite schema version table) so fresh hosted DBs bootstrap cleanly and upgrades are idempotent.
- Add CI test coverage against both in-memory SQLite and a containerized PostgreSQL 16+ service.

### Phase 2 — First-Run Setup Wizard & Connection Profiles (`src-tauri` + `ui`)
- Build a **Setup Wizard** shown on first launch (or when switching vaults/profiles):
  1. **Choose Storage Mode:**
     - **Local Database (SQLite):** Pick default app-data path or custom local directory (warn if path appears to be on a network mount or cloud-sync folder).
     - **Hosted Database (PostgreSQL):** Enter host/VIP, port (`5432`), database name, username, password (stored via OS keychain, never written in plaintext to the repo), TLS mode (`require` / `verify-ca` / `verify-full`), and optional custom CA certificate path.
  2. **Pre-Flight Connection Test:** Verify TCP reachability, TLS handshake, PostgreSQL version (>= 15, 16+ recommended), `UTF8` encoding, and schema create/write privileges.
  3. **Bootstrap / Attach:** Initialize schema + vault passphrase on an empty DB, or attach to an existing MimirWell PostgreSQL vault (validating schema version compatibility).
- Add a **Connection Status Bar** in the UI showing active backend (`Local SQLite` vs. `PostgreSQL @ host`), TLS state, and automatic reconnect feedback during HA failovers.

### Phase 3 — Bidirectional Migration Wizard (`mimirwell-core`, `mimirwell-cli`, `ui`)
Provide both a guided UI wizard (Settings -> Database -> Migrate Backend) and a `mimirwell-cli migrate-db` subcommand supporting **SQLite -> PostgreSQL** and **PostgreSQL -> SQLite**:

1. **Pre-Flight & Safety Checks:**
   - Require the vault to be unlocked and pause background sync/quote jobs.
   - Verify source DB integrity (`PRAGMA integrity_check` on SQLite; schema version match on Postgres).
   - Create an automatic timestamped backup of the source DB (and target DB if non-empty) before touching data.
   - Refuse to overwrite a non-empty target database unless the user explicitly confirms a clean wipe/overwrite.
2. **Ordered Transactional Copy:**
   - Apply target schema migrations first.
   - Copy all tables in topological foreign-key dependency order inside batched transactions with progress events streamed to the UI.
   - Preserve exact IDs, timestamps, `crypto_v2` sealed blobs, `holding_tx_sync` records, and audit metadata.
   - On PostgreSQL targets, reset all `SERIAL` / `IDENTITY` sequences (`setval`) to `MAX(id)` after bulk load.
3. **Post-Migration Verification & Atomic Cutover:**
   - Compare per-table row counts between source and target.
   - Verify double-entry accounting invariants (all transaction splits sum to zero, account balances match, holding share totals match).
   - Switch active `BackendConfig` to the new target only after all checks pass; on any failure, leave the original backend active and intact.
   - Keep the old database untouched as a rollback fallback until the user verifies the migrated vault.

### Phase 4 — Multi-Machine Resilience & Polish
- Handle PostgreSQL HA failovers cleanly (detect broken/read-only connections after Patroni/VIP switchover, reconnect pool with backoff, and surface a non-destructive retry toast).
- Add lightweight optimistic concurrency checks (or refresh-on-focus) so two open desktop instances stay consistent without silently clobbering edits.
- Extend `mimirwell-cli` with `db-check`, `db-backup`, and `migrate-db` commands for headless scripting and Proxmox/cron automation.

### Phase 5 — Cross-Platform Release Packaging
- Verify clean builds on Linux (`.deb`, `.rpm`, `.AppImage`, `pacman`) and macOS (`.app`, `.dmg` via MacPorts or `rustup`).
- Update `.github/workflows/build.yml` to run SQLite + PostgreSQL integration tests and multi-OS build checks.

## Verification Checklist for v3.0.0 GA
- [ ] All existing `cargo test --workspace` tests pass on both SQLite and PostgreSQL backends.
- [ ] Setup wizard successfully initializes a fresh Local SQLite vault and a fresh Hosted PostgreSQL vault.
- [ ] Round-trip migration (`SQLite -> PostgreSQL -> SQLite`) produces identical row counts, account balances, holdings, and unlocked `crypto_v2` secrets.
- [ ] Simulated Patroni primary failover reconnects an open MimirWell desktop session without data corruption.
- [ ] Zero plaintext DB passwords stored in git-tracked files or unencrypted config files.
