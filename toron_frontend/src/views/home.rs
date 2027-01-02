use crate::{
    components::{
        labels::{empty_list_label, store_error_label},
        HomeViewBar, LegacyImportOffer, QuickCapture, ReminderSettings, RitualBanner, TaskList,
        TaskListActions, TodayView,
    },
    models::{DayPlan, HomeView, TaskFilter, TaskId},
    state::use_task_store,
    Route,
};
use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    let store = use_task_store();
    let navigator = use_navigator();
    let today = store.today();
    let view = store.home_view();
    let tasks = store.tasks();
    let top_task = store.daily_plan(today).and_then(|plan| plan.top_task_id);
    let actions = TaskListActions {
        on_select: use_callback(move |id: TaskId| {
            navigator.push(Route::TaskPage { id });
        }),
        on_toggle: use_callback(move |id: TaskId| store.toggle_done(&id)),
        on_assign_today: use_callback(move |id: TaskId| store.assign_to_today(&id)),
    };

    rsx! {
        section { id: "tasks",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{store_error_label(&error)}" }
            }
            LegacyImportOffer {}
            h2 { "Mes tâches" }
            HomeViewBar { views: view.offered(&tasks), selected: view, on_select: move |next| store.set_home_view(next) }
            match view {
                HomeView::Today => rsx! {
                    if let Some(day) = store.day_waiting_for_a_plan() {
                        RitualBanner { day, today }
                    }
                    TodayView {
                        plan: DayPlan::of(tasks, today, top_task.as_ref()),
                        today,
                        actions,
                        on_show_undated: move |_| store.set_home_view(HomeView::List(TaskFilter::Active)),
                    }
                },
                HomeView::List(filter) => rsx! {
                    TaskList {
                        tasks: filter.select(tasks),
                        today,
                        empty_message: empty_list_label(filter).to_owned(),
                        actions,
                    }
                },
            }
            ReminderSettings {}
            QuickCapture { today, on_add: move |task| store.add_task(task) }
        }
    }
}
