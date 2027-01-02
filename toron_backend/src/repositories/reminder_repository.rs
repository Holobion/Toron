use async_trait::async_trait;

use super::{RepositoryError, WriteOutcome};
use crate::domain::{Reminder, Timestamp, UserId};

/// Persistence of the reminders already shown.
#[async_trait]
pub trait ReminderRepository: Send + Sync {
    /// Inserts `reminder`. When the same one was already recorded, the earliest `shown_at` is kept.
    /// [`WriteOutcome::Skipped`] means the reminder of another owner has that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn record(&self, reminder: &Reminder) -> Result<WriteOutcome, RepositoryError>;

    /// Removes the reminders of `owner` shown before `limit`.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn forget_before(&self, owner: UserId, limit: Timestamp) -> Result<(), RepositoryError>;
}
