use crate::{
    errors::AppError,
    models::ApiEnvelope,
    repositories::commodities::{self, CommodityFilter},
    services::auth,
    AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};
#[derive(Deserialize)]
pub struct ListQuery {
    search: Option<String>,
    category: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
}
#[derive(Serialize)]
pub struct Page<T> {
    items: Vec<T>,
    page: u32,
    limit: u32,
    total: u64,
}
fn pagination(page: Option<u32>, limit: Option<u32>) -> (u32, u32, u64) {
    let page = page.unwrap_or(1).max(1);
    let limit = limit.unwrap_or(20).clamp(1, 100);
    (page, limit, (page.saturating_sub(1) as u64) * limit as u64)
}
pub async fn list(
    State(s): State<AppState>,
    Query(q): Query<ListQuery>,
) -> Result<Json<ApiEnvelope<Page<commodities::CommodityRow>>>, AppError> {
    let (page, limit, offset) = pagination(q.page, q.limit);
    let (items, total) = commodities::list(
        &s.pool,
        CommodityFilter {
            search: q.search.as_deref(),
            category: q.category.as_deref(),
            active: true,
            limit,
            offset,
        },
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Daftar komoditas",
        Page {
            items,
            page,
            limit,
            total,
        },
    )))
}
pub async fn detail(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<ApiEnvelope<commodities::CommodityRow>>, AppError> {
    let item = commodities::by_slug(&s.pool, &slug)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(ApiEnvelope::ok("Detail komoditas", item)))
}
#[derive(Deserialize)]
pub struct CreateBody {
    slug: String,
    name: String,
    description: Option<String>,
    category_code: String,
    unit_code: String,
}
#[derive(Deserialize)]
pub struct UpdateBody {
    name: String,
    description: Option<String>,
    is_active: bool,
}
#[derive(Serialize)]
pub struct Created {
    id: u64,
}
pub async fn create(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<CreateBody>,
) -> Result<(axum::http::StatusCode, Json<ApiEnvelope<Created>>), AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "commodity.manage").await?;
    if b.slug.trim().is_empty()
        || b.slug.len() > 120
        || b.name.trim().is_empty()
        || b.name.len() > 160
    {
        return Err(AppError::Validation(
            "Slug atau nama komoditas tidak valid".into(),
        ));
    }
    let id = commodities::create(
        &s.pool,
        b.slug.trim(),
        b.name.trim(),
        b.description.as_deref(),
        &b.category_code,
        &b.unit_code,
    )
    .await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(ApiEnvelope::ok("Komoditas dibuat", Created { id })),
    ))
}
pub async fn update(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
    Json(b): Json<UpdateBody>,
) -> Result<Json<ApiEnvelope<serde_json::Value>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "commodity.manage").await?;
    if b.name.trim().is_empty() || b.name.len() > 160 {
        return Err(AppError::Validation("Nama komoditas tidak valid".into()));
    }
    commodities::update(
        &s.pool,
        id,
        b.name.trim(),
        b.description.as_deref(),
        b.is_active,
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Komoditas diperbarui",
        serde_json::json!({"id":id,"is_active":b.is_active}),
    )))
}
pub async fn deactivate(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
) -> Result<Json<ApiEnvelope<serde_json::Value>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "commodity.manage").await?;
    commodities::deactivate(&s.pool, id).await?;
    Ok(Json(ApiEnvelope::ok(
        "Komoditas dinonaktifkan",
        serde_json::json!({"id":id,"is_active":false}),
    )))
}
