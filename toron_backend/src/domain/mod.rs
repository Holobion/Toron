//! Validated domain types, mirroring `doc/DATA_MODEL.md` and the frontend models.

mod change;
mod contribution;
mod daily_plan;
mod email_address;
mod ids;
mod local_time;
mod password;
mod reminder;
mod task;
mod task_priority;
mod task_schedule;
mod task_status;
mod text;
mod timestamp;

pub use change::Change;
pub use contribution::Contribution;
pub use daily_plan::{DailyPlan, DailyPlanChanges};
pub use email_address::{EmailAddress, EmailError, MAX_EMAIL_LENGTH};
pub use ids::{ContributionId, DailyPlanId, IdError, ReminderId, TaskId, UserId};
pub use local_time::{LocalDate, LocalDateError, LocalDateTime, LocalDateTimeError};
pub use password::{MAX_PASSWORD_LENGTH, MIN_NEW_PASSWORD_LENGTH, Password, PasswordError};
pub use reminder::Reminder;
pub use task::{Task, TaskChanges, UpdatedBeforeCreated};
pub use task_priority::{TaskPriority, TaskPriorityError};
pub use task_schedule::{TaskSchedule, TaskScheduleError, TimeWindow};
pub use task_status::{TaskStatus, TaskStatusError};
pub use text::{
    ContributionContent, MAX_CONTENT_LENGTH, MAX_DESCRIPTION_LENGTH, MAX_TITLE_LENGTH,
    TaskDescription, TaskTitle, TextError,
};
pub use timestamp::{Timestamp, TimestampError};
