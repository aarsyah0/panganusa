use crate::errors::AppError;
use chrono::NaiveDateTime;
use sqlx::{MySql, MySqlPool, Transaction};

#[derive(sqlx::FromRow)]
pub struct UserAuthRow {
    pub id: u64,
    pub email: String,
    pub display_name: String,
    pub password_hash: String,
    pub account_status: String,
    pub role: String,
}
#[derive(sqlx::FromRow)]
pub struct CurrentUserRow {
    pub id: u64,
    pub email: String,
    pub display_name: String,
    pub account_status: String,
    pub role: String,
}

pub async fn user_by_email(pool: &MySqlPool, email: &str) -> Result<Option<UserAuthRow>, AppError> {
    Ok(sqlx::query_as("SELECT u.id,u.email,u.display_name,u.password_hash,u.account_status,COALESCE((SELECT r.code FROM user_roles ur JOIN roles r ON r.id=ur.role_id WHERE ur.user_id=u.id ORDER BY CASE WHEN r.code IN ('super_administrator','administrator','verifier') THEN 0 WHEN r.code='farmer' THEN 1 ELSE 2 END LIMIT 1),'public') role FROM users u WHERE u.email=? AND u.deleted_at IS NULL LIMIT 1").bind(email).fetch_optional(pool).await?)
}
pub async fn password_hash(pool: &MySqlPool, id: u64) -> Result<Option<String>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT password_hash FROM users WHERE id=? AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}
pub async fn current_user(
    pool: &MySqlPool,
    token_hash: &str,
    now: NaiveDateTime,
) -> Result<Option<CurrentUserRow>, AppError> {
    Ok(sqlx::query_as("SELECT u.id,u.email,u.display_name,u.account_status,COALESCE((SELECT r.code FROM user_roles ur JOIN roles r ON r.id=ur.role_id WHERE ur.user_id=u.id ORDER BY CASE WHEN r.code IN ('super_administrator','administrator','verifier') THEN 0 WHEN r.code='farmer' THEN 1 ELSE 2 END LIMIT 1),'public') role FROM auth_sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=? AND s.revoked_at IS NULL AND s.expires_at>? AND u.account_status='active' AND u.deleted_at IS NULL LIMIT 1").bind(token_hash).bind(now).fetch_optional(pool).await?)
}
pub async fn create_session(
    pool: &MySqlPool,
    user_id: u64,
    token_hash: &str,
    expires_at: NaiveDateTime,
) -> Result<(), AppError> {
    sqlx::query("INSERT INTO auth_sessions(user_id,token_hash,expires_at) VALUES(?,?,?)")
        .bind(user_id)
        .bind(token_hash)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(())
}
pub async fn revoke_session(
    pool: &MySqlPool,
    token_hash: &str,
    now: NaiveDateTime,
) -> Result<(), AppError> {
    sqlx::query("UPDATE auth_sessions SET revoked_at=? WHERE token_hash=? AND revoked_at IS NULL")
        .bind(now)
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}
pub async fn register(
    pool: &MySqlPool,
    email: &str,
    name: &str,
    password_hash: &str,
) -> Result<u64, AppError> {
    let mut tx = pool.begin().await?;
    let result = sqlx::query(
        "INSERT INTO users(email,display_name,password_hash,account_status) VALUES(?,?,?,'active')",
    )
    .bind(email)
    .bind(name)
    .bind(password_hash)
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        if error
            .as_database_error()
            .and_then(|db| db.code())
            .is_some_and(|code| code == "1062")
        {
            AppError::Conflict
        } else {
            AppError::Database(error)
        }
    })?;
    let user_id = result.last_insert_id();
    let granted = sqlx::query(
        "INSERT INTO user_roles(user_id,role_id) SELECT ?,id FROM roles WHERE code='public'",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if granted.rows_affected() != 1 {
        return Err(AppError::NotReady);
    }
    tx.commit().await?;
    Ok(user_id)
}
pub async fn update_profile(
    pool: &MySqlPool,
    id: u64,
    name: &str,
    phone: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query("UPDATE users SET display_name=?,phone_e164=? WHERE id=? AND deleted_at IS NULL")
        .bind(name)
        .bind(phone)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
pub async fn change_password(
    pool: &MySqlPool,
    id: u64,
    hash: &str,
    now: NaiveDateTime,
) -> Result<(), AppError> {
    let mut tx: Transaction<'_, MySql> = pool.begin().await?;
    sqlx::query("UPDATE users SET password_hash=? WHERE id=? AND deleted_at IS NULL")
        .bind(hash)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE auth_sessions SET revoked_at=? WHERE user_id=? AND revoked_at IS NULL")
        .bind(now)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn has_permission(
    pool: &MySqlPool,
    user_id: u64,
    permission: &str,
) -> Result<bool, AppError> {
    let value:Option<i32>=sqlx::query_scalar("SELECT 1 FROM user_roles ur JOIN role_permissions rp ON rp.role_id=ur.role_id JOIN permissions p ON p.id=rp.permission_id WHERE ur.user_id=? AND p.code=? LIMIT 1").bind(user_id).bind(permission).fetch_optional(pool).await?;
    Ok(value.is_some())
}
