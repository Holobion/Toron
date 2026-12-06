use crate::{
    error::E2eError,
    process::ProcessGuard,
    readiness::{ensure_port_free, wait_until_listening},
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

/// Port the frontend dev server proxies `/api` to (see `toron_frontend/Dioxus.toml`).
pub const BACKEND_PORT: u16 = 3000;
const SIGN_UP_FROM_ONE_ADDRESS_RATE_LIMIT_PER_MINUTE: &str = "100000";

/// A running backend built from the backend crate, stopped when dropped.
#[derive(Debug)]
pub struct BackendServer {
    _process: ProcessGuard,
}

impl BackendServer {
    /// Generates a fresh signing key, starts the backend of `crate_dir` against `database_url`
    /// on [`BACKEND_PORT`] and waits until it accepts connections. The key only lives in the
    /// backend's environment and is never written to disk.
    ///
    /// Returns an error if the port is taken, the key cannot be generated, or the backend
    /// exits early or is not listening after `timeout`.
    pub async fn start(
        crate_dir: &Path,
        database_url: &str,
        timeout: Duration,
    ) -> Result<Self, E2eError> {
        ensure_port_free("the backend", BACKEND_PORT)?;
        let manifest = crate_dir.join("Cargo.toml");
        let signing_key = generate_signing_key(manifest.clone()).await?;

        let mut command = cargo_run(&manifest);
        command
            .env("DATABASE_URL", database_url)
            .env("JWT_PRIVATE_KEY", signing_key)
            .env("JWT_PRIVATE_KEY_FILE", "")
            .env("PORT", BACKEND_PORT.to_string())
            .env(
                "AUTH_RATE_LIMIT_PER_MINUTE",
                SIGN_UP_FROM_ONE_ADDRESS_RATE_LIMIT_PER_MINUTE,
            )
            .env("TRUST_PROXY_HEADERS", "false")
            .env("RUST_LOG", "warn");
        let mut process = ProcessGuard::spawn(command)?;
        wait_until_listening(&mut process, BACKEND_PORT, timeout).await?;
        Ok(Self { _process: process })
    }
}

fn cargo_run(manifest: &Path) -> Command {
    let mut command = Command::new("cargo");
    command
        .args(["run", "--quiet", "--manifest-path"])
        .arg(manifest);
    command
}

async fn generate_signing_key(manifest: PathBuf) -> Result<String, E2eError> {
    let output = tokio::task::spawn_blocking(move || {
        let mut command = cargo_run(&manifest);
        command.args(["--", "generate-key"]).output()
    })
    .await
    .map_err(|error| E2eError::ProcessStart {
        program: "cargo run -- generate-key".to_owned(),
        source: std::io::Error::other(error),
    })?
    .map_err(|source| E2eError::ProcessStart {
        program: "cargo run -- generate-key".to_owned(),
        source,
    })?;
    if !output.status.success() {
        return Err(E2eError::CommandFailed {
            program: "cargo run -- generate-key".to_owned(),
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    String::from_utf8(output.stdout).map_err(|_| E2eError::CommandFailed {
        program: "cargo run -- generate-key".to_owned(),
        status: output.status,
        stderr: "the key is not UTF-8".to_owned(),
    })
}
