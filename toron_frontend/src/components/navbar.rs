use crate::{components::button::Button, state::use_session_store, Route};
use dioxus::prelude::*;

/// The top bar: the links to the tasks and to the planning of the day and, when signed in, the account and the sign-out button.
#[component]
pub fn Navbar() -> Element {
    let sessions = use_session_store();
    rsx! {
        nav { id: "navbar",
            span { class: "navbar-links",
                Link { to: Route::Home {}, "Tâches" }
                if sessions.current().is_some() {
                    Link { to: Route::Planning {}, "Planifier" }
                }
            }
            if let Some(session) = sessions.current() {
                span { class: "navbar-account",
                    span {
                        class: "navbar-email",
                        title: "{session.email.as_str()}",
                        "{session.email.as_str()}"
                    }
                    Button { id: "sign-out", onclick: move |_| async move { sessions.sign_out().await }, "Se déconnecter" }
                }
            }
        }
        main { Outlet::<Route> {} }
    }
}
