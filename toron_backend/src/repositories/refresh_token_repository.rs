use async_trait::async_trait;
use uuid::Uuid;

use super::RepositoryError;
use crate::{
    auth::RefreshTokenDigest,
    domain::{Timestamp, UserId},
};

/// A refresh token to store. Tokens issued from one sign-in, rotation after rotation, share a
/// `family_id`, so a stolen and replayed token revokes the whole chain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewRefreshToken {
    pub id: Uuid,
    pub family_id: Uuid,
    pub user_id: UserId,
    pub digest: RefreshTokenDigest,
    pub created_at: Timestamp,
    pub expires_at: Timestamp,
}

/// A stored refresh token and what happened to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredRefreshToken {
    pub id: Uuid,
    pub family_id: Uuid,
    pub user_id: UserId,
    pub expires_at: Timestamp,
    /// When it was exchanged for its successor; a token is used once.
    pub rotated_at: Option<Timestamp>,
    /// When its family was revoked (sign-out or detected reuse).
    pub revoked_at: Option<Timestamp>,
}

/// Persistence of refresh tokens, by digest only. Server-only: never synchronized.
#[async_trait]
pub trait RefreshTokenRepository: Send + Sync {
    /// Stores a new token.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn insert(&self, token: &NewRefreshToken) -> Result<(), RepositoryError>;

    /// Returns the token stored under `digest`, or `None` when there is none.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the row is invalid.
    async fn find(
        &self,
        digest: &RefreshTokenDigest,
    ) -> Result<Option<StoredRefreshToken>, RepositoryError>;

    /// Marks the token `id` as rotated at `at`, only if it was neither rotated nor revoked.
    /// Returns whether this call rotated it, so two concurrent uses cannot both succeed.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn mark_rotated(&self, id: Uuid, at: Timestamp) -> Result<bool, RepositoryError>;

    /// Deletes every token that expired before `now`.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn purge_expired(&self, now: Timestamp) -> Result<(), RepositoryError>;

    /// Revokes every token of `family_id` not revoked yet.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn revoke_family(&self, family_id: Uuid, at: Timestamp) -> Result<(), RepositoryError>;
}
