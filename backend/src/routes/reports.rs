use crate::{handlers::reports, AppState};
use axum::{
    routing::{get, post},
    Router,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/reports", post(reports::create).get(reports::mine))
        .route("/reports/pending", get(reports::pending))
        .route("/reports/{id}/review", post(reports::review))
}
