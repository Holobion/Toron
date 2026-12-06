use thiserror::Error;

/// Reason the environment does not describe a valid [`super::Config`].
#[derive(Debug, Error, Eq, PartialEq)]
pub enum ConfigError {
    #[error("environment variable {name} is required")]
    Missing { name: &'static str },
    #[error("DATABASE_URL must be a postgres:// or postgresql:// URL with a host")]
    InvalidDatabaseUrl,
    #[error("PORT must be a number between 1 and 65535, got {value:?}")]
    InvalidPort { value: String },
    #[error("RUST_LOG is not a valid log filter ({value:?}): {reason}")]
    InvalidLogFilter { value: String, reason: String },
    #[error("set JWT_PRIVATE_KEY_FILE (path to a PEM file) or JWT_PRIVATE_KEY (PEM text)")]
    MissingSigningKey,
    #[error("set only one of JWT_PRIVATE_KEY_FILE and JWT_PRIVATE_KEY")]
    AmbiguousSigningKey,
}
