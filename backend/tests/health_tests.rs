use axum::{body::Body, http::Request};
use panganusa_backend::{app, config::Settings, middleware::security::RateLimiter, AppState};
use std::{sync::Arc, time::Duration};
use tower::ServiceExt;

fn test_app() -> axum::Router {
    let settings = settings();
    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .connect_lazy(&settings.database_url)
        .unwrap();
    app_with_pool(pool)
}
fn settings() -> Settings {
    Settings {
        app_name: "test".into(),
        app_env: "test".into(),
        bind_addr: "127.0.0.1:0".parse().unwrap(),
        database_url: "mysql://root@127.0.0.1:1/panganusa_dev".into(),
        database_max_connections: 1,
        database_acquire_timeout: Duration::from_secs(1),
        database_connect_timeout: Duration::from_secs(1),
        request_timeout: Duration::from_secs(2),
        rate_limit_requests: 1,
        rate_limit_window: Duration::from_secs(30),
        cors_allowed_origins: vec!["http://localhost:3000".into()],
    }
}
fn app_with_pool(pool: sqlx::MySqlPool) -> axum::Router {
    app(
        AppState {
            pool,
            rate_limit: Arc::new(RateLimiter::new(1, Duration::from_secs(30))),
            secure_cookies: false,
        },
        &settings(),
    )
}
#[tokio::test]
async fn live_returns_standard_json_and_request_id() {
    let response = test_app()
        .oneshot(
            Request::builder()
                .uri("/api/v1/health/live")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert!(response.headers().contains_key("x-request-id"));
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["success"], true);
    assert_eq!(json["data"]["status"], "live");
}
#[tokio::test]
async fn health_is_excluded_from_rate_limit() {
    let app = test_app();
    for _ in 0..2 {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health/live")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
    }
}
#[tokio::test]
async fn readiness_uses_database_and_returns_safe_error() {
    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .connect_lazy(&settings().database_url)
        .unwrap();
    pool.close().await;
    let response = app_with_pool(pool)
        .oneshot(
            Request::builder()
                .uri("/api/v1/health/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 503);
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(body.contains("SERVICE_UNAVAILABLE"));
    assert!(!body.contains("mysql://"));
}

#[tokio::test]
async fn unknown_routes_use_standard_json_error() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/missing")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["error"]["code"], "NOT_FOUND");
}
