use crate::{
    models::{AccessToken, Session},
    repositories::StoredSessionRepository,
    services::{restore_action, AuthClient, Clock, RestoreAction, SignedIn, SystemClock},
    storage::{default_storage, AppStorage, StorageError},
    sync::TokenSource,
};
use dioxus::prelude::*;

/// Tokens that expire sooner than this are refreshed before use.
const TOKEN_MARGIN_SECONDS: u64 = 60;

fn now_seconds() -> u64 {
    SystemClock.now().as_millis() / 1000
}

/// Who is signed in, shared by every view.
///
/// The [`Session`] is kept in local storage so a reload, even offline, stays signed in and shows
/// the user's local data. The [`AccessToken`] is kept in memory only, so a script reading
/// storage cannot steal it; after a reload, [`Self::restore`] gets a new one with the
/// `HttpOnly` refresh cookie.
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
    pub fn access_token(&self) -> Option<AccessToken> {
        self.access_token.read().clone()
    }

    /// Returns an access token that stays valid for at least a minute, refreshing it with the
    /// refresh cookie when needed. Returns `None` when nobody is signed in or the backend cannot
    /// be reached (the user stays signed in and the caller retries later).
    pub async fn valid_token(&self) -> Option<AccessToken> {
        let current = self.access_token()?;
        if current.is_valid_for(now_seconds(), TOKEN_MARGIN_SECONDS) {
            return Some(current);
        }
        self.refreshed_token().await
    }

    /// Gets a new access token with the refresh cookie, whatever the current one looks like.
    /// A refusal from the backend signs the user out. Returns `None` when no token could be had.
    pub async fn refreshed_token(&self) -> Option<AccessToken> {
        let session = self.current()?;
        let outcome = AuthClient::for_current_origin().refresh().await;
        match restore_action(&session, outcome) {
            RestoreAction::UseToken(token) => {
                let mut access_token = self.access_token;
                access_token.set(Some(token.clone()));
                Some(token)
            }
            RestoreAction::SignOut => {
                self.forget();
                None
            }
            RestoreAction::StayOffline => None,
        }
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

    /// Gets a fresh access token for the stored session, if any. Only a refusal from the
    /// backend signs the user out; offline, the user stays signed in with their local data.
    pub async fn restore(&self) {
        let Some(session) = self.current() else {
            return;
        };
        let outcome = AuthClient::for_current_origin().refresh().await;
        match restore_action(&session, outcome) {
            RestoreAction::UseToken(token) => {
                let mut access_token = self.access_token;
                access_token.set(Some(token));
            }
            RestoreAction::SignOut => self.forget(),
            RestoreAction::StayOffline => {}
        }
    }

    /// Signs out: asks the backend to revoke the session (best effort), then forgets it on
    /// this device. Local task data stays, scoped to its user, for the next sign-in.
    pub async fn sign_out(&self) {
        AuthClient::for_current_origin().sign_out().await;
        self.forget();
    }

    fn forget(&self) {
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

impl TokenSource for SessionStore {
    async fn valid_token(&self) -> Option<AccessToken> {
        SessionStore::valid_token(self).await
    }

    async fn refreshed_token(&self) -> Option<AccessToken> {
        SessionStore::refreshed_token(self).await
    }
}
