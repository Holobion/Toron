use super::{KeyValueStorage, StorageError};
use crate::models::UserId;

#[allow(
    dead_code,
    reason = "used by the import of the browser storage data (story 4.6)"
)]
/// A [`KeyValueStorage`] that keeps one user's values apart from everyone else's,
/// by storing each key under `toron.user.<user id>.` in the wrapped storage.
#[derive(Clone, Debug)]
pub struct ScopedStorage<S> {
    inner: S,
    prefix: String,
}

impl<S: KeyValueStorage> ScopedStorage<S> {
    /// Wraps `inner` so every key is scoped to `user`.
    #[allow(
        dead_code,
        reason = "used by the import of the browser storage data (story 4.6)"
    )]
    pub fn new(inner: S, user: &UserId) -> Self {
        Self {
            inner,
            prefix: format!("toron.user.{}.", user.as_str()),
        }
    }

    fn scoped(&self, key: &str) -> String {
        format!("{}{key}", self.prefix)
    }
}

impl<S: KeyValueStorage> KeyValueStorage for ScopedStorage<S> {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.inner.get(&self.scoped(key))
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        let key = self.scoped(key);
        self.inner.set(&key, value)
    }

    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        let key = self.scoped(key);
        self.inner.remove(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::InMemoryStorage;

    fn user(id: &str) -> UserId {
        UserId::parse(id).expect("valid user id")
    }

    #[test]
    fn users_do_not_see_each_others_values() {
        let shared = InMemoryStorage::default();
        let mut ada = ScopedStorage::new(shared, &user("11111111-1111-4111-8111-111111111111"));
        ada.set("toron.tasks.v1", "ada's").expect("set");

        let grace = ScopedStorage::new(
            ada.inner.clone(),
            &user("22222222-2222-4222-8222-222222222222"),
        );
        assert_eq!(grace.get("toron.tasks.v1").expect("get"), None);
        assert_eq!(
            ada.get("toron.tasks.v1").expect("get").as_deref(),
            Some("ada's")
        );
        assert_eq!(
            ada.inner
                .get("toron.user.11111111-1111-4111-8111-111111111111.toron.tasks.v1")
                .expect("get")
                .as_deref(),
            Some("ada's")
        );
    }

    #[test]
    fn removes_only_the_scoped_value() {
        let mut storage = ScopedStorage::new(
            InMemoryStorage::default(),
            &user("11111111-1111-4111-8111-111111111111"),
        );
        storage.set("key", "value").expect("set");
        storage.remove("key").expect("remove");
        assert_eq!(storage.get("key").expect("get"), None);
    }
}
