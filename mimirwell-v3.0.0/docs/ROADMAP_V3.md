# MimirWell v3.x Roadmap — Multi-Backend Storage (Local SQLite & Hosted Databases)

## Vision & Goals

MimirWell v3.x introduces **pluggable hosted database support** alongside the existing zero-setup **local SQLite** backend so users can run MimirWell across multiple machines (Linux, macOS, Windows) using whichever SQL database fits their homelab or cloud stack, while preserving a 100% offline, single-file local experience as the default.

Core v3.x deliverables:
1. **Multi-Backend Storage Abstraction:** Cleanly decouple `mimirwell-core` from raw `rusqlite` calls using a backend-neutral storage layer so all domain engines (ledger, holdings, tax lots, planner, business, property, AI) work identically across supported SQL engines.
2. **First-Run Setup Wizard:** Let users choose **Local SQLite** or a **Hosted Database** (LAN/Proxmox or Cloud) on initial launch, test connectivity/TLS/permissions, and bootstrap the schema automatically.
3. **Any-to-Any Migration Wizard:** Safely migrate an entire vault between any two supported backends (`SQLite <-> PostgreSQL <-> MariaDB/MySQL <-> libSQL`) via a canonical typed-row pipeline with pre-flight checks, automatic backups, double-entry balance verification, and rollback on error.
4. **Hosted DB Prerequisites & Operations Guide:** Document security, TLS, HA/quorum, backup/PITR, and LAN/Cloud setup requirements for each database family in `docs/HOSTED_DB_PREREQS.md`.

## Supported Database Matrix & Rollout Tiers

| Database Engine | Target Release | Primary Use Case | Rust Driver / Layer | HA / Redundancy Model |
| :--- | :--- | :--- | :--- | :--- |
| **SQLite** (Local) | `v3.0.0` (Default) | Single-machine, offline-first, zero infrastructure | `rusqlite` / `sqlx` (`sqlite`) | Local SSD + encrypted backup / `rsync` when closed |
| **PostgreSQL 15+ / 16+** | `v3.0.0` (Tier 1) | Primary hosted DB for LAN/Proxmox HA & Cloud | `sqlx` (`postgres`) or `postgres` + `r2d2` | Patroni + `etcd` + HAProxy/VIP, `pg_auto_failover`, or Cloud Multi-AZ |
| **MariaDB 10.11+ / MySQL 8.0+** | `v3.1.0` (Tier 2) | Existing homelab/NAS (Synology/TrueNAS) or managed cloud stacks | `sqlx` (`mysql`) | Galera Cluster + ProxySQL/VIP, InnoDB Cluster, or Cloud Multi-AZ |
| **libSQL / Turso** | `v3.1.0` (Tier 2) | SQLite-compatible remote DB over HTTPS + fast local read replicas | `libsql` | Self-hosted `sqld` or Turso Cloud multi-region replication |
| **CockroachDB** | `v3.2.0+` (Tier 3) | Zero-Patroni distributed SQL with built-in Raft HA | PostgreSQL wire protocol (`sqlx`) | Native multi-node Raft consensus across 3+ Proxmox nodes |
| **SQL Server 2022+ / Azure SQL** | `v3.2.0+` (Tier 3) | Windows/Enterprise homelab or Azure-hosted deployments | `tiberius` (pure-Rust TDS) | Always On Availability Groups or Azure SQL Geo-Replication |

**Explicit Non-Goals:** Document/NoSQL databases (MongoDB, DynamoDB, Firestore) are out of scope. MimirWell's double-entry accounting ledger, multi-split transactions, tax-lot matching, and relational rollups require strict ACID relational semantics.

## Architectural Decisions for Multi-DB Maintainability

- **Avoid N copies of raw SQL:** Because v3.x targets multiple SQL dialects (SQLite, PostgreSQL, MariaDB/MySQL, libSQL, and later CockroachDB/SQL Server), Phase 1 should evaluate **`sqlx` + `sea-query`** (or a thin query-builder + dialect helper) rather than maintaining hand-duplicated raw SQL strings for every engine.
- **Canonical Migration Format (`N` readers + `N` writers, not `N²` converters):** The Migration Wizard extracts tables in topological foreign-key order into a backend-agnostic typed row stream and loads them into the target engine. Supporting a new database automatically unlocks migration to and from every other supported backend.
- **Consistent Vault Security:** Existing `crypto_v2` (`argon2id` + `xchacha20poly1305`) sealed values are stored identically as opaque text/blob fields across all backends. Hosted DB credentials live in the OS keychain (or are prompted on unlock) and are never written in plaintext to git-tracked files.

## Phased Implementation Plan

### Phase 0 — v3.0.0 Scaffolding & Documentation (Done)
- Duplicate `mimirwell-v2.6.4/` to `mimirwell-v3.0.0/` and bump version pointers (`Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, `AGENTS.md`, `.github/workflows/build.yml`).
- Add `docs/ROADMAP_V3.md` and `docs/HOSTED_DB_PREREQS.md` covering multi-engine LAN and Cloud prerequisites.
- Define the extensible `BackendConfig` enum (`Sqlite`, `Postgres`, plus reserved variants for `MySql`, `LibSql`, `CockroachDb`, `SqlServer`).

### Phase 1 — Database Abstraction & PostgreSQL Core (`v3.0.0`) (Done)
- **Shipped Architecture:** Synchronous `DbConn` (`rusqlite` + `postgres` + `postgres-native-tls`) + `keyring` v3 OS keychain credential storage + portable PostgreSQL backup/restore (keeping local SQLite as default).
- Translated SQLite-specific DDL/DML for PostgreSQL compatibility:
  - Parameter binding (`?` vs. `$1`).
  - Identity keys (`AUTOINCREMENT` vs. `BIGSERIAL`/`GENERATED ALWAYS AS IDENTITY`).
  - Upserts (`ON CONFLICT DO UPDATE`).
  - Strict types & date/time normalization.
  - Per-backend session initialization replacing SQLite `PRAGMA` calls.
- Shipped versioned schema migrations for SQLite and PostgreSQL 16+ with dual-backend CI integration tests.

### Phase 2 — First-Run Setup Wizard & Connection Profiles (`v3.0.0`) (Done)
- Build a **Setup Wizard** shown on first launch (or when switching vaults/profiles):
  1. **Choose Storage Engine:**
     - **Local Database (SQLite):** Default app-data path or custom local directory (warn if path is on SMB/NFS or cloud-sync folder).
     - **Hosted Database:** Engine selector (PostgreSQL active in `v3.0.0`; MariaDB/MySQL, libSQL/Turso, CockroachDB, SQL Server added in `v3.1.0+`), host/VIP or URL, port, database name, username, password/token (stored in OS keychain), TLS mode (`require` / `verify-ca` / `verify-full`), and optional custom CA certificate path.
  2. **Pre-Flight Connection Test:** Verify network reachability, TLS handshake, engine version, `UTF8`/`utf8mb4` encoding, strict SQL mode (where applicable), and schema create/write privileges.
  3. **Bootstrap / Attach:** Initialize schema + vault passphrase on an empty DB, or attach to an existing MimirWell vault after validating schema version compatibility.
- Add a **Connection Status Bar** in the UI showing active engine, host, TLS state, and reconnect status during HA failovers.

### Phase 3 — Any-to-Any Migration Wizard (`v3.0.0`) (Done)
Provide both a guided UI wizard (Settings -> Database -> Migrate Backend) and `mimirwell-cli migrate-db`:

1. **Pre-Flight & Safety Checks:**
   - Require the vault to be unlocked and pause background sync/quote jobs.
   - Verify source DB integrity and schema version compatibility.
   - Create an automatic timestamped backup of the source DB (and target DB if non-empty).
   - Refuse to overwrite a non-empty target database unless explicitly confirmed.
2. **Ordered Transactional Copy:**
   - Apply target schema migrations first.
   - Stream all tables in topological foreign-key order via the canonical row format inside batched transactions with UI progress reporting.
   - Preserve exact IDs, timestamps, `crypto_v2` sealed blobs, `holding_tx_sync` records, and audit metadata.
   - Reset target sequences / `AUTO_INCREMENT` counters (`setval` on Postgres, `ALTER TABLE ... AUTO_INCREMENT` on MariaDB/MySQL) after bulk load.
3. **Post-Migration Verification & Atomic Cutover:**
   - Compare per-table row counts between source and target.
   - Verify double-entry accounting invariants (zero-sum transaction splits, matching account balances, matching holding share totals).
   - Switch active `BackendConfig` only after all checks pass; on failure, keep the original backend active and untouched.

### Phase 4 — Multi-Machine Resilience & Cross-Platform Packaging (`v3.0.0`) (Done)
- Handle HA failovers cleanly (detect broken/read-only connections after Patroni/VIP switchover, reconnect with bounded backoff, expose `reconnect_count` via `get_backend_status`, and show a non-destructive info toast on recovery).
- Add throttled refresh-on-focus (`focus` / `visibilitychange`, max once every 15s when hosted PostgreSQL is active and no modal/wizard is open) so multiple open desktop clients stay consistent.
- Extend `.github/workflows/build.yml` with a `postgres:16` service container for CI integration tests, and document macOS Sequoia Local Network / signing requirements in `docs/HOSTED_DB_PREREQS.md`.

### Phase 5 — Tier 2 & Tier 3 Hosted Backends (`v3.1.0` & `v3.2.0+`)
- **`v3.1.0` — MariaDB / MySQL:** Add `sqlx` `mysql` backend, `InnoDB` + `utf8mb4` migrations, Galera/ProxySQL failover testing, and Setup/Migration Wizard support.
- **`v3.1.0` — libSQL / Turso:** Add `libsql` backend supporting remote HTTPS/TLS endpoints (`sqld` on Proxmox or Turso Cloud) plus optional local embedded replicas for low-latency offline-tolerant reads.
- **`v3.2.0+` — CockroachDB & SQL Server:** Add CockroachDB compatibility layer over the PostgreSQL backend (handling Raft retries and serial IDs) and optional `tiberius` SQL Server / Azure SQL backend.

## Verification Checklist for v3.0.0 GA
- [ ] All existing `cargo test --workspace` tests pass on both SQLite and PostgreSQL backends.
- [ ] Setup wizard initializes fresh Local SQLite and Hosted PostgreSQL vaults with TLS verification.
- [ ] Round-trip migration (`SQLite -> PostgreSQL -> SQLite`) produces identical row counts, account balances, holdings, and unlocked `crypto_v2` secrets.
- [ ] Simulated Patroni primary failover reconnects an open MimirWell desktop session without data corruption.
- [ ] Zero plaintext DB credentials stored in git-tracked files or unencrypted config files.
