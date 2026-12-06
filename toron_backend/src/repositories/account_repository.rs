use async_trait::async_trait;

use super::{RepositoryError, WriteOutcome};
use crate::{
    auth::PasswordDigest,
    domain::{EmailAddress, Timestamp, UserId},
};

/// A new user with its sign-in credentials, before it is stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewAccount {
    pub user_id: UserId,
    pub email: EmailAddress,
    pub password: PasswordDigest,
    pub created_at: Timestamp,
}

/// The credentials stored for an email address.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredAccount {
    pub user_id: UserId,
    pub password: PasswordDigest,
}

/// Persistence of accounts: a user row and its credentials, kept out of synchronization.
#[async_trait]
pub trait AccountRepository: Send + Sync {
    /// Creates the user and its credentials together.
    /// [`WriteOutcome::Skipped`] means the email address already has an account; nothing is
    /// written then.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn create(&self, account: &NewAccount) -> Result<WriteOutcome, RepositoryError>;

    /// Returns the account of `email`, or `None` when there is none.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the stored row is invalid.
    async fn find_by_email(
        &self,
        email: &EmailAddress,
    ) -> Result<Option<StoredAccount>, RepositoryError>;
}
