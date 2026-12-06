use crate::{
    backend_server::BackendServer,
    browser::Chromedriver,
    config::{BackendSource, E2eConfig, FrontendSource},
    dev_server::DevServer,
    error::E2eError,
};
use std::time::Duration;
use thirtyfour::WebDriver;
use tokio::sync::{Mutex, MutexGuard};

static EXCLUSIVE_RUN: Mutex<()> = Mutex::const_new(());

/// The frontend under test and a browser session pointed at it.
pub struct TestApp {
    pub driver: WebDriver,
    base_url: String,
    startup_timeout: Duration,
    headless: bool,
    _chromedriver: Chromedriver,
    _dev_server: Option<DevServer>,
    _backend: Option<BackendServer>,
    _exclusive_run: MutexGuard<'static, ()>,
}

impl TestApp {
    /// Waits for any other running `TestApp` to finish, reads [`E2eConfig`] from the environment, then starts the backend and the frontend (unless an external URL is given) and a Chrome session.
    ///
    /// Returns an error if the configuration is invalid or any process or session fails to start.
    pub async fn start() -> Result<Self, E2eError> {
        let exclusive_run = EXCLUSIVE_RUN.lock().await;
        let config = E2eConfig::from_env()?;
        let backend = match &config.backend {
            BackendSource::External => None,
            BackendSource::Start {
                crate_dir,
                database_url,
            } => Some(BackendServer::start(crate_dir, database_url, config.startup_timeout).await?),
        };
        let (base_url, dev_server) = match &config.frontend {
            FrontendSource::External { base_url } => (base_url.clone(), None),
            FrontendSource::DevServer { crate_dir, port } => {
                let server = DevServer::start(crate_dir, *port, config.startup_timeout).await?;
                (server.base_url().to_owned(), Some(server))
            }
        };
        let chromedriver =
            Chromedriver::start(&config.chromedriver_program, config.chromedriver_port).await?;
        let driver = chromedriver.new_session(config.headless).await?;
        Ok(Self {
            driver,
            base_url,
            startup_timeout: config.startup_timeout,
            headless: config.headless,
            _chromedriver: chromedriver,
            _dev_server: dev_server,
            _backend: backend,
            _exclusive_run: exclusive_run,
        })
    }

    /// Returns the absolute URL of `path` (which must start with `/`) on the frontend under test.
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    /// Returns how long a test may wait for the first page to render (the dev server may still be compiling).
    pub fn startup_timeout(&self) -> Duration {
        self.startup_timeout
    }

    /// Opens another browser session with its own storage and cookies, like a second device.
    /// The caller ends it with `quit`.
    ///
    /// Returns an [`E2eError::WebDriver`] if the session cannot be created.
    pub async fn second_session(&self) -> Result<WebDriver, E2eError> {
        self._chromedriver.new_session(self.headless).await
    }

    /// Closes the browser session.
    ///
    /// Returns an [`E2eError::WebDriver`] if the driver cannot end the session.
    pub async fn shutdown(self) -> Result<(), E2eError> {
        self.driver.clone().quit().await?;
        Ok(())
    }
}
