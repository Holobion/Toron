//! Validated domain types, mirroring `doc/DATA_MODEL.md` and the frontend models.

mod contribution;
mod ids;
mod task;
mod task_status;
mod text;
mod timestamp;

pub use contribution::Contribution;
pub use ids::{ContributionId, IdError, TaskId, UserId};
pub use task::{Task, TaskChanges, UpdatedBeforeCreated};
pub use task_status::{TaskStatus, TaskStatusError};
pub use text::{
    ContributionContent, MAX_CONTENT_LENGTH, MAX_DESCRIPTION_LENGTH, MAX_TITLE_LENGTH,
    TaskDescription, TaskTitle, TextError,
};
pub use timestamp::{Timestamp, TimestampError};
