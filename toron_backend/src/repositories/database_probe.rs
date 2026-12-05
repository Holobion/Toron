use async_trait::async_trait;

use super::RepositoryError;

/// Checks that the database answers, for the health endpoint.
#[async_trait]
pub trait DatabaseProbe: Send + Sync {
    /// Runs a trivial query.
    ///
    /// Returns a [`RepositoryError`] when the database does not answer.
    async fn ping(&self) -> Result<(), RepositoryError>;
}
