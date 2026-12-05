//! Application state shared by every view through the Dioxus context.

mod task_store;

pub use task_store::{provide_task_store, use_task_store};
