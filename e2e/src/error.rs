use std::{process::ExitStatus, time::Duration};

/// Errors raised while preparing or running an end-to-end test.
#[derive(Debug, thiserror::Error)]
pub enum E2eError {
    #[error("environment variable {name} has an invalid value {value:?}: {reason}")]
    InvalidEnvironment {
        name: &'static str,
        value: String,
        reason: &'static str,
    },

    #[error("environment variable {name} is required: {reason}")]
    MissingEnvironment {
        name: &'static str,
        reason: &'static str,
    },

    #[error("{program} failed ({status}): {stderr}")]
    CommandFailed {
        program: String,
        status: ExitStatus,
        stderr: String,
    },

    #[error("port {port} needed by {service} is already in use; stop the process holding it")]
    PortInUse { service: &'static str, port: u16 },

    #[error("failed to start {program}: {source}")]
    ProcessStart {
        program: String,
        source: std::io::Error,
    },

    #[error("{program} exited ({status}) before listening on port {port}")]
    ProcessExited {
        program: String,
        status: ExitStatus,
        port: u16,
    },

    #[error("{program} was not listening on port {port} after {timeout:?}")]
    ServiceTimeout {
        program: String,
        port: u16,
        timeout: Duration,
    },

    #[error("browser automation failed: {0}")]
    WebDriver(#[from] thirtyfour::error::WebDriverError),
}
