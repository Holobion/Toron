mod support;

use axum::http::{Method, StatusCode};
use serde_json::json;
use support::app::{memory_app, send};
use toron_backend::{config::Port, healthcheck};

#[tokio::test]
async fn health_reports_status_version_and_database() {
    let (status, body) = send(&memory_app(), Method::GET, "/api/health", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION"), "database": "up" })
    );
}

#[tokio::test]
async fn health_is_only_served_under_the_api_prefix() {
    let (status, _) = send(&memory_app(), Method::GET, "/health", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn free_port(listener: &std::net::TcpListener) -> Port {
    Port::parse(&listener.local_addr().expect("address").port().to_string()).expect("port")
}

#[tokio::test]
async fn container_healthcheck_succeeds_against_a_running_server() {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = free_port(&std_listener);
    std_listener.set_nonblocking(true).expect("non-blocking");
    let listener = tokio::net::TcpListener::from_std(std_listener).expect("listener");
    tokio::spawn(async move { axum::serve(listener, memory_app()).await });

    healthcheck::check(port).await.expect("healthy");
}

#[tokio::test]
async fn container_healthcheck_fails_without_a_server() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = free_port(&listener);
    drop(listener);

    assert!(healthcheck::check(port).await.is_err());
}
