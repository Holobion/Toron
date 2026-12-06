use std::{net::SocketAddr, process::ExitCode, sync::Arc};

use thiserror::Error;
use tokio::{net::TcpListener, signal};
use toron_backend::{
    auth::{self, HashError, KeyError, PasswordHasher, TokenKey},
    config::{Config, Port},
    healthcheck,
    repositories::{RepositoryError, postgres},
    routes::{self, AppState, AuthSetup},
    services::SystemClock,
    telemetry,
};

const HEALTHCHECK_COMMAND: &str = "healthcheck";
const GENERATE_KEY_COMMAND: &str = "generate-key";

#[tokio::main]
async fn main() -> ExitCode {
    dotenvy::dotenv().ok();
    match std::env::args().nth(1).as_deref() {
        Some(HEALTHCHECK_COMMAND) => return run_healthcheck().await,
        Some(GENERATE_KEY_COMMAND) => return print_new_key(),
        _ => {}
    }

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("invalid configuration: {error}");
            return ExitCode::FAILURE;
        }
    };
    telemetry::init(&config.log_filter);

    match serve(&config).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "server stopped");
            ExitCode::FAILURE
        }
    }
}

/// Reason the server could not start or stopped with an error.
#[derive(Debug, Error)]
enum StartupError {
    #[error("cannot load the token signing key: {0}")]
    SigningKey(#[from] KeyError),
    #[error("cannot prepare password hashing: {0}")]
    PasswordHashing(#[from] HashError),
    #[error("cannot connect to the database: {0}")]
    Database(#[from] RepositoryError),
    #[error("cannot apply migrations: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("server error: {0}")]
    Io(#[from] std::io::Error),
}

async fn serve(config: &Config) -> Result<(), StartupError> {
    let token_key = Arc::new(TokenKey::load(&config.signing_key)?);
    tracing::info!(kid = token_key.key_id(), "token signing key loaded");
    if config.auth.secure_cookies {
        tracing::info!(
            "refresh cookie is Secure: browsers only keep it over HTTPS or on localhost; set REFRESH_COOKIE_SECURE=false to serve plain HTTP on another host"
        );
    }
    let pool = postgres::connect(&config.database_url).await?;
    postgres::migrate(&pool).await?;
    tracing::info!("database migrations applied");

    let auth = AuthSetup {
        token_key,
        settings: config.auth.clone(),
        hasher: Arc::new(PasswordHasher::recommended()?),
    };
    let state = AppState::postgres(pool, Arc::new(SystemClock), auth);
    let listener = TcpListener::bind(("0.0.0.0", config.port.get())).await?;
    tracing::info!(
        port = config.port.get(),
        version = env!("CARGO_PKG_VERSION"),
        "listening"
    );
    let app = routes::router(state).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let interrupt = async {
        if let Err(error) = signal::ctrl_c().await {
            tracing::error!(%error, "could not listen for Ctrl+C");
        }
    };
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => tracing::error!(%error, "could not listen for SIGTERM"),
        }
    };
    tokio::select! {
        () = interrupt => {},
        () = terminate => {},
    }
    tracing::info!("shutting down");
}

async fn run_healthcheck() -> ExitCode {
    let port = match std::env::var("PORT") {
        Ok(raw) if !raw.trim().is_empty() => match Port::parse(&raw) {
            Ok(port) => port,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        },
        _ => Port::DEFAULT,
    };
    match healthcheck::check(port).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("unhealthy: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Prints a new Ed25519 private key in PKCS#8 PEM format, for `JWT_PRIVATE_KEY_FILE`.
fn print_new_key() -> ExitCode {
    match auth::generate_private_key_pem() {
        Ok(pem) => {
            print!("{}", pem.as_str());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
