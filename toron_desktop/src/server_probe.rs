use crate::server_address::ServerAddress;
use serde::Deserialize;
use std::{io, time::Duration};
use thiserror::Error;
use ureq::Agent;

const HEALTH_PATH: &str = "/api/health";
const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_BODY_BYTES: u64 = 16 * 1024;

/// The reason a server cannot be opened.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ProbeError {
    #[error("the server cannot be reached")]
    Unreachable,
    #[error("the certificate of the server is not trusted")]
    UntrustedCertificate,
    #[error("the server is not a Toron server")]
    NotToron,
    #[error("the server has no access to its database")]
    Unhealthy,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum HealthStatus {
    Ok,
    Unavailable,
}

#[derive(Deserialize)]
struct HealthBody {
    status: HealthStatus,
}

/// Asks the health endpoint of `server` whether a working Toron server answers there. Blocks for
/// ten seconds at most, and does not follow redirections.
///
/// Returns a [`ProbeError`] when the server cannot be opened.
pub fn probe(server: &ServerAddress) -> Result<(), ProbeError> {
    let tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .tls_config(tls)
        .build()
        .into();
    let mut response = agent
        .get(format!("{server}{HEALTH_PATH}"))
        .call()
        .map_err(|error| classify(&error))?;
    let text = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY_BYTES)
        .read_to_string()
        .map_err(|_| ProbeError::NotToron)?;
    let body: HealthBody = serde_json::from_str(&text).map_err(|_| match response.status() {
        status if status.is_server_error() => ProbeError::Unreachable,
        _ => ProbeError::NotToron,
    })?;
    match body.status {
        HealthStatus::Ok => Ok(()),
        HealthStatus::Unavailable => Err(ProbeError::Unhealthy),
    }
}

fn classify(error: &ureq::Error) -> ProbeError {
    match error {
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => ProbeError::UntrustedCertificate,
        ureq::Error::Io(error) if error.kind() == io::ErrorKind::InvalidData => {
            ProbeError::UntrustedCertificate
        }
        _ => ProbeError::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    fn answering(status: &'static str, body: &'static str) -> ServerAddress {
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let address = listener.local_addr().expect("address");
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("request");
            let _ = stream.read(&mut [0; 4096]);
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        });
        ServerAddress::parse(&address.to_string()).expect("loopback")
    }

    #[test]
    fn recognises_a_toron_server() {
        let server = answering(
            "200 OK",
            r#"{"status":"ok","version":"0.1.1","database":"up"}"#,
        );
        assert_eq!(probe(&server), Ok(()));
    }

    #[test]
    fn says_why_a_server_cannot_be_opened() {
        for (status, body, expected) in [
            (
                "503 Service Unavailable",
                r#"{"status":"unavailable","database":"down"}"#,
                ProbeError::Unhealthy,
            ),
            ("200 OK", "<html></html>", ProbeError::NotToron),
            ("404 Not Found", "", ProbeError::NotToron),
            (
                "302 Found\r\nLocation: /elsewhere",
                "",
                ProbeError::NotToron,
            ),
            ("502 Bad Gateway", "<html></html>", ProbeError::Unreachable),
        ] {
            assert_eq!(probe(&answering(status, body)), Err(expected), "{status}");
        }
    }

    #[test]
    fn reports_a_closed_port() {
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())
            .expect("port");
        let server = ServerAddress::parse(&port.to_string()).expect("loopback");
        assert_eq!(probe(&server), Err(ProbeError::Unreachable));
    }
}
