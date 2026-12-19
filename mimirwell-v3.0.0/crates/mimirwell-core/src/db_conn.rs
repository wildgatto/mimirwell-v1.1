use crate::backend::{BackendConfig, TlsMode};
use crate::error::{LedgerError, Result};
use native_tls::{Certificate, TlsConnector};
use postgres::config::SslMode;
use postgres::types::ToSql;
use postgres::{Client, Config as PgConfig, Row as PgRow};
use postgres_native_tls::MakeTlsConnector;
use rusqlite::types::{ToSql as RusqliteToSql, Value as SqliteValue, ValueRef as SqliteValueRef};
use rusqlite::Connection;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Unified parameter value supported across SQLite and PostgreSQL.
#[derive(Debug, Clone, PartialEq)]
pub enum DbParam {
    Null,
    Int(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl From<i64> for DbParam {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}

impl From<i32> for DbParam {
    fn from(v: i32) -> Self {
        Self::Int(i64::from(v))
    }
}

impl From<bool> for DbParam {
    fn from(v: bool) -> Self {
        Self::Int(if v { 1 } else { 0 })
    }
}

impl From<f64> for DbParam {
    fn from(v: f64) -> Self {
        Self::Float(v)
    }
}

impl From<String> for DbParam {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}

impl From<&str> for DbParam {
    fn from(v: &str) -> Self {
        Self::Text(v.to_string())
    }
}

impl From<Vec<u8>> for DbParam {
    fn from(v: Vec<u8>) -> Self {
        Self::Blob(v)
    }
}

impl<T: Into<DbParam>> From<Option<T>> for DbParam {
    fn from(v: Option<T>) -> Self {
        match v {
            Some(inner) => inner.into(),
            None => Self::Null,
        }
    }
}

impl DbParam {
    fn to_sqlite_value(&self) -> SqliteValue {
        match self {
            DbParam::Null => SqliteValue::Null,
            DbParam::Int(v) => SqliteValue::Integer(*v),
            DbParam::Float(v) => SqliteValue::Real(*v),
            DbParam::Text(v) => SqliteValue::Text(v.clone()),
            DbParam::Blob(v) => SqliteValue::Blob(v.clone()),
        }
    }
}

/// Owned, backend-neutral row value.
#[derive(Debug, Clone, PartialEq)]
pub enum DbValue {
    Null,
    Int(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
}

/// Backend-neutral materialized row returned by `DbConn` query helpers.
#[derive(Debug, Clone)]
pub struct DbRow {
    columns: Vec<String>,
    index_by_name: HashMap<String, usize>,
    values: Vec<DbValue>,
}

impl DbRow {
    pub fn from_sqlite(row: &rusqlite::Row<'_>) -> Result<Self> {
        let col_count = row.as_ref().column_count();
        let mut columns = Vec::with_capacity(col_count);
        let mut index_by_name = HashMap::with_capacity(col_count);
        let mut values = Vec::with_capacity(col_count);

        for i in 0..col_count {
            let name = row.as_ref().column_name(i).unwrap_or("").to_string();
            index_by_name.insert(name.clone(), i);
            columns.push(name);
            let val = match row.get_ref(i)? {
                SqliteValueRef::Null => DbValue::Null,
                SqliteValueRef::Integer(v) => DbValue::Int(v),
                SqliteValueRef::Real(v) => DbValue::Float(v),
                SqliteValueRef::Text(bytes) => {
                    DbValue::Text(String::from_utf8_lossy(bytes).into_owned())
                }
                SqliteValueRef::Blob(bytes) => DbValue::Blob(bytes.to_vec()),
            };
            values.push(val);
        }

        Ok(Self {
            columns,
            index_by_name,
            values,
        })
    }

    pub fn from_postgres(row: &PgRow) -> Self {
        let cols = row.columns();
        let mut columns = Vec::with_capacity(cols.len());
        let mut index_by_name = HashMap::with_capacity(cols.len());
        let mut values = Vec::with_capacity(cols.len());

        for (i, col) in cols.iter().enumerate() {
            let name = col.name().to_string();
            index_by_name.insert(name.clone(), i);
            columns.push(name);

            let val = match col.type_().name() {
                "bool" => row
                    .try_get::<_, Option<bool>>(i)
                    .ok()
                    .flatten()
                    .map(|b| DbValue::Int(if b { 1 } else { 0 }))
                    .unwrap_or(DbValue::Null),
                "int2" => row
                    .try_get::<_, Option<i16>>(i)
                    .ok()
                    .flatten()
                    .map(|v| DbValue::Int(i64::from(v)))
                    .unwrap_or(DbValue::Null),
                "int4" => row
                    .try_get::<_, Option<i32>>(i)
                    .ok()
                    .flatten()
                    .map(|v| DbValue::Int(i64::from(v)))
                    .unwrap_or(DbValue::Null),
                "int8" => row
                    .try_get::<_, Option<i64>>(i)
                    .ok()
                    .flatten()
                    .map(DbValue::Int)
                    .unwrap_or(DbValue::Null),
                "float4" => row
                    .try_get::<_, Option<f32>>(i)
                    .ok()
                    .flatten()
                    .map(|v| DbValue::Float(f64::from(v)))
                    .unwrap_or(DbValue::Null),
                "float8" => row
                    .try_get::<_, Option<f64>>(i)
                    .ok()
                    .flatten()
                    .map(DbValue::Float)
                    .unwrap_or(DbValue::Null),
                "bytea" => row
                    .try_get::<_, Option<Vec<u8>>>(i)
                    .ok()
                    .flatten()
                    .map(DbValue::Blob)
                    .unwrap_or(DbValue::Null),
                _ => row
                    .try_get::<_, Option<String>>(i)
                    .ok()
                    .flatten()
                    .map(DbValue::Text)
                    .unwrap_or(DbValue::Null),
            };
            values.push(val);
        }

        Self {
            columns,
            index_by_name,
            values,
        }
    }

    pub fn column_names(&self) -> &[String] {
        &self.columns
    }

    pub fn values(&self) -> &[DbValue] {
        &self.values
    }

    pub fn get_value(&self, idx: usize) -> Result<&DbValue> {
        self.values
            .get(idx)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Column index {idx} out of bounds")))
    }

    pub fn get_by_name(&self, name: &str) -> Result<&DbValue> {
        let idx = *self
            .index_by_name
            .get(name)
            .ok_or_else(|| LedgerError::InvalidInput(format!("Column '{name}' not found")))?;
        self.get_value(idx)
    }

    pub fn get_i64(&self, idx: usize) -> Result<i64> {
        match self.get_value(idx)? {
            DbValue::Int(v) => Ok(*v),
            DbValue::Text(s) => s
                .parse::<i64>()
                .map_err(|e| LedgerError::InvalidInput(format!("Invalid i64 in column {idx}: {e}"))),
            other => Err(LedgerError::InvalidInput(format!(
                "Expected integer in column {idx}, got {other:?}"
            ))),
        }
    }

    pub fn get_f64(&self, idx: usize) -> Result<f64> {
        match self.get_value(idx)? {
            DbValue::Float(v) => Ok(*v),
            DbValue::Int(v) => Ok(*v as f64),
            DbValue::Text(s) => s
                .parse::<f64>()
                .map_err(|e| LedgerError::InvalidInput(format!("Invalid f64 in column {idx}: {e}"))),
            other => Err(LedgerError::InvalidInput(format!(
                "Expected float in column {idx}, got {other:?}"
            ))),
        }
    }

    pub fn get_string(&self, idx: usize) -> Result<String> {
        match self.get_value(idx)? {
            DbValue::Text(s) => Ok(s.clone()),
            DbValue::Int(v) => Ok(v.to_string()),
            DbValue::Float(v) => Ok(v.to_string()),
            other => Err(LedgerError::InvalidInput(format!(
                "Expected text in column {idx}, got {other:?}"
            ))),
        }
    }

    pub fn get_opt_string(&self, idx: usize) -> Result<Option<String>> {
        match self.get_value(idx)? {
            DbValue::Null => Ok(None),
            _ => Ok(Some(self.get_string(idx)?)),
        }
    }

    pub fn get_opt_i64(&self, idx: usize) -> Result<Option<i64>> {
        match self.get_value(idx)? {
            DbValue::Null => Ok(None),
            _ => Ok(Some(self.get_i64(idx)?)),
        }
    }

    pub fn get_blob(&self, idx: usize) -> Result<Vec<u8>> {
        match self.get_value(idx)? {
            DbValue::Blob(b) => Ok(b.clone()),
            other => Err(LedgerError::InvalidInput(format!(
                "Expected blob in column {idx}, got {other:?}"
            ))),
        }
    }
}

/// Reconnectable PostgreSQL client holding its `BackendConfig` and in-memory secret
/// so HA failovers (e.g., Patroni/VIP switchover) can reconnect transparently.
pub struct PgConnection {
    config: BackendConfig,
    password: String,
    client: Client,
    in_transaction: bool,
    pub last_reconnect_at: Option<Instant>,
}

impl PgConnection {
    pub fn connect(config: BackendConfig, password: String) -> Result<Self> {
        let client = open_pg_client(&config, &password)?;
        Ok(Self {
            config,
            password,
            client,
            in_transaction: false,
            last_reconnect_at: None,
        })
    }

    pub fn config(&self) -> &BackendConfig {
        &self.config
    }

    pub fn is_in_transaction(&self) -> bool {
        self.in_transaction
    }

    /// Reconnects with bounded exponential backoff (3 attempts: 100ms, 300ms, 700ms).
    pub fn reconnect_with_backoff(&mut self) -> Result<()> {
        let delays_ms = [100_u64, 300, 700];
        let mut last_err = None;
        for delay in delays_ms {
            match open_pg_client(&self.config, &self.password) {
                Ok(client) => {
                    self.client = client;
                    self.in_transaction = false;
                    self.last_reconnect_at = Some(Instant::now());
                    return Ok(());
                }
                Err(e) => {
                    last_err = Some(e);
                    std::thread::sleep(Duration::from_millis(delay));
                }
            }
        }
        Err(last_err.unwrap_or_else(|| {
            LedgerError::Postgres("Failed to reconnect to PostgreSQL".to_string())
        }))
    }

    pub fn client_mut(&mut self) -> &mut Client {
        &mut self.client
    }
}

fn open_pg_client(config: &BackendConfig, password: &str) -> Result<Client> {
    let BackendConfig::Postgres {
        host,
        port,
        database,
        username,
        tls_mode,
        ca_cert_path,
        connect_timeout_secs,
    } = config
    else {
        return Err(LedgerError::InvalidInput(
            "Expected Postgres BackendConfig".to_string(),
        ));
    };

    let mut tls_builder = TlsConnector::builder();
    if let Some(ca_path) = ca_cert_path {
        let pem_bytes = std::fs::read(ca_path)?;
        let cert = Certificate::from_pem(&pem_bytes).map_err(|e| {
            LedgerError::InvalidInput(format!(
                "Invalid PEM CA certificate {}: {e}",
                ca_path.display()
            ))
        })?;
        tls_builder.add_root_certificate(cert);
    }

    match tls_mode {
        TlsMode::VerifyFull => {}
        TlsMode::VerifyCa => {
            tls_builder.danger_accept_invalid_hostnames(true);
        }
        TlsMode::Require => {
            tls_builder.danger_accept_invalid_certs(true);
            tls_builder.danger_accept_invalid_hostnames(true);
        }
    }

    let connector = tls_builder
        .build()
        .map_err(|e| LedgerError::Postgres(format!("TLS init failed: {e}")))?;
    let tls = MakeTlsConnector::new(connector);

    let mut pg_config = PgConfig::new();
    pg_config
        .host(host)
        .port(*port)
        .dbname(database)
        .user(username)
        .password(password)
        .connect_timeout(Duration::from_secs(*connect_timeout_secs))
        .ssl_mode(SslMode::Require)
        .application_name("mimirwell");

    pg_config
        .connect(tls)
        .map_err(|e| LedgerError::Postgres(format!("PostgreSQL connection failed: {}", format_pg_error(&e))))
}

/// Formats a `postgres::Error` with its server SQLSTATE, message, and optional diagnostic fields.
/// Falls back to `{e:?}` when the error did not originate from a PostgreSQL server response.
pub fn format_pg_error(e: &postgres::Error) -> String {
    if let Some(db_err) = e.as_db_error() {
        let mut parts = vec![format!(
            "SQLSTATE {}: {}",
            db_err.code().code(),
            db_err.message()
        )];
        if let Some(detail) = db_err.detail() {
            parts.push(format!("detail={detail}"));
        }
        if let Some(hint) = db_err.hint() {
            parts.push(format!("hint={hint}"));
        }
        if let Some(position) = db_err.position() {
            parts.push(format!("position={position:?}"));
        }
        if let Some(table) = db_err.table() {
            parts.push(format!("table={table}"));
        }
        if let Some(column) = db_err.column() {
            parts.push(format!("column={column}"));
        }
        if let Some(constraint) = db_err.constraint() {
            parts.push(format!("constraint={constraint}"));
        }
        parts.join(" | ")
    } else {
        format!("{e:?}")
    }
}

/// Returns true if the `postgres::Error` indicates a closed/broken socket or read-only failover state.
pub fn is_retryable_pg_error(err: &postgres::Error) -> bool {
    if err.is_closed() {
        return true;
    }
    if let Some(db_err) = err.as_db_error() {
        let code = db_err.code().code();
        // 25006 = read_only_sql_transaction (Patroni switchover / standby)
        // 57P01 = admin_shutdown, 57P02 = crash_shutdown, 57P03 = cannot_connect_now
        // 08000 / 08003 / 08006 = connection exception
        return matches!(
            code,
            "25006" | "57P01" | "57P02" | "57P03" | "08000" | "08003" | "08006"
        );
    }
    false
}

/// Synchronous, backend-neutral database connection enum.
pub enum DbConn {
    Sqlite(Connection),
    Postgres(Box<PgConnection>),
}

impl DbConn {
    pub fn is_sqlite(&self) -> bool {
        matches!(self, Self::Sqlite(_))
    }

    pub fn is_postgres(&self) -> bool {
        matches!(self, Self::Postgres(_))
    }

    pub fn as_sqlite(&self) -> Result<&Connection> {
        match self {
            Self::Sqlite(conn) => Ok(conn),
            Self::Postgres(_) => Err(LedgerError::InvalidInput(
                "Operation requires a SQLite connection".to_string(),
            )),
        }
    }

    pub fn as_sqlite_mut(&mut self) -> Result<&mut Connection> {
        match self {
            Self::Sqlite(conn) => Ok(conn),
            Self::Postgres(_) => Err(LedgerError::InvalidInput(
                "Operation requires a SQLite connection".to_string(),
            )),
        }
    }

    pub fn execute(&mut self, sql: &str, params: &[DbParam]) -> Result<usize> {
        match self {
            Self::Sqlite(conn) => {
                let values: Vec<SqliteValue> = params.iter().map(DbParam::to_sqlite_value).collect();
                let refs: Vec<&dyn RusqliteToSql> =
                    values.iter().map(|v| v as &dyn RusqliteToSql).collect();
                Ok(conn.execute(sql, refs.as_slice())?)
            }
            Self::Postgres(pg) => {
                let pg_sql = translate_placeholders_to_pg(sql);
                let result = exec_pg_params(&mut pg.client, &pg_sql, params);
                match result {
                    Ok(n) => Ok(n),
                    Err(e) if is_retryable_pg_error(&e) => {
                        if pg.in_transaction {
                            pg.in_transaction = false;
                            let _ = pg.reconnect_with_backoff();
                            return Err(LedgerError::Postgres(
                                "Connection lost during active transaction (failover detected). Reconnected; please retry.".to_string(),
                            ));
                        }
                        pg.reconnect_with_backoff()?;
                        exec_pg_params(&mut pg.client, &pg_sql, params)
                            .map_err(|e2| LedgerError::Postgres(format!("PostgreSQL execute failed after reconnect: {}", format_pg_error(&e2))))
                    }
                    Err(e) => Err(LedgerError::Postgres(format!("PostgreSQL execute failed: {}", format_pg_error(&e)))),
                }
            }
        }
    }

    pub fn execute_batch(&mut self, sql: &str) -> Result<()> {
        match self {
            Self::Sqlite(conn) => {
                conn.execute_batch(sql)?;
                Ok(())
            }
            Self::Postgres(pg) => match pg.client.batch_execute(sql) {
                Ok(()) => Ok(()),
                Err(e) if is_retryable_pg_error(&e) && !pg.in_transaction => {
                    pg.reconnect_with_backoff()?;
                    pg.client
                        .batch_execute(sql)
                        .map_err(|e2| LedgerError::Postgres(format!("PostgreSQL batch failed after reconnect: {}", format_pg_error(&e2))))
                }
                Err(e) => Err(LedgerError::Postgres(format!("PostgreSQL batch failed: {}", format_pg_error(&e)))),
            },
        }
    }

    pub fn query_row(&mut self, sql: &str, params: &[DbParam]) -> Result<DbRow> {
        let mut rows = self.query_map(sql, params, Ok)?;
        rows.pop().ok_or_else(|| {
            LedgerError::Database(rusqlite::Error::QueryReturnedNoRows)
        })
    }

    pub fn query_map<T, F>(&mut self, sql: &str, params: &[DbParam], mut f: F) -> Result<Vec<T>>
    where
        F: FnMut(DbRow) -> Result<T>,
    {
        match self {
            Self::Sqlite(conn) => {
                let values: Vec<SqliteValue> = params.iter().map(DbParam::to_sqlite_value).collect();
                let refs: Vec<&dyn RusqliteToSql> =
                    values.iter().map(|v| v as &dyn RusqliteToSql).collect();
                let mut stmt = conn.prepare(sql)?;
                let mut rows = stmt.query(refs.as_slice())?;
                let mut out = Vec::new();
                while let Some(row) = rows.next()? {
                    out.push(f(DbRow::from_sqlite(row)?)?);
                }
                Ok(out)
            }
            Self::Postgres(pg) => {
                let pg_sql = translate_placeholders_to_pg(sql);
                let pg_rows = match query_pg_params(&mut pg.client, &pg_sql, params) {
                    Ok(r) => r,
                    Err(e) if is_retryable_pg_error(&e) => {
                        if pg.in_transaction {
                            pg.in_transaction = false;
                            let _ = pg.reconnect_with_backoff();
                            return Err(LedgerError::Postgres(
                                "Connection lost during active transaction (failover detected). Reconnected; please retry.".to_string(),
                            ));
                        }
                        pg.reconnect_with_backoff()?;
                        query_pg_params(&mut pg.client, &pg_sql, params)
                            .map_err(|e2| LedgerError::Postgres(format!("PostgreSQL query failed after reconnect: {}", format_pg_error(&e2))))?
                    }
                    Err(e) => return Err(LedgerError::Postgres(format!("PostgreSQL query failed: {}", format_pg_error(&e)))),
                };
                let mut out = Vec::with_capacity(pg_rows.len());
                for row in &pg_rows {
                    out.push(f(DbRow::from_postgres(row))?);
                }
                Ok(out)
            }
        }
    }

    pub fn transaction<T, F>(&mut self, f: F) -> Result<T>
    where
        F: FnOnce(&mut DbConn) -> Result<T>,
    {
        match self {
            Self::Sqlite(_) => {
                self.execute_batch("BEGIN")?;
            }
            Self::Postgres(pg) => {
                pg.client
                    .batch_execute("BEGIN")
                    .map_err(|e| LedgerError::Postgres(format!("BEGIN failed: {}", format_pg_error(&e))))?;
                pg.in_transaction = true;
            }
        }
        match f(self) {
            Ok(val) => {
                match self {
                    Self::Sqlite(_) => self.execute_batch("COMMIT")?,
                    Self::Postgres(pg) => {
                        pg.client
                            .batch_execute("COMMIT")
                            .map_err(|e| LedgerError::Postgres(format!("COMMIT failed: {}", format_pg_error(&e))))?;
                        pg.in_transaction = false;
                    }
                }
                Ok(val)
            }
            Err(e) => {
                match self {
                    Self::Sqlite(_) => {
                        let _ = self.execute_batch("ROLLBACK");
                    }
                    Self::Postgres(pg) => {
                        let _ = pg.client.batch_execute("ROLLBACK");
                        pg.in_transaction = false;
                    }
                }
                Err(e)
            }
        }
    }

    /// Dialect helper: returns column names for a given table.
    pub fn table_columns(&mut self, table: &str) -> Result<Vec<String>> {
        if self.is_sqlite() {
            let sql = format!("PRAGMA table_info(\"{}\")", table.replace('"', "\"\""));
            self.query_map(&sql, &[], |row| row.get_string(1))
        } else {
            self.query_map(
                "SELECT column_name FROM information_schema.columns WHERE table_schema = 'public' AND table_name = ? ORDER BY ordinal_position",
                &[DbParam::Text(table.to_string())],
                |row| row.get_string(0),
            )
        }
    }

    pub fn now_sql(&self) -> &'static str {
        if self.is_postgres() {
            "CURRENT_TIMESTAMP"
        } else {
            "datetime('now')"
        }
    }

    pub fn insert_or_ignore_sql(&self, table: &str, cols: &[&str], placeholders: &str) -> String {
        let col_list = cols.join(", ");
        if self.is_postgres() {
            format!("INSERT INTO {table} ({col_list}) VALUES ({placeholders}) ON CONFLICT DO NOTHING")
        } else {
            format!("INSERT OR IGNORE INTO {table} ({col_list}) VALUES ({placeholders})")
        }
    }

    pub fn insert_or_replace_sql(
        &self,
        table: &str,
        cols: &[&str],
        conflict_cols: &[&str],
        placeholders: &str,
    ) -> String {
        let col_list = cols.join(", ");
        if self.is_postgres() {
            let conflict = conflict_cols.join(", ");
            let updates: Vec<String> = cols
                .iter()
                .filter(|c| !conflict_cols.contains(c))
                .map(|c| format!("{c} = EXCLUDED.{c}"))
                .collect();
            if updates.is_empty() {
                format!("INSERT INTO {table} ({col_list}) VALUES ({placeholders}) ON CONFLICT ({conflict}) DO NOTHING")
            } else {
                format!(
                    "INSERT INTO {table} ({col_list}) VALUES ({placeholders}) ON CONFLICT ({conflict}) DO UPDATE SET {}",
                    updates.join(", ")
                )
            }
        } else {
            format!("INSERT OR REPLACE INTO {table} ({col_list}) VALUES ({placeholders})")
        }
    }

    pub fn last_insert_rowid_sql(&self) -> &'static str {
        if self.is_postgres() {
            "RETURNING id"
        } else {
            "last_insert_rowid()"
        }
    }
}

fn build_pg_boxed_params(params: &[DbParam]) -> Vec<Box<dyn ToSql + Sync>> {
    params
        .iter()
        .map(|p| -> Box<dyn ToSql + Sync> {
            match p {
                DbParam::Null => Box::new(Option::<String>::None),
                DbParam::Int(v) => Box::new(*v),
                DbParam::Float(v) => Box::new(*v),
                DbParam::Text(v) => Box::new(v.clone()),
                DbParam::Blob(v) => Box::new(v.clone()),
            }
        })
        .collect()
}

fn exec_pg_params(
    client: &mut Client,
    sql: &str,
    params: &[DbParam],
) -> std::result::Result<usize, postgres::Error> {
    let boxed = build_pg_boxed_params(params);
    let refs: Vec<&(dyn ToSql + Sync)> = boxed.iter().map(|b| b.as_ref()).collect();
    client.execute(sql, refs.as_slice()).map(|n| n as usize)
}

fn query_pg_params(
    client: &mut Client,
    sql: &str,
    params: &[DbParam],
) -> std::result::Result<Vec<PgRow>, postgres::Error> {
    let boxed = build_pg_boxed_params(params);
    let refs: Vec<&(dyn ToSql + Sync)> = boxed.iter().map(|b| b.as_ref()).collect();
    client.query(sql, refs.as_slice())
}

/// Safely translates SQLite `?` and `?N` placeholders into PostgreSQL `$N` placeholders.
/// Skips single-quoted string literals (handling `''` escapes), double-quoted identifiers,
/// `--` single-line comments, and `/* ... */` block comments.
pub fn translate_placeholders_to_pg(sql: &str) -> String {
    let bytes = sql.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + 16);
    let mut i = 0;
    let mut next_param: usize = 1;

    while i < len {
        let ch = bytes[i] as char;

        // Single-quoted string literal
        if ch == '\'' {
            out.push(ch);
            i += 1;
            while i < len {
                let c = bytes[i] as char;
                out.push(c);
                i += 1;
                if c == '\'' {
                    if i < len && bytes[i] as char == '\'' {
                        // Escaped single quote ''
                        out.push('\'');
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
            continue;
        }

        // Double-quoted identifier
        if ch == '"' {
            out.push(ch);
            i += 1;
            while i < len {
                let c = bytes[i] as char;
                out.push(c);
                i += 1;
                if c == '"' {
                    if i < len && bytes[i] as char == '"' {
                        out.push('"');
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
            continue;
        }

        // Single-line comment --
        if ch == '-' && i + 1 < len && bytes[i + 1] as char == '-' {
            out.push_str("--");
            i += 2;
            while i < len {
                let c = bytes[i] as char;
                out.push(c);
                i += 1;
                if c == '\n' {
                    break;
                }
            }
            continue;
        }

        // Block comment /* ... */
        if ch == '/' && i + 1 < len && bytes[i + 1] as char == '*' {
            out.push_str("/*");
            i += 2;
            while i < len {
                let c = bytes[i] as char;
                if c == '*' && i + 1 < len && bytes[i + 1] as char == '/' {
                    out.push_str("*/");
                    i += 2;
                    break;
                }
                out.push(c);
                i += 1;
            }
            continue;
        }

        // Placeholder ? or ?N
        if ch == '?' {
            let start_digits = i + 1;
            let mut end_digits = start_digits;
            while end_digits < len && bytes[end_digits].is_ascii_digit() {
                end_digits += 1;
            }
            if end_digits > start_digits {
                let num_str = &sql[start_digits..end_digits];
                out.push('$');
                out.push_str(num_str);
                i = end_digits;
            } else {
                out.push('$');
                out.push_str(&next_param.to_string());
                next_param += 1;
                i += 1;
            }
            continue;
        }

        out.push(ch);
        i += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_anonymous_placeholders() {
        let sql = "SELECT * FROM accounts WHERE id = ? AND name = ?";
        assert_eq!(
            translate_placeholders_to_pg(sql),
            "SELECT * FROM accounts WHERE id = $1 AND name = $2"
        );
    }

    #[test]
    fn translates_numbered_placeholders() {
        let sql = "UPDATE t SET a = ?1, b = ?2 WHERE c = ?1";
        assert_eq!(
            translate_placeholders_to_pg(sql),
            "UPDATE t SET a = $1, b = $2 WHERE c = $1"
        );
    }

    #[test]
    fn skips_question_marks_in_strings_and_escaped_quotes() {
        let sql = "SELECT 'what''s up?' AS msg, id FROM t WHERE name = ? AND note != '?'";
        assert_eq!(
            translate_placeholders_to_pg(sql),
            "SELECT 'what''s up?' AS msg, id FROM t WHERE name = $1 AND note != '?'"
        );
    }

    #[test]
    fn skips_comments_and_quoted_identifiers() {
        let sql = "SELECT \"col?\" FROM t -- ignore ? here\n/* and ? here */ WHERE x = ?";
        assert_eq!(
            translate_placeholders_to_pg(sql),
            "SELECT \"col?\" FROM t -- ignore ? here\n/* and ? here */ WHERE x = $1"
        );
    }

    #[test]
    fn dialect_helpers_sqlite_and_pg() {
        let conn = DbConn::Sqlite(Connection::open_in_memory().unwrap());
        assert_eq!(conn.now_sql(), "datetime('now')");
        assert_eq!(
            conn.insert_or_ignore_sql("t", &["a", "b"], "?, ?"),
            "INSERT OR IGNORE INTO t (a, b) VALUES (?, ?)"
        );
        assert_eq!(
            conn.insert_or_replace_sql("t", &["a", "b"], &["a"], "?, ?"),
            "INSERT OR REPLACE INTO t (a, b) VALUES (?, ?)"
        );
    }
}
