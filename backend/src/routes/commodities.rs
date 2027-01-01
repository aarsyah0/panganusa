use crate::{handlers::commodities, AppState};
use axum::{routing::get, Router};
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/commodities",
            get(commodities::list).post(commodities::create),
        )
        .route(
            "/commodities/{value}",
            get(commodities::detail)
                .patch(commodities::update)
                .delete(commodities::deactivate),
        )
}
