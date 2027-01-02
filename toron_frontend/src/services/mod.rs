//! Application services containing task and account use cases.

mod auth_client;
mod auth_error;
mod clock;
mod contribution_service;
mod id_generator;
mod legacy_import;
mod local_calendar;
mod planning_service;
mod refresh_error;
mod reminder_service;
mod session_restore;
mod task_service;
mod uuid_generator;

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(unused_imports, reason = "used by the browser sync connection")
)]
pub use auth_client::current_origin;
pub use auth_client::{AuthClient, Refreshed, SignedIn};
pub use auth_error::AuthError;
#[cfg(test)]
pub use clock::StepClock;
pub use clock::{Clock, SystemClock};
pub use contribution_service::ContributionService;
pub use id_generator::IdGenerator;
#[cfg(test)]
pub use id_generator::SequentialIdGenerator;
pub use legacy_import::{answer_offer, find_legacy_data, LegacyData};
pub use local_calendar::local_now;
pub use planning_service::PlanningService;
pub use refresh_error::RefreshError;
pub use reminder_service::ReminderService;
pub use session_restore::{restore_action, RestoreAction};
pub use task_service::TaskService;
pub use uuid_generator::UuidGenerator;
