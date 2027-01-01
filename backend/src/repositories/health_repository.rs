use crate::errors::AppError;
use sqlx::MySqlPool;

pub async fn ping(pool: &MySqlPool) -> Result<(), AppError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool)
        .await?;
    Ok(())
}
