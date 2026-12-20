use crate::db_conn::{DbConn, DbParam, DbValue};
use crate::error::{LedgerError, Result};
use crate::pg_schema::ALL_TABLES_FK_ORDER;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct MigrationOptions {
    pub force_overwrite: bool,
    pub backup_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TableMigrationCount {
    pub table: String,
    pub source_rows: i64,
    pub target_rows: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MigrationProgress {
    pub table: String,
    pub table_index: usize,
    pub total_tables: usize,
    pub rows_copied: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MigrationReport {
    pub tables_copied: Vec<TableMigrationCount>,
    pub total_rows_copied: i64,
    pub source_backup_path: Option<String>,
    pub imbalance_count_source: i64,
    pub imbalance_count_target: i64,
    pub verified: bool,
}

fn db_value_to_param(v: DbValue) -> DbParam {
    match v {
        DbValue::Null => DbParam::Null,
        DbValue::Int(i) => DbParam::Int(i),
        DbValue::Float(f) => DbParam::Float(f),
        DbValue::Text(s) => DbParam::Text(s),
        DbValue::Blob(b) => DbParam::Blob(b),
    }
}

fn table_exists(conn: &mut DbConn, table: &str) -> Result<bool> {
    let cols = conn.table_columns(table)?;
    Ok(!cols.is_empty())
}

fn count_rows(conn: &mut DbConn, table: &str) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) FROM \"{table}\"");
    let row = conn.query_row_raw(&sql, &[])?;
    row.get_i64(0)
}

fn param_to_key(p: &DbParam) -> Option<String> {
    match p {
        DbParam::Text(s) if !s.is_empty() => Some(s.clone()),
        DbParam::Int(i) => Some(i.to_string()),
        _ => None,
    }
}

fn self_ref_fk_indices(table: &str, cols: &[String]) -> Vec<usize> {
    let mut indices = Vec::new();
    for (idx, col) in cols.iter().enumerate() {
        let is_self_ref = col == "parent_id" || (table == "accounts" && col == "linked_asset_id");
        if is_self_ref {
            indices.push(idx);
        }
    }
    indices
}

/// Topologically sorts rows for self-referential tables (any table with `id` and `parent_id`,
/// plus `accounts.linked_asset_id`) so parent/referenced rows are always inserted before children.
/// Any dangling self-reference whose target ID does not exist in the table is set to NULL with a
/// warning so migration does not abort with a foreign key violation.
fn toposort_self_ref_rows(
    table: &str,
    cols: &[String],
    rows: Vec<Vec<DbParam>>,
) -> Vec<Vec<DbParam>> {
    let Some(id_idx) = cols.iter().position(|c| c == "id") else {
        return rows;
    };
    let fk_indices = self_ref_fk_indices(table, cols);
    if fk_indices.is_empty() || rows.len() <= 1 {
        return rows;
    }

    let all_ids: HashSet<String> = rows
        .iter()
        .filter_map(|row| param_to_key(&row[id_idx]))
        .collect();

    let mut inserted_ids: HashSet<String> = HashSet::with_capacity(all_ids.len());
    let mut ordered: Vec<Vec<DbParam>> = Vec::with_capacity(rows.len());
    let mut remaining = rows;

    while !remaining.is_empty() {
        let mut ready = Vec::new();
        let mut pending = Vec::new();

        for row in remaining {
            let is_ready = fk_indices.iter().all(|&fk_idx| match param_to_key(&row[fk_idx]) {
                None => true,
                Some(ref_id) => inserted_ids.contains(&ref_id),
            });
            if is_ready {
                ready.push(row);
            } else {
                pending.push(row);
            }
        }

        if !ready.is_empty() {
            for row in ready {
                if let Some(id) = param_to_key(&row[id_idx]) {
                    inserted_ids.insert(id);
                }
                ordered.push(row);
            }
            remaining = pending;
        } else {
            // Break immediately if no row became ready: clear any remaining cyclic/orphan
            // self-references (e.g. parent_id, linked_asset_id) to NULL with a warning.
            for row in &mut pending {
                let row_id = param_to_key(&row[id_idx]).unwrap_or_else(|| "<unknown>".to_string());
                for &fk_idx in &fk_indices {
                    if let Some(ref_id) = param_to_key(&row[fk_idx]) {
                        let reason = if all_ids.contains(&ref_id) {
                            "cyclic"
                        } else {
                            "dangling"
                        };
                        eprintln!(
                            "warning: migrate_db: table '{table}' row '{row_id}' has {reason} {}='{ref_id}'; setting to NULL",
                            cols[fk_idx]
                        );
                        row[fk_idx] = DbParam::Null;
                    }
                }
            }
            ordered.extend(pending);
            break;
        }
    }

    ordered
}

fn count_unbalanced_transactions(conn: &mut DbConn) -> Result<i64> {
    if !table_exists(conn, "splits")? {
        return Ok(0);
    }
    let sql = "SELECT COUNT(*) FROM (SELECT transaction_id FROM splits GROUP BY transaction_id HAVING ABS(SUM(CAST(amount AS REAL))) > 0.005) AS bad";
    match conn.query_row_raw(sql, &[]) {
        Ok(row) => row.get_i64(0),
        Err(_) => Ok(0),
    }
}

/// Copies all MimirWell tables in canonical FK-safe order from `src` to `dst`,
/// verifying per-table row counts and double-entry zero-sum split invariants.
pub fn migrate_database(
    src: &mut DbConn,
    dst: &mut DbConn,
    opts: &MigrationOptions,
) -> Result<MigrationReport> {
    migrate_database_with_progress(src, dst, opts, |_| {})
}

/// Same as [`migrate_database`], invoking `on_progress` after each table is copied.
pub fn migrate_database_with_progress<F>(
    src: &mut DbConn,
    dst: &mut DbConn,
    opts: &MigrationOptions,
    mut on_progress: F,
) -> Result<MigrationReport>
where
    F: FnMut(MigrationProgress),
{
    // Pre-flight: refuse to overwrite a non-empty target unless explicitly forced.
    if !opts.force_overwrite && table_exists(dst, "accounts")? {
        let existing_accounts = count_rows(dst, "accounts")?;
        if existing_accounts > 0 {
            return Err(LedgerError::InvalidInput(format!(
                "Target database is not empty ({existing_accounts} accounts found). Pass force_overwrite=true to overwrite."
            )));
        }
    }

    // Bootstrap PostgreSQL schema if target is PostgreSQL.
    // When force_overwrite is enabled, drop all managed tables first so any stale
    // table definitions from an earlier build are cleanly replaced.
    if dst.is_postgres() {
        if opts.force_overwrite {
            for table in ALL_TABLES_FK_ORDER.iter().rev() {
                let drop_sql = format!("DROP TABLE IF EXISTS \"{table}\" CASCADE");
                dst.execute(&drop_sql, &[])?;
            }
        }
        crate::pg_schema::bootstrap_postgres_schema(dst)?;
    }

    let imbalance_count_source = count_unbalanced_transactions(src)?;

    // Determine the exact list of tables to migrate so progress indices are accurate.
    // Intersect source and target columns so obsolete legacy columns in older vaults
    // are skipped with a warning instead of aborting the migration.
    let mut active_tables: Vec<(&'static str, Vec<String>)> = Vec::new();
    for table in ALL_TABLES_FK_ORDER {
        let src_cols = src.table_columns(table)?;
        if src_cols.is_empty() {
            continue;
        }
        let dst_cols = dst.table_columns(table)?;
        if dst_cols.is_empty() {
            continue;
        }
        let dst_col_set: HashSet<String> = dst_cols.into_iter().collect();
        let mut common_cols = Vec::with_capacity(src_cols.len());
        for col in src_cols {
            if dst_col_set.contains(&col) {
                common_cols.push(col);
            } else {
                eprintln!(
                    "warning: migrate_db: skipping column '{col}' on table '{table}' (not present in target schema)"
                );
            }
        }
        if common_cols.is_empty() {
            continue;
        }
        active_tables.push((table, common_cols));
    }
    let total_tables = active_tables.len();
    let dst_is_postgres = dst.is_postgres();

    // Load and toposort source rows before opening the target write transaction.
    let mut table_payloads: Vec<(&'static str, Vec<String>, Vec<Vec<DbParam>>)> =
        Vec::with_capacity(total_tables);
    for (table, src_cols) in active_tables {
        let col_list = src_cols
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let select_sql = format!("SELECT {col_list} FROM \"{table}\"");
        let rows: Vec<Vec<DbParam>> = src.query_map(&select_sql, &[], |row| {
            Ok(row.values().iter().cloned().map(db_value_to_param).collect())
        })?;
        let rows = toposort_self_ref_rows(table, &src_cols, rows);
        table_payloads.push((table, src_cols, rows));
    }

    // Wrap all target writes (optional delete + batched multi-row inserts) in a single transaction.
    dst.transaction(|tx| {
        if opts.force_overwrite {
            for table in ALL_TABLES_FK_ORDER.iter().rev() {
                let del_sql = format!("DELETE FROM \"{table}\"");
                let _ = tx.execute(&del_sql, &[]);
            }
        }

        for (idx, (table, src_cols, rows)) in table_payloads.iter().enumerate() {
            let row_count = rows.len() as i64;
            if row_count > 0 {
                let col_list = src_cols
                    .iter()
                    .map(|c| format!("\"{c}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                let col_count = src_cols.len().max(1);
                // Stay well under PostgreSQL's 65,535 bind parameter limit per statement.
                let batch_size = (60_000 / col_count).clamp(1, 500);
                let row_placeholder = format!(
                    "({})",
                    src_cols.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
                );

                for chunk in rows.chunks(batch_size) {
                    let values_sql = std::iter::repeat(row_placeholder.as_str())
                        .take(chunk.len())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let insert_sql = if dst_is_postgres {
                        format!(
                            "INSERT INTO \"{table}\" ({col_list}) VALUES {values_sql} ON CONFLICT DO NOTHING"
                        )
                    } else {
                        format!(
                            "INSERT OR IGNORE INTO \"{table}\" ({col_list}) VALUES {values_sql}"
                        )
                    };

                    let mut params: Vec<DbParam> = Vec::with_capacity(chunk.len() * col_count);
                    for row in chunk {
                        params.extend(row.iter().cloned());
                    }
                    tx.execute(&insert_sql, &params)?;
                }
            }

            on_progress(MigrationProgress {
                table: (*table).to_string(),
                table_index: idx + 1,
                total_tables,
                rows_copied: row_count,
            });
        }
        Ok(())
    })?;

    // Reset PostgreSQL serial sequences outside the main transaction so non-serial TEXT `id`
    // columns cannot abort the bulk insert transaction.
    if dst_is_postgres {
        for (table, src_cols, rows) in &table_payloads {
            if !rows.is_empty() && src_cols.iter().any(|c| c == "id") {
                let seq_sql = format!(
                    "SELECT setval(pg_get_serial_sequence('{table}', 'id'), COALESCE((SELECT MAX(id) FROM \"{table}\"), 1), true)"
                );
                let _ = dst.execute_batch(&seq_sql);
            }
        }
        // Update planner statistics immediately after bulk load.
        let _ = dst.execute_batch("ANALYZE;");
    }

    let mut tables_copied = Vec::with_capacity(total_tables);
    let mut total_rows_copied: i64 = 0;
    for (table, _src_cols, rows) in &table_payloads {
        let source_rows = rows.len() as i64;
        let target_rows = count_rows(dst, table)?;
        total_rows_copied += target_rows;
        tables_copied.push(TableMigrationCount {
            table: (*table).to_string(),
            source_rows,
            target_rows,
        });
    }

    let imbalance_count_target = count_unbalanced_transactions(dst)?;
    let all_counts_match = tables_copied.iter().all(|t| t.source_rows == t.target_rows);
    let verified = all_counts_match && imbalance_count_source == imbalance_count_target;

    if !verified {
        return Err(LedgerError::InvalidInput(format!(
            "Post-migration verification failed (counts_match={all_counts_match}, src_imbalances={imbalance_count_source}, dst_imbalances={imbalance_count_target})"
        )));
    }

    Ok(MigrationReport {
        tables_copied,
        total_rows_copied,
        source_backup_path: None,
        imbalance_count_source,
        imbalance_count_target,
        verified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;

    #[test]
    fn sqlite_to_sqlite_migration_preserves_rows_and_invariants() {
        let src_db = Database::open_in_memory().expect("open src");
        let dst_db = Database::open_in_memory().expect("open dst");

        src_db
            .conn
            .execute_batch(
                "PRAGMA foreign_keys = OFF;
                 INSERT INTO accounts (id, parent_id, name, account_type) VALUES ('acct_a_child', 'acct_z_parent', 'Child Checking', 'Asset');
                 INSERT INTO accounts (id, parent_id, name, account_type) VALUES ('acct_z_parent', NULL, 'Parent Banking', 'Asset');
                 PRAGMA foreign_keys = ON;",
            )
            .expect("insert parent/child accounts");
        src_db
            .conn
            .execute(
                "INSERT INTO meta (key, value) VALUES ('crypto_v2_test', 'sealed_blob_v2')",
                [],
            )
            .expect("insert meta");
        for conn in [&src_db.conn, &dst_db.conn] {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS holding_tx_sync (holding_id TEXT NOT NULL, tx_id TEXT NOT NULL, PRIMARY KEY (holding_id, tx_id));",
            )
            .expect("create holding_tx_sync");
        }
        src_db
            .conn
            .execute(
                "INSERT INTO holding_tx_sync (holding_id, tx_id) VALUES ('h1', 't1')",
                [],
            )
            .expect("insert holding_tx_sync");

        let mut src_conn = src_db.conn;
        let mut dst_conn = dst_db.conn;

        let report = migrate_database(&mut src_conn, &mut dst_conn, &MigrationOptions::default())
            .expect("migrate sqlite to sqlite");
        assert!(report.verified);
        assert_eq!(report.imbalance_count_source, 0);
        assert_eq!(report.imbalance_count_target, 0);
        assert!(report.total_rows_copied >= 2);

        let meta_val = dst_conn
            .query_row_raw(
                "SELECT value FROM meta WHERE key = ?",
                &[DbParam::Text("crypto_v2_test".to_string())],
            )
            .expect("read meta")
            .get_string(0)
            .expect("meta string");
        assert_eq!(meta_val, "sealed_blob_v2");

        let sync_count = count_rows(&mut dst_conn, "holding_tx_sync").expect("count sync");
        assert_eq!(sync_count, 1);

        let child_parent = dst_conn
            .query_row_raw(
                "SELECT parent_id FROM accounts WHERE id = ?",
                &[DbParam::Text("acct_a_child".to_string())],
            )
            .expect("read child account")
            .get_string(0)
            .expect("parent_id string");
        assert_eq!(child_parent, "acct_z_parent");
    }

    fn parse_test_pg_url(url: &str) -> (crate::backend::BackendConfig, String) {
        let stripped = url
            .strip_prefix("postgresql://")
            .or_else(|| url.strip_prefix("postgres://"))
            .expect("MIMIRWELL_TEST_PG_URL must start with postgresql:// or postgres://");

        let (authority_and_path, query) = match stripped.split_once('?') {
            Some((a, q)) => (a, q),
            None => (stripped, ""),
        };

        let (authority, path) = authority_and_path
            .split_once('/')
            .expect("MIMIRWELL_TEST_PG_URL must include /<database>");
        let database = path.to_string();

        let (creds, hostport) = authority
            .rsplit_once('@')
            .expect("MIMIRWELL_TEST_PG_URL must include user:pass@host:port");
        let (username, password) = match creds.split_once(':') {
            Some((u, p)) => (u.to_string(), p.to_string()),
            None => (creds.to_string(), String::new()),
        };

        let (host, port) = match hostport.rsplit_once(':') {
            Some((h, p)) => (
                h.to_string(),
                p.parse::<u16>().expect("Invalid port in MIMIRWELL_TEST_PG_URL"),
            ),
            None => (hostport.to_string(), 5432),
        };

        let mut tls_mode = crate::backend::TlsMode::VerifyFull;
        let mut ca_cert_path: Option<PathBuf> = None;

        for pair in query.split('&').filter(|s| !s.is_empty()) {
            if let Some((k, v)) = pair.split_once('=') {
                match k {
                    "sslmode" => {
                        tls_mode = match v {
                            "disable" | "prefer" => crate::backend::TlsMode::Disable,
                            "require" => crate::backend::TlsMode::Require,
                            "verify-ca" => crate::backend::TlsMode::VerifyCa,
                            _ => crate::backend::TlsMode::VerifyFull,
                        };
                    }
                    "sslrootcert" => {
                        if v != "system" && !v.is_empty() {
                            ca_cert_path = Some(PathBuf::from(v));
                        }
                    }
                    _ => {}
                }
            }
        }

        let cfg = crate::backend::BackendConfig::Postgres {
            host,
            port,
            database,
            username,
            tls_mode,
            ca_cert_path,
            connect_timeout_secs: 15,
        };
        (cfg, password)
    }

    #[test]
    #[ignore = "Requires live PostgreSQL 16+ via MIMIRWELL_TEST_PG_URL"]
    fn test_roundtrip_sqlite_postgres_sqlite() {
        let pg_url = std::env::var("MIMIRWELL_TEST_PG_URL")
            .expect("Set MIMIRWELL_TEST_PG_URL to run live PostgreSQL round-trip test");
        let (pg_cfg, pg_password) = parse_test_pg_url(&pg_url);

        let src_path = std::env::temp_dir().join(format!(
            "mimirwell_rt_src_{}.db",
            uuid::Uuid::new_v4()
        ));
        let dst_path = std::env::temp_dir().join(format!(
            "mimirwell_rt_dst_{}.db",
            uuid::Uuid::new_v4()
        ));

        let src_db = Database::open(&src_path).expect("open temp src sqlite");

        // Seed accounts, double-entry transaction + splits, holding, holding_tx_sync, crypto_v2 secret, and a property row.
        src_db
            .conn
            .execute_batch(
                "PRAGMA foreign_keys = OFF;
                 INSERT INTO accounts (id, parent_id, name, account_type) VALUES ('acct_a_child', 'acct_z_parent', 'Child Checking', 'Asset');
                 INSERT INTO accounts (id, parent_id, name, account_type) VALUES ('acct_z_parent', NULL, 'Parent Banking', 'Asset');
                 PRAGMA foreign_keys = ON;
                 INSERT INTO accounts (id, name, account_type) VALUES ('acct_chk', 'Test Checking', 'Asset');
                 INSERT INTO accounts (id, name, account_type) VALUES ('acct_inc', 'Test Income', 'Income');
                 INSERT INTO transactions (id, date, description) VALUES ('tx_1', '2026-01-15', 'Paycheck');
                 INSERT INTO splits (id, transaction_id, account_id, amount) VALUES ('sp_1', 'tx_1', 'acct_chk', '1250.50');
                 INSERT INTO splits (id, transaction_id, account_id, amount) VALUES ('sp_2', 'tx_1', 'acct_inc', '-1250.50');
                 INSERT INTO holdings (id, account_id, ticker, shares, cost_basis, current_price) VALUES ('h_1', 'acct_chk', 'VTI', '12.5000', '2500.00', '250.00');
                 CREATE TABLE IF NOT EXISTS holding_tx_sync (holding_id TEXT NOT NULL, tx_id TEXT NOT NULL, PRIMARY KEY (holding_id, tx_id));
                 INSERT INTO holding_tx_sync (holding_id, tx_id) VALUES ('h_1', 'tx_1');",
            )
            .expect("seed core rows");

        let _ = src_db.conn.execute(
            "INSERT INTO properties (id, name, address) VALUES ('prop_1', 'Test Duplex', '100 Main St')",
            [],
        );

        let secret_key = crate::crypto_v2::generate_random_key_32().expect("generate key");
        let plaintext = "rt-vault-secret-2026";
        let sealed = crate::crypto_v2::seal_secret_v2(&secret_key, plaintext).expect("seal secret");
        src_db
            .conn
            .execute(
                "INSERT OR REPLACE INTO meta (key, value) VALUES ('crypto_v2_rt_test', ?1)",
                crate::db_conn::params![sealed],
            )
            .expect("insert sealed secret");

        let mut src_conn = src_db.conn;
        let pg_raw = crate::db_conn::PgConnection::connect(pg_cfg, pg_password)
            .expect("connect live postgres");
        let mut pg_conn = DbConn::Postgres(Box::new(pg_raw));

        // SQLite -> PostgreSQL
        let to_pg = migrate_database(
            &mut src_conn,
            &mut pg_conn,
            &MigrationOptions {
                force_overwrite: true,
                backup_dir: None,
            },
        )
        .expect("migrate sqlite -> postgres");
        assert!(to_pg.verified);
        assert_eq!(to_pg.imbalance_count_source, 0);
        assert_eq!(to_pg.imbalance_count_target, 0);

        // Verify PostgreSQL row counts and balance sum match SQLite
        let pg_chk_bal: f64 = pg_conn
            .query_row_raw(
                "SELECT COALESCE(SUM(CAST(amount AS DOUBLE PRECISION)), 0) FROM splits WHERE account_id = ?",
                &[DbParam::Text("acct_chk".to_string())],
            )
            .expect("pg checking balance")
            .get_f64(0)
            .expect("pg bal f64");
        assert!((pg_chk_bal - 1250.50).abs() < 1e-6);

        let pg_shares: f64 = pg_conn
            .query_row_raw(
                "SELECT CAST(shares AS DOUBLE PRECISION) FROM holdings WHERE id = ?",
                &[DbParam::Text("h_1".to_string())],
            )
            .expect("pg holding shares")
            .get_f64(0)
            .expect("pg shares f64");
        assert!((pg_shares - 12.5).abs() < 1e-6);

        // PostgreSQL -> fresh SQLite
        let dst_db = Database::open(&dst_path).expect("open temp dst sqlite");
        dst_db
            .conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS holding_tx_sync (holding_id TEXT NOT NULL, tx_id TEXT NOT NULL, PRIMARY KEY (holding_id, tx_id));",
            )
            .expect("create dst holding_tx_sync");
        let mut dst_conn = dst_db.conn;

        let to_sqlite = migrate_database(
            &mut pg_conn,
            &mut dst_conn,
            &MigrationOptions {
                force_overwrite: true,
                backup_dir: None,
            },
        )
        .expect("migrate postgres -> sqlite");
        assert!(to_sqlite.verified);
        assert_eq!(to_sqlite.imbalance_count_source, 0);
        assert_eq!(to_sqlite.imbalance_count_target, 0);

        // Verify per-table row counts match between src and dst
        for t in &to_pg.tables_copied {
            let src_n = count_rows(&mut src_conn, &t.table).unwrap_or(0);
            let dst_n = count_rows(&mut dst_conn, &t.table).unwrap_or(0);
            assert_eq!(src_n, dst_n, "row count mismatch for table {}", t.table);
        }

        // Verify checking balance, holding shares, and crypto_v2 decryption after round-trip
        let dst_chk_bal = dst_conn
            .query_row_raw(
                "SELECT COALESCE(SUM(CAST(amount AS REAL)), 0) FROM splits WHERE account_id = ?",
                &[DbParam::Text("acct_chk".to_string())],
            )
            .expect("dst checking balance")
            .get_f64(0)
            .expect("dst bal f64");
        assert!((dst_chk_bal - 1250.50).abs() < 1e-6);

        let dst_shares = dst_conn
            .query_row_raw(
                "SELECT CAST(shares AS REAL) FROM holdings WHERE id = ?",
                &[DbParam::Text("h_1".to_string())],
            )
            .expect("dst shares")
            .get_f64(0)
            .expect("dst shares f64");
        assert!((dst_shares - 12.5).abs() < 1e-6);

        let dst_sealed = dst_conn
            .query_row_raw(
                "SELECT value FROM meta WHERE key = ?",
                &[DbParam::Text("crypto_v2_rt_test".to_string())],
            )
            .expect("dst sealed secret")
            .get_string(0)
            .expect("dst sealed string");
        let decrypted = crate::crypto_v2::unseal_secret_v2(&secret_key, &dst_sealed)
            .expect("decrypt round-tripped crypto_v2 secret");
        assert_eq!(decrypted, plaintext);

        let _ = std::fs::remove_file(&src_path);
        let _ = std::fs::remove_file(&dst_path);
    }
}
