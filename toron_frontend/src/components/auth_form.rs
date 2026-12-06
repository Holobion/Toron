use crate::{
    components::{
        button::Button,
        labels::{auth_error_label, email_error_label, password_error_label, storage_error_label},
    },
    models::{EmailAddress, Password, PasswordError},
    services::AuthClient,
    state::use_session_store,
    Route,
};
use dioxus::prelude::*;

/// Whether the form creates an account or signs in to an existing one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthMode {
    SignUp,
    SignIn,
}

impl AuthMode {
    fn title(self) -> &'static str {
        match self {
            Self::SignUp => "Créer un compte",
            Self::SignIn => "Connexion",
        }
    }

    fn submit_label(self) -> &'static str {
        match self {
            Self::SignUp => "Créer mon compte",
            Self::SignIn => "Se connecter",
        }
    }

    fn password_autocomplete(self) -> &'static str {
        match self {
            Self::SignUp => "new-password",
            Self::SignIn => "current-password",
        }
    }

    fn parse_password(self, raw: &str) -> Result<Password, PasswordError> {
        match self {
            Self::SignUp => Password::parse_new(raw),
            Self::SignIn => Password::parse_existing(raw),
        }
    }
}

/// The email and password form of the sign-up and sign-in pages. On success the user is
/// signed in and taken to their tasks; on failure the form says why, in French.
#[component]
pub fn AuthForm(mode: AuthMode) -> Element {
    let sessions = use_session_store();
    let navigator = use_navigator();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if busy() {
            return;
        }
        let parsed_email = match EmailAddress::parse(&email()) {
            Ok(parsed) => parsed,
            Err(reason) => return error.set(Some(email_error_label(&reason))),
        };
        let parsed_password = match mode.parse_password(&password()) {
            Ok(parsed) => parsed,
            Err(reason) => return error.set(Some(password_error_label(&reason))),
        };
        busy.set(true);
        error.set(None);
        spawn(async move {
            let client = AuthClient::for_current_origin();
            let outcome = match mode {
                AuthMode::SignUp => client.sign_up(&parsed_email, &parsed_password).await,
                AuthMode::SignIn => client.sign_in(&parsed_email, &parsed_password).await,
            };
            busy.set(false);
            match outcome {
                Ok(signed_in) => match sessions.sign_in(signed_in) {
                    Ok(()) => {
                        navigator.replace(Route::Home {});
                    }
                    Err(reason) => error.set(Some(storage_error_label(&reason).to_owned())),
                },
                Err(reason) => error.set(Some(auth_error_label(&reason, mode))),
            }
        });
    };

    rsx! {
        form { id: "auth-form", class: "auth-form", onsubmit: submit,
            h2 { "{mode.title()}" }
            label { class: "auth-field",
                "Adresse e-mail"
                input {
                    r#type: "email",
                    name: "email",
                    autocomplete: "email",
                    required: true,
                    value: "{email}",
                    oninput: move |event| email.set(event.value()),
                }
            }
            label { class: "auth-field",
                "Mot de passe"
                input {
                    r#type: "password",
                    name: "password",
                    autocomplete: mode.password_autocomplete(),
                    required: true,
                    value: "{password}",
                    oninput: move |event| password.set(event.value()),
                }
            }
            if let Some(message) = error() {
                p { class: "auth-error", role: "alert", "{message}" }
            }
            Button { r#type: "submit", disabled: busy(), "{mode.submit_label()}" }
        }
    }
}
