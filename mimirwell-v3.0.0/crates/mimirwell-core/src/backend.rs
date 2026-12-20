use crate::error::{LedgerError, Result};
use native_tls::{Certificate, TlsConnector};
use postgres::config::SslMode;
use postgres::Config as PgConfig;
use postgres_native_tls::MakeTlsConnector;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TlsMode {
    Disable,
    Require,
    VerifyCa,
    #[default]
    VerifyFull,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "engine", rename_all = "kebab-case")]
pub enum BackendConfig {
    Sqlite {
        path: Option<PathBuf>,
    },
    Postgres {
        host: String,
        port: u16,
        database: String,
        username: String,
        tls_mode: TlsMode,
        ca_cert_path: Option<PathBuf>,
        connect_timeout_secs: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DbCheckReport {
    pub engine: String,
    pub server_version: String,
    pub encoding: String,
    pub tls_active: bool,
    pub can_create_temp_table: bool,
    pub latency_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackendStatus {
    pub engine: String,
    pub display_label: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub path: Option<String>,
    pub tls_active: bool,
    pub connected: bool,
    pub needs_reconnect: bool,
    pub reconnect_count: u64,
    pub is_first_run: bool,
    pub warning: Option<String>,
}

const KEYRING_SERVICE: &str = "mimirwell-db";

/// Returns the deterministic OS keychain user key (`<user>@<host>:<port>/<database>`) for PostgreSQL.
pub fn db_credential_user(cfg: &BackendConfig) -> Option<String> {
    match cfg {
        BackendConfig::Sqlite { .. } => None,
        BackendConfig::Postgres {
            host,
            port,
            database,
            username,
            ..
        } => Some(format!("{username}@{host}:{port}/{database}")),
    }
}

/// Returns a deterministic credential key for OS keychain lookup without exposing passwords.
pub fn db_credential_key(cfg: &BackendConfig) -> Option<String> {
    db_credential_user(cfg).map(|user| format!("mimirwell:postgres:{user}"))
}

/// Stores the PostgreSQL password in the OS keychain (`service = "mimirwell-db"`,
/// `user = "<user>@<host>:<port>/<database>"`). No-op for SQLite.
pub fn store_db_password(cfg: &BackendConfig, password: &str) -> Result<()> {
    let Some(user) = db_credential_user(cfg) else {
        return Ok(());
    };
    let entry = keyring::Entry::new(KEYRING_SERVICE, &user)
        .map_err(|e| LedgerError::InvalidInput(format!("OS keychain entry error for {user}: {e}")))?;
    entry
        .set_password(password)
        .map_err(|e| LedgerError::InvalidInput(format!("OS keychain store error for {user}: {e}")))?;
    Ok(())
}

/// Loads the PostgreSQL password from the OS keychain if available.
pub fn load_db_password(cfg: &BackendConfig) -> Option<String> {
    let user = db_credential_user(cfg)?;
    let entry = keyring::Entry::new(KEYRING_SERVICE, &user).ok()?;
    match entry.get_password() {
        Ok(pw) if !pw.is_empty() => Some(pw),
        _ => None,
    }
}

/// Resolves the hosted DB password from an explicit override, `MIMIRWELL_DB_PASSWORD`,
/// or the OS keychain. Never reads or logs credentials from `backend.json`.
pub fn resolve_db_password(cfg: &BackendConfig, explicit: Option<&str>) -> Option<String> {
    if let Some(pw) = explicit {
        if !pw.is_empty() {
            return Some(pw.to_string());
        }
    }
    if matches!(cfg, BackendConfig::Postgres { .. }) {
        if let Ok(env_pw) = std::env::var("MIMIRWELL_DB_PASSWORD") {
            if !env_pw.is_empty() {
                return Some(env_pw);
            }
        }
        return load_db_password(cfg);
    }
    None
}

/// Returns a warning if a custom SQLite path appears to be on a network share or cloud-sync folder.
pub fn sqlite_path_warning(path: &Path) -> Option<String> {
    let s = path.to_string_lossy().to_lowercase();
    for marker in [
        "/mnt/",
        "/volumes/",
        "/net/",
        "smb://",
        "nfs://",
        "dropbox",
        "onedrive",
        "icloud",
        "google drive",
        "googledrive",
    ] {
        if s.contains(marker) {
            return Some(format!(
                "Path '{}' looks like a network share or cloud-sync folder. SQLite WAL files can corrupt on shared filesystems.",
                path.display()
            ));
        }
    }
    None
}

/// Builds a UI-safe `BackendStatus` summary for the given configuration.
pub fn build_backend_status(cfg: &BackendConfig, connected: bool) -> BackendStatus {
    let is_first_run = !default_backend_config_path().exists() && !crate::default_db_path().exists();
    match cfg {
        BackendConfig::Sqlite { path } => {
            let effective = path.clone().unwrap_or_else(crate::default_db_path);
            let warning = sqlite_path_warning(&effective);
            BackendStatus {
                engine: "sqlite".to_string(),
                display_label: "Local SQLite".to_string(),
                host: None,
                port: None,
                database: None,
                path: Some(effective.display().to_string()),
                tls_active: false,
                connected,
                needs_reconnect: !connected,
                reconnect_count: 0,
                is_first_run,
                warning,
            }
        }
        BackendConfig::Postgres {
            host,
            port,
            database,
            tls_mode,
            ..
        } => BackendStatus {
            engine: "postgres".to_string(),
            display_label: format!("PostgreSQL @ {host}"),
            host: Some(host.clone()),
            port: Some(*port),
            database: Some(database.clone()),
            path: None,
            tls_active: matches!(
                tls_mode,
                TlsMode::Require | TlsMode::VerifyCa | TlsMode::VerifyFull
            ),
            connected,
            needs_reconnect: !connected,
            reconnect_count: 0,
            is_first_run,
            warning: None,
        },
    }
}

/// Returns the default path for the backend configuration file (`backend.json`).
pub fn default_backend_config_path() -> PathBuf {
    crate::default_data_dir().join("backend.json")
}

/// Loads `BackendConfig` from disk, defaulting to `BackendConfig::Sqlite { path: None }`
/// when the config file does not exist.
pub fn load_backend_config(path: &Path) -> Result<BackendConfig> {
    if !path.exists() {
        return Ok(BackendConfig::Sqlite { path: None });
    }
    let raw = std::fs::read_to_string(path)?;
    serde_json::from_str(&raw).map_err(|e| {
        LedgerError::InvalidInput(format!("Failed to parse backend config {}: {e}", path.display()))
    })
}

/// Saves `BackendConfig` as pretty-printed JSON, restricting parent directory (`0700`)
/// and file (`0600`) permissions on Unix platforms.
pub fn save_backend_config(path: &Path, cfg: &BackendConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
            crate::restrict_dir_perms(parent);
        }
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| LedgerError::InvalidInput(format!("Failed to serialize backend config: {e}")))?;
    std::fs::write(path, json)?;
    crate::restrict_file_perms(path);
    Ok(())
}

/// Performs a synchronous PostgreSQL TLS pre-flight check without storing or logging the password.
#[allow(clippy::too_many_arguments)]
pub fn test_postgres_connection(
    host: &str,
    port: u16,
    database: &str,
    username: &str,
    password: &str,
    tls_mode: TlsMode,
    ca_cert_path: Option<&Path>,
    connect_timeout_secs: u64,
) -> Result<DbCheckReport> {
    let mut tls_builder = TlsConnector::builder();

    if let Some(ca_path) = ca_cert_path {
        let pem_bytes = std::fs::read(ca_path)?;
        let cert = Certificate::from_pem(&pem_bytes).map_err(|e| {
            LedgerError::InvalidInput(format!("Invalid PEM CA certificate {}: {e}", ca_path.display()))
        })?;
        tls_builder.add_root_certificate(cert);
    }

    match tls_mode {
        TlsMode::Disable => {
            return Err(LedgerError::InvalidInput(
                "TLS is required for hosted PostgreSQL connection checks".to_string(),
            ));
        }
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
        .map_err(|e| LedgerError::Postgres(format!("Failed to initialize TLS connector: {e}")))?;
    let tls = MakeTlsConnector::new(connector);

    let mut pg_config = PgConfig::new();
    pg_config
        .host(host)
        .port(port)
        .dbname(database)
        .user(username)
        .password(password)
        .connect_timeout(Duration::from_secs(connect_timeout_secs))
        .ssl_mode(SslMode::Require)
        .application_name("mimirwell");

    let start = Instant::now();
    let mut client = pg_config
        .connect(tls)
        .map_err(|e| LedgerError::Postgres(format!("Connection failed: {}", crate::db_conn::format_pg_error(&e))))?;
    let latency_ms = start.elapsed().as_millis();

    let row = client
        .query_one(
            "SELECT version(), pg_encoding_to_char(encoding) FROM pg_database WHERE datname = current_database()",
            &[],
        )
        .map_err(|e| LedgerError::Postgres(format!("Version query failed: {}", crate::db_conn::format_pg_error(&e))))?;
    let server_version: String = row.get(0);
    let encoding: String = row.get(1);

    let tls_row = client
        .query_one(
            "SELECT COALESCE((SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()), false)",
            &[],
        )
        .map_err(|e| LedgerError::Postgres(format!("TLS status query failed: {}", crate::db_conn::format_pg_error(&e))))?;
    let tls_active: bool = tls_row.get(0);

    client
        .batch_execute("CREATE TEMP TABLE _mimirwell_preflight (id INTEGER); DROP TABLE _mimirwell_preflight;")
        .map_err(|e| LedgerError::Postgres(format!("Temp table check failed: {}", crate::db_conn::format_pg_error(&e))))?;

    Ok(DbCheckReport {
        engine: "postgres".to_string(),
        server_version,
        encoding,
        tls_active,
        can_create_temp_table: true,
        latency_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_config_round_trip() {
        let cfg = BackendConfig::Sqlite {
            path: Some(PathBuf::from("/tmp/example/mimirwell.db")),
        };
        let json = serde_json::to_string(&cfg).expect("serialize sqlite config");
        let val: serde_json::Value = serde_json::from_str(&json).expect("parse json");
        assert_eq!(val["engine"], "sqlite");
        assert!(val.get("password").is_none());

        let decoded: BackendConfig = serde_json::from_str(&json).expect("deserialize sqlite config");
        assert_eq!(decoded, cfg);
    }

    #[test]
    fn postgres_config_round_trip_no_password() {
        let cfg = BackendConfig::Postgres {
            host: "db.example.invalid".to_string(),
            port: 5432,
            database: "mimirwell".to_string(),
            username: "app_user".to_string(),
            tls_mode: TlsMode::VerifyFull,
            ca_cert_path: Some(PathBuf::from("/etc/ssl/certs/ca.pem")),
            connect_timeout_secs: 10,
        };
        let json = serde_json::to_string(&cfg).expect("serialize postgres config");
        let val: serde_json::Value = serde_json::from_str(&json).expect("parse json");
        assert_eq!(val["engine"], "postgres");
        assert_eq!(val["tls_mode"], "verify-full");
        assert!(val.get("password").is_none());

        let decoded: BackendConfig = serde_json::from_str(&json).expect("deserialize postgres config");
        assert_eq!(decoded, cfg);
    }

    #[test]
    fn load_missing_config_defaults_to_sqlite_none() {
        let missing = std::env::temp_dir().join(format!(
            "mimirwell-missing-backend-{}.json",
            uuid::Uuid::new_v4()
        ));
        let cfg = load_backend_config(&missing).expect("load missing config");
        assert_eq!(cfg, BackendConfig::Sqlite { path: None });
    }

    #[test]
    fn save_and_load_config_round_trip() {
        let dir = std::env::temp_dir().join(format!("mimirwell-backend-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("backend.json");
        let cfg = BackendConfig::Postgres {
            host: "db.example.invalid".to_string(),
            port: 5433,
            database: "ledger".to_string(),
            username: "ledger_user".to_string(),
            tls_mode: TlsMode::VerifyCa,
            ca_cert_path: None,
            connect_timeout_secs: 15,
        };
        save_backend_config(&path, &cfg).expect("save config");
        let loaded = load_backend_config(&path).expect("load config");
        assert_eq!(loaded, cfg);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
