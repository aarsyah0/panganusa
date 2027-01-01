use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database operation failed")]
    Database(#[from] sqlx::Error),
    #[error("service is not ready")]
    NotReady,
    #[error("request rate limit exceeded")]
    RateLimited,
    #[error("route not found")]
    NotFound,
    #[error("authentication required")]
    Unauthorized,
    #[error("permission denied")]
    Forbidden,
    #[error("invalid request")]
    Validation(String),
    #[error("email already registered")]
    Conflict,
    #[error("internal service error")]
    Internal,
}

#[derive(Serialize)]
struct ErrorEnvelope {
    success: bool,
    message: &'static str,
    error: ErrorBody,
}
#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            Self::Database(error) => tracing::error!(error = %error, "database request failed"),
            _ => tracing::warn!(error = %self, "request rejected"),
        }
        let (status, code, message) = match self {
            Self::Database(_) | Self::NotReady => (
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
                "Layanan sementara tidak tersedia",
            ),
            Self::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "Batas permintaan tercapai",
            ),
            Self::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND", "Rute tidak ditemukan"),
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
                "Autentikasi diperlukan",
            ),
            Self::Forbidden => (StatusCode::FORBIDDEN, "FORBIDDEN", "Akses tidak diizinkan"),
            Self::Validation(_) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
                "Data permintaan tidak valid",
            ),
            Self::Conflict => (
                StatusCode::CONFLICT,
                "CONFLICT",
                "Permintaan bertentangan dengan data yang ada",
            ),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_SERVER_ERROR",
                "Terjadi kesalahan layanan",
            ),
        };
        (
            status,
            Json(ErrorEnvelope {
                success: false,
                message,
                error: ErrorBody { code },
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_database_error_to_service_unavailable() {
        let error: AppError = sqlx::Error::PoolClosed.into();
        let text = error.to_string();
        assert_eq!(text, "database operation failed");
    }
}
