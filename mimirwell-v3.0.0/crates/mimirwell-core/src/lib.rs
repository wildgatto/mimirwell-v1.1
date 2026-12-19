pub mod backend;
pub mod biz_ops_db;
pub mod business_db;
pub mod cashflow_radar;
pub mod closing_binder;
pub mod crypto_v2;
pub mod db;
pub mod db_conn;
pub mod entity_db;
pub mod envelopes;
pub mod error;
pub mod gnucash_import;
pub mod io_ofx_csv;
pub mod migrate_db;
pub mod models;
pub mod net_worth_waterfall;
pub mod pg_schema;
pub mod property_db;
pub mod property_phase2_db;
pub mod property_phase3_db;
pub mod reimbursements;
pub mod reports;
pub mod simplefin;

pub use biz_ops_db::{
    BizBill, BizBillPayment, BizCatalogItem, BizContact, BizInteraction, BizMileageLog,
    BizProject, BizTimeEntry, BizVendor,
};
pub use cashflow_radar::{compute_cashflow_radar, CashFlowRadarResult, SubscriptionVampire};
pub use closing_binder::{
    build_cpa_closing_binder, BinderChecklistItem, ClosingBinderInput, ClosingBinderResult,
};
pub use db::Database;
pub use entity_db::{EntityRecord, QsbsLotRecord, TrustModelRecord};
pub use envelopes::{
    compute_zero_based_envelopes, EnvelopeInput, EnvelopeRow, ZeroBasedBudgetResult,
};
pub use error::{LedgerError, Result};
pub use models::*;
pub use net_worth_waterfall::{
    compute_net_worth_waterfall, MilestoneTrophy, NetWorthWaterfallResult, WaterfallStep,
};
pub use reimbursements::{summarize_reimbursements, ReimbursableExpense, ReimbursementSummary};

/// Returns the platform-appropriate MimirWell application data directory:
/// - Windows: `%LOCALAPPDATA%\mimirwell` (falls back to `%APPDATA%\mimirwell` or `%USERPROFILE%\AppData\Local\mimirwell`)
/// - macOS: `$HOME/Library/Application Support/mimirwell`
/// - Linux / Unix: `$XDG_DATA_HOME/mimirwell` or `$HOME/.local/share/mimirwell`
pub fn default_data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return std::path::PathBuf::from(dir).join("mimirwell");
        }
        if let Some(dir) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            return std::path::PathBuf::from(dir).join("mimirwell");
        }
        if let Some(profile) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
            return std::path::PathBuf::from(profile)
                .join("AppData")
                .join("Local")
                .join("mimirwell");
        }
        return std::path::PathBuf::from(".").join("mimirwell");
    }

    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").unwrap_or_else(|| ".".into());
        return std::path::PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("mimirwell");
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return std::path::PathBuf::from(xdg).join("mimirwell");
        }
        let home = std::env::var_os("HOME").unwrap_or_else(|| ".".into());
        std::path::PathBuf::from(home).join(".local/share/mimirwell")
    }
}

/// Returns the default SQLite ledger database path for the current platform.
pub fn default_db_path() -> std::path::PathBuf {
    default_data_dir().join("mimirwell.db")
}

/// Returns the default local receipts directory for the current platform.
pub fn default_receipts_dir() -> std::path::PathBuf {
    default_data_dir().join("receipts")
}

/// Suppresses extra console windows when spawning helper CLI tools (`pdftotext`, `tesseract`) from Windows GUI builds.
pub fn configure_background_command(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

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

#[cfg(test)]
mod platform_tests {
    use super::*;

    #[test]
    fn default_paths_and_background_command_work() {
        assert!(default_data_dir().ends_with("mimirwell"));
        assert!(default_db_path().ends_with("mimirwell.db"));
        assert!(default_receipts_dir().ends_with("receipts"));
        let mut cmd = std::process::Command::new("echo");
        configure_background_command(&mut cmd);
    }
}
