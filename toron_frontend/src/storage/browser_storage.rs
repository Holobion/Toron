#[cfg(target_arch = "wasm32")]
mod local {
    use crate::storage::{KeyValueStorage, StorageError};

    /// A [`KeyValueStorage`] backed by the browser's `localStorage`.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct BrowserStorage;

    fn local_storage() -> Result<web_sys::Storage, StorageError> {
        web_sys::window()
            .and_then(|window| window.local_storage().ok().flatten())
            .ok_or(StorageError::Unavailable)
    }

    impl KeyValueStorage for BrowserStorage {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            local_storage()?
                .get_item(key)
                .map_err(|_| StorageError::Unavailable)
        }

        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            local_storage()?
                .set_item(key, value)
                .map_err(|_| StorageError::WriteFailed {
                    key: key.to_owned(),
                })
        }

        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            local_storage()?
                .remove_item(key)
                .map_err(|_| StorageError::Unavailable)
        }
    }
}

/// The storage the app persists to: `localStorage` in the browser, memory elsewhere (tests, native builds).
#[cfg(target_arch = "wasm32")]
pub type AppStorage = local::BrowserStorage;

/// The storage the app persists to: `localStorage` in the browser, memory elsewhere (tests, native builds).
#[cfg(not(target_arch = "wasm32"))]
pub type AppStorage = crate::storage::InMemoryStorage;

/// Returns a handle on the storage the app persists to.
pub fn default_storage() -> AppStorage {
    AppStorage::default()
}
