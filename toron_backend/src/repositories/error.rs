use thiserror::Error;

/// Failure of a persistence operation.
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("stored {table} row {id} is invalid: {reason}")]
    CorruptRow {
        table: &'static str,
        id: String,
        reason: String,
    },
}
