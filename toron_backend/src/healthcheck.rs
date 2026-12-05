//! Self health check used by the container `HEALTHCHECK`, so the runtime image needs no HTTP client.

use std::time::Duration;

use thiserror::Error;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

use crate::config::Port;

const TIMEOUT: Duration = Duration::from_secs(3);
const REQUEST: &[u8] = b"GET /api/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";

/// Reason the local health check failed.
#[derive(Debug, Error)]
pub enum HealthcheckError {
    #[error("could not reach the server: {0}")]
    Io(#[from] std::io::Error),
    #[error("the server did not answer within {TIMEOUT:?}")]
    Timeout,
    #[error("the server answered {status_line:?}")]
    Unhealthy { status_line: String },
}

/// Calls `GET /api/health` on `127.0.0.1:port` and succeeds only on a `200` answer.
///
/// Returns a [`HealthcheckError`] when the server is unreachable, too slow or not healthy.
pub async fn check(port: Port) -> Result<(), HealthcheckError> {
    timeout(TIMEOUT, request(port))
        .await
        .map_err(|_| HealthcheckError::Timeout)?
}

async fn request(port: Port) -> Result<(), HealthcheckError> {
    let mut stream = TcpStream::connect(("127.0.0.1", port.get())).await?;
    stream.write_all(REQUEST).await?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await?;
    let status_line = String::from_utf8_lossy(&response)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    if status_line.split_whitespace().nth(1) == Some("200") {
        Ok(())
    } else {
        Err(HealthcheckError::Unhealthy { status_line })
    }
}
