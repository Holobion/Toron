use crate::{
    error::E2eError,
    process::ProcessGuard,
    readiness::{ensure_port_free, wait_until_listening},
};
use std::{process::Command, time::Duration};
use thirtyfour::{ChromiumLikeCapabilities, DesiredCapabilities, WebDriver};

const DRIVER_STARTUP_TIMEOUT: Duration = Duration::from_secs(30);

/// A running chromedriver process, stopped when dropped.
#[derive(Debug)]
pub struct Chromedriver {
    port: u16,
    _process: ProcessGuard,
}

impl Chromedriver {
    /// Starts `program` (a chromedriver binary) on `port` and waits until it accepts connections.
    ///
    /// Returns an error if the port is already taken, or the binary cannot be started, exits early or does not listen within 30 seconds.
    pub async fn start(program: &str, port: u16) -> Result<Self, E2eError> {
        ensure_port_free("chromedriver", port)?;
        let mut command = Command::new(program);
        command.arg(format!("--port={port}"));
        let mut process = ProcessGuard::spawn(command)?;
        wait_until_listening(&mut process, port, DRIVER_STARTUP_TIMEOUT).await?;
        Ok(Self {
            port,
            _process: process,
        })
    }

    /// Opens a new Chrome session through this driver, headless unless `headless` is false.
    ///
    /// Returns an [`E2eError::WebDriver`] if the session cannot be created.
    pub async fn new_session(&self, headless: bool) -> Result<WebDriver, E2eError> {
        let mut capabilities = DesiredCapabilities::chrome();
        if headless {
            capabilities.set_headless()?;
        }
        capabilities.add_arg("--no-sandbox")?;
        capabilities.add_arg("--disable-dev-shm-usage")?;
        capabilities.add_arg("--window-size=1280,800")?;
        let driver =
            WebDriver::new(format!("http://127.0.0.1:{}", self.port), capabilities).await?;
        Ok(driver)
    }
}
