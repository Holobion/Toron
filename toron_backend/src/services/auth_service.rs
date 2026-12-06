use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use uuid::Uuid;

use super::{Clock, ServiceError};
use crate::{
    auth::{AccessToken, PasswordDigest, PasswordHasher, RateLimiter, TokenError, TokenIssuer},
    domain::{EmailAddress, Password, UserId},
    repositories::{AccountRepository, NewAccount},
};

/// Failed sign-ins allowed per email address in [`FAILED_SIGN_IN_WINDOW`].
pub const FAILED_SIGN_IN_LIMIT: u32 = 10;
/// Window over which failed sign-ins per email address are counted.
pub const FAILED_SIGN_IN_WINDOW: Duration = Duration::from_secs(15 * 60);

/// Account use cases: sign up and sign in. Answers never reveal whether an email address has an
/// account.
#[derive(Clone)]
pub struct AuthService {
    accounts: Arc<dyn AccountRepository>,
    hasher: Arc<PasswordHasher>,
    issuer: TokenIssuer,
    clock: Arc<dyn Clock>,
    failed_sign_ins: Arc<RateLimiter<EmailAddress>>,
}

impl AuthService {
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        hasher: Arc<PasswordHasher>,
        issuer: TokenIssuer,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            accounts,
            hasher,
            issuer,
            clock,
            failed_sign_ins: Arc::new(RateLimiter::new(
                FAILED_SIGN_IN_LIMIT,
                FAILED_SIGN_IN_WINDOW,
            )),
        }
    }

    /// Verifies an access token at the current time and returns the user it was issued to.
    ///
    /// Returns the [`TokenError`] describing why the token is not valid.
    pub fn authenticate(&self, token: &str) -> Result<UserId, TokenError> {
        self.issuer.verify(token, self.clock.now())
    }

    /// Creates an account for `email`. When the address already has one, nothing changes and
    /// the call succeeds all the same (after the same hashing work), so the answer does not
    /// reveal it.
    ///
    /// Returns [`ServiceError::Internal`] when hashing fails, or a repository error.
    pub async fn register(
        &self,
        email: EmailAddress,
        password: Password,
    ) -> Result<(), ServiceError> {
        let digest = self.hash(password).await?;
        let user_id = UserId::from_uuid(Uuid::new_v4())
            .map_err(|error| ServiceError::Internal(error.to_string()))?;
        let account = NewAccount {
            user_id,
            email,
            password: digest,
            created_at: self.clock.now(),
        };
        self.accounts.create(&account).await?;
        Ok(())
    }

    /// Checks `password` for the account of `email` and issues an access token.
    ///
    /// Returns [`ServiceError::InvalidCredentials`] when the address has no account or the
    /// password is wrong (the same answer and comparable timing in both cases), and
    /// [`ServiceError::TooManyAttempts`] after [`FAILED_SIGN_IN_LIMIT`] failures for the address.
    pub async fn login(
        &self,
        email: EmailAddress,
        password: Password,
    ) -> Result<AccessToken, ServiceError> {
        self.failed_sign_ins
            .check(&email, Instant::now())
            .map_err(ServiceError::TooManyAttempts)?;
        let account = self.accounts.find_by_email(&email).await?;
        let digest = account.as_ref().map(|account| account.password.clone());
        let verified = self.verify(password, digest).await?;
        match account {
            Some(account) if verified => self
                .issuer
                .issue(account.user_id, self.clock.now())
                .map_err(|error| ServiceError::Internal(error.to_string())),
            _ => {
                // The limit was checked above; a race past it only lets one more attempt through.
                let _ = self.failed_sign_ins.hit(&email, Instant::now());
                Err(ServiceError::InvalidCredentials)
            }
        }
    }

    async fn hash(&self, password: Password) -> Result<PasswordDigest, ServiceError> {
        let hasher = self.hasher.clone();
        tokio::task::spawn_blocking(move || hasher.hash(&password))
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))?
            .map_err(|error| ServiceError::Internal(error.to_string()))
    }

    async fn verify(
        &self,
        password: Password,
        digest: Option<PasswordDigest>,
    ) -> Result<bool, ServiceError> {
        let hasher = self.hasher.clone();
        tokio::task::spawn_blocking(move || hasher.verify(&password, digest.as_ref()))
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))
    }
}
