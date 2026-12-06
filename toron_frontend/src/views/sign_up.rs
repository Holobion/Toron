use crate::{
    components::{AuthForm, AuthMode},
    models::MIN_NEW_PASSWORD_LENGTH,
    Route,
};
use dioxus::prelude::*;

/// The sign-up page, at `/inscription`.
#[component]
pub fn SignUp() -> Element {
    rsx! {
        section { id: "sign-up", class: "auth-page",
            AuthForm { mode: AuthMode::SignUp }
            p { class: "auth-hint", "Au moins {MIN_NEW_PASSWORD_LENGTH} caractères pour le mot de passe." }
            p { class: "auth-switch",
                "Déjà un compte ? "
                Link { to: Route::SignIn {}, "Se connecter" }
            }
        }
    }
}
