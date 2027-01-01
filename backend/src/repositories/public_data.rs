use crate::errors::AppError;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

#[derive(Debug, Serialize, FromRow)]
pub struct RegionRow {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub level: String,
    pub official_code: Option<String>,
    pub name: String,
}
#[derive(Debug, Serialize, FromRow)]
pub struct ReferenceItem {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub symbol: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct MarketRow {
    pub id: u64,
    pub name: String,
    pub market_type: String,
    pub region_id: u64,
    pub region: String,
    pub latitude: Option<String>,
    pub longitude: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PriceRow {
    pub id: u64,
    pub commodity_id: u64,
    pub commodity_slug: String,
    pub commodity: String,
    pub category: String,
    pub price: String,
    pub currency: String,
    pub unit: String,
    pub grade: Option<String>,
    pub region_id: u64,
    pub region: String,
    pub market_id: Option<u64>,
    pub market: Option<String>,
    pub market_type: Option<String>,
    pub market_level: String,
    pub market_level_code: String,
    pub price_kind: String,
    pub observation_kind: String,
    pub verification_status: String,
    pub observed_at: String,
    pub source: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PriceHistoryRow {
    pub date: String,
    pub average_price: String,
    pub minimum_price: String,
    pub maximum_price: String,
    pub sample_count: u64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PriceChainRow {
    pub level_code: String,
    pub level_name: String,
    pub unit: String,
    pub grade: Option<String>,
    pub average_price: String,
    pub sample_count: u64,
    pub first_observed_at: String,
    pub last_observed_at: String,
}

#[derive(Default)]
pub struct PriceFilter<'a> {
    pub commodity: Option<&'a str>,
    pub region_id: Option<u64>,
    pub market_id: Option<u64>,
    pub market_level: Option<&'a str>,
    pub from: Option<&'a str>,
    pub to: Option<&'a str>,
    pub limit: u32,
    pub offset: u64,
}

pub async fn regions(
    pool: &MySqlPool,
    parent_id: Option<u64>,
    level: Option<&str>,
) -> Result<Vec<RegionRow>, AppError> {
    let mut sql = String::from("SELECT id,parent_id,region_level AS level,official_code,name FROM regions WHERE is_active=1");
    if parent_id.is_some() {
        sql.push_str(" AND parent_id=?");
    }
    if level.is_some() {
        sql.push_str(" AND region_level=?");
    }
    sql.push_str(" ORDER BY name ASC LIMIT 500");
    let mut q = sqlx::query_as::<_, RegionRow>(&sql);
    if let Some(id) = parent_id {
        q = q.bind(id);
    }
    if let Some(value) = level {
        q = q.bind(value);
    }
    Ok(q.fetch_all(pool).await?)
}

pub async fn market_levels(pool: &MySqlPool) -> Result<Vec<ReferenceItem>, AppError> {
    Ok(
        sqlx::query_as("SELECT id,code,name,NULL symbol FROM market_levels ORDER BY sort_order")
            .fetch_all(pool)
            .await?,
    )
}
pub async fn units(pool: &MySqlPool) -> Result<Vec<ReferenceItem>, AppError> {
    Ok(
        sqlx::query_as("SELECT id,code,name,symbol FROM units WHERE is_active=1 ORDER BY name")
            .fetch_all(pool)
            .await?,
    )
}

pub async fn markets(
    pool: &MySqlPool,
    region_id: Option<u64>,
    search: Option<&str>,
    limit: u32,
    offset: u64,
) -> Result<Vec<MarketRow>, AppError> {
    let mut sql = String::from("SELECT m.id,m.name,mt.name market_type,m.region_id,r.name region,CAST(m.latitude AS CHAR) latitude,CAST(m.longitude AS CHAR) longitude FROM markets m JOIN market_types mt ON mt.id=m.market_type_id JOIN regions r ON r.id=m.region_id WHERE m.is_active=1 AND r.is_active=1");
    if region_id.is_some() {
        sql.push_str(" AND m.region_id=?");
    }
    if search.is_some() {
        sql.push_str(" AND m.name LIKE ?");
    }
    sql.push_str(" ORDER BY m.name ASC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, MarketRow>(&sql);
    if let Some(id) = region_id {
        q = q.bind(id);
    }
    if let Some(value) = search {
        q = q.bind(format!("%{}%", value.trim()));
    }
    Ok(q.bind(limit.clamp(1, 100))
        .bind(offset)
        .fetch_all(pool)
        .await?)
}

pub async fn prices(pool: &MySqlPool, f: PriceFilter<'_>) -> Result<Vec<PriceRow>, AppError> {
    let mut sql = String::from("SELECT p.id,p.commodity_id,c.slug commodity_slug,c.name commodity,cc.name category,CAST(p.price_amount AS CHAR) price,p.currency,u.symbol unit,p.grade,p.region_id,r.name region,p.market_id,m.name market,mt.name market_type,ml.name market_level,ml.code market_level_code,p.price_kind,p.observation_kind,p.verification_state verification_status,DATE_FORMAT(p.observed_at,'%Y-%m-%dT%H:%i:%s') observed_at,ds.name source FROM price_observations p JOIN commodities c ON c.id=p.commodity_id JOIN commodity_categories cc ON cc.id=c.category_id JOIN regions r ON r.id=p.region_id JOIN data_sources ds ON ds.id=p.source_id JOIN market_levels ml ON ml.id=p.market_level_id JOIN units u ON u.id=p.unit_id LEFT JOIN markets m ON m.id=p.market_id LEFT JOIN market_types mt ON mt.id=m.market_type_id WHERE p.publication_state='published' AND p.deleted_at IS NULL AND c.is_active=1 AND r.is_active=1 AND ds.is_active=1");
    if f.commodity.is_some() {
        sql.push_str(" AND (c.slug=? OR c.id=?)");
    }
    if f.region_id.is_some() {
        sql.push_str(" AND p.region_id=?");
    }
    if f.market_id.is_some() {
        sql.push_str(" AND p.market_id=?");
    }
    if f.market_level.is_some() {
        sql.push_str(" AND ml.code=?");
    }
    if f.from.is_some() {
        sql.push_str(" AND p.observed_at>=?");
    }
    if f.to.is_some() {
        sql.push_str(" AND p.observed_at<DATE_ADD(?,INTERVAL 1 DAY)");
    }
    sql.push_str(" ORDER BY p.observed_at DESC,p.id DESC LIMIT ? OFFSET ?");
    let mut q = sqlx::query_as::<_, PriceRow>(&sql);
    if let Some(value) = f.commodity {
        q = q.bind(value).bind(value.parse::<u64>().unwrap_or(0));
    }
    if let Some(value) = f.region_id {
        q = q.bind(value);
    }
    if let Some(value) = f.market_id {
        q = q.bind(value);
    }
    if let Some(value) = f.market_level {
        q = q.bind(value);
    }
    if let Some(value) = f.from {
        q = q.bind(format!("{value} 00:00:00"));
    }
    if let Some(value) = f.to {
        q = q.bind(format!("{value} 00:00:00"));
    }
    Ok(q.bind(f.limit.clamp(1, 100))
        .bind(f.offset)
        .fetch_all(pool)
        .await?)
}

pub async fn price_history(
    pool: &MySqlPool,
    commodity: &str,
    region_id: u64,
    unit: &str,
    grade: Option<&str>,
    market_level: &str,
    days: u16,
) -> Result<Vec<PriceHistoryRow>, AppError> {
    let rows = sqlx::query_as::<_, PriceHistoryRow>("SELECT DATE_FORMAT(DATE(p.observed_at),'%Y-%m-%d') date,CAST(AVG(p.price_amount) AS CHAR) average_price,CAST(MIN(p.price_amount) AS CHAR) minimum_price,CAST(MAX(p.price_amount) AS CHAR) maximum_price,COUNT(*) sample_count FROM price_observations p JOIN commodities c ON c.id=p.commodity_id JOIN units u ON u.id=p.unit_id JOIN market_levels ml ON ml.id=p.market_level_id WHERE (c.slug=? OR c.id=?) AND p.region_id=? AND u.symbol=? AND p.grade <=> ? AND ml.code=? AND p.publication_state='published' AND p.deleted_at IS NULL AND c.is_active=1 AND p.observed_at>=DATE_SUB(CURRENT_TIMESTAMP(),INTERVAL ? DAY) GROUP BY DATE(p.observed_at) ORDER BY DATE(p.observed_at) ASC").bind(commodity).bind(commodity.parse::<u64>().unwrap_or(0)).bind(region_id).bind(unit).bind(grade).bind(market_level).bind(days.clamp(1, 365)).fetch_all(pool).await?;
    Ok(rows)
}

pub async fn price_chain(
    pool: &MySqlPool,
    commodity: &str,
    region_id: u64,
    unit: &str,
    grade: Option<&str>,
    days: u16,
) -> Result<Vec<PriceChainRow>, AppError> {
    Ok(sqlx::query_as::<_, PriceChainRow>("SELECT ml.code level_code,ml.name level_name,u.symbol unit,p.grade,CAST(AVG(p.price_amount) AS CHAR) average_price,COUNT(*) sample_count,DATE_FORMAT(MIN(p.observed_at),'%Y-%m-%dT%H:%i:%s') first_observed_at,DATE_FORMAT(MAX(p.observed_at),'%Y-%m-%dT%H:%i:%s') last_observed_at FROM price_observations p JOIN commodities c ON c.id=p.commodity_id JOIN units u ON u.id=p.unit_id JOIN market_levels ml ON ml.id=p.market_level_id WHERE (c.slug=? OR c.id=?) AND p.region_id=? AND u.symbol=? AND p.grade <=> ? AND p.publication_state='published' AND p.deleted_at IS NULL AND c.is_active=1 AND p.observed_at>=DATE_SUB(CURRENT_TIMESTAMP(),INTERVAL ? DAY) GROUP BY ml.id,ml.code,ml.name,u.id,u.symbol,p.grade ORDER BY ml.sort_order").bind(commodity).bind(commodity.parse::<u64>().unwrap_or(0)).bind(region_id).bind(unit).bind(grade).bind(days.clamp(1, 365)).fetch_all(pool).await?)
}
