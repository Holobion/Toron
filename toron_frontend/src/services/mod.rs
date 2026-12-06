//! Application services containing task and account use cases.

mod auth_client;
mod auth_error;
mod clock;
mod contribution_service;
mod id_generator;
mod task_service;
mod uuid_generator;

pub use auth_client::{AuthClient, SignedIn};
pub use auth_error::AuthError;
#[cfg(test)]
pub use clock::StepClock;
pub use clock::{Clock, SystemClock};
pub use contribution_service::ContributionService;
pub use id_generator::IdGenerator;
#[cfg(test)]
pub use id_generator::SequentialIdGenerator;
pub use task_service::TaskService;
pub use uuid_generator::UuidGenerator;
