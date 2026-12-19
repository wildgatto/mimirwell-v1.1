# MimirWell Security, Hygiene & Engineering Roadmap

Active development line: **`mimirwell-v3.0.0/`** (updated 2026-12-19).
Security and hygiene remediation items below originate from the `mimirwell-v2.6.3/` audit (completed through the `mimirwell-v2.6.4/` baseline, including QFX holdings sync, per-row/bulk ledger review controls, and ticker lock + QFX price ingestion).

## v3.x — Multi-Backend Storage (Local SQLite & Hosted Databases)

Detailed design, database tier matrix, and deployment prerequisites live in `mimirwell-v3.0.0/docs/ROADMAP_V3.md` and `mimirwell-v3.0.0/docs/HOSTED_DB_PREREQS.md`.

**Planned Database Support Tiers:**
- **Tier 1 (`v3.0.0` GA):** Local **SQLite** (default, offline-first) and hosted **PostgreSQL 15+ / 16+** (LAN/Proxmox HA & Cloud).
- **Tier 2 (`v3.1.0`):** **MariaDB 10.11+ / MySQL 8.0+** (InnoDB, Galera/InnoDB Cluster, managed cloud) and **libSQL / Turso** (self-hosted `sqld` or managed cloud with optional local embedded replicas).
- **Tier 3 (`v3.2.0+` Stretch):** **CockroachDB** (PostgreSQL wire-compatible distributed HA) and **Microsoft SQL Server / Azure SQL** (`tiberius`).
- **Non-Goals:** Document/NoSQL stores (MongoDB, DynamoDB, Firestore) are out of scope due to strict ACID double-entry ledger and relational tax-lot requirements.

- [x] **Phase 0 — v3.0.0 Scaffold & Architecture Docs**
  - **Where:** `mimirwell-v3.0.0/`, `mimirwell-v3.0.0/docs/ROADMAP_V3.md`, `mimirwell-v3.0.0/docs/HOSTED_DB_PREREQS.md`
  - **Done:** Duplicated `mimirwell-v2.6.4/` into `mimirwell-v3.0.0/`, bumped workspace/Tauri/root pointers to `3.0.0`, and documented LAN (Proxmox HA) and Cloud prerequisites across supported SQL engines.

- [ ] **Phase 1 — Storage Backend Abstraction & PostgreSQL Core (`v3.0.0`)**
  - **Where:** `mimirwell-v3.0.0/crates/mimirwell-core/src/db.rs` (and new backend modules)
  - **Action:** Introduce a backend-neutral `DbBackend` abstraction (evaluating `sqlx` + `sea-query` so SQLite, PostgreSQL, and future MariaDB/MySQL share a single query/migration architecture rather than duplicating raw SQL per engine). Ship SQLite (default) + PostgreSQL 16+ first with versioned migrations and dual-backend CI tests.

- [ ] **Phase 2 — First-Run Setup Wizard & Connection Profiles (`v3.0.0`)**
  - **Where:** `mimirwell-v3.0.0/src-tauri/src/lib.rs`, `mimirwell-v3.0.0/ui/src/`
  - **Action:** Add a guided Setup Wizard letting users choose **Local SQLite** or a **Hosted Database** (PostgreSQL in `v3.0.0`, extensible to MariaDB/MySQL, libSQL/Turso, CockroachDB, and SQL Server). Include TCP/TLS (`sslmode=require` / `verify-full` + custom CA) and privilege pre-flight checks, store DB credentials in the OS keychain (never plaintext in repo/config), and add an active backend/TLS status indicator in the UI.

- [ ] **Phase 3 — Any-to-Any Migration Wizard (`v3.0.0`)**
  - **Where:** `mimirwell-v3.0.0/crates/mimirwell-core/`, `crates/mimirwell-cli/`, `ui/src/`
  - **Action:** Implement a canonical export/import migration engine (UI wizard + `mimirwell-cli migrate-db`) so adding a new DB engine automatically enables migrating to/from every other backend (starting with `SQLite <-> PostgreSQL`, then extending to MariaDB/MySQL and libSQL). Include automatic pre-migration backups, FK-ordered transactional copy preserving `crypto_v2` blobs and `holding_tx_sync`, sequence/auto-increment reset, per-table row-count and double-entry zero-sum verification, and atomic cutover with rollback on any error.

- [ ] **Phase 4 — Multi-Machine Resilience & Cross-Platform Packaging (`v3.0.0`)**
  - **Where:** `mimirwell-v3.0.0/crates/mimirwell-core/`, `src-tauri/`, `.github/workflows/build.yml`
  - **Action:** Handle HA failovers cleanly (pool reconnect + retry toast on Patroni/VIP or Galera/ProxySQL switchover), add refresh-on-focus / optimistic concurrency checks for multiple open desktops, and verify macOS (`.app`/`.dmg` via MacPorts/`rustup`) alongside Linux bundles.

- [ ] **Phase 5 — Additional Hosted Backends (`v3.1.0` & `v3.2.0+`)**
  - **Where:** `mimirwell-v3.0.0/crates/mimirwell-core/`, `ui/src/`, `.github/workflows/build.yml`
  - **Action:** Add `v3.1.0` backends for **MariaDB / MySQL** (`InnoDB`, `utf8mb4`, `STRICT_TRANS_TABLES`) and **libSQL / Turso** (remote HTTP/TLS + optional embedded local replica), followed by `v3.2.0+` stretch support for **CockroachDB** and **SQL Server / Azure SQL**.

## P0 — High Severity Security

- [x] **Enforce vault lock on all Tauri IPC commands (213 of 402 unguarded)**
  - **Where:** `mimirwell-v2.6.3/src-tauri/src/lib.rs`, `property_phase2_commands.rs`, `property_phase3_commands.rs`
  - **Issue:** Commands such as `upsert_account`, `list_holdings`, `get_portfolio_analytics`, `list_budgets`, `list_recurring_bills`, `forecast_cashflow`, `import_csv_mapped`, `bulk_recategorize_transactions`, `reconcile_splits`, and `extract_receipt_preview` run even when `vault_unlocked` is `false`.
  - **Action:** Introduce a central wrapper helper (e.g., `with_unlocked_db(&state, |db| ...)`) and require it on every command except explicit pre-unlock endpoints (`is_vault_locked`, `unlock_vault`, etc.). Add an automated test or lint asserting coverage.

- [x] **Replace hand-rolled cryptography & disk-adjacent `.vault.key`** *(wired `crypto_v2` `argon2id:` / `enc2:` + `getrandom` CSPRNG; legacy `pbkdf2:` / `enc1:` read-only upgrade)*
  - **Where:** `mimirwell-v2.6.3/crates/mimirwell-core/src/db.rs` (`local_vault_key`, `seal_secret_value`, `pbkdf2_hmac_sha256`, `xor_ctr_stream`)
  - **Issue:** Custom SHA-256/HMAC/CTR/PBKDF2 implementations (note `pbkdf2_hmac_sha256` uses a 32-byte key block instead of HMAC-SHA256's 64-byte block size for passphrases >32 bytes). Secret-sealing key `.vault.key` is generated from two `Uuid::new_v4()` values and stored beside `mimirwell.db`.
  - **Action:** Migrate to audited crates (`argon2`, `chacha20poly1305` or `aes-gcm`, `getrandom`). Store the master key in the OS credential store (`keyring`) or derive it from the vault passphrase. Keep legacy decryption strictly read-only for one-way migration.

- [ ] **Evaluate full-database encryption at rest (local SQLCipher & hosted TLS/host boundary)**
  - **Where:** `mimirwell-v3.0.0/Cargo.toml` (`rusqlite` `bundled` feature)
  - **Issue:** Local `mimirwell.db` is plaintext SQLite at rest; vault lock gates UI/IPC and `crypto_v2` seals secret values.
  - **Action:** For local SQLite, evaluate app-level SQLCipher (`bundled-sqlcipher`) with safe `sqlcipher_export()` copy-and-swap migration (without requiring OS full-disk encryption). For hosted databases, enforce TLS (`verify-full`) and document the server-side storage boundary in `docs/HOSTED_DB_PREREQS.md`.

## P1 — Medium Severity Security

- [x] **Cap Gzip decompression size (`GzDecoder` OOM / zip-bomb protection)**
  - **Where:** `mimirwell-v2.6.3/crates/mimirwell-core/src/db.rs` (`unpack_receipts_tar_gz`, `restore_encrypted_backup`) and `crates/mimirwell-core/src/gnucash_import.rs`
  - **Action:** Wrap `GzDecoder` in `.take(MAX_UNCOMPRESSED_BYTES)` (e.g., 256 MiB) and return an error if the limit is reached.

- [x] **Prevent CLI argument injection in `pdftotext` and `tesseract`**
  - **Where:** `mimirwell-v2.6.3/src-tauri/src/lib.rs` (`extract_receipt_blocking`) and `crates/mimirwell-core/src/io_ofx_csv.rs` (`parse_pdf_rows`)
  - **Action:** Insert `--` before user-supplied file paths and verify the path resolves to an existing regular file.

- [x] **Validate SimpleFIN outbound URL hosts (SSRF hardening)**
  - **Where:** `mimirwell-v2.6.3/crates/mimirwell-core/src/simplefin.rs` (`split_basic_auth_https_url`, `claim_setup_token`)
  - **Action:** Reject loopback, link-local, and private RFC1918 IP literals (or allowlist expected SimpleFIN Bridge domains) before making HTTPS requests.

## P2 — Low Severity, PII & Repository Hygiene

- [x] **Scrub personal usernames, private LAN IPs, internal hostnames, and local mount paths**
  - **Where:**
    - `AGENTS.md` (lines 16–17, 29, 31)
    - `mimirwell-v2.6.3/AGENTS.md` (line 23)
    - `mimirwell-v2.6.3/HANDOFF.md` (lines 24–25)
    - `mimirwell-v2.6.3/scripts/ai_review.py` (line 8)
    - `mimirwell-v2.6.3/scripts/build_test_fix.sh` (line 5)
    - `mimirwell-v2.6.3/scripts/run_release_qa.sh` (lines 11–12)
  - **Action:** Replace hardcoded values with generic defaults (`http://localhost:11434`, `user@qa-host`, `<REPO_ROOT>`) and load homelab values from environment variables or a gitignored `.env.local`.

- [ ] **Note on Git commit metadata**
  - Existing commit `6e31b25` carries author email `<prior-author-email>`. If you want full privacy in future commits, configure GitHub's `users.noreply.github.com` email locally.

## P3 — CI, Functionality & Documentation Drift

- [x] **Activate and update GitHub Actions CI workflow**
  - **Where:** `mimirwell-v2.6.3/.github/workflows/build.yml`
  - **Action:** Move/mirror to root `.github/workflows/build.yml`, update `working-directory` from `mimirwell-v1.6.1` to `mimirwell-v2.6.3` (now `mimirwell-v3.0.0`), and add `npm --prefix ui test`.

- [ ] **Audit remaining non-test `f64` usage in financial crates**
  - **Counts (`v2.6.4`):** `mimirwell-core` (134), `mimirwell-market` (176), `mimirwell-planner` (417), `mimirwell-business` (3 — verified display-only `gross_margin_pct` in `operations.rs`), `mimirwell-property` (0).
  - **Action:** Verify none of the `mimirwell-core` or `mimirwell-business` `f64` usages affect ledger balances or monetary totals (statistical/Monte Carlo math in `mimirwell-planner` is expected).

- [x] **Align version strings in inner release docs**
  - **Where:** `mimirwell-v2.6.3/README.md` (references `v1.10.0` / `mimirwell-v1.9.0/`) and `mimirwell-v2.6.3/BUILD_AND_RUN.md` (references `v1.6.1` / 6-crate workspace).
  - **Action:** Update headers, crate counts, and folder paths to `mimirwell-v2.6.3/`.
