use crate::{
    error::E2eError,
    process::ProcessGuard,
    readiness::{ensure_port_free, wait_until_listening},
};
use std::{path::Path, process::Command, time::Duration};

/// A running `dx serve` instance for the frontend crate, stopped when dropped.
#[derive(Debug)]
pub struct DevServer {
    base_url: String,
    _process: ProcessGuard,
}

impl DevServer {
    /// Starts `dx serve` for the web platform in `crate_dir` on `port` and waits until the port accepts connections.
    ///
    /// Returns an error if the port is already taken, `dx` cannot be started, exits early, or the port stays closed for longer than `timeout`.
    pub async fn start(crate_dir: &Path, port: u16, timeout: Duration) -> Result<Self, E2eError> {
        ensure_port_free("dx serve", port)?;
        let mut command = Command::new("dx");
        command.current_dir(crate_dir).args([
            "serve",
            "--platform",
            "web",
            "--port",
            &port.to_string(),
            "--open",
            "false",
            "--interactive",
            "false",
            "--hot-reload",
            "false",
        ]);
        let mut process = ProcessGuard::spawn(command)?;
        wait_until_listening(&mut process, port, timeout).await?;
        Ok(Self {
            base_url: format!("http://127.0.0.1:{port}"),
            _process: process,
        })
    }

    /// Returns the URL the dev server answers on, without trailing slash.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}
