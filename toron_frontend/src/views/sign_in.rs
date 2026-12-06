use crate::{
    components::{AuthForm, AuthMode},
    Route,
};
use dioxus::prelude::*;

/// The sign-in page, at `/connexion`.
#[component]
pub fn SignIn() -> Element {
    rsx! {
        section { id: "sign-in", class: "auth-page",
            AuthForm { mode: AuthMode::SignIn }
            p { class: "auth-switch",
                "Pas encore de compte ? "
                Link { to: Route::SignUp {}, "Créer un compte" }
            }
        }
    }
}
