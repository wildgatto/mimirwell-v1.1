use thiserror::Error;

#[derive(Debug, Error)]
pub enum LedgerError {
    #[error("Unbalanced double-entry transaction: splits sum to {0} (must be 0.00)")]
    UnbalancedTransaction(String),

    #[error("Cannot delete account: {0}")]
    AccountDeleteBlocked(String),

    #[error("GnuCash lockfile detected at {0}. Close GnuCash before importing.")]
    GnuCashLocked(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("SimpleFIN Bridge error: {0}")]
    SimpleFin(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("XML parse error: {0}")]
    Xml(String),

    #[error("PostgreSQL error: {0}")]
    Postgres(String),
}

pub type Result<T> = std::result::Result<T, LedgerError>;
