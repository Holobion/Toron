use crate::{
    instance_lock::InstanceLockError,
    labels::{STARTUP_ERROR_TITLE, startup_error_label},
    server_address::ServerAddressError,
    window::WindowError,
};
use gtk::{ButtonsType, DialogFlags, MessageDialog, MessageType, prelude::*};
use thiserror::Error;

/// The reason the application cannot start.
#[derive(Debug, Error)]
pub enum StartupError {
    #[error("no configuration folder for this user")]
    NoConfigFolder,
    #[error("no data folder for this user")]
    NoDataFolder,
    #[error(transparent)]
    Instance(#[from] InstanceLockError),
    #[error("invalid TORON_SERVER_URL: {0}")]
    ServerVariable(#[from] ServerAddressError),
    #[error(transparent)]
    Window(#[from] WindowError),
}

/// Explains `error` in a dialog and waits until the user closes it. Does nothing without a display.
pub fn show_startup_error(error: &StartupError) {
    if gtk::init().is_err() {
        return;
    }
    let dialog = MessageDialog::new(
        None::<&gtk::Window>,
        DialogFlags::empty(),
        MessageType::Error,
        ButtonsType::Close,
        STARTUP_ERROR_TITLE,
    );
    dialog.set_title(STARTUP_ERROR_TITLE);
    dialog.set_secondary_text(Some(startup_error_label(error)));
    dialog.run();
}
