# MimirWell v3.x — Hosted Database Prerequisites (LAN & Cloud)

MimirWell v3.x supports hosting your financial vault on an external SQL database so multiple machines (Linux, macOS, Windows) can share the same ledger safely. **`v3.0.0`** launches with **PostgreSQL** support, with **MariaDB/MySQL** and **libSQL/Turso** planned for **`v3.1.0`** and **CockroachDB / SQL Server** for **`v3.2.0+`**.

Before configuring a hosted database in the Setup Wizard or migrating from Local SQLite, make sure your environment meets the prerequisites below.

## 1. Universal Prerequisites (All Hosted Engines, LAN & Cloud)

- **Transport Encryption (TLS):** TLS 1.2+ is mandatory for all network connections. Use certificate verification (`verify-full` / verified HTTPS) with a trusted CA bundle wherever possible.
- **Dedicated Least-Privilege Account:** Create a dedicated `mimirwell` database and a non-admin application user (`mimirwell_app`) with permissions scoped strictly to that database.
- **Unicode Encoding:** Always configure full Unicode (`UTF8` in Postgres/libSQL/CockroachDB, `utf8mb4` in MariaDB/MySQL, `NVARCHAR`/UTF-8 collation in SQL Server) for currency symbols and international payees.
- **Connection Headroom:** Reserve **10–20 connections** per concurrent MimirWell desktop client (except HTTP-based libSQL/Turso, which multiplexes over HTTPS).
- **Automated Backups + Restore Testing:** High availability replicates accidental `DELETE`s and bad migrations immediately. Always pair HA with scheduled backups and Point-in-Time Recovery (PITR), and verify a restore before retiring local SQLite.

## 2. Engine-Specific Prerequisites

### PostgreSQL (`v3.0.0` — Recommended Primary Hosted Engine)
- **Version:** PostgreSQL **16+** recommended (**15** minimum).
- **Auth & TLS:** `scram-sha-256` authentication (never `md5` or `trust` over LAN/Cloud) and `sslmode=require` (preferably `verify-full`).
- **Bootstrap SQL:**
  ```sql
  CREATE ROLE mimirwell_app WITH LOGIN PASSWORD 'REPLACE_WITH_STRONG_PASSWORD';
  CREATE DATABASE mimirwell OWNER mimirwell_app ENCODING 'UTF8';
  REVOKE ALL ON DATABASE mimirwell FROM PUBLIC;
  GRANT ALL PRIVILEGES ON DATABASE mimirwell TO mimirwell_app;
  \c mimirwell
  ALTER SCHEMA public OWNER TO mimirwell_app;
  ```
- **Pooler Note:** If using PgBouncer or Supavisor, prefer **Direct** or **Session Mode** endpoints over Transaction Mode unless prepared statements are explicitly enabled/tested.

### MariaDB / MySQL (`v3.1.0`)
- **Version:** **MariaDB 10.11 LTS / 11+** or **MySQL 8.0 / 8.4 LTS**.
- **Storage Engine & Strict Mode:** `InnoDB` required (never `MyISAM`); enable `STRICT_TRANS_TABLES` in `sql_mode` so invalid dates or truncated decimals fail loudly instead of silently corrupting financial rows.
- **Charset & TLS:** `CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci` and `REQUIRE SSL` / `REQUIRE X509` on the application user.
- **Bootstrap SQL:**
  ```sql
  CREATE DATABASE mimirwell CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
  CREATE USER 'mimirwell_app'@'192.168.0.%' IDENTIFIED BY 'REPLACE_WITH_STRONG_PASSWORD' REQUIRE SSL;
  GRANT ALL PRIVILEGES ON mimirwell.* TO 'mimirwell_app'@'192.168.0.%';
  FLUSH PRIVILEGES;
  ```

### libSQL / Turso (`v3.1.0`)
- **Runtime:** Self-hosted **`sqld` (libSQL Server)** on Proxmox/Docker behind a TLS reverse proxy (Caddy/Traefik/Nginx), or **Turso Cloud**.
- **Transport & Auth:** Connects over **HTTPS (`libsql://` / `https://`)** using a scoped JWT auth token—no raw DB TCP port needs to be exposed.
- **Embedded Replicas (Optional):** If enabling local read replicas, keep the local replica file on each machine's local SSD (never on SMB/NFS).

### CockroachDB (`v3.2.0+` Stretch)
- **Version:** CockroachDB **v23.2+** running in **secure mode** (never `--insecure` on a network) with generated CA/node/client certs.
- **Cluster Sizing:** Requires **3+ nodes** (one per Proxmox host, or 2 Proxmox nodes + 3rd witness host) for automatic Raft consensus and zero-Patroni failover.

### Microsoft SQL Server / Azure SQL (`v3.2.0+` Stretch)
- **Version:** **SQL Server 2022+** (Linux/Windows container or VM) or **Azure SQL Database**.
- **Transport:** Force encrypted TDS (`Encrypt=true`, `TrustServerCertificate=false` with valid CA).

## 3. LAN / Self-Hosted Prerequisites (Proxmox, Homelab, On-Prem)

Running your database on your own LAN keeps all financial data on hardware you physically control with sub-millisecond latency.

### Networking & Security
- **Static IP or Virtual IP (VIP):** Assign a static LAN IP/DNS name (e.g., `db.home.lan`) or a Keepalived VIP for HA clusters.
- **Firewall Isolation:** Restrict DB ports (`5432` Postgres, `3306` MariaDB/MySQL, `26257` CockroachDB, `1433` SQL Server, `443` libSQL HTTPS) to your trusted workstation VLAN/subnet or private VPN (WireGuard / Tailscale). **Never** port-forward database ports to the public internet.
- **TLS Certificates:** Issue server certs from your internal homelab CA (or Let's Encrypt DNS-01) and provide the CA cert in MimirWell's Setup Wizard for `verify-full`.
- **Remote Access:** Reach your LAN database away from home via WireGuard or Tailscale rather than opening public ports.

### High Availability / Redundancy on Proxmox
1. **Database-Level HA (Recommended — 5–15s failover, RPO = 0 possible):**
   - **PostgreSQL:** 2 VMs/LXCs pinned to separate Proxmox nodes (HA anti-affinity) running **Patroni** (with `synchronous_mode: true` for RPO=0) + `etcd` + **HAProxy/Keepalived VIP** (or `pg_auto_failover`).
   - **MariaDB:** 3-node **Galera Cluster** (or 2 MariaDB nodes + `garbd` arbitrator) behind **ProxySQL / HAProxy + Keepalived VIP**.
   - **CockroachDB:** 3-node native Raft cluster behind HAProxy/Keepalived VIP (no external Patroni/etcd needed).
   - **Quorum Rule (Critical for 2-Node Proxmox):** Consensus systems (`etcd`, Corosync QDevice, Galera `garbd`, CockroachDB Raft) require an **odd number of votes** to prevent split-brain. On a 2-node Proxmox cluster, place a tiny 3rd witness on a separate always-on machine (e.g., an Ubuntu server, NAS, or Raspberry Pi).
2. **VM-Level HA (Simpler — 30–60s failover):**
   - Run **1 database VM** on Proxmox HA backed by **shared storage** (Ceph across 3+ nodes or redundant SAN/iSCSI) with 3-vote Corosync quorum.
   - *Avoid* periodic ZFS replication (`pvesr`) for automatic HA failover of a financial ledger unless you accept losing up to the replication interval (1–5 minutes) of recent writes on a host crash.

### LAN Backups & Recovery
- **PostgreSQL:** `pgBackRest` (continuous WAL archiving + PITR to NAS/MinIO) + Proxmox Backup Server (PBS).
- **MariaDB/MySQL:** `mariadb-backup` / Percona XtraBackup + binary log archiving + PBS.
- **libSQL (`sqld`):** Bottomless S3/MinIO WAL replication or scheduled snapshot exports + PBS.

## 4. Cloud Managed Database Prerequisites

Supported managed cloud targets include **AWS RDS / Aurora** (Postgres & MySQL), **Google Cloud SQL** (Postgres, MySQL, SQL Server), **Neon** (Postgres), **Supabase** (Postgres), **Turso** (libSQL), **DigitalOcean Managed Databases** (Postgres & MySQL), **CockroachDB Cloud**, and **Azure SQL**.

### Network, Latency & Cold Starts
- **Restrict Ingress:** Avoid leaving `0.0.0.0/0` open permanently. Prefer IP allowlists restricted to your home/VPN static IP, or private tunnels (Cloud SQL Auth Proxy, Tailscale subnet router, AWS PrivateLink/SSM).
- **Verify Provider CA:** Download your provider's root CA bundle (e.g., AWS RDS Global Bundle) and enable `verify-full` in MimirWell.
- **Latency & Serverless Wake-Up:** Pick the closest region (target `< 40 ms` RTT). Serverless scale-to-zero tiers (Neon, Aurora Serverless v2 with pause) can add 1–5 seconds on first connect after idle—increase connect timeout in MimirWell's profile if using scale-to-zero.

### Privacy & Cost Trade-Offs
- **Data Exposure Model:** MimirWell's `crypto_v2` (`argon2id` + `xchacha20poly1305`) encrypts vault secrets at the application layer, and cloud providers encrypt storage at rest. Standard SQL columns (account names, transaction descriptions, amounts, holdings) remain structured relational data on the cloud host. If you prefer your ledger never leave your physical control, use **Local SQLite** or a **LAN/Proxmox** host.
- **Billing:** Verify compute, storage, automated PITR backup retention (7–30 days), and egress pricing before migrating.

## 5. Pre-Migration Checklist (Before Running the Migration Wizard)

- [ ] Target database meets the minimum engine version, Unicode encoding, and strict-mode requirements above.
- [ ] TLS connection (`verify-full` or verified HTTPS) and least-privilege `mimirwell_app` credentials pass a manual test login from your desktop.
- [ ] Automated backups (and PITR/WAL archiving where supported) are configured and test-restored.
- [ ] All other MimirWell desktop instances are closed before starting a migration.
- [ ] A manual backup copy of your source database has been saved outside the active data directory.

## 6. macOS Sequoia Local Network Note

When connecting to a LAN-hosted PostgreSQL instance from macOS Sequoia (macOS 15+):
- **Usage Description (`src-tauri/Info.plist`):** Ensure `src-tauri/Info.plist` includes `NSLocalNetworkUsageDescription` explaining why MimirWell accesses your local network to reach your hosted database.
- **Stable Code Signing (`APPLE_SIGNING_IDENTITY`):** Sign self-built `.app` bundles with a local Code Signing certificate via `APPLE_SIGNING_IDENTITY` so macOS Sequoia preserves both **Local Network** and **Keychain** (`keyring` v3) permissions across rebuilds instead of re-prompting or blocking connections.
