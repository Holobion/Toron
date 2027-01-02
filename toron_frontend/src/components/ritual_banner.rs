use crate::{
    components::{labels::ritual_invitation_label, schedule_labels::day_label},
    models::LocalDate,
    Route,
};
use dioxus::prelude::*;

/// Invites to plan `day`, as read on `today`, with a link to the planning page.
#[component]
pub fn RitualBanner(day: LocalDate, today: LocalDate) -> Element {
    rsx! {
        aside { class: "ritual-banner",
            span { "{ritual_invitation_label(day, today)}" }
            Link { class: "ritual-banner-link", to: Route::Planning {},
                "Planifier {day_label(day, today)}"
            }
        }
    }
}
