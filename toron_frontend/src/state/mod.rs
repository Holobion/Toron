//! Application state shared by every view through the Dioxus context.

mod session_store;
mod store_error;
mod task_store;

pub use session_store::{provide_session_store, use_session_store};
pub use store_error::StoreError;
pub use task_store::{provide_task_store, use_task_store};
