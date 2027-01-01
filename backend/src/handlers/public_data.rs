use crate::{
    errors::AppError,
    models::ApiEnvelope,
    repositories::public_data::{self, PriceFilter},
    AppState,
};
use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct RegionQuery {
    parent_id: Option<u64>,
    level: Option<String>,
}
pub async fn regions(
    State(s): State<AppState>,
    Query(q): Query<RegionQuery>,
) -> Result<Json<ApiEnvelope<Vec<public_data::RegionRow>>>, AppError> {
    if q.level.as_deref().is_some_and(|v| {
        !["country", "province", "regency_city", "district", "village"].contains(&v)
    }) {
        return Err(AppError::Validation("Tingkat wilayah tidak valid".into()));
    }
    let rows = public_data::regions(&s.pool, q.parent_id, q.level.as_deref()).await?;
    Ok(Json(ApiEnvelope::ok("Daftar wilayah", rows)))
}

pub async fn market_levels(
    State(s): State<AppState>,
) -> Result<Json<ApiEnvelope<Vec<public_data::ReferenceItem>>>, AppError> {
    Ok(Json(ApiEnvelope::ok(
        "Tingkat pasar",
        public_data::market_levels(&s.pool).await?,
    )))
}
pub async fn units(
    State(s): State<AppState>,
) -> Result<Json<ApiEnvelope<Vec<public_data::ReferenceItem>>>, AppError> {
    Ok(Json(ApiEnvelope::ok(
        "Satuan aktif",
        public_data::units(&s.pool).await?,
    )))
}

#[derive(Deserialize)]
pub struct MarketQuery {
    region_id: Option<u64>,
    search: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
}
pub async fn markets(
    State(s): State<AppState>,
    Query(q): Query<MarketQuery>,
) -> Result<Json<ApiEnvelope<Vec<public_data::MarketRow>>>, AppError> {
    let page = q.page.unwrap_or(1).max(1);
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    let rows = public_data::markets(
        &s.pool,
        q.region_id,
        q.search.as_deref(),
        limit,
        u64::from(page - 1) * u64::from(limit),
    )
    .await?;
    Ok(Json(ApiEnvelope::ok("Daftar pasar", rows)))
}

#[derive(Deserialize)]
pub struct PriceQuery {
    commodity: Option<String>,
    region_id: Option<u64>,
    market_id: Option<u64>,
    market_level: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
}
pub async fn prices(
    State(s): State<AppState>,
    Query(q): Query<PriceQuery>,
) -> Result<Json<ApiEnvelope<Vec<public_data::PriceRow>>>, AppError> {
    for date in [&q.date_from, &q.date_to].into_iter().flatten() {
        if chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_err() {
            return Err(AppError::Validation(
                "Tanggal harus berformat YYYY-MM-DD".into(),
            ));
        }
    }
    if q.date_from
        .as_ref()
        .zip(q.date_to.as_ref())
        .is_some_and(|(from, to)| from > to)
    {
        return Err(AppError::Validation(
            "Tanggal awal harus sebelum tanggal akhir".into(),
        ));
    }
    let page = q.page.unwrap_or(1).max(1);
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    let rows = public_data::prices(
        &s.pool,
        PriceFilter {
            commodity: q.commodity.as_deref(),
            region_id: q.region_id,
            market_id: q.market_id,
            market_level: q.market_level.as_deref(),
            from: q.date_from.as_deref(),
            to: q.date_to.as_deref(),
            limit,
            offset: u64::from(page - 1) * u64::from(limit),
        },
    )
    .await?;
    Ok(Json(ApiEnvelope::ok("Observasi harga terpublikasi", rows)))
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    commodity: String,
    region_id: u64,
    unit: String,
    grade: Option<String>,
    market_level: String,
    days: Option<u16>,
}
pub async fn price_history(
    State(s): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> Result<Json<ApiEnvelope<Vec<public_data::PriceHistoryRow>>>, AppError> {
    if q.commodity.trim().is_empty()
        || q.commodity.len() > 120
        || q.unit.trim().is_empty()
        || q.market_level.trim().is_empty()
    {
        return Err(AppError::Validation("Komoditas tidak valid".into()));
    }
    let rows = public_data::price_history(
        &s.pool,
        q.commodity.trim(),
        q.region_id,
        q.unit.trim(),
        q.grade.as_deref(),
        q.market_level.trim(),
        q.days.unwrap_or(30),
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Riwayat agregat observasi harga",
        rows,
    )))
}

#[derive(Deserialize)]
pub struct ChainQuery {
    commodity: String,
    region_id: u64,
    unit: String,
    grade: Option<String>,
    days: Option<u16>,
}
pub async fn price_chain(
    State(s): State<AppState>,
    Query(q): Query<ChainQuery>,
) -> Result<Json<ApiEnvelope<Vec<public_data::PriceChainRow>>>, AppError> {
    if q.commodity.trim().is_empty() || q.commodity.len() > 120 || q.unit.trim().is_empty() {
        return Err(AppError::Validation(
            "Kriteria rantai harga tidak valid".into(),
        ));
    }
    let rows = public_data::price_chain(
        &s.pool,
        q.commodity.trim(),
        q.region_id,
        q.unit.trim(),
        q.grade.as_deref(),
        q.days.unwrap_or(30),
    )
    .await?;
    Ok(Json(ApiEnvelope::ok(
        "Ringkasan observasi per tingkat pasar",
        rows,
    )))
}
