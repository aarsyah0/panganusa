use crate::errors::AppError;
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{FromRow, MySql, MySqlPool, Transaction};

#[derive(Debug, Serialize, FromRow)]
pub struct ReportRow {
    pub id: u64,
    pub public_id: String,
    pub commodity: String,
    pub region: String,
    pub market: Option<String>,
    pub market_level: String,
    pub reported_price: String,
    pub unit: String,
    pub price_kind: String,
    pub grade: Option<String>,
    pub observed_at: String,
    pub description: Option<String>,
    pub status: String,
    pub review_notes: Option<String>,
    pub created_at: String,
}

const REPORT_SELECT: &str = "SELECT cr.id,cr.public_id,c.name commodity,r.name region,m.name market,ml.name market_level,CAST(cr.reported_price AS CHAR) reported_price,u.symbol unit,cr.price_kind,cr.grade,DATE_FORMAT(cr.observed_at,'%Y-%m-%dT%H:%i:%s') observed_at,cr.description,cr.status,cr.review_notes,DATE_FORMAT(cr.created_at,'%Y-%m-%dT%H:%i:%s') created_at FROM community_reports cr JOIN commodities c ON c.id=cr.commodity_id JOIN regions r ON r.id=cr.region_id LEFT JOIN markets m ON m.id=cr.market_id JOIN market_levels ml ON ml.id=cr.market_level_id JOIN units u ON u.id=cr.unit_id";

pub struct NewReport<'a> {
    pub public_id: &'a str,
    pub user_id: u64,
    pub commodity_id: u64,
    pub region_id: u64,
    pub market_id: Option<u64>,
    pub level: &'a str,
    pub unit: &'a str,
    pub price: Decimal,
    pub kind: &'a str,
    pub grade: Option<&'a str>,
    pub observed_at: NaiveDateTime,
    pub description: Option<&'a str>,
    pub request_id: Option<&'a str>,
}
#[derive(FromRow)]
struct ReviewTarget {
    previous: String,
    commodity: u64,
    region: u64,
    market: Option<u64>,
    level: u16,
    unit: u16,
    price: Decimal,
    kind: String,
    grade: Option<String>,
    observed: NaiveDateTime,
}

pub async fn create(pool: &MySqlPool, input: NewReport<'_>) -> Result<u64, AppError> {
    let NewReport {
        public_id,
        user_id,
        commodity_id,
        region_id,
        market_id,
        level,
        unit,
        price,
        kind,
        grade,
        observed_at,
        description,
        request_id,
    } = input;
    let valid: bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM commodities WHERE id=? AND is_active=1) AND EXISTS(SELECT 1 FROM regions WHERE id=? AND is_active=1)").bind(commodity_id).bind(region_id).fetch_one(pool).await?;
    if !valid {
        return Err(AppError::Validation(
            "Komoditas atau wilayah tidak tersedia".into(),
        ));
    }
    if let Some(id) = market_id {
        let belongs: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM markets WHERE id=? AND region_id=? AND is_active=1)",
        )
        .bind(id)
        .bind(region_id)
        .fetch_one(pool)
        .await?;
        if !belongs {
            return Err(AppError::Validation(
                "Pasar tidak aktif atau bukan bagian dari wilayah tersebut".into(),
            ));
        }
    }
    let mut tx: Transaction<'_, MySql> = pool.begin().await?;
    let result = sqlx::query("INSERT INTO community_reports(public_id,reporter_user_id,commodity_id,region_id,market_id,market_level_id,unit_id,reported_price,price_kind,grade,observed_at,description,status) SELECT ?,?,?,?,?,ml.id,u.id,?,?,?,?,?,'pending' FROM market_levels ml JOIN units u ON u.code=? WHERE ml.code=? AND u.is_active=1")
        .bind(public_id).bind(user_id).bind(commodity_id).bind(region_id).bind(market_id).bind(price).bind(kind).bind(grade).bind(observed_at).bind(description).bind(unit).bind(level).execute(&mut *tx).await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Validation(
            "Tingkat pasar atau satuan tidak ditemukan".into(),
        ));
    }
    let id = result.last_insert_id();
    sqlx::query("INSERT INTO audit_logs(actor_user_id,action_code,entity_type,entity_id,request_id,summary) VALUES(?,'report.submitted','community_report',?,?,?)")
        .bind(user_id).bind(id).bind(request_id).bind("Community price report submitted").execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn mine(
    pool: &MySqlPool,
    user_id: u64,
    limit: u32,
    offset: u64,
) -> Result<Vec<ReportRow>, AppError> {
    let sql=format!("{REPORT_SELECT} WHERE cr.reporter_user_id=? ORDER BY cr.created_at DESC,cr.id DESC LIMIT ? OFFSET ?");
    Ok(sqlx::query_as::<_, ReportRow>(&sql)
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?)
}

pub async fn pending(
    pool: &MySqlPool,
    limit: u32,
    offset: u64,
) -> Result<Vec<ReportRow>, AppError> {
    let sql=format!("{REPORT_SELECT} WHERE cr.status IN ('pending','under_review') ORDER BY cr.created_at ASC,cr.id ASC LIMIT ? OFFSET ?");
    Ok(sqlx::query_as::<_, ReportRow>(&sql)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?)
}

pub async fn review(
    pool: &MySqlPool,
    report_id: u64,
    reviewer_id: u64,
    status: &str,
    notes: Option<&str>,
    now: NaiveDateTime,
    request_id: Option<&str>,
) -> Result<Option<u64>, AppError> {
    let mut tx: Transaction<'_, MySql> = pool.begin().await?;
    let current: Option<ReviewTarget> = sqlx::query_as("SELECT cr.status previous,cr.commodity_id commodity,cr.region_id region,cr.market_id market,cr.market_level_id level,cr.unit_id unit,cr.reported_price price,cr.price_kind kind,cr.grade,cr.observed_at observed FROM community_reports cr WHERE cr.id=? FOR UPDATE").bind(report_id).fetch_optional(&mut *tx).await?;
    let Some(current) = current else {
        return Err(AppError::NotFound);
    };
    if !["pending", "under_review"].contains(&current.previous.as_str()) {
        return Err(AppError::Conflict);
    }
    let observation_id = if status == "approved" {
        let observation_kind = match current.kind.as_str() {
            "farmer_reported" => "reported",
            "asking" => "asking",
            _ => "observed",
        };
        let result=sqlx::query("INSERT INTO price_observations(commodity_id,region_id,market_id,source_id,submitted_by_user_id,market_level_id,unit_id,price_amount,currency,price_kind,observation_kind,grade,observed_at,verification_state,publication_state,notes) SELECT ?,?,?,ds.id,?, ?,?,?,'IDR',?,?,?,?,'verified_observation','published',? FROM data_sources ds WHERE ds.code='community-submitted' AND ds.is_active=1")
            .bind(current.commodity).bind(current.region).bind(current.market).bind(reviewer_id).bind(current.level).bind(current.unit).bind(current.price).bind(&current.kind).bind(observation_kind).bind(&current.grade).bind(current.observed).bind(notes).execute(&mut *tx).await?;
        if result.rows_affected() != 1 {
            return Err(AppError::NotReady);
        }
        sqlx::query("INSERT INTO verification_records(price_observation_id,verifier_user_id,status,method,evidence_summary,notes,verified_at) VALUES(?,?,'verified_observation','document_review',?,?,?)")
            .bind(result.last_insert_id()).bind(reviewer_id).bind(format!("Approved community report {report_id}")).bind(notes).bind(now).execute(&mut *tx).await?;
        Some(result.last_insert_id())
    } else {
        None
    };
    sqlx::query("UPDATE community_reports SET status=?,review_notes=?,reviewer_user_id=?,reviewed_at=?,resulting_observation_id=? WHERE id=?")
        .bind(status).bind(notes).bind(reviewer_id).bind(now).bind(observation_id).bind(report_id).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO community_report_reviews(report_id,reviewer_user_id,previous_status,new_status,review_notes,resulting_observation_id,reviewed_at) VALUES(?,?,?,?,?,?,?)")
        .bind(report_id).bind(reviewer_id).bind(&current.previous).bind(status).bind(notes).bind(observation_id).bind(now).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO audit_logs(actor_user_id,action_code,entity_type,entity_id,request_id,summary) VALUES(?,?,?,?,?,?)")
        .bind(reviewer_id).bind(format!("report.{status}")).bind("community_report").bind(report_id).bind(request_id).bind(format!("Community report {status}")).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(observation_id)
}
