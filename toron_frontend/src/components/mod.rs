//! Reusable UI components for the Toron frontend.

mod navbar;
pub use navbar::Navbar;

pub mod labels;
pub mod schedule_labels;

mod auth_form;
pub use auth_form::{AuthForm, AuthMode};

mod session_guard;
pub use session_guard::{RequireSession, RequireSignedOut};

mod task_item;
pub use task_item::TaskItem;

mod task_list;
pub use task_list::{TaskList, TaskListActions};

mod today_view;
pub use today_view::TodayView;

mod task_status_badge;
pub use task_status_badge::TaskStatusBadge;

mod task_priority_badge;
pub use task_priority_badge::TaskPriorityBadge;

mod priority_select;
pub use priority_select::PrioritySelect;

mod schedule_editor;
pub use schedule_editor::ScheduleEditor;

mod schedule_picker;
pub use schedule_picker::SchedulePicker;

mod reminder_settings;
pub use reminder_settings::ReminderSettings;

mod reminder_watcher;
pub use reminder_watcher::ReminderWatcher;

mod day_choice;
pub use day_choice::DayChoice;

mod triage_list;
pub use triage_list::{TriageActions, TriageList};

mod leftover_list;
pub use leftover_list::{LeftoverActions, LeftoverList};

mod carried_over_badge;
pub use carried_over_badge::CarriedOverBadge;

mod to_deepen_badge;
pub use to_deepen_badge::ToDeepenBadge;

mod to_deepen_button;
pub use to_deepen_button::ToDeepenButton;

mod planned_list;
pub use planned_list::{PlannedList, PlanningTask};

mod suggestion_list;
pub use suggestion_list::SuggestionList;

mod top_task_choice;
pub use top_task_choice::TopTaskChoice;

mod ritual_progress;
pub use ritual_progress::RitualProgress;

mod ritual_banner;
pub use ritual_banner::RitualBanner;

mod undo_bar;
pub use undo_bar::UndoBar;

mod task_edit_form;
pub use task_edit_form::TaskEditForm;

mod activity_log;
pub use activity_log::ActivityLog;

mod home_view_bar;
pub use home_view_bar::HomeViewBar;

mod search_field;
pub use search_field::SearchField;

mod search_results;
pub use search_results::SearchResultsView;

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
