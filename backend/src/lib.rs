pub mod config;
pub mod database;
pub mod errors;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod security;
pub mod services;
pub mod utils;

use crate::{
    config::Settings,
    middleware::{
        request_id,
        security::{self as security_middleware, RateLimiter},
    },
};
use axum::{middleware as axum_middleware, Router};
use http::{header, HeaderValue, Method};
use sqlx::MySqlPool;
use std::{sync::Arc, time::Duration};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    timeout::TimeoutLayer,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub rate_limit: Arc<RateLimiter>,
    pub secure_cookies: bool,
}

pub fn app(state: AppState, settings: &Settings) -> Router {
    let origins: Vec<HeaderValue> = settings
        .cors_allowed_origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::ACCEPT,
            HeaderNameCompat::request_id(),
        ])
        .expose_headers([HeaderNameCompat::request_id()])
        .max_age(Duration::from_secs(600));
    routes::api::router()
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            security_middleware::policy,
        ))
        .layer(axum_middleware::from_fn(request_id::request_id))
        .layer(cors)
        .layer(TimeoutLayer::with_status_code(
            http::StatusCode::REQUEST_TIMEOUT,
            settings.request_timeout,
        ))
        .with_state(state)
}

struct HeaderNameCompat;
impl HeaderNameCompat {
    fn request_id() -> header::HeaderName {
        header::HeaderName::from_static("x-request-id")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use std::sync::Arc;
    use tower::ServiceExt;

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
            rate_limit_requests: 5,
            rate_limit_window: Duration::from_secs(60),
            cors_allowed_origins: vec!["http://localhost:3000".into()],
        }
    }
    fn test_app() -> Router {
        let pool = sqlx::mysql::MySqlPoolOptions::new()
            .connect_lazy("mysql://root@127.0.0.1/panganusa_dev")
            .unwrap();
        let state = AppState {
            pool,
            rate_limit: Arc::new(RateLimiter::new(5, Duration::from_secs(60))),
            secure_cookies: false,
        };
        app(state, &settings())
    }
    #[tokio::test]
    async fn liveness_does_not_need_database() {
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
    }
    #[tokio::test]
    async fn readiness_fails_cleanly_when_pool_is_closed() {
        let pool = sqlx::mysql::MySqlPoolOptions::new()
            .connect_lazy("mysql://root@127.0.0.1:3306/panganusa_dev")
            .unwrap();
        pool.close().await;
        let state = AppState {
            pool,
            rate_limit: Arc::new(RateLimiter::new(5, Duration::from_secs(60))),
            secure_cookies: false,
        };
        let response = app(state, &settings())
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health/ready")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 503);
    }
}
