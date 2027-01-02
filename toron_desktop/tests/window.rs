//! Runs the real application against a small local server. Needs a display:
//! `xvfb-run cargo test -- --include-ignored`.

use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::Path,
    process::{Child, Command},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    thread,
    time::Duration,
};
use tempfile::TempDir;

const PAGE_TIMEOUT: Duration = Duration::from_secs(20);
const QUIET_TIME: Duration = Duration::from_secs(3);
const HEALTHY: &str = r#"{"status":"ok","version":"0.0.0","database":"up"}"#;
const UNHEALTHY: &str = r#"{"status":"unavailable","version":"0.0.0","database":"down"}"#;
const LEAVING_PAGE: &str = r#"<script>
fetch('/loaded').then(() => { location.href = 'file:///etc/hostname'; });
setTimeout(() => fetch('/still-here'), 1000);
</script>"#;

struct FakeServer {
    address: SocketAddr,
    paths: Receiver<String>,
}

impl FakeServer {
    fn start(health: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let address = listener.local_addr().expect("address");
        let (sender, paths) = channel();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let sender = sender.clone();
                thread::spawn(move || answer(stream, health, &sender));
            }
        });
        Self { address, paths }
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    fn wait_for(&self, expected: &str) {
        loop {
            let path = self
                .paths
                .recv_timeout(PAGE_TIMEOUT)
                .unwrap_or_else(|_| panic!("{expected} was not requested"));
            if path == expected {
                return;
            }
        }
    }
}

fn answer(mut stream: TcpStream, health: &str, paths: &Sender<String>) {
    let mut buffer = [0; 8192];
    let length = stream.read(&mut buffer).unwrap_or(0);
    let request = String::from_utf8_lossy(&buffer[..length]);
    let Some(path) = request.split_whitespace().nth(1) else {
        return;
    };
    let (kind, body) = match path {
        "/api/health" => ("application/json", health),
        "/" => ("text/html", LEAVING_PAGE),
        _ => ("text/plain", ""),
    };
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = paths.send(path.to_owned());
}

struct App(Child);

impl App {
    fn start(home: &Path, server_url: Option<&str>) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_toron"));
        command
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .env_remove("TORON_SERVER_URL");
        if let Some(url) = server_url {
            command.env("TORON_SERVER_URL", url);
        }
        Self(command.spawn().expect("the application starts"))
    }

    fn is_running(&mut self) -> bool {
        self.0.try_wait().expect("status").is_none()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn home() -> TempDir {
    tempfile::tempdir().expect("folder")
}

#[test]
#[ignore = "needs a display"]
fn opens_the_configured_server_and_stays_on_it() {
    let server = FakeServer::start(HEALTHY);
    let home = home();
    let _app = App::start(home.path(), Some(&server.url()));
    for path in ["/api/health", "/", "/loaded", "/still-here"] {
        server.wait_for(path);
    }
}

#[test]
#[ignore = "needs a display"]
fn opens_the_server_saved_earlier() {
    let server = FakeServer::start(HEALTHY);
    let home = home();
    let folder = home.path().join("config/toron");
    fs::create_dir_all(&folder).expect("folder");
    fs::write(
        folder.join("settings.json"),
        format!(r#"{{"server_url":"{}"}}"#, server.url()),
    )
    .expect("settings");
    let _app = App::start(home.path(), None);
    server.wait_for("/");
}

#[test]
#[ignore = "needs a display"]
fn does_not_open_an_unhealthy_server() {
    let server = FakeServer::start(UNHEALTHY);
    let home = home();
    let mut app = App::start(home.path(), Some(&server.url()));
    server.wait_for("/api/health");
    assert_eq!(
        server.paths.recv_timeout(QUIET_TIME),
        Err(RecvTimeoutError::Timeout)
    );
    assert!(app.is_running(), "the window explains the problem");
}

#[test]
#[ignore = "needs a display"]
fn a_second_instance_explains_itself_without_opening_the_server() {
    let server = FakeServer::start(HEALTHY);
    let home = home();
    let _first = App::start(home.path(), Some(&server.url()));
    server.wait_for("/still-here");
    let mut second = App::start(home.path(), Some(&server.url()));
    assert_eq!(
        server.paths.recv_timeout(QUIET_TIME),
        Err(RecvTimeoutError::Timeout)
    );
    assert!(second.is_running(), "a dialog explains the problem");
}
