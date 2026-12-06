use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::TimeDelta;
use uuid::Uuid;

use super::{Clock, ServiceError};
use crate::{
    auth::{
        AccessToken, PasswordDigest, PasswordHasher, RateLimiter, RefreshToken, TokenError,
        TokenIssuer,
    },
    domain::{EmailAddress, Password, Timestamp, UserId},
    repositories::{
        AccountRepository, NewAccount, NewRefreshToken, RefreshTokenRepository, StoredRefreshToken,
    },
};

/// Failed sign-ins allowed per email address in [`FAILED_SIGN_IN_WINDOW`].
pub const FAILED_SIGN_IN_LIMIT: u32 = 10;
/// Window over which failed sign-ins per email address are counted.
pub const FAILED_SIGN_IN_WINDOW: Duration = Duration::from_secs(15 * 60);

/// How long a refresh token stays valid if it is not used; each use issues a new one, so a
/// user who comes back within this delay, even after a long time offline, stays signed in.
pub const REFRESH_TOKEN_TTL: TimeDelta = TimeDelta::days(30);
/// How long after a rotation the old refresh token still gets an access token (without a new
/// refresh token), so two tabs refreshing at once do not sign the user out. Past it, a reused
/// token is treated as stolen and its whole family is revoked.
pub const REFRESH_REUSE_GRACE: TimeDelta = TimeDelta::seconds(30);

/// What a successful sign-in or refresh gives the client.
#[derive(Debug)]
pub struct Grant {
    pub access: AccessToken,
    /// The refresh token to use next time; `None` when the client already received it (a
    /// concurrent refresh inside [`REFRESH_REUSE_GRACE`]).
    pub refresh: Option<RefreshToken>,
}

/// Account use cases: sign up, sign in, refresh and sign out. Answers never reveal whether an email address has an
/// account.
#[derive(Clone)]
pub struct AuthService {
    accounts: Arc<dyn AccountRepository>,
    refresh_tokens: Arc<dyn RefreshTokenRepository>,
    hasher: Arc<PasswordHasher>,
    issuer: TokenIssuer,
    clock: Arc<dyn Clock>,
    failed_sign_ins: Arc<RateLimiter<EmailAddress>>,
}

impl AuthService {
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        refresh_tokens: Arc<dyn RefreshTokenRepository>,
        hasher: Arc<PasswordHasher>,
        issuer: TokenIssuer,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            accounts,
            refresh_tokens,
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

    /// Checks `password` for the account of `email` and issues an access token and the first
    /// refresh token of a new family.
    ///
    /// Returns [`ServiceError::InvalidCredentials`] when the address has no account or the
    /// password is wrong (the same answer and comparable timing in both cases), and
    /// [`ServiceError::TooManyAttempts`] after [`FAILED_SIGN_IN_LIMIT`] failures for the address.
    pub async fn login(
        &self,
        email: EmailAddress,
        password: Password,
    ) -> Result<Grant, ServiceError> {
        self.failed_sign_ins
            .check(&email, Instant::now())
            .map_err(ServiceError::TooManyAttempts)?;
        let account = self.accounts.find_by_email(&email).await?;
        let digest = account.as_ref().map(|account| account.password.clone());
        let verified = self.verify(password, digest).await?;
        match account {
            Some(account) if verified => {
                let now = self.clock.now();
                self.purge_expired_refresh_tokens(now).await;
                let refresh = self
                    .store_refresh_token(account.user_id, Uuid::new_v4(), now)
                    .await?;
                Ok(Grant {
                    access: self.issue(account.user_id, now)?,
                    refresh: Some(refresh),
                })
            }
            _ => {
                let _ = self.failed_sign_ins.hit(&email, Instant::now());
                Err(ServiceError::InvalidCredentials)
            }
        }
    }

    /// Exchanges a refresh token for a new access token and its successor refresh token. The
    /// successor is stored before the old token is marked used, so a failure in between loses
    /// nothing. The token is single use: a second use inside [`REFRESH_REUSE_GRACE`] only gets an access
    /// token, a later one revokes the whole family.
    ///
    /// Returns [`ServiceError::InvalidSession`] when the token is unknown, expired, revoked or
    /// reused, and a repository error when the store fails.
    pub async fn refresh(&self, token: &RefreshToken) -> Result<Grant, ServiceError> {
        let now = self.clock.now();
        let stored = self.find_active(token, now).await?;
        if let Some(rotated_at) = stored.rotated_at {
            return self.reused(&stored, rotated_at, now).await;
        }
        let successor = self
            .store_refresh_token(stored.user_id, stored.family_id, now)
            .await?;
        if !self.refresh_tokens.mark_rotated(stored.id, now).await? {
            let current = self.find_active(token, now).await?;
            return self
                .reused(&current, current.rotated_at.unwrap_or(now), now)
                .await;
        }
        Ok(Grant {
            access: self.issue(stored.user_id, now)?,
            refresh: Some(successor),
        })
    }

    /// Signs out: revokes the family of `token`, so neither it nor any token issued from the
    /// same sign-in works any more. An unknown token is ignored.
    ///
    /// Returns a repository error when the store fails.
    pub async fn logout(&self, token: &RefreshToken) -> Result<(), ServiceError> {
        if let Some(stored) = self.refresh_tokens.find(&token.digest()).await? {
            self.refresh_tokens
                .revoke_family(stored.family_id, self.clock.now())
                .await?;
        }
        Ok(())
    }

    async fn purge_expired_refresh_tokens(&self, now: Timestamp) {
        if let Err(error) = self.refresh_tokens.purge_expired(now).await {
            tracing::warn!(%error, "could not delete expired refresh tokens");
        }
    }

    async fn find_active(
        &self,
        token: &RefreshToken,
        now: Timestamp,
    ) -> Result<StoredRefreshToken, ServiceError> {
        match self.refresh_tokens.find(&token.digest()).await? {
            Some(stored) if stored.revoked_at.is_none() && stored.expires_at > now => Ok(stored),
            _ => Err(ServiceError::InvalidSession),
        }
    }

    async fn reused(
        &self,
        stored: &StoredRefreshToken,
        rotated_at: Timestamp,
        now: Timestamp,
    ) -> Result<Grant, ServiceError> {
        if now.as_datetime() - rotated_at.as_datetime() <= REFRESH_REUSE_GRACE {
            return Ok(Grant {
                access: self.issue(stored.user_id, now)?,
                refresh: None,
            });
        }
        self.refresh_tokens
            .revoke_family(stored.family_id, now)
            .await?;
        tracing::warn!(user = %stored.user_id, "refresh token reused; its family is revoked");
        Err(ServiceError::InvalidSession)
    }

    async fn store_refresh_token(
        &self,
        user_id: UserId,
        family_id: Uuid,
        now: Timestamp,
    ) -> Result<RefreshToken, ServiceError> {
        let token =
            RefreshToken::generate().map_err(|error| ServiceError::Internal(error.to_string()))?;
        self.refresh_tokens
            .insert(&NewRefreshToken {
                id: Uuid::new_v4(),
                family_id,
                user_id,
                digest: token.digest(),
                created_at: now,
                expires_at: Timestamp::from_datetime(now.as_datetime() + REFRESH_TOKEN_TTL),
            })
            .await?;
        Ok(token)
    }

    fn issue(&self, user_id: UserId, now: Timestamp) -> Result<AccessToken, ServiceError> {
        self.issuer
            .issue(user_id, now)
            .map_err(|error| ServiceError::Internal(error.to_string()))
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
