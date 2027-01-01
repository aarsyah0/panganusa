use crate::{
    errors::AppError, models::ApiEnvelope, repositories::reports, services::auth, AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;

#[derive(Deserialize)]
pub struct NewReport {
    commodity_id: u64,
    region_id: u64,
    market_id: Option<u64>,
    market_level: String,
    unit: String,
    price: String,
    price_kind: String,
    grade: Option<String>,
    observed_at: String,
    description: Option<String>,
}
pub async fn create(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<NewReport>,
) -> Result<(axum::http::StatusCode, Json<ApiEnvelope<serde_json::Value>>), AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "report.create").await?;
    let price = Decimal::from_str(b.price.trim())
        .map_err(|_| AppError::Validation("Harga harus berupa angka desimal".into()))?;
    if price < Decimal::ZERO || price.scale() > 2 || price > Decimal::new(999_999_999_999_999, 2) {
        return Err(AppError::Validation(
            "Harga harus 0 atau lebih dan maksimal dua angka desimal".into(),
        ));
    }
    if !["market_observed", "farmer_reported", "asking"].contains(&b.price_kind.as_str()) {
        return Err(AppError::Validation("Jenis harga tidak valid".into()));
    }
    let observed = NaiveDateTime::parse_from_str(&b.observed_at, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(&b.observed_at, "%Y-%m-%d %H:%M:%S"))
        .map_err(|_| AppError::Validation("Waktu harus berformat YYYY-MM-DDTHH:MM:SS".into()))?;
    if b.grade.as_ref().is_some_and(|v| v.len() > 100)
        || b.description.as_ref().is_some_and(|v| v.len() > 2000)
    {
        return Err(AppError::Validation(
            "Mutu atau deskripsi terlalu panjang".into(),
        ));
    }
    let public_id = uuid::Uuid::new_v4().simple().to_string()[..26].to_owned();
    let id = reports::create(
        &s.pool,
        reports::NewReport {
            public_id: &public_id,
            user_id: user.id,
            commodity_id: b.commodity_id,
            region_id: b.region_id,
            market_id: b.market_id,
            level: &b.market_level,
            unit: &b.unit,
            price,
            kind: &b.price_kind,
            grade: b.grade.as_deref(),
            observed_at: observed,
            description: b.description.as_deref(),
            request_id: headers.get("x-request-id").and_then(|x| x.to_str().ok()),
        },
    )
    .await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(ApiEnvelope::ok(
            "Laporan harga terkirim untuk ditinjau",
            serde_json::json!({"id":id,"public_id":public_id,"status":"pending"}),
        )),
    ))
}

#[derive(Deserialize)]
pub struct ListQuery {
    page: Option<u32>,
    limit: Option<u32>,
}
pub async fn mine(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ListQuery>,
) -> Result<Json<ApiEnvelope<Vec<reports::ReportRow>>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    let page = q.page.unwrap_or(1).max(1);
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    Ok(Json(ApiEnvelope::ok(
        "Laporan saya",
        reports::mine(
            &s.pool,
            user.id,
            limit,
            u64::from(page - 1) * u64::from(limit),
        )
        .await?,
    )))
}
pub async fn pending(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ListQuery>,
) -> Result<Json<ApiEnvelope<Vec<reports::ReportRow>>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "report.review").await?;
    let page = q.page.unwrap_or(1).max(1);
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    Ok(Json(ApiEnvelope::ok(
        "Laporan menunggu tinjauan",
        reports::pending(&s.pool, limit, u64::from(page - 1) * u64::from(limit)).await?,
    )))
}
#[derive(Deserialize)]
pub struct ReviewBody {
    status: String,
    notes: Option<String>,
}
pub async fn review(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
    Json(b): Json<ReviewBody>,
) -> Result<Json<ApiEnvelope<serde_json::Value>>, AppError> {
    let user = auth::authenticated(&s.pool, &headers).await?;
    auth::require_permission(&s.pool, user.id, "report.review").await?;
    if !["under_review", "approved", "rejected", "needs_correction"].contains(&b.status.as_str())
        || b.notes.as_ref().is_some_and(|v| v.len() > 4000)
    {
        return Err(AppError::Validation(
            "Keputusan atau catatan tinjauan tidak valid".into(),
        ));
    }
    let request_id = headers.get("x-request-id").and_then(|x| x.to_str().ok());
    let observation = reports::review(
        &s.pool,
        id,
        user.id,
        &b.status,
        b.notes.as_deref(),
        chrono::Utc::now().naive_utc(),
        request_id,
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Tinjauan laporan disimpan",
        serde_json::json!({"id":id,"status":b.status,"price_observation_id":observation}),
    )))
}
