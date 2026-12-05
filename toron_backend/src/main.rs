use std::process::ExitCode;

use tokio::{net::TcpListener, signal};
use toron_backend::{
    config::{Config, Port},
    healthcheck, routes, telemetry,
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

async fn serve(config: &Config) -> std::io::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", config.port.get())).await?;
    tracing::info!(
        port = config.port.get(),
        version = env!("CARGO_PKG_VERSION"),
        "listening"
    );
    axum::serve(listener, routes::router())
        .with_graceful_shutdown(shutdown_signal())
        .await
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
