use crate::{errors::AppError, repositories::health_repository};
use sqlx::MySqlPool;

pub async fn readiness(pool: &MySqlPool) -> Result<(), AppError> {
    health_repository::ping(pool).await
}
