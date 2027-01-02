use crate::{
    connection::FormError, instance_lock::InstanceLockError, server_address::ServerAddressError,
    server_probe::ProbeError, startup_error::StartupError,
};

pub const WINDOW_TITLE: &str = "Toron";
pub const MENU_TITLE: &str = "Serveur";
pub const MENU_RELOAD: &str = "Recharger";
pub const MENU_CHANGE_SERVER: &str = "Changer de serveur…";
pub const MENU_QUIT: &str = "Quitter";
pub const STARTUP_ERROR_TITLE: &str = "Toron ne peut pas s’ouvrir";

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

/// Returns the French message shown when the application cannot start.
pub fn startup_error_label(error: &StartupError) -> &'static str {
    match error {
        StartupError::Instance(InstanceLockError::AlreadyRunning) => {
            "Toron est déjà ouvert. Sa fenêtre est peut-être réduite ou sur un autre bureau."
        }
        StartupError::Instance(InstanceLockError::Io(_)) | StartupError::NoDataFolder => {
            "Le dossier de données de Toron n’est pas accessible."
        }
        StartupError::NoConfigFolder => "Le dossier de configuration est introuvable.",
        StartupError::ServerVariable(_) => {
            "La variable TORON_SERVER_URL ne contient pas une adresse de serveur valide."
        }
        StartupError::Window(_) => "La fenêtre n’a pas pu être créée.",
    }
}
