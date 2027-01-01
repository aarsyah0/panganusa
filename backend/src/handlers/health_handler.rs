use crate::{
    errors::AppError,
    models::{ApiEnvelope, HealthStatus},
    services::health_service,
    AppState,
};
use axum::{extract::State, Json};

pub async fn live() -> Json<ApiEnvelope<HealthStatus>> {
    Json(ApiEnvelope::ok(
        "Proses aplikasi aktif",
        HealthStatus { status: "live" },
    ))
}

pub async fn ready(
    State(state): State<AppState>,
) -> Result<Json<ApiEnvelope<HealthStatus>>, AppError> {
    health_service::readiness(&state.pool).await?;
    Ok(Json(ApiEnvelope::ok(
        "Aplikasi siap menerima permintaan",
        HealthStatus { status: "ready" },
    )))
}
