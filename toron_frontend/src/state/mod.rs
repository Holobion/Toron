//! Application state shared by every view through the Dioxus context.

mod day_changes;
mod session_store;
mod store_error;
mod task_store;
mod undo;
mod user_sync;

pub use session_store::{provide_session_store, use_session_store, SessionStore};
pub use store_error::StoreError;
pub use task_store::{provide_task_store, use_task_store, TaskStore};
pub use undo::{Undo, UndoableAction};
