use crate::{
    errors::AppError, models::ApiEnvelope, repositories::farmers, services::auth, AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;

#[derive(Deserialize)]
pub struct PageQuery {
    page: Option<u32>,
    limit: Option<u32>,
}
fn page(q: PageQuery) -> (u32, u64) {
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    (
        limit,
        u64::from(q.page.unwrap_or(1).max(1) - 1) * u64::from(limit),
    )
}
pub async fn profile(
    State(s): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ApiEnvelope<Option<farmers::FarmerProfile>>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "farmer.profile.manage").await?;
    Ok(Json(ApiEnvelope::ok(
        "Profil petani",
        farmers::profile(&s.pool, user.id).await?,
    )))
}
#[derive(Deserialize)]
pub struct ProfileBody {
    region_id: u64,
    farm_name: Option<String>,
    display_name: Option<String>,
    land_area_hectares: Option<String>,
    profile_description: Option<String>,
}
pub async fn save_profile(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<ProfileBody>,
) -> Result<Json<ApiEnvelope<serde_json::Value>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "farmer.profile.manage").await?;
    let area = b
        .land_area_hectares
        .as_deref()
        .map(Decimal::from_str)
        .transpose()
        .map_err(|_| AppError::Validation("Luas lahan tidak valid".into()))?;
    if area
        .is_some_and(|v| v < Decimal::ZERO || v.scale() > 3 || v > Decimal::new(9_999_999_999, 3))
        || b.farm_name.as_ref().is_some_and(|v| v.len() > 180)
        || b.display_name.as_ref().is_some_and(|v| v.len() > 160)
        || b.profile_description
            .as_ref()
            .is_some_and(|v| v.len() > 4000)
    {
        return Err(AppError::Validation(
            "Data profil petani tidak valid".into(),
        ));
    }
    let id = farmers::save_profile(
        &s.pool,
        user.id,
        b.region_id,
        b.farm_name.as_deref(),
        b.display_name.as_deref(),
        area,
        b.profile_description.as_deref(),
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Profil petani disimpan",
        serde_json::json!({"id":id}),
    )))
}
pub async fn harvest_list(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageQuery>,
) -> Result<Json<ApiEnvelope<Vec<farmers::HarvestRow>>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "harvest.manage").await?;
    let (limit, offset) = page(q);
    Ok(Json(ApiEnvelope::ok(
        "Catatan panen",
        farmers::harvests(&s.pool, user.id, limit, offset).await?,
    )))
}
#[derive(Deserialize)]
pub struct HarvestBody {
    commodity_id: u64,
    region_id: u64,
    harvest_date: String,
    estimated_quantity: Option<String>,
    actual_quantity: Option<String>,
    unit: String,
    grade: Option<String>,
    notes: Option<String>,
}
pub async fn harvest_create(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<HarvestBody>,
) -> Result<(axum::http::StatusCode, Json<ApiEnvelope<serde_json::Value>>), AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "harvest.manage").await?;
    let date = NaiveDate::parse_from_str(&b.harvest_date, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Tanggal panen harus YYYY-MM-DD".into()))?;
    let estimated = decimal_opt(b.estimated_quantity.as_deref())?;
    let actual = decimal_opt(b.actual_quantity.as_deref())?;
    if estimated.is_some_and(|v| {
        v < Decimal::ZERO || v.scale() > 3 || v > Decimal::new(999_999_999_999_999, 3)
    }) || actual.is_some_and(|v| {
        v < Decimal::ZERO || v.scale() > 3 || v > Decimal::new(999_999_999_999_999, 3)
    }) || b.grade.as_ref().is_some_and(|v| v.len() > 100)
        || b.notes.as_ref().is_some_and(|v| v.len() > 4000)
    {
        return Err(AppError::Validation(
            "Kuantitas atau catatan panen tidak valid".into(),
        ));
    }
    let id = farmers::create_harvest(
        &s.pool,
        user.id,
        b.commodity_id,
        b.region_id,
        date,
        estimated,
        actual,
        &b.unit,
        b.grade.as_deref(),
        "planned",
        b.notes.as_deref(),
    )
    .await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(ApiEnvelope::ok(
            "Panen tercatat",
            serde_json::json!({"id":id,"status":"planned"}),
        )),
    ))
}
#[derive(Deserialize)]
pub struct HarvestStatus {
    status: String,
}
pub async fn harvest_status(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
    Json(b): Json<HarvestStatus>,
) -> Result<Json<ApiEnvelope<serde_json::Value>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "harvest.manage").await?;
    if !["in_progress", "harvested", "completed", "cancelled"].contains(&b.status.as_str()) {
        return Err(AppError::Validation("Status panen tidak valid".into()));
    }
    farmers::set_harvest_status(&s.pool, user.id, id, &b.status).await?;
    Ok(Json(ApiEnvelope::ok(
        "Status panen diperbarui",
        serde_json::json!({"id":id,"status":b.status}),
    )))
}
pub async fn sales_list(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageQuery>,
) -> Result<Json<ApiEnvelope<Vec<farmers::SaleRow>>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "sale.manage").await?;
    let (limit, offset) = page(q);
    Ok(Json(ApiEnvelope::ok(
        "Penjualan petani",
        farmers::sales(&s.pool, user.id, limit, offset).await?,
    )))
}
#[derive(Deserialize)]
pub struct SaleBody {
    harvest_id: Option<u64>,
    commodity_id: u64,
    market_id: Option<u64>,
    region_id: u64,
    quantity: String,
    unit: String,
    unit_price: String,
    buyer_type: Option<String>,
    grade: Option<String>,
    transaction_at: String,
    private_notes: Option<String>,
}
pub async fn sale_create(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<SaleBody>,
) -> Result<(axum::http::StatusCode, Json<ApiEnvelope<serde_json::Value>>), AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "sale.manage").await?;
    let quantity = Decimal::from_str(&b.quantity)
        .map_err(|_| AppError::Validation("Kuantitas tidak valid".into()))?;
    let price = Decimal::from_str(&b.unit_price)
        .map_err(|_| AppError::Validation("Harga jual tidak valid".into()))?;
    if quantity <= Decimal::ZERO
        || price < Decimal::ZERO
        || quantity.scale() > 3
        || price.scale() > 2
        || quantity > Decimal::new(999_999_999_999_999, 3)
        || price > Decimal::new(999_999_999_999_999, 2)
        || b.buyer_type.as_ref().is_some_and(|v| v.len() > 48)
        || b.grade.as_ref().is_some_and(|v| v.len() > 100)
        || b.private_notes.as_ref().is_some_and(|v| v.len() > 4000)
    {
        return Err(AppError::Validation(
            "Kuantitas harus positif dan harga tidak boleh negatif".into(),
        ));
    }
    let at = NaiveDateTime::parse_from_str(&b.transaction_at, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(&b.transaction_at, "%Y-%m-%d %H:%M:%S"))
        .map_err(|_| AppError::Validation("Waktu transaksi harus YYYY-MM-DDTHH:MM:SS".into()))?;
    let id = farmers::create_sale(
        &s.pool,
        user.id,
        b.harvest_id,
        b.commodity_id,
        b.market_id,
        b.region_id,
        quantity,
        &b.unit,
        price,
        b.buyer_type.as_deref(),
        b.grade.as_deref(),
        at,
        b.private_notes.as_deref(),
    )
    .await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(ApiEnvelope::ok(
            "Penjualan tercatat",
            serde_json::json!({"id":id,"verification_state":"unreviewed"}),
        )),
    ))
}
fn decimal_opt(value: Option<&str>) -> Result<Option<Decimal>, AppError> {
    value
        .map(Decimal::from_str)
        .transpose()
        .map_err(|_| AppError::Validation("Kuantitas desimal tidak valid".into()))
}
