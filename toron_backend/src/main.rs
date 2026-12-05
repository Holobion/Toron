use std::{process::ExitCode, sync::Arc};

use thiserror::Error;
use tokio::{net::TcpListener, signal};
use toron_backend::{
    config::{Config, Port},
    healthcheck,
    repositories::{RepositoryError, postgres},
    routes::{self, AppState},
    services::SystemClock,
    telemetry,
};

const HEALTHCHECK_COMMAND: &str = "healthcheck";

#[tokio::main]
async fn main() -> ExitCode {
    dotenvy::dotenv().ok();
    if std::env::args().nth(1).as_deref() == Some(HEALTHCHECK_COMMAND) {
        return run_healthcheck().await;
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
    #[error("cannot connect to the database: {0}")]
    Database(#[from] RepositoryError),
    #[error("cannot apply migrations: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("server error: {0}")]
    Io(#[from] std::io::Error),
}

async fn serve(config: &Config) -> Result<(), StartupError> {
    let pool = postgres::connect(&config.database_url).await?;
    postgres::migrate(&pool).await?;
    tracing::info!("database migrations applied");

    let state = AppState::postgres(pool, Arc::new(SystemClock));
    let listener = TcpListener::bind(("0.0.0.0", config.port.get())).await?;
    tracing::info!(
        port = config.port.get(),
        version = env!("CARGO_PKG_VERSION"),
        "listening"
    );
    axum::serve(listener, routes::router(state))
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
