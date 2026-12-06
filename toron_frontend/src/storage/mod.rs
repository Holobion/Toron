//! Key-value storage ports and implementations used by the persistent repositories.

mod browser_storage;
#[cfg(any(test, not(target_arch = "wasm32")))]
pub(crate) mod in_memory_storage;
mod key_value_storage;
mod scoped_storage;
mod storage_error;

pub use browser_storage::{default_storage, AppStorage};
#[cfg(any(test, not(target_arch = "wasm32")))]
pub use in_memory_storage::InMemoryStorage;
pub use key_value_storage::KeyValueStorage;
#[allow(
    unused_imports,
    reason = "used by the import of the browser storage data (story 4.6)"
)]
pub use scoped_storage::ScopedStorage;
pub use storage_error::StorageError;
