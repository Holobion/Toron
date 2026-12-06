use super::{KeyValueStorage, StorageError};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// A [`KeyValueStorage`] that keeps its values in memory; they are lost when the last handle is
/// dropped. Like the browser storage, every clone is a handle on the same values.
#[derive(Clone, Debug, Default)]
pub struct InMemoryStorage {
    values: Rc<RefCell<HashMap<String, String>>>,
}

impl KeyValueStorage for InMemoryStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.values.borrow().get(key).cloned())
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.values
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        self.values.borrow_mut().remove(key);
        Ok(())
    }
}
