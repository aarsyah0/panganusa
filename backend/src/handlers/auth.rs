use crate::{errors::AppError, models::ApiEnvelope, services::auth, AppState};
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
const COOKIE: &str = "panganusa_session";
#[derive(Deserialize)]
pub struct RegisterBody {
    email: String,
    display_name: String,
    password: String,
}
#[derive(Deserialize)]
pub struct LoginBody {
    email: String,
    password: String,
}
#[derive(Deserialize)]
pub struct ProfileBody {
    display_name: String,
    phone_e164: Option<String>,
}
#[derive(Deserialize)]
pub struct PasswordBody {
    current_password: String,
    new_password: String,
}
#[derive(Serialize)]
pub struct UserView {
    id: u64,
    email: String,
    display_name: String,
    role: String,
}
fn view(user: auth::AuthUser) -> UserView {
    UserView {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        role: user.role,
    }
}
fn cookie_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            (key == COOKIE).then(|| value.to_owned())
        })
}
fn set_cookie(token: &str, secure: bool) -> String {
    format!(
        "{COOKIE}={token}; Path=/; Max-Age=1209600; HttpOnly; SameSite=Lax{}",
        if secure { "; Secure" } else { "" }
    )
}
fn clear_cookie(secure: bool) -> String {
    format!(
        "{COOKIE}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax{}",
        if secure { "; Secure" } else { "" }
    )
}
fn with_cookie<T: Serialize>(
    status: StatusCode,
    message: &'static str,
    data: T,
    value: String,
) -> Response {
    let mut response = (status, Json(ApiEnvelope::ok(message, data))).into_response();
    if let Ok(cookie) = value.parse() {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}
pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterBody>,
) -> Result<Response, AppError> {
    auth::register(&state.pool, &body.email, &body.display_name, &body.password).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiEnvelope::ok(
            "Akun berhasil dibuat",
            serde_json::json!({"registered":true,"role":"public"}),
        )),
    )
        .into_response())
}
pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginBody>,
) -> Result<Response, AppError> {
    let (user, token) = auth::login(&state.pool, &body.email, &body.password).await?;
    Ok(with_cookie(
        StatusCode::OK,
        "Login berhasil",
        view(user),
        set_cookie(&token, state.secure_cookies),
    ))
}
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if let Some(token) = cookie_token(&headers) {
        auth::logout(&state.pool, &token).await?
    }
    Ok(with_cookie(
        StatusCode::OK,
        "Sesi diakhiri",
        serde_json::json!({"logged_out":true}),
        clear_cookie(state.secure_cookies),
    ))
}
pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ApiEnvelope<UserView>>, AppError> {
    let token = cookie_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = auth::current(&state.pool, &token).await?;
    Ok(Json(ApiEnvelope::ok("Pengguna aktif", view(user))))
}
pub async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ProfileBody>,
) -> Result<Json<ApiEnvelope<UserView>>, AppError> {
    let token = cookie_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = auth::current(&state.pool, &token).await?;
    auth::update_profile(
        &state.pool,
        user.id,
        &body.display_name,
        body.phone_e164.as_deref(),
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Profil diperbarui",
        UserView {
            id: user.id,
            email: user.email,
            display_name: body.display_name.trim().to_owned(),
            role: user.role,
        },
    )))
}
pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PasswordBody>,
) -> Result<Response, AppError> {
    let token = cookie_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = auth::current(&state.pool, &token).await?;
    auth::change_password(
        &state.pool,
        user.id,
        &body.current_password,
        &body.new_password,
    )
    .await?;
    Ok(with_cookie(
        StatusCode::OK,
        "Kata sandi diperbarui; login ulang diperlukan",
        serde_json::json!({"reauthentication_required":true}),
        clear_cookie(state.secure_cookies),
    ))
}
