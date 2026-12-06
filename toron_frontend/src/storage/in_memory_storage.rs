use super::{KeyValueStorage, StorageError};
use std::collections::HashMap;

/// A [`KeyValueStorage`] that keeps its values in memory; they are lost when it is dropped.
#[derive(Clone, Debug, Default)]
pub struct InMemoryStorage {
    values: HashMap<String, String>,
}

impl KeyValueStorage for InMemoryStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.values.get(key).cloned())
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.values.insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        self.values.remove(key);
        Ok(())
    }
}
