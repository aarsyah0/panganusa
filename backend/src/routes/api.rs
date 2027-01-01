use super::health;
use crate::AppState;
use axum::Router;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest(
            "/api/v1",
            health::router()
                .merge(crate::handlers::auth_routes::router())
                .merge(crate::routes::commodities::router())
                .merge(crate::routes::public_data::router()),
        )
        .fallback(|| async { crate::errors::AppError::NotFound })
}
