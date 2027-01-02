use crate::server_address::{ServerAddress, ServerAddressError};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

const FILE_NAME: &str = "settings.json";

/// The reason the settings cannot be read or written.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("cannot access {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("{path} is not a valid settings file: {source}")]
    Malformed {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("{path} holds an invalid server address: {source}")]
    InvalidAddress {
        path: PathBuf,
        source: ServerAddressError,
    },
}

#[derive(Deserialize, Serialize)]
struct SettingsFile {
    server_url: String,
}

/// Keeps the settings of the application in a JSON file.
#[derive(Clone, Debug)]
pub struct SettingsStore {
    folder: PathBuf,
}

impl SettingsStore {
    /// Keeps the settings in `folder`, created on the first save.
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Returns the saved server address, or `None` when there is none yet.
    ///
    /// Returns a [`SettingsError`] when the file exists but cannot be read or is invalid.
    pub fn load(&self) -> Result<Option<ServerAddress>, SettingsError> {
        let path = self.folder.join(FILE_NAME);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(SettingsError::Io { path, source }),
        };
        let file: SettingsFile = match serde_json::from_str(&text) {
            Ok(file) => file,
            Err(source) => return Err(SettingsError::Malformed { path, source }),
        };
        ServerAddress::parse(&file.server_url)
            .map(Some)
            .map_err(|source| SettingsError::InvalidAddress { path, source })
    }

    /// Saves the server address. The previous file stays intact when writing fails.
    ///
    /// Returns a [`SettingsError`] when the folder or the file cannot be written.
    pub fn save(&self, server: &ServerAddress) -> Result<(), SettingsError> {
        let path = self.folder.join(FILE_NAME);
        let file = SettingsFile {
            server_url: server.to_string(),
        };
        write_atomically(&self.folder, &path, &file).map_err(|source| SettingsError::Io {
            path: path.clone(),
            source,
        })
    }
}

fn write_atomically(folder: &Path, path: &Path, file: &SettingsFile) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let draft = path.with_extension("json.new");
    fs::write(&draft, serde_json::to_string_pretty(file)?)?;
    fs::rename(&draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_last_saved_address() {
        let folder = tempfile::tempdir().expect("folder");
        let store = SettingsStore::new(folder.path().join("new"));
        assert_eq!(store.load().expect("load"), None);
        for input in ["https://one.example.com", "https://two.example.com"] {
            let address = ServerAddress::parse(input).expect("valid");
            store.save(&address).expect("save");
            assert_eq!(store.load().expect("load"), Some(address));
        }
    }

    #[test]
    fn checks_the_file_again() {
        let folder = tempfile::tempdir().expect("folder");
        let store = SettingsStore::new(folder.path().to_owned());
        let write = |text: &str| fs::write(folder.path().join(FILE_NAME), text).expect("write");
        write("{");
        assert!(matches!(store.load(), Err(SettingsError::Malformed { .. })));
        write(r#"{"server_url":"http://192.168.1.10"}"#);
        assert!(matches!(
            store.load(),
            Err(SettingsError::InvalidAddress { .. })
        ));
    }
}
