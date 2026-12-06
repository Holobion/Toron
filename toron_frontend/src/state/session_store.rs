use crate::{
    models::{AccessToken, Session},
    repositories::StoredSessionRepository,
    services::SignedIn,
    storage::{default_storage, AppStorage, StorageError},
};
use dioxus::prelude::*;

/// Who is signed in, shared by every view.
///
/// The [`Session`] is kept in local storage so a reload, even offline, stays signed in and shows
/// the user's local data. The [`AccessToken`] is kept in memory only, so a script reading
/// storage cannot steal it; it is lost on reload until the refresh flow gets a new one.
#[derive(Clone, Copy)]
pub struct SessionStore {
    session: Signal<Option<Session>>,
    access_token: Signal<Option<AccessToken>>,
    repository: Signal<StoredSessionRepository<AppStorage>>,
}

impl SessionStore {
    fn load() -> Self {
        let mut repository = StoredSessionRepository::new(default_storage());
        let session = repository.load().unwrap_or_else(|_| {
            let _ = repository.clear();
            None
        });
        Self {
            session: Signal::new(session),
            access_token: Signal::new(None),
            repository: Signal::new(repository),
        }
    }

    /// Returns the signed-in session, or `None` when nobody is signed in.
    pub fn current(&self) -> Option<Session> {
        self.session.read().clone()
    }

    /// Returns the access token of this page's sign-in, if it still has one.
    #[allow(dead_code, reason = "used by the sync API calls of Phase 4")]
    pub fn access_token(&self) -> Option<AccessToken> {
        self.access_token.read().clone()
    }

    /// Records a successful sign-in.
    ///
    /// Returns a [`StorageError`] when the session cannot be stored; nobody is then signed in.
    pub fn sign_in(&self, signed_in: SignedIn) -> Result<(), StorageError> {
        let mut repository = self.repository;
        repository.write().save(&signed_in.session)?;
        let (mut session, mut access_token) = (self.session, self.access_token);
        access_token.set(Some(signed_in.access_token));
        session.set(Some(signed_in.session));
        Ok(())
    }

    /// Signs out on this device: forgets the session and the token. Local task data stays,
    /// scoped to its user, for the next sign-in.
    pub fn sign_out(&self) {
        let mut repository = self.repository;
        let _ = repository.write().clear();
        let (mut session, mut access_token) = (self.session, self.access_token);
        access_token.set(None);
        session.set(None);
    }
}

/// Creates the [`SessionStore`] from local storage and makes it available to every descendant of the calling component.
pub fn provide_session_store() -> SessionStore {
    use_context_provider(SessionStore::load)
}

/// Returns the [`SessionStore`] provided by an ancestor; it must have been created with [`provide_session_store`].
pub fn use_session_store() -> SessionStore {
    use_context::<SessionStore>()
}
