use crate::{errors::AppError, repositories::auth as repo, security};
use chrono::{Duration, Utc};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;
use uuid::Uuid;
const SESSION_DAYS: i64 = 14;
#[derive(Clone)]
pub struct AuthUser {
    pub id: u64,
    pub email: String,
    pub display_name: String,
    pub role: String,
}
pub fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}
pub async fn register(
    pool: &MySqlPool,
    email: &str,
    name: &str,
    password: &str,
) -> Result<(), AppError> {
    let email = email.trim().to_lowercase();
    let name = name.trim();
    if !email.contains('@') || email.len() > 254 {
        return Err(AppError::Validation("Alamat email tidak valid".into()));
    }
    if name.is_empty() || name.len() > 160 {
        return Err(AppError::Validation(
            "Nama wajib diisi dan maksimal 160 karakter".into(),
        ));
    }
    validate_password(password)?;
    let hash = security::hash_password(password).map_err(|_| AppError::Internal)?;
    repo::register(pool, &email, name, &hash).await?;
    Ok(())
}
pub async fn login(
    pool: &MySqlPool,
    email: &str,
    password: &str,
) -> Result<(AuthUser, String), AppError> {
    let email = email.trim().to_lowercase();
    let user = repo::user_by_email(pool, &email)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if user.account_status != "active"
        || !security::verify_password(password, &user.password_hash).unwrap_or(false)
    {
        return Err(AppError::Unauthorized);
    }
    let token = Uuid::new_v4().to_string();
    let expires = Utc::now().naive_utc() + Duration::days(SESSION_DAYS);
    repo::create_session(pool, user.id, &token_hash(&token), expires).await?;
    Ok((
        AuthUser {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            role: user.role,
        },
        token,
    ))
}
pub async fn current(pool: &MySqlPool, token: &str) -> Result<AuthUser, AppError> {
    let user = repo::current_user(pool, &token_hash(token), Utc::now().naive_utc())
        .await?
        .ok_or(AppError::Unauthorized)?;
    Ok(AuthUser {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        role: user.role,
    })
}
pub async fn logout(pool: &MySqlPool, token: &str) -> Result<(), AppError> {
    repo::revoke_session(pool, &token_hash(token), Utc::now().naive_utc()).await
}
pub async fn update_profile(
    pool: &MySqlPool,
    id: u64,
    name: &str,
    phone: Option<&str>,
) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 160 {
        return Err(AppError::Validation(
            "Nama wajib diisi dan maksimal 160 karakter".into(),
        ));
    }
    repo::update_profile(pool, id, name, phone).await
}
pub async fn change_password(
    pool: &MySqlPool,
    id: u64,
    current_password: &str,
    password: &str,
) -> Result<(), AppError> {
    validate_password(password)?;
    let stored = repo::password_hash(pool, id)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if !security::verify_password(current_password, &stored).unwrap_or(false) {
        return Err(AppError::Unauthorized);
    }
    let hash = security::hash_password(password).map_err(|_| AppError::Internal)?;
    repo::change_password(pool, id, &hash, Utc::now().naive_utc()).await
}
fn validate_password(password: &str) -> Result<(), AppError> {
    if password.chars().count() < 12 || password.len() > 1024 {
        return Err(AppError::Validation(
            "Kata sandi harus minimal 12 karakter dan maksimal 1024 byte".into(),
        ));
    }
    Ok(())
}
pub async fn require_permission(
    pool: &MySqlPool,
    user_id: u64,
    permission: &str,
) -> Result<(), AppError> {
    if crate::repositories::auth::has_permission(pool, user_id, permission).await? {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}
pub async fn authenticated(
    pool: &MySqlPool,
    headers: &axum::http::HeaderMap,
) -> Result<AuthUser, AppError> {
    let token = headers
        .get(axum::http::header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|cookie| {
            cookie.split(';').find_map(|part| {
                let (key, value) = part.trim().split_once('=')?;
                (key == "panganusa_session").then(|| value.to_owned())
            })
        })
        .ok_or(AppError::Unauthorized)?;
    current(pool, &token).await
}
