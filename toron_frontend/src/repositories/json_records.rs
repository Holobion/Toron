use crate::storage::{KeyValueStorage, StorageError};
use serde::{de::DeserializeOwned, Serialize};

/// Reads the JSON array stored under `key`, or an empty list when nothing is stored yet.
///
/// Returns [`StorageError::Corrupted`] when the text is not a valid array of `T`, and
/// [`StorageError::Unavailable`] when the storage cannot be read.
pub fn read_records<T: DeserializeOwned>(
    storage: &impl KeyValueStorage,
    key: &str,
) -> Result<Vec<T>, StorageError> {
    match storage.get(key)? {
        None => Ok(Vec::new()),
        Some(text) => serde_json::from_str(&text).map_err(|_| StorageError::Corrupted {
            key: key.to_owned(),
        }),
    }
}

/// Stores `records` as a JSON array under `key`.
///
/// Returns [`StorageError::WriteFailed`] when the records cannot be written, and
/// [`StorageError::Unavailable`] when the storage cannot be used.
pub fn write_records<T: Serialize>(
    storage: &mut impl KeyValueStorage,
    key: &str,
    records: &[T],
) -> Result<(), StorageError> {
    let text = serde_json::to_string(records).map_err(|_| StorageError::WriteFailed {
        key: key.to_owned(),
    })?;
    storage.set(key, &text)
}
