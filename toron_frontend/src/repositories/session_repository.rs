use crate::{
    models::Session,
    storage::{KeyValueStorage, StorageError},
};

const SESSION_KEY: &str = "toron.session.v1";

/// Keeps the [`Session`] of this device in a [`KeyValueStorage`], so a reload stays signed in.
#[derive(Clone, Debug)]
pub struct StoredSessionRepository<S> {
    storage: S,
}

impl<S: KeyValueStorage> StoredSessionRepository<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    /// Returns the stored session, or `None` when nobody is signed in.
    ///
    /// Returns [`StorageError::Corrupted`] when the stored value is not a valid session, and
    /// [`StorageError::Unavailable`] when the storage cannot be read.
    pub fn load(&self) -> Result<Option<Session>, StorageError> {
        match self.storage.get(SESSION_KEY)? {
            None => Ok(None),
            Some(text) => {
                serde_json::from_str(&text)
                    .map(Some)
                    .map_err(|_| StorageError::Corrupted {
                        key: SESSION_KEY.to_owned(),
                    })
            }
        }
    }

    /// Stores `session`, replacing any previous one.
    ///
    /// Returns [`StorageError::WriteFailed`] or [`StorageError::Unavailable`] when it cannot be written.
    pub fn save(&mut self, session: &Session) -> Result<(), StorageError> {
        let text = serde_json::to_string(session).map_err(|_| StorageError::WriteFailed {
            key: SESSION_KEY.to_owned(),
        })?;
        self.storage.set(SESSION_KEY, &text)
    }

    /// Forgets the stored session.
    ///
    /// Returns [`StorageError::Unavailable`] when the storage cannot be used.
    pub fn clear(&mut self) -> Result<(), StorageError> {
        self.storage.remove(SESSION_KEY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::{EmailAddress, UserId},
        storage::InMemoryStorage,
    };

    fn session() -> Session {
        Session {
            user_id: UserId::parse("11111111-1111-4111-8111-111111111111").expect("id"),
            email: EmailAddress::parse("ada@example.org").expect("email"),
        }
    }

    #[test]
    fn saves_loads_and_clears_the_session() {
        let mut repository = StoredSessionRepository::new(InMemoryStorage::default());
        assert_eq!(repository.load().expect("load"), None);

        repository.save(&session()).expect("save");
        assert_eq!(repository.load().expect("load"), Some(session()));

        repository.clear().expect("clear");
        assert_eq!(repository.load().expect("load"), None);
    }

    #[test]
    fn refuses_a_tampered_session() {
        let mut storage = InMemoryStorage::default();
        storage
            .set(
                SESSION_KEY,
                r#"{"user_id":"../x","email":"ada@example.org"}"#,
            )
            .expect("set");
        assert_eq!(
            StoredSessionRepository::new(storage).load(),
            Err(StorageError::Corrupted {
                key: SESSION_KEY.to_owned()
            })
        );
    }
}
