use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use toron_backend::{config::Port, healthcheck, routes};
use tower::ServiceExt;

#[tokio::test]
async fn health_reports_status_and_version() {
    let response = routes::router()
        .oneshot(
            Request::get("/api/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    let body = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let json: Value = serde_json::from_slice(&body).expect("json body");
    assert_eq!(
        json,
        json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") })
    );
}

#[tokio::test]
async fn health_is_only_served_under_the_api_prefix() {
    let response = routes::router()
        .oneshot(
            Request::get("/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn container_healthcheck_succeeds_against_a_running_server() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let port =
        Port::parse(&listener.local_addr().expect("address").port().to_string()).expect("port");
    tokio::spawn(async move { axum::serve(listener, routes::router()).await });

    healthcheck::check(port).await.expect("healthy");
}

#[tokio::test]
async fn container_healthcheck_fails_without_a_server() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port =
        Port::parse(&listener.local_addr().expect("address").port().to_string()).expect("port");
    drop(listener);

    assert!(healthcheck::check(port).await.is_err());
}
