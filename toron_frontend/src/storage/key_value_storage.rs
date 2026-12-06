use super::StorageError;

/// A synchronous string key-value store.
pub trait KeyValueStorage {
    /// Returns the text stored under `key`, or `None` when nothing is stored there.
    ///
    /// Returns [`StorageError::Unavailable`] when the storage cannot be read.
    fn get(&self, key: &str) -> Result<Option<String>, StorageError>;

    /// Stores `value` under `key`, replacing any previous value.
    ///
    /// Returns [`StorageError::Unavailable`] when the storage cannot be used, or
    /// [`StorageError::WriteFailed`] when the write is refused.
    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError>;

    /// Removes the value stored under `key`; removing a missing key does nothing.
    ///
    /// Returns [`StorageError::Unavailable`] when the storage cannot be used.
    fn remove(&mut self, key: &str) -> Result<(), StorageError>;
}
