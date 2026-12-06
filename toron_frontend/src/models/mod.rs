//! Domain models used across the frontend.

mod access_token;
mod contribution;
mod contribution_content;
mod contribution_id;
mod email_address;
mod password;
mod session;
mod task;
mod task_description;
mod task_filter;
mod task_id;
mod task_status;
mod task_title;
mod timestamp;
mod user_id;

pub use access_token::AccessToken;
pub use contribution::Contribution;
#[allow(unused_imports)]
pub use contribution_content::{ContributionContent, ContributionContentError, MAX_CONTENT_LENGTH};
pub use contribution_id::ContributionId;
#[allow(unused_imports)]
pub use email_address::{EmailAddress, EmailError, MAX_EMAIL_LENGTH};
#[allow(unused_imports)]
pub use password::{Password, PasswordError, MAX_PASSWORD_LENGTH, MIN_NEW_PASSWORD_LENGTH};
pub use session::Session;
#[allow(unused_imports)]
pub use task::{NewTask, SyncStatus, Task};
#[allow(unused_imports)]
pub use task_description::{TaskDescription, TaskDescriptionError, MAX_DESCRIPTION_LENGTH};
pub use task_filter::TaskFilter;
pub use task_id::TaskId;
pub use task_status::TaskStatus;
#[allow(unused_imports)]
pub use task_title::{TaskTitle, TaskTitleError, MAX_TITLE_LENGTH};
#[allow(
    unused_imports,
    reason = "the error is returned by Timestamp::parse_rfc3339"
)]
pub use timestamp::{Timestamp, TimestampError};
pub use user_id::UserId;
