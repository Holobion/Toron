use super::{LocalDateTime, ReminderId, TaskId, Timestamp, UserId};

/// A reminder that was shown to its owner on one of their devices, recorded so that the others do
/// not show it again.
///
/// Its id is derived from what it is about and when ([`ReminderId::for_moment`]).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reminder {
    pub id: ReminderId,
    pub owner_id: UserId,
    /// The task to do, or `None` for the reminder to plan the next day.
    pub task_id: Option<TaskId>,
    pub due_at: LocalDateTime,
    pub shown_at: Timestamp,
}
