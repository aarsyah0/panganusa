use crate::{handlers::public_data, AppState};
use axum::{routing::get, Router};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/regions", get(public_data::regions))
        .route("/market-levels", get(public_data::market_levels))
        .route("/units", get(public_data::units))
        .route("/markets", get(public_data::markets))
        .route("/prices", get(public_data::prices))
        .route("/prices/history", get(public_data::price_history))
        .route("/price-chain", get(public_data::price_chain))
        .merge(crate::routes::reports::router())
        .merge(crate::routes::farmers::router())
}
