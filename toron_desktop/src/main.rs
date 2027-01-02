use std::{env, process::ExitCode};
use toron_desktop::{
    InstanceLock, ServerAddress, SettingsStore, StartupError, run, show_startup_error,
};

const SERVER_URL_VARIABLE: &str = "TORON_SERVER_URL";
const APPLICATION_FOLDER: &str = "toron";

fn start() -> Result<(), StartupError> {
    let config_folder = dirs::config_dir()
        .ok_or(StartupError::NoConfigFolder)?
        .join(APPLICATION_FOLDER);
    let data_folder = dirs::data_dir()
        .ok_or(StartupError::NoDataFolder)?
        .join(APPLICATION_FOLDER);
    let _lock = InstanceLock::acquire(&data_folder)?;
    let settings = SettingsStore::new(config_folder);
    let server = match env::var(SERVER_URL_VARIABLE) {
        Ok(address) => Some(ServerAddress::parse(&address)?),
        Err(_) => settings.load().unwrap_or_else(|error| {
            eprintln!("toron: {error}");
            None
        }),
    };
    run(server, settings, data_folder.join("webview"))?;
    Ok(())
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("toron: {error}");
            show_startup_error(&error);
            ExitCode::FAILURE
        }
    }
}
