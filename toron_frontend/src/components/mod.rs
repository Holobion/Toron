//! Reusable UI components for the Toron frontend.

mod navbar;
pub use navbar::Navbar;

pub mod labels;
pub mod schedule_labels;

mod auth_form;
pub use auth_form::{AuthForm, AuthMode};

mod session_guard;
pub use session_guard::{RequireSession, RequireSignedOut};

mod task_list;
pub use task_list::TaskList;

mod task_status_badge;
pub use task_status_badge::TaskStatusBadge;

mod task_priority_badge;
pub use task_priority_badge::TaskPriorityBadge;

mod priority_select;
pub use priority_select::PrioritySelect;

mod schedule_editor;
pub use schedule_editor::ScheduleEditor;

mod task_edit_form;
pub use task_edit_form::TaskEditForm;

mod activity_log;
pub use activity_log::ActivityLog;

mod task_filter_bar;
pub use task_filter_bar::TaskFilterBar;

mod legacy_import_offer;
pub use legacy_import_offer::LegacyImportOffer;

mod sync_indicator;
pub use sync_indicator::SyncIndicator;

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
