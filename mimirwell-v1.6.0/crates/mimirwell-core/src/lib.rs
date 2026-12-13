pub mod db;
pub mod error;
pub mod gnucash_import;
pub mod io_ofx_csv;
pub mod models;
pub mod reports;
pub mod simplefin;

pub use db::Database;
pub use error::{LedgerError, Result};
pub use models::*;

/// Restricts directory permissions to owner-only (`0700`) on Unix platforms.
pub fn restrict_dir_perms(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// Restricts file permissions to owner-only (`0600`) on Unix platforms.
pub fn restrict_file_perms(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}
