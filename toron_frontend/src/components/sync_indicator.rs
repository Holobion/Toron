use crate::{
    components::labels::{sync_state_label, sync_summary_name},
    state::use_task_store,
};
use dioxus::prelude::*;

/// The global synchronization indicator: whether the app is online, syncing or up to date, and
/// how many local changes are still waiting to be uploaded or were refused.
#[component]
pub fn SyncIndicator() -> Element {
    let state = use_task_store().sync_state();
    rsx! {
        p {
            id: "sync-indicator",
            role: "status",
            "data-state": sync_summary_name(state.summary()),
            "{sync_state_label(&state)}"
        }
    }
}
