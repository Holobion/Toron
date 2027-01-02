//! Domain models used across the frontend.

mod access_token;
mod carry_over;
mod civil;
mod contribution;
mod contribution_content;
mod contribution_id;
mod daily_plan;
mod daily_plan_id;
mod day_agenda;
mod day_part;
mod day_plan;
mod email_address;
mod excerpt;
mod folded_text;
mod home_view;
mod local_time;
mod password;
mod reminder;
mod reminder_id;
mod reminder_queue;
mod ritual_step;
mod schedule_draft;
mod session;
mod task;
mod task_description;
mod task_edit;
mod task_filter;
mod task_id;
mod task_priority;
mod task_schedule;
mod task_search;
mod task_status;
mod task_title;
#[cfg(test)]
mod test_task;
mod timestamp;
mod triage;
mod user_id;

pub use access_token::AccessToken;
pub use carry_over::{leftovers, postponed_day};
pub use contribution::Contribution;
#[allow(unused_imports)]
pub use contribution_content::{ContributionContent, ContributionContentError, MAX_CONTENT_LENGTH};
pub use contribution_id::ContributionId;
pub use daily_plan::DailyPlan;
pub use daily_plan_id::DailyPlanId;
pub use day_agenda::DayAgenda;
pub use day_part::DayPart;
pub use day_plan::{DayPlan, DaySlot};
#[allow(unused_imports)]
pub use email_address::{EmailAddress, EmailError, MAX_EMAIL_LENGTH};
pub use home_view::HomeView;
#[allow(unused_imports)]
pub use local_time::{LocalDate, LocalDateTime, LocalTimeError, TimeOfDay, Weekday};
#[allow(unused_imports)]
pub use password::{Password, PasswordError, MAX_PASSWORD_LENGTH, MIN_NEW_PASSWORD_LENGTH};
pub use reminder::{planning_reminder, task_reminder, undated_count, Reminder, ReminderSubject};
pub use reminder_id::ReminderId;
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(unused_imports, reason = "only the browser build shows reminders")
)]
pub use reminder_queue::ReminderQueue;
pub use ritual_step::{RitualBacklog, RitualStep};
pub use schedule_draft::{captured_schedule, ScheduleDraft, ScheduleDraftError, ScheduleKind};
pub use session::Session;
#[allow(unused_imports)]
pub use task::{NewTask, SyncStatus, Task};
#[allow(unused_imports)]
pub use task_description::{TaskDescription, TaskDescriptionError, MAX_DESCRIPTION_LENGTH};
pub use task_edit::TaskEdit;
pub use task_filter::TaskFilter;
pub use task_id::TaskId;
pub use task_priority::TaskPriority;
#[allow(unused_imports)]
pub use task_schedule::{TaskSchedule, TaskScheduleError, TimeWindow};
pub use task_search::{SearchIndex, SearchQuery, TaskMatch};
pub use task_status::TaskStatus;
#[allow(unused_imports)]
pub use task_title::{TaskTitle, TaskTitleError, MAX_TITLE_LENGTH};
#[cfg(test)]
pub use test_task::test_task;
#[allow(
    unused_imports,
    reason = "the error is returned by Timestamp::parse_rfc3339"
)]
pub use timestamp::{Timestamp, TimestampError};
pub use triage::{new_captures, MissingField};
pub use user_id::UserId;
