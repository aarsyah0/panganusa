use crate::{handlers::auth, AppState};
use axum::{
    routing::{get, patch, post},
    Router,
};
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/profile", patch(auth::profile))
        .route("/auth/change-password", post(auth::change_password))
}
