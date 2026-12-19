# MimirWell v3.0.0 — Hosted Database Prerequisites (LAN & Cloud)

MimirWell v3.0.0 supports running against a hosted **PostgreSQL** database so you can access the same financial vault from multiple machines (Linux, macOS, Windows). Before configuring a hosted database in the Setup Wizard or migrating from Local SQLite, make sure your database environment meets the prerequisites below.

## 1. Core PostgreSQL Requirements (LAN & Cloud)

Every hosted PostgreSQL deployment must meet these baseline requirements:

- **PostgreSQL Version:** PostgreSQL **16+** recommended (PostgreSQL **15** minimum).
- **Character Encoding & Locale:** `UTF8` database encoding (required for currency symbols, international payees, and JSON metadata).
- **Authentication:** `scram-sha-256` password authentication enabled (do not use legacy `md5` or `trust` over a network).
- **Transport Encryption (TLS):** TLS 1.2+ enabled on the server. MimirWell should connect with `sslmode=require` at minimum, and `sslmode=verify-full` with a trusted CA certificate wherever possible.
- **Dedicated Database & Least-Privilege Role:** Create a dedicated database (e.g., `mimirwell`) and a non-superuser application role (`mimirwell_app`) owning that database:
  ```sql
  CREATE ROLE mimirwell_app WITH LOGIN PASSWORD 'REPLACE_WITH_STRONG_PASSWORD';
  CREATE DATABASE mimirwell OWNER mimirwell_app ENCODING 'UTF8';
  REVOKE ALL ON DATABASE mimirwell FROM PUBLIC;
  GRANT ALL PRIVILEGES ON DATABASE mimirwell TO mimirwell_app;
  ```
- **Connection Limits:** Reserve at least **10–20 connections** per concurrent MimirWell desktop client (each client maintains a small pool).
- **Automated Backups:** Enable automated backups **and** test restores before migrating production financial data. Replication/HA is not a backup.

## 2. LAN / Self-Hosted Prerequisites (Proxmox, Homelab, On-Prem)

Running PostgreSQL on your own LAN (for example, on Proxmox VMs/LXCs) keeps all financial data strictly on hardware you control with sub-millisecond latency.

### Networking & Security
- **Static IP or Virtual IP (VIP):** Assign a static LAN IP or DNS name (e.g., `pg.home.lan`) or a Keepalived VIP for HA clusters.
- **Firewall & `pg_hba.conf`:** Restrict TCP port `5432` to your trusted workstation VLAN/subnet or private VPN (WireGuard / Tailscale). **Never** port-forward `5432` directly to the public internet.
  - Example `pg_hba.conf` rule (TLS required, SCRAM-SHA-256):
    ```text
    hostssl  mimirwell  mimirwell_app  192.168.0.0/24  scram-sha-256
    ```
- **TLS Certificates:** Provision a server certificate signed by your internal homelab CA (or Let's Encrypt via DNS-01 challenge) and supply the CA bundle in MimirWell's Setup Wizard so `sslmode=verify-full` works without disabling certificate verification.
- **Remote Access Away from Home:** Use a private VPN (WireGuard or Tailscale) to reach your LAN PostgreSQL host rather than exposing the database publicly.

### High Availability / Redundancy (Proxmox)
Choose one of the two supported HA topologies:

1. **Database-Level HA (Recommended — 5–15s failover, RPO = 0 possible):**
   - **2 PostgreSQL VMs/LXCs** pinned to separate Proxmox nodes (via HA anti-affinity rules) managed by **Patroni** (or `pg_auto_failover`) with streaming replication. Enable `synchronous_mode: true` in Patroni if you require zero lost commits on a node crash.
   - **Quorum Witness (Required for 2-Node Proxmox):** Both Patroni (`etcd`) and Proxmox HA require an **odd number of votes** to prevent split-brain. On a 2-node Proxmox setup, run a lightweight 3rd `etcd` witness (and Corosync QDevice) on a separate always-on machine (e.g., an Ubuntu server, NAS, or Raspberry Pi). On 3+ Proxmox nodes, place one `etcd` member on each node.
   - **Single Endpoint:** Run **HAProxy + Keepalived** sharing a VIP, with HAProxy polling Patroni's `:8008/primary` health check so MimirWell always connects to one stable address.
2. **VM-Level HA (Simpler — 30–60s failover):**
   - **1 PostgreSQL VM** on Proxmox HA backed by **shared storage** (Ceph across 3+ nodes or redundant SAN/iSCSI) with proper cluster quorum (3 nodes or 2 nodes + QDevice).
   - *Avoid* relying on periodic ZFS replication (`pvesr`) for automatic failover of a financial database unless you accept losing up to the replication interval (1–5 minutes) of recent writes on an unplanned host crash.

### LAN Backups & Recovery
- Configure **pgBackRest** for continuous WAL archiving + Point-in-Time Recovery (PITR) to a separate NAS or S3-compatible target (MinIO), paired with **Proxmox Backup Server (PBS)** VM snapshots.
- Verify at least one test restore into a scratch database before retiring your local SQLite file.

## 3. Cloud Managed PostgreSQL Prerequisites

Managed cloud offerings (AWS RDS / Aurora PostgreSQL, Google Cloud SQL, Neon, Supabase, DigitalOcean Managed PostgreSQL, Aiven) remove server administration overhead, with a few important trade-offs for a desktop financial app.

### Provider & Connection Requirements
- **Direct PostgreSQL Wire Protocol:** Your provider must allow standard libpq/PostgreSQL connections over TCP (`5432` or provider-assigned port) with TLS enabled.
- **Connection Pooling Caveat (PgBouncer / Supavisor):** If your provider routes traffic through a connection pooler, use the **Direct Connection** or **Session Mode** endpoint rather than Transaction Mode unless prepared statements and session-level settings are explicitly tested with MimirWell.
- **Serverless Cold Starts:** Serverless tiers (e.g., Neon scale-to-zero, Aurora Serverless v2 with pause) may add 1–5 seconds of wake-up latency on the first query after idle periods; increase the connect timeout in MimirWell's connection profile if using scale-to-zero.

### Network & Access Control
- **Restrict Ingress:** Never leave `0.0.0.0/0` open permanently if your provider supports tighter controls. Prefer:
  - Provider **IP allowlists** restricted to your home/VPN static egress IP, or
  - **Private networking / tunnel** (Cloud SQL Auth Proxy, AWS SSM/Tailscale subnet router, or WireGuard jump host).
- **Verify Server Identity:** Download your cloud provider's root CA bundle (e.g., AWS RDS Global Bundle) and configure `sslmode=verify-full` in MimirWell.

### Security, Privacy & Cost Considerations
- **Data Exposure Model:** MimirWell's `crypto_v2` (`argon2id` + `xchacha20poly1305`) encrypts vault secrets at the application layer, and cloud providers encrypt disks at rest. However, standard SQL columns (account names, transaction descriptions, amounts, holdings) are stored as structured relational data on the cloud database host. If you prefer your ledger never leave your physical control, use **Local SQLite** or a **LAN/Proxmox** host instead.
- **Latency:** Pick the cloud region geographically closest to your machines (target `< 40 ms` RTT). High-latency links noticeably slow down screens that issue many sequential queries.
- **Backups & Retention:** Enable automated daily snapshots + Point-in-Time Recovery (7–30 day retention) and verify whether backups or egress traffic incur extra monthly charges.

## 4. Pre-Migration Checklist (Before Running the Migration Wizard)

- [ ] PostgreSQL 15+ (16+ recommended) is reachable from your desktop over TLS (`sslmode=require` or `verify-full`).
- [ ] Dedicated `mimirwell` database (`UTF8`) and least-privilege `mimirwell_app` role exist and pass a `psql` test login.
- [ ] Automated backups (and PITR/WAL archiving if desired) are configured and tested.
- [ ] All other MimirWell instances are closed before starting a Local SQLite <-> Hosted PostgreSQL migration.
- [ ] A manual backup copy of your existing `mimirwell.db` has been saved outside the active data directory.
