use crate::{error::E2eError, process::ProcessGuard};
use std::{io::ErrorKind, net::TcpListener as StdTcpListener, time::Duration};
use tokio::{
    net::TcpStream,
    time::{Instant, sleep},
};

const POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Checks that nothing listens on `port` on `127.0.0.1`, `0.0.0.0` or `[::1]`.
///
/// Returns an [`E2eError::PortInUse`] naming `service` if the port is already bound on any of them.
/// An address family the machine does not support is ignored.
pub fn ensure_port_free(service: &'static str, port: u16) -> Result<(), E2eError> {
    for host in ["127.0.0.1", "0.0.0.0", "::1"] {
        match StdTcpListener::bind((host, port)) {
            Ok(listener) => drop(listener),
            Err(error) if error.kind() == ErrorKind::AddrNotAvailable => {}
            Err(_) => return Err(E2eError::PortInUse { service, port }),
        }
    }
    Ok(())
}

/// Waits until `process` accepts TCP connections on `127.0.0.1:port`.
///
/// Returns an [`E2eError::ProcessExited`] as soon as the process exits, or an
/// [`E2eError::ServiceTimeout`] if the port is still closed after `timeout`.
pub async fn wait_until_listening(
    process: &mut ProcessGuard,
    port: u16,
    timeout: Duration,
) -> Result<(), E2eError> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = process.exit_status() {
            return Err(E2eError::ProcessExited {
                program: process.program().to_owned(),
                status,
                port,
            });
        }
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(E2eError::ServiceTimeout {
                program: process.program().to_owned(),
                port,
                timeout,
            });
        }
        sleep(POLL_INTERVAL).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use socket2::{Domain, Socket, Type};
    use std::{net::SocketAddr, process::Command};
    use tokio::net::TcpListener;

    /// Returns a bound, non-listening socket and its port.
    fn reserve_closed_port() -> (Socket, u16) {
        let socket = Socket::new(Domain::IPV4, Type::STREAM, None).expect("socket");
        let address: SocketAddr = "127.0.0.1:0".parse().expect("address");
        socket.bind(&address.into()).expect("bind");
        let port = socket
            .local_addr()
            .expect("local address")
            .as_socket()
            .expect("inet address")
            .port();
        (socket, port)
    }

    fn long_running_process() -> ProcessGuard {
        let mut command = Command::new("sleep");
        command.arg("30");
        ProcessGuard::spawn(command).expect("sleep starts")
    }

    #[tokio::test]
    async fn returns_once_the_port_accepts_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        let mut process = long_running_process();
        wait_until_listening(&mut process, port, Duration::from_secs(2))
            .await
            .expect("port is open");
    }

    #[tokio::test]
    async fn times_out_when_nothing_listens() {
        let (_reserved, port) = reserve_closed_port();
        let mut process = long_running_process();
        let result = wait_until_listening(&mut process, port, Duration::from_millis(300)).await;
        assert!(matches!(result, Err(E2eError::ServiceTimeout { .. })));
    }

    #[tokio::test]
    async fn fails_fast_when_the_process_exits() {
        let (_reserved, port) = reserve_closed_port();
        let mut process = ProcessGuard::spawn(Command::new("false")).expect("false starts");
        let started = Instant::now();
        let result = wait_until_listening(&mut process, port, Duration::from_secs(30)).await;
        assert!(matches!(result, Err(E2eError::ProcessExited { .. })));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn reports_a_port_already_in_use() {
        let listener = StdTcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("address").port();
        assert!(matches!(
            ensure_port_free("test service", port),
            Err(E2eError::PortInUse {
                service: "test service",
                ..
            })
        ));
    }
}
