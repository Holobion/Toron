use async_trait::async_trait;

use super::RepositoryError;
use crate::domain::{Timestamp, UserId};

/// Persistence of users, the owners of synchronized rows.
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Creates the user `id` at `now` unless it already exists.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn ensure_exists(&self, id: UserId, now: Timestamp) -> Result<(), RepositoryError>;
}
