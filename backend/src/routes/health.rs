use crate::{handlers::health_handler, AppState};
use axum::{routing::get, Router};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_handler::live))
        .route("/health/live", get(health_handler::live))
        .route("/health/ready", get(health_handler::ready))
}
