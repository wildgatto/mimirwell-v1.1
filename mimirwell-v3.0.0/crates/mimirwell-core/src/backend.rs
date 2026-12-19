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
        .map_err(|e| LedgerError::Postgres(format!("Connection failed: {e}")))?;
    let latency_ms = start.elapsed().as_millis();

    let row = client
        .query_one(
            "SELECT version(), pg_encoding_to_char(encoding) FROM pg_database WHERE datname = current_database()",
            &[],
        )
        .map_err(|e| LedgerError::Postgres(format!("Version query failed: {e}")))?;
    let server_version: String = row.get(0);
    let encoding: String = row.get(1);

    let tls_row = client
        .query_one(
            "SELECT COALESCE((SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()), false)",
            &[],
        )
        .map_err(|e| LedgerError::Postgres(format!("TLS status query failed: {e}")))?;
    let tls_active: bool = tls_row.get(0);

    client
        .batch_execute("CREATE TEMP TABLE _mimirwell_preflight (id INTEGER); DROP TABLE _mimirwell_preflight;")
        .map_err(|e| LedgerError::Postgres(format!("Temp table check failed: {e}")))?;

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
