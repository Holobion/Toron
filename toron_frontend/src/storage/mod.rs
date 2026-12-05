//! Key-value storage ports and implementations used by the persistent repositories.

mod browser_storage;
pub(crate) mod in_memory_storage;
mod key_value_storage;
mod storage_error;

pub use browser_storage::{default_storage, AppStorage};
pub use in_memory_storage::InMemoryStorage;
pub use key_value_storage::KeyValueStorage;
pub use storage_error::StorageError;
