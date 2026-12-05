//! Reusable UI components for the Toron frontend.

mod navbar;
pub use navbar::Navbar;

pub mod labels;

mod task_list;
pub use task_list::TaskList;

mod task_status_badge;
pub use task_status_badge::TaskStatusBadge;

mod task_edit_form;
pub use task_edit_form::TaskEditForm;

mod activity_log;
pub use activity_log::ActivityLog;

mod task_filter_bar;
pub use task_filter_bar::TaskFilterBar;

mod quick_capture;
pub use quick_capture::QuickCapture;

mod task_detail;
pub use task_detail::TaskDetail;

#[allow(
    dead_code,
    reason = "vendored dioxus-components library, not every variant is used yet"
)]
pub mod badge;
#[allow(
    dead_code,
    reason = "vendored dioxus-components library, not every variant is used yet"
)]
pub mod button;
#[allow(
    dead_code,
    reason = "vendored dioxus-components library, not every variant is used yet"
)]
pub mod card;
