//! Domain models used across the frontend.

mod task;
mod task_description;
mod task_id;
mod task_status;
mod task_title;
mod timestamp;

#[allow(unused_imports)]
pub use task::{NewTask, SyncStatus, Task};
#[allow(unused_imports)]
pub use task_description::{TaskDescription, TaskDescriptionError, MAX_DESCRIPTION_LENGTH};
#[allow(unused_imports)]
pub use task_id::{TaskId, TaskIdError};
pub use task_status::TaskStatus;
#[allow(unused_imports)]
pub use task_title::{TaskTitle, TaskTitleError, MAX_TITLE_LENGTH};
pub use timestamp::Timestamp;
