use crate::{connection::FormError, server_address::ServerAddressError, server_probe::ProbeError};

pub const WINDOW_TITLE: &str = "Toron";
pub const MENU_TITLE: &str = "Serveur";
pub const MENU_RELOAD: &str = "Recharger";
pub const MENU_CHANGE_SERVER: &str = "Changer de serveur…";
pub const MENU_QUIT: &str = "Quitter";

/// Returns the French message shown above the address form.
pub fn form_error_label(error: FormError) -> &'static str {
    match error {
        FormError::Address(error) => address_error_label(error),
        FormError::Server(error) => probe_error_label(error),
    }
}

fn address_error_label(error: ServerAddressError) -> &'static str {
    match error {
        ServerAddressError::Empty => "Saisis l’adresse de ton serveur.",
        ServerAddressError::Invalid => "Cette adresse n’est pas valide.",
        ServerAddressError::ContainsCredentials => {
            "L’adresse ne doit contenir ni identifiant ni mot de passe."
        }
        ServerAddressError::Insecure => {
            "L’adresse doit commencer par https:// (http:// n’est accepté que pour localhost)."
        }
    }
}

/// Returns the French message shown when a server cannot be opened.
pub fn probe_error_label(error: ProbeError) -> &'static str {
    match error {
        ProbeError::Unreachable => "Le serveur ne répond pas.",
        ProbeError::UntrustedCertificate => {
            "Le certificat du serveur n’est pas reconnu par cet ordinateur."
        }
        ProbeError::NotToron => "Aucun serveur Toron ne répond à cette adresse.",
        ProbeError::Unhealthy => "Le serveur répond, mais sa base de données est indisponible.",
    }
}
