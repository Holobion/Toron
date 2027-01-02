use crate::{
    models::{Reminder, ReminderId, Timestamp},
    storage::StorageError,
};

/// Persistence port for the reminders already shown, on this device or another one.
pub trait ReminderRepository {
    /// Returns whether the reminder `id` was already shown.
    fn was_shown(&self, id: ReminderId) -> bool;

    /// Records that `reminder` was shown at `shown_at`.
    ///
    /// Returns a [`StorageError`] when it cannot be stored.
    fn record(&mut self, reminder: &Reminder, shown_at: Timestamp) -> Result<(), StorageError>;
}
