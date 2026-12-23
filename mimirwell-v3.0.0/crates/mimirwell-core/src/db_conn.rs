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

/// Trait converting common Rust parameter types into `DbParam` for `params![...]` macro ergonomics.
pub trait IntoDbParam {
    fn into_db_param(self) -> DbParam;
}

impl IntoDbParam for DbParam {
    fn into_db_param(self) -> DbParam { self }
}
impl IntoDbParam for i32 {
    fn into_db_param(self) -> DbParam { DbParam::Int(i64::from(self)) }
}
impl IntoDbParam for &i32 {
    fn into_db_param(self) -> DbParam { DbParam::Int(i64::from(*self)) }
}
impl IntoDbParam for i64 {
    fn into_db_param(self) -> DbParam { DbParam::Int(self) }
}
impl IntoDbParam for &i64 {
    fn into_db_param(self) -> DbParam { DbParam::Int(*self) }
}
impl IntoDbParam for usize {
    fn into_db_param(self) -> DbParam { DbParam::Int(self as i64) }
}
impl IntoDbParam for f64 {
    fn into_db_param(self) -> DbParam { DbParam::Float(self) }
}
impl IntoDbParam for &f64 {
    fn into_db_param(self) -> DbParam { DbParam::Float(*self) }
}
impl IntoDbParam for bool {
    fn into_db_param(self) -> DbParam { DbParam::Int(if self { 1 } else { 0 }) }
}
impl IntoDbParam for &bool {
    fn into_db_param(self) -> DbParam { DbParam::Int(if *self { 1 } else { 0 }) }
}
impl IntoDbParam for &DbParam {
    fn into_db_param(self) -> DbParam { self.clone() }
}
impl IntoDbParam for &usize {
    fn into_db_param(self) -> DbParam { DbParam::Int(*self as i64) }
}
impl IntoDbParam for &&[u8] {
    fn into_db_param(self) -> DbParam { DbParam::Blob((*self).to_vec()) }
}
impl IntoDbParam for &&String {
    fn into_db_param(self) -> DbParam { DbParam::Text((*self).clone()) }
}
impl IntoDbParam for &str {
    fn into_db_param(self) -> DbParam { DbParam::Text(self.to_string()) }
}
impl IntoDbParam for &&&str {
    fn into_db_param(self) -> DbParam { DbParam::Text((**self).to_string()) }
}
impl IntoDbParam for &&i64 {
    fn into_db_param(self) -> DbParam { DbParam::Int(**self) }
}
impl IntoDbParam for &&str {
    fn into_db_param(self) -> DbParam { DbParam::Text((*self).to_string()) }
}
impl IntoDbParam for String {
    fn into_db_param(self) -> DbParam { DbParam::Text(self) }
}
impl IntoDbParam for &String {
    fn into_db_param(self) -> DbParam { DbParam::Text(self.clone()) }
}
impl IntoDbParam for &[u8] {
    fn into_db_param(self) -> DbParam { DbParam::Blob(self.to_vec()) }
}
impl IntoDbParam for Vec<u8> {
    fn into_db_param(self) -> DbParam { DbParam::Blob(self) }
}
impl IntoDbParam for &Vec<u8> {
    fn into_db_param(self) -> DbParam { DbParam::Blob(self.clone()) }
}
impl IntoDbParam for rust_decimal::Decimal {
    fn into_db_param(self) -> DbParam { DbParam::Text(self.to_string()) }
}
impl IntoDbParam for &rust_decimal::Decimal {
    fn into_db_param(self) -> DbParam { DbParam::Text(self.to_string()) }
}
impl<T: IntoDbParam> IntoDbParam for Option<T> {
    fn into_db_param(self) -> DbParam {
        match self {
            Some(v) => v.into_db_param(),
            None => DbParam::Null,
        }
    }
}
impl<T: IntoDbParam + Clone> IntoDbParam for &Option<T> {
    fn into_db_param(self) -> DbParam {
        match self {
            Some(v) => v.clone().into_db_param(),
            None => DbParam::Null,
        }
    }
}

/// Trait allowing `DbConn` methods to accept `[]`, `&[DbParam]`, `Vec<DbParam>`, or `params![...]`.
pub trait IntoDbParams {
    fn into_db_params(self) -> Vec<DbParam>;
}

impl IntoDbParams for &[DbParam] {
    fn into_db_params(self) -> Vec<DbParam> { self.to_vec() }
}
impl IntoDbParams for Vec<DbParam> {
    fn into_db_params(self) -> Vec<DbParam> { self }
}
impl IntoDbParams for &Vec<DbParam> {
    fn into_db_params(self) -> Vec<DbParam> { self.clone() }
}
impl<const N: usize> IntoDbParams for [DbParam; N] {
    fn into_db_params(self) -> Vec<DbParam> { self.into_iter().collect() }
}
impl<const N: usize> IntoDbParams for &[DbParam; N] {
    fn into_db_params(self) -> Vec<DbParam> { self.to_vec() }
}

/// Drop-in replacement for `rusqlite::params!` producing a `Vec<DbParam>`.
/// Borrows each argument (`&$x`) so values can be reused after the query, matching `rusqlite::params!`.
#[macro_export]
macro_rules! db_params {
    () => {
        Vec::<$crate::db_conn::DbParam>::new()
    };
    ($($x:expr),+ $(,)?) => {
        vec![$($crate::db_conn::IntoDbParam::into_db_param(&$x)),+]
    };
}

pub use crate::db_params as params;

/// Trait matching `rusqlite::OptionalExtension` for turning `QueryReturnedNoRows` into `Ok(None)`.
pub trait OptionalExt<T> {
    fn optional(self) -> Result<Option<T>>;
}

impl<T> OptionalExt<T> for Result<T> {
    fn optional(self) -> Result<Option<T>> {
        match self {
            Ok(v) => Ok(Some(v)),
            Err(LedgerError::Database(rusqlite::Error::QueryReturnedNoRows)) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// Trait converting a `DbValue` into a typed Rust value for `DbRow::get<_, T>(idx)`.
pub trait FromDbValue: Sized {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self>;
}

impl FromDbValue for i64 {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> { row.get_i64(idx) }
}
impl FromDbValue for i32 {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> { row.get_i64(idx).map(|v| v as i32) }
}
impl FromDbValue for f64 {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> { row.get_f64(idx) }
}
impl FromDbValue for bool {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> {
        match row.get_value(idx)? {
            DbValue::Int(v) => Ok(*v != 0),
            DbValue::Text(s) => Ok(s == "1" || s.eq_ignore_ascii_case("true")),
            other => Err(LedgerError::InvalidInput(format!("Expected bool in column {idx}, got {other:?}"))),
        }
    }
}
impl FromDbValue for String {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> { row.get_string(idx) }
}
impl FromDbValue for Vec<u8> {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> { row.get_blob(idx) }
}
impl<T: FromDbValue> FromDbValue for Option<T> {
    fn from_db_value(row: &DbRow, idx: usize) -> Result<Self> {
        match row.get_value(idx)? {
            DbValue::Null => Ok(None),
            _ => Ok(Some(T::from_db_value(row, idx)?)),
        }
    }
}

/// Index trait for `DbRow::get` so both `0` (inferred `i32`) and `usize` compile like `rusqlite::Row::get`.
pub trait DbRowIndex {
    fn to_col_idx(self) -> usize;
}
impl DbRowIndex for usize {
    fn to_col_idx(self) -> usize { self }
}
impl DbRowIndex for i32 {
    fn to_col_idx(self) -> usize { self as usize }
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

    pub fn get<I: DbRowIndex, T: FromDbValue>(&self, idx: I) -> Result<T> {
        T::from_db_value(self, idx.to_col_idx())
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
struct PgInner {
    client: Client,
    tx_depth: usize,
    last_activity: Instant,
    last_reconnect_at: Option<Instant>,
    reconnect_count: u64,
    stmt_cache: std::collections::HashMap<String, postgres::Statement>,
    stmt_cache_order: std::collections::VecDeque<String>,
}

const PG_STMT_CACHE_MAX: usize = 512;
const PG_KEEPALIVES_IDLE: Duration = Duration::from_secs(30);
const PG_KEEPALIVES_INTERVAL: Duration = Duration::from_secs(10);
const PG_KEEPALIVES_RETRIES: u32 = 3;
const PG_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const PG_IDLE_PROBE_THRESHOLD: Duration = Duration::from_secs(60);
const PG_STATEMENT_TIMEOUT_OPTION: &str = "-c statement_timeout=30000";

/// Returns true when a top-level query should probe/reconnect before running.
fn should_probe_idle(
    is_closed: bool,
    tx_depth: usize,
    last_activity: Instant,
    threshold: Duration,
) -> bool {
    tx_depth == 0 && (is_closed || last_activity.elapsed() > threshold)
}

pub struct PgConnection {
    config: BackendConfig,
    password: String,
    inner: std::sync::Mutex<PgInner>,
}

impl PgConnection {
    pub fn connect(config: BackendConfig, password: String) -> Result<Self> {
        let client = open_pg_client(&config, &password)?;
        Ok(Self {
            config,
            password,
            inner: std::sync::Mutex::new(PgInner {
                client,
                tx_depth: 0,
                last_activity: Instant::now(),
                last_reconnect_at: None,
                reconnect_count: 0,
                stmt_cache: std::collections::HashMap::new(),
                stmt_cache_order: std::collections::VecDeque::new(),
            }),
        })
    }

    pub fn config(&self) -> &BackendConfig {
        &self.config
    }

    pub fn is_in_transaction(&self) -> bool {
        self.inner
            .lock()
            .map(|g| g.tx_depth > 0)
            .unwrap_or(false)
    }

    pub fn tx_depth(&self) -> usize {
        self.inner
            .lock()
            .map(|g| g.tx_depth)
            .unwrap_or(0)
    }

    pub fn last_reconnect_at(&self) -> Option<Instant> {
        self.inner
            .lock()
            .ok()
            .and_then(|g| g.last_reconnect_at)
    }

    pub fn reconnect_count(&self) -> u64 {
        self.inner
            .lock()
            .ok()
            .map(|g| g.reconnect_count)
            .unwrap_or(0)
    }

    /// Reconnects with bounded exponential backoff (3 attempts: 100ms, 300ms, 700ms).
    pub fn reconnect_with_backoff(&self) -> Result<()> {
        let delays_ms = [100_u64, 300, 700];
        let mut last_err = None;
        for delay in delays_ms {
            match open_pg_client(&self.config, &self.password) {
                Ok(client) => {
                    if let Ok(mut g) = self.inner.lock() {
                        g.client = client;
                        g.tx_depth = 0;
                        g.last_activity = Instant::now();
                        g.last_reconnect_at = Some(Instant::now());
                        g.reconnect_count = g.reconnect_count.saturating_add(1);
                        g.stmt_cache.clear();
                        g.stmt_cache_order.clear();
                    }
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

    /// Probes an idle or closed top-level connection before executing a query.
    /// If the connection is closed or the probe fails, reconnects and clears `stmt_cache`.
    fn ensure_pg_live(&self) -> Result<()> {
        let need_reconnect = {
            let mut g = self.lock_inner();
            if !should_probe_idle(
                g.client.is_closed(),
                g.tx_depth,
                g.last_activity,
                PG_IDLE_PROBE_THRESHOLD,
            ) {
                return Ok(());
            }
            if g.client.is_closed() {
                true
            } else {
                match g.client.simple_query("") {
                    Ok(_) => {
                        g.last_activity = Instant::now();
                        false
                    }
                    Err(_) => true,
                }
            }
        };
        if need_reconnect {
            self.reconnect_with_backoff()?;
        }
        Ok(())
    }

    fn lock_inner(&self) -> std::sync::MutexGuard<'_, PgInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn configure_pg_config(
    pg_config: &mut PgConfig,
    host: &str,
    port: u16,
    database: &str,
    username: &str,
    password: &str,
    connect_timeout_secs: u64,
    ssl_mode: SslMode,
) {
    let timeout = if connect_timeout_secs == 0 {
        PG_CONNECT_TIMEOUT
    } else {
        Duration::from_secs(connect_timeout_secs.min(PG_CONNECT_TIMEOUT.as_secs()))
    };
    pg_config
        .host(host)
        .port(port)
        .dbname(database)
        .user(username)
        .password(password)
        .connect_timeout(timeout)
        .keepalives(true)
        .keepalives_idle(PG_KEEPALIVES_IDLE)
        .keepalives_interval(PG_KEEPALIVES_INTERVAL)
        .keepalives_retries(PG_KEEPALIVES_RETRIES)
        .options(PG_STATEMENT_TIMEOUT_OPTION)
        .ssl_mode(ssl_mode)
        .application_name("mimirwell");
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

    if matches!(tls_mode, TlsMode::Disable) {
        let mut pg_config = PgConfig::new();
        configure_pg_config(
            &mut pg_config,
            host,
            *port,
            database,
            username,
            password,
            *connect_timeout_secs,
            SslMode::Disable,
        );
        return pg_config
            .connect(postgres::NoTls)
            .map_err(|e| LedgerError::Postgres(format!("PostgreSQL connection failed: {}", format_pg_error(&e))));
    }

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
        TlsMode::Disable => unreachable!(),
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
    configure_pg_config(
        &mut pg_config,
        host,
        *port,
        database,
        username,
        password,
        *connect_timeout_secs,
        SslMode::Require,
    );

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

fn is_retryable_io_kind(kind: std::io::ErrorKind) -> bool {
    matches!(
        kind,
        std::io::ErrorKind::BrokenPipe
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::TimedOut
            | std::io::ErrorKind::UnexpectedEof
            | std::io::ErrorKind::ConnectionAborted
    )
}

/// Returns true if the `postgres::Error` indicates a closed/broken socket or read-only failover state.
pub fn is_retryable_pg_error(err: &postgres::Error) -> bool {
    if err.is_closed() {
        return true;
    }
    if let Some(io_err) = std::error::Error::source(err)
        .and_then(|s| s.downcast_ref::<std::io::Error>())
    {
        if is_retryable_io_kind(io_err.kind()) {
            return true;
        }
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

/// Backend-neutral prepared statement handle returned by `DbConn::prepare`.
pub struct DbStatement<'a> {
    conn: &'a DbConn,
    sql: String,
}

impl<'a> DbStatement<'a> {
    pub fn execute(&mut self, params: impl IntoDbParams) -> Result<usize> {
        self.conn.execute(&self.sql, params)
    }

    pub fn query_row<T, F>(&mut self, params: impl IntoDbParams, f: F) -> Result<T>
    where
        F: FnMut(&DbRow) -> Result<T>,
    {
        self.conn.query_row(&self.sql, params, f)
    }

    pub fn query_map<T, F>(
        &mut self,
        params: impl IntoDbParams,
        mut f: F,
    ) -> Result<std::vec::IntoIter<Result<T>>>
    where
        F: FnMut(&DbRow) -> Result<T>,
    {
        let rows = self.conn.query_map_rows(&self.sql, params)?;
        let out: Vec<Result<T>> = rows.iter().map(|r| f(r)).collect();
        Ok(out.into_iter())
    }
}

/// RAII transaction guard returned by `DbConn::unchecked_transaction`.
/// Derefs to `DbConn`; rolls back automatically on drop unless `commit()` is called.
pub struct DbTransaction<'a> {
    conn: &'a DbConn,
    savepoint: Option<String>,
    committed: bool,
}

impl<'a> DbTransaction<'a> {
    pub fn commit(mut self) -> Result<()> {
        match self.conn {
            DbConn::Sqlite(_) => {
                self.conn.execute_batch("COMMIT")?;
            }
            DbConn::Postgres(pg) => {
                let mut g = pg.lock_inner();
                if g.tx_depth <= 1 {
                    g.client
                        .batch_execute("COMMIT")
                        .map_err(|e| LedgerError::Postgres(format!("COMMIT failed: {}", format_pg_error(&e))))?;
                    g.tx_depth = 0;
                } else {
                    let sp = self.savepoint.as_deref().unwrap_or("_mw_tx");
                    g.client
                        .batch_execute(&format!("RELEASE SAVEPOINT {sp};"))
                        .map_err(|e| LedgerError::Postgres(format!("RELEASE SAVEPOINT failed: {}", format_pg_error(&e))))?;
                    g.tx_depth -= 1;
                }
            }
        }
        self.committed = true;
        Ok(())
    }

    pub fn rollback(mut self) -> Result<()> {
        match self.conn {
            DbConn::Sqlite(_) => {
                let _ = self.conn.execute_batch("ROLLBACK");
            }
            DbConn::Postgres(pg) => {
                let mut g = pg.lock_inner();
                if g.tx_depth <= 1 {
                    let _ = g.client.batch_execute("ROLLBACK");
                    g.tx_depth = 0;
                } else {
                    let sp = self.savepoint.as_deref().unwrap_or("_mw_tx");
                    let _ = g.client.batch_execute(&format!("ROLLBACK TO SAVEPOINT {sp}; RELEASE SAVEPOINT {sp};"));
                    g.tx_depth -= 1;
                }
            }
        }
        self.committed = true;
        Ok(())
    }
}

impl<'a> std::ops::Deref for DbTransaction<'a> {
    type Target = DbConn;
    fn deref(&self) -> &Self::Target {
        self.conn
    }
}

impl<'a> Drop for DbTransaction<'a> {
    fn drop(&mut self) {
        if !self.committed {
            match self.conn {
                DbConn::Sqlite(_) => {
                    let _ = self.conn.execute_batch("ROLLBACK");
                }
                DbConn::Postgres(pg) => {
                    let mut g = pg.lock_inner();
                    if g.tx_depth <= 1 {
                        let _ = g.client.batch_execute("ROLLBACK");
                        g.tx_depth = 0;
                    } else {
                        let sp = self.savepoint.as_deref().unwrap_or("_mw_tx");
                        let _ = g.client.batch_execute(&format!("ROLLBACK TO SAVEPOINT {sp}; RELEASE SAVEPOINT {sp};"));
                        g.tx_depth -= 1;
                    }
                }
            }
        }
    }
}

impl DbConn {
    pub fn unchecked_transaction(&self) -> Result<DbTransaction<'_>> {
        let savepoint = match self {
            Self::Sqlite(_) => {
                self.execute_batch("BEGIN")?;
                None
            }
            Self::Postgres(pg) => {
                let mut g = pg.lock_inner();
                if g.tx_depth == 0 {
                    g.client
                        .batch_execute("BEGIN")
                        .map_err(|e| LedgerError::Postgres(format!("BEGIN failed: {}", format_pg_error(&e))))?;
                    g.tx_depth = 1;
                    None
                } else {
                    let sp = format!("_mw_tx_{}", g.tx_depth);
                    g.client
                        .batch_execute(&format!("SAVEPOINT {sp};"))
                        .map_err(|e| LedgerError::Postgres(format!("SAVEPOINT failed: {}", format_pg_error(&e))))?;
                    g.tx_depth += 1;
                    Some(sp)
                }
            }
        };
        Ok(DbTransaction {
            conn: self,
            savepoint,
            committed: false,
        })
    }

    pub fn prepare(&self, sql: &str) -> Result<DbStatement<'_>> {
        Ok(DbStatement {
            conn: self,
            sql: sql.to_string(),
        })
    }

    pub fn is_sqlite(&self) -> bool {
        matches!(self, Self::Sqlite(_))
    }

    pub fn is_postgres(&self) -> bool {
        matches!(self, Self::Postgres(_))
    }

    pub fn reconnect_count(&self) -> u64 {
        match self {
            Self::Sqlite(_) => 0,
            Self::Postgres(pg) => pg.reconnect_count(),
        }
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

    pub fn execute(&self, sql: &str, params: impl IntoDbParams) -> Result<usize> {
        let params_vec = params.into_db_params();
        let params = params_vec.as_slice();
        match self {
            Self::Sqlite(conn) => {
                let values: Vec<SqliteValue> = params.iter().map(DbParam::to_sqlite_value).collect();
                let refs: Vec<&dyn RusqliteToSql> =
                    values.iter().map(|v| v as &dyn RusqliteToSql).collect();
                Ok(conn.execute(sql, refs.as_slice())?)
            }
            Self::Postgres(pg) => {
                let trimmed = sql.trim_start();
                if trimmed.len() >= 6 && trimmed[..6].eq_ignore_ascii_case("PRAGMA") {
                    return Ok(0);
                }
                pg.ensure_pg_live()?;
                let pg_sql = translate_sql_to_pg(sql);
                let (result, in_tx) = {
                    let mut g = pg.lock_inner();
                    let in_tx = g.tx_depth > 0;
                    let r = exec_pg_params(&mut g, &pg_sql, params);
                    if r.is_ok() {
                        g.last_activity = Instant::now();
                    }
                    (r, in_tx)
                };
                match result {
                    Ok(n) => Ok(n),
                    Err(e) if is_retryable_pg_error(&e) => {
                        if in_tx {
                            pg.lock_inner().tx_depth = 0;
                            let _ = pg.reconnect_with_backoff();
                            return Err(LedgerError::Postgres(
                                "Connection lost during active transaction (failover detected). Reconnected; please retry.".to_string(),
                            ));
                        }
                        pg.reconnect_with_backoff()?;
                        let mut g = pg.lock_inner();
                        let res = exec_pg_params(&mut g, &pg_sql, params);
                        if res.is_ok() {
                            g.last_activity = Instant::now();
                        }
                        res.map_err(|e2| LedgerError::Postgres(format!("PostgreSQL execute failed after reconnect: {}", format_pg_error(&e2))))
                    }
                    Err(e) => Err(LedgerError::Postgres(format!("PostgreSQL execute failed: {}", format_pg_error(&e)))),
                }
            }
        }
    }

    pub fn execute_batch(&self, sql: &str) -> Result<()> {
        match self {
            Self::Sqlite(conn) => {
                conn.execute_batch(sql)?;
                Ok(())
            }
            Self::Postgres(pg) => {
                let trimmed = sql.trim_start();
                if trimmed.len() >= 6 && trimmed[..6].eq_ignore_ascii_case("PRAGMA") {
                    return Ok(());
                }
                pg.ensure_pg_live()?;
                let (result, in_tx) = {
                    let mut g = pg.lock_inner();
                    let in_tx = g.tx_depth > 0;
                    let r = g.client.batch_execute(sql);
                    if r.is_ok() {
                        g.last_activity = Instant::now();
                    }
                    (r, in_tx)
                };
                match result {
                    Ok(()) => Ok(()),
                    Err(e) if is_retryable_pg_error(&e) && !in_tx => {
                        pg.reconnect_with_backoff()?;
                        let mut g = pg.lock_inner();
                        let res = g.client.batch_execute(sql);
                        if res.is_ok() {
                            g.last_activity = Instant::now();
                        }
                        res.map_err(|e2| LedgerError::Postgres(format!("PostgreSQL batch failed after reconnect: {}", format_pg_error(&e2))))
                    }
                    Err(e) => Err(LedgerError::Postgres(format!("PostgreSQL batch failed: {}", format_pg_error(&e)))),
                }
            }
        }
    }

    pub fn query_row_raw(&self, sql: &str, params: impl IntoDbParams) -> Result<DbRow> {
        let rows = self.query_map_rows(sql, params)?;
        rows.into_iter().next().ok_or_else(|| {
            LedgerError::Database(rusqlite::Error::QueryReturnedNoRows)
        })
    }

    pub fn query_row<T, F>(&self, sql: &str, params: impl IntoDbParams, mut f: F) -> Result<T>
    where
        F: FnMut(&DbRow) -> Result<T>,
    {
        let row = self.query_row_raw(sql, params)?;
        f(&row)
    }

    pub fn query_row_optional(&self, sql: &str, params: impl IntoDbParams) -> Result<Option<DbRow>> {
        let rows = self.query_map_rows(sql, params)?;
        Ok(rows.into_iter().next())
    }

    pub fn query_map_rows(&self, sql: &str, params: impl IntoDbParams) -> Result<Vec<DbRow>> {
        self.query_map(sql, params, Ok)
    }

    pub fn query_map<T, F>(&self, sql: &str, params: impl IntoDbParams, mut f: F) -> Result<Vec<T>>
    where
        F: FnMut(DbRow) -> Result<T>,
    {
        let params_vec = params.into_db_params();
        let params = params_vec.as_slice();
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
                pg.ensure_pg_live()?;
                let pg_sql = translate_sql_to_pg(sql);
                let (result, in_tx) = {
                    let mut g = pg.lock_inner();
                    let in_tx = g.tx_depth > 0;
                    let r = query_pg_params(&mut g, &pg_sql, params);
                    if r.is_ok() {
                        g.last_activity = Instant::now();
                    }
                    (r, in_tx)
                };
                let pg_rows = match result {
                    Ok(r) => r,
                    Err(e) if is_retryable_pg_error(&e) => {
                        if in_tx {
                            pg.lock_inner().tx_depth = 0;
                            let _ = pg.reconnect_with_backoff();
                            return Err(LedgerError::Postgres(
                                "Connection lost during active transaction (failover detected). Reconnected; please retry.".to_string(),
                            ));
                        }
                        pg.reconnect_with_backoff()?;
                        let mut g = pg.lock_inner();
                        let res = query_pg_params(&mut g, &pg_sql, params);
                        if res.is_ok() {
                            g.last_activity = Instant::now();
                        }
                        res.map_err(|e2| LedgerError::Postgres(format!("PostgreSQL query failed after reconnect: {}", format_pg_error(&e2))))?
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

    pub fn with_savepoint<T, F>(&self, name: &str, f: F) -> Result<T>
    where
        F: FnOnce(&DbConn) -> Result<T>,
    {
        match self {
            Self::Sqlite(_) => {
                self.execute_batch(&format!("SAVEPOINT {name};"))?;
                match f(self) {
                    Ok(val) => {
                        self.execute_batch(&format!("RELEASE SAVEPOINT {name};"))?;
                        Ok(val)
                    }
                    Err(e) => {
                        let _ = self.execute_batch(&format!(
                            "ROLLBACK TO SAVEPOINT {name}; RELEASE SAVEPOINT {name};"
                        ));
                        Err(e)
                    }
                }
            }
            Self::Postgres(pg) => {
                let is_outer = {
                    let mut g = pg.lock_inner();
                    if g.tx_depth == 0 {
                        g.client.batch_execute("BEGIN").map_err(|e| {
                            LedgerError::Postgres(format!("BEGIN failed: {}", format_pg_error(&e)))
                        })?;
                        g.tx_depth = 1;
                        true
                    } else {
                        g.client
                            .batch_execute(&format!("SAVEPOINT {name};"))
                            .map_err(|e| {
                                LedgerError::Postgres(format!(
                                    "SAVEPOINT {name} failed: {}",
                                    format_pg_error(&e)
                                ))
                            })?;
                        g.tx_depth += 1;
                        false
                    }
                };
                match f(self) {
                    Ok(val) => {
                        let mut g = pg.lock_inner();
                        if is_outer || g.tx_depth <= 1 {
                            g.client.batch_execute("COMMIT").map_err(|e| {
                                LedgerError::Postgres(format!(
                                    "COMMIT failed: {}",
                                    format_pg_error(&e)
                                ))
                            })?;
                            g.tx_depth = 0;
                        } else {
                            g.client
                                .batch_execute(&format!("RELEASE SAVEPOINT {name};"))
                                .map_err(|e| {
                                    LedgerError::Postgres(format!(
                                        "RELEASE SAVEPOINT {name} failed: {}",
                                        format_pg_error(&e)
                                    ))
                                })?;
                            g.tx_depth -= 1;
                        }
                        Ok(val)
                    }
                    Err(e) => {
                        let mut g = pg.lock_inner();
                        if is_outer || g.tx_depth <= 1 {
                            let _ = g.client.batch_execute("ROLLBACK");
                            g.tx_depth = 0;
                        } else {
                            let _ = g.client.batch_execute(&format!(
                                "ROLLBACK TO SAVEPOINT {name}; RELEASE SAVEPOINT {name};"
                            ));
                            g.tx_depth -= 1;
                        }
                        Err(e)
                    }
                }
            }
        }
    }

    pub fn transaction<T, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&DbConn) -> Result<T>,
    {
        match self {
            Self::Sqlite(_) => {
                self.execute_batch("BEGIN")?;
                match f(self) {
                    Ok(val) => {
                        self.execute_batch("COMMIT")?;
                        Ok(val)
                    }
                    Err(e) => {
                        let _ = self.execute_batch("ROLLBACK");
                        Err(e)
                    }
                }
            }
            Self::Postgres(_) => self.with_savepoint("_mw_tx", f),
        }
    }

    /// Dialect helper: returns column names for a given table.
    pub fn table_columns(&self, table: &str) -> Result<Vec<String>> {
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

    pub fn last_insert_rowid(&self) -> Result<i64> {
        match self {
            Self::Sqlite(conn) => Ok(conn.last_insert_rowid()),
            Self::Postgres(_) => Err(LedgerError::InvalidInput(
                "last_insert_rowid() is SQLite-only; use INSERT ... RETURNING id on PostgreSQL".to_string(),
            )),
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

fn get_or_prepare_pg(
    inner: &mut PgInner,
    sql: &str,
) -> std::result::Result<postgres::Statement, postgres::Error> {
    if let Some(stmt) = inner.stmt_cache.get(sql) {
        return Ok(stmt.clone());
    }
    let stmt = inner.client.prepare(sql)?;
    if inner.stmt_cache.len() >= PG_STMT_CACHE_MAX {
        if let Some(oldest) = inner.stmt_cache_order.pop_front() {
            inner.stmt_cache.remove(&oldest);
        }
    }
    let key = sql.to_string();
    inner.stmt_cache_order.push_back(key.clone());
    inner.stmt_cache.insert(key, stmt.clone());
    Ok(stmt)
}

fn exec_pg_params(
    inner: &mut PgInner,
    sql: &str,
    params: &[DbParam],
) -> std::result::Result<usize, postgres::Error> {
    let stmt = get_or_prepare_pg(inner, sql)?;
    let boxed = build_pg_boxed_params(params);
    let refs: Vec<&(dyn ToSql + Sync)> = boxed.iter().map(|b| b.as_ref()).collect();
    inner.client.execute(&stmt, refs.as_slice()).map(|n| n as usize)
}

fn query_pg_params(
    inner: &mut PgInner,
    sql: &str,
    params: &[DbParam],
) -> std::result::Result<Vec<PgRow>, postgres::Error> {
    let stmt = get_or_prepare_pg(inner, sql)?;
    let boxed = build_pg_boxed_params(params);
    let refs: Vec<&(dyn ToSql + Sync)> = boxed.iter().map(|b| b.as_ref()).collect();
    inner.client.query(&stmt, refs.as_slice())
}

/// Full SQLite-to-PostgreSQL SQL dialect translator used by `DbConn::Postgres`.
/// Handles:
/// - `datetime('now')` -> `CURRENT_TIMESTAMP`
/// - `date('now')` -> `CURRENT_DATE`
/// - `INSERT OR IGNORE INTO` -> `INSERT INTO ... ON CONFLICT DO NOTHING`
/// - `?` / `?N` -> `$N` placeholders (skipping string literals and comments)
pub fn translate_sql_to_pg(sql: &str) -> String {
    let mut s = translate_placeholders_to_pg(sql);
    // Replace datetime('now') and date('now') outside basic usage
    if s.contains("datetime('now')") {
        s = s.replace("datetime('now')", "CURRENT_TIMESTAMP");
    }
    if s.contains("DATETIME('now')") {
        s = s.replace("DATETIME('now')", "CURRENT_TIMESTAMP");
    }
    if s.contains("date('now')") {
        s = s.replace("date('now')", "CURRENT_DATE");
    }
    if s.contains("DATE('now')") {
        s = s.replace("DATE('now')", "CURRENT_DATE");
    }
    let trimmed = s.trim_start();
    if trimmed.len() >= 19 && trimmed[..19].eq_ignore_ascii_case("INSERT OR IGNORE IN") {
        let idx = s.len() - trimmed.len();
        let replaced = format!("{}{}", &s[..idx], &trimmed[..6]);
        let rest = &trimmed[16..]; // starts with "INTO ..."
        let mut out = format!("{replaced}{rest}");
        let upper = out.to_ascii_uppercase();
        if !upper.contains("ON CONFLICT") {
            let trimmed_end = out.trim_end();
            if let Some(without_semi) = trimmed_end.strip_suffix(';') {
                out = format!("{without_semi} ON CONFLICT DO NOTHING;");
            } else {
                out = format!("{trimmed_end} ON CONFLICT DO NOTHING");
            }
        }
        s = out;
    }
    s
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

    #[test]
    fn idle_probe_trigger_respects_tx_depth_and_elapsed() {
        let fresh = Instant::now();
        let stale = Instant::now() - Duration::from_secs(61);
        let threshold = Duration::from_secs(60);

        assert!(!should_probe_idle(false, 0, fresh, threshold));
        assert!(should_probe_idle(true, 0, fresh, threshold));
        assert!(should_probe_idle(false, 0, stale, threshold));
        // Never probe mid-transaction
        assert!(!should_probe_idle(true, 1, stale, threshold));
        assert!(!should_probe_idle(false, 2, stale, threshold));
    }

    #[test]
    fn retryable_io_kinds_include_expected_disconnect_errors() {
        use std::io::ErrorKind;
        assert!(is_retryable_io_kind(ErrorKind::BrokenPipe));
        assert!(is_retryable_io_kind(ErrorKind::ConnectionReset));
        assert!(is_retryable_io_kind(ErrorKind::TimedOut));
        assert!(is_retryable_io_kind(ErrorKind::UnexpectedEof));
        assert!(is_retryable_io_kind(ErrorKind::ConnectionAborted));
        assert!(!is_retryable_io_kind(ErrorKind::InvalidInput));
        assert!(!is_retryable_io_kind(ErrorKind::PermissionDenied));
    }

    #[test]
    fn configure_pg_config_applies_keepalives_timeout_and_options() {
        let mut cfg = PgConfig::new();
        configure_pg_config(
            &mut cfg,
            "localhost",
            5432,
            "mimirwell",
            "app",
            "secret",
            30,
            SslMode::Disable,
        );
        assert_eq!(cfg.get_connect_timeout(), Some(&PG_CONNECT_TIMEOUT));
        assert_eq!(cfg.get_keepalives(), true);
        assert_eq!(cfg.get_keepalives_idle(), PG_KEEPALIVES_IDLE);
        assert_eq!(cfg.get_keepalives_interval(), Some(PG_KEEPALIVES_INTERVAL));
        assert_eq!(cfg.get_keepalives_retries(), Some(PG_KEEPALIVES_RETRIES));
        assert_eq!(cfg.get_options(), Some(PG_STATEMENT_TIMEOUT_OPTION));
    }
}
