use crate::{handlers::farmers, AppState};
use axum::{
    routing::{get, patch},
    Router,
};
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/farmer/profile",
            get(farmers::profile)
                .post(farmers::save_profile)
                .patch(farmers::save_profile),
        )
        .route(
            "/farmer/harvests",
            get(farmers::harvest_list).post(farmers::harvest_create),
        )
        .route(
            "/farmer/harvests/{id}/status",
            patch(farmers::harvest_status),
        )
        .route(
            "/farmer/sales",
            get(farmers::sales_list).post(farmers::sale_create),
        )
}
