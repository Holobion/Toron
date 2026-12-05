use std::fmt;

/// Why reading or writing local storage failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageError {
    /// The storage cannot be used (blocked by the browser, or missing).
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(dead_code, reason = "only the browser storage can be unavailable")
    )]
    Unavailable,
    /// The value stored under `key` is not valid data and was not trusted.
    Corrupted { key: String },
    /// The value could not be written (for example, the quota is exceeded).
    WriteFailed { key: String },
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("local storage is unavailable"),
            Self::Corrupted { key } => {
                write!(formatter, "the data stored under {key} is corrupted")
            }
            Self::WriteFailed { key } => write!(formatter, "could not write the data under {key}"),
        }
    }
}
