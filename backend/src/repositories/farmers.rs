use crate::errors::AppError;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

#[derive(Debug, Serialize, FromRow)]
pub struct FarmerProfile {
    pub id: u64,
    pub region_id: u64,
    pub region: String,
    pub farm_name: Option<String>,
    pub display_name: Option<String>,
    pub land_area_hectares: Option<String>,
    pub profile_description: Option<String>,
    pub verification_state: String,
}
#[derive(Debug, Serialize, FromRow)]
pub struct HarvestRow {
    pub id: u64,
    pub commodity_id: u64,
    pub commodity: String,
    pub region_id: u64,
    pub region: String,
    pub harvest_date: String,
    pub estimated_quantity: Option<String>,
    pub actual_quantity: Option<String>,
    pub unit: String,
    pub grade: Option<String>,
    pub status: String,
    pub notes: Option<String>,
}
#[derive(Debug, Serialize, FromRow)]
pub struct SaleRow {
    pub id: u64,
    pub commodity_id: u64,
    pub commodity: String,
    pub region_id: u64,
    pub region: String,
    pub quantity: String,
    pub unit: String,
    pub unit_price: String,
    pub total_amount: String,
    pub buyer_type: Option<String>,
    pub grade: Option<String>,
    pub transaction_at: String,
    pub verification_state: String,
    pub status: String,
}

pub async fn profile(pool: &MySqlPool, user_id: u64) -> Result<Option<FarmerProfile>, AppError> {
    Ok(sqlx::query_as("SELECT f.id,f.region_id,r.name region,f.farm_name,f.public_display_name display_name,CAST(f.land_area_hectares AS CHAR) land_area_hectares,f.profile_description,f.verification_state FROM farmers f JOIN regions r ON r.id=f.region_id WHERE f.user_id=? AND f.deleted_at IS NULL").bind(user_id).fetch_optional(pool).await?)
}
pub async fn save_profile(
    pool: &MySqlPool,
    user_id: u64,
    region: u64,
    farm: Option<&str>,
    display: Option<&str>,
    area: Option<Decimal>,
    description: Option<&str>,
) -> Result<u64, AppError> {
    let active: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM regions WHERE id=? AND is_active=1)")
            .bind(region)
            .fetch_one(pool)
            .await?;
    if !active {
        return Err(AppError::Validation("Wilayah tidak aktif".into()));
    }
    sqlx::query("INSERT INTO farmers(user_id,region_id,farm_name,public_display_name,land_area_hectares,profile_description,verification_state) SELECT ?,r.id,?,?,?,?,'pending' FROM regions r WHERE r.id=? AND r.is_active=1 ON DUPLICATE KEY UPDATE region_id=VALUES(region_id),farm_name=VALUES(farm_name),public_display_name=VALUES(public_display_name),land_area_hectares=VALUES(land_area_hectares),profile_description=VALUES(profile_description),verification_state=IF(verification_state='verified','verified','pending')")
        .bind(user_id).bind(farm).bind(display).bind(area).bind(description).bind(region).execute(pool).await?;
    let id: u64 =
        sqlx::query_scalar("SELECT id FROM farmers WHERE user_id=? AND deleted_at IS NULL")
            .bind(user_id)
            .fetch_one(pool)
            .await?;
    Ok(id)
}
pub async fn harvests(
    pool: &MySqlPool,
    user_id: u64,
    limit: u32,
    offset: u64,
) -> Result<Vec<HarvestRow>, AppError> {
    Ok(sqlx::query_as("SELECT h.id,h.commodity_id,c.name commodity,h.region_id,r.name region,DATE_FORMAT(h.harvest_date,'%Y-%m-%d') harvest_date,CAST(h.estimated_quantity AS CHAR) estimated_quantity,CAST(h.actual_quantity AS CHAR) actual_quantity,u.symbol unit,h.grade,h.status,h.notes FROM harvests h JOIN farmers f ON f.id=h.farmer_id JOIN commodities c ON c.id=h.commodity_id JOIN regions r ON r.id=h.region_id JOIN units u ON u.id=h.unit_id WHERE f.user_id=? AND f.deleted_at IS NULL AND h.deleted_at IS NULL ORDER BY h.harvest_date DESC,h.id DESC LIMIT ? OFFSET ?").bind(user_id).bind(limit).bind(offset).fetch_all(pool).await?)
}
#[allow(clippy::too_many_arguments)] // Keeps the validated harvest columns explicit at the repository boundary.
pub async fn create_harvest(
    pool: &MySqlPool,
    user_id: u64,
    commodity: u64,
    region: u64,
    date: NaiveDate,
    estimated: Option<Decimal>,
    actual: Option<Decimal>,
    unit: &str,
    grade: Option<&str>,
    status: &str,
    notes: Option<&str>,
) -> Result<u64, AppError> {
    let result=sqlx::query("INSERT INTO harvests(farmer_id,commodity_id,region_id,harvest_date,estimated_quantity,actual_quantity,unit_id,grade,status,notes) SELECT f.id,c.id,r.id,?,?,?,u.id,?,?,? FROM farmers f JOIN commodities c ON c.id=? AND c.is_active=1 JOIN regions r ON r.id=? AND r.is_active=1 JOIN units u ON u.code=? AND u.is_active=1 WHERE f.user_id=? AND f.deleted_at IS NULL")
        .bind(date).bind(estimated).bind(actual).bind(grade).bind(status).bind(notes).bind(commodity).bind(region).bind(unit).bind(user_id).execute(pool).await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Validation(
            "Profil petani, komoditas, wilayah, atau satuan tidak tersedia".into(),
        ));
    }
    Ok(result.last_insert_id())
}
pub async fn set_harvest_status(
    pool: &MySqlPool,
    user_id: u64,
    id: u64,
    status: &str,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let previous:Option<String>=sqlx::query_scalar("SELECT h.status FROM harvests h JOIN farmers f ON f.id=h.farmer_id WHERE h.id=? AND f.user_id=? AND f.deleted_at IS NULL AND h.deleted_at IS NULL FOR UPDATE").bind(id).bind(user_id).fetch_optional(&mut *tx).await?;
    let previous = previous.ok_or(AppError::NotFound)?;
    let allowed = previous == status
        || matches!(
            (previous.as_str(), status),
            ("planned", "in_progress" | "cancelled")
                | ("in_progress", "harvested" | "cancelled")
                | ("harvested", "completed")
        );
    if !allowed {
        return Err(AppError::Conflict);
    }
    sqlx::query("UPDATE harvests SET status=? WHERE id=?")
        .bind(status)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn sales(
    pool: &MySqlPool,
    user_id: u64,
    limit: u32,
    offset: u64,
) -> Result<Vec<SaleRow>, AppError> {
    Ok(sqlx::query_as("SELECT s.id,s.commodity_id,c.name commodity,s.region_id,r.name region,CAST(s.quantity AS CHAR) quantity,u.symbol unit,CAST(s.unit_price AS CHAR) unit_price,CAST(s.total_amount AS CHAR) total_amount,s.buyer_type,s.grade,DATE_FORMAT(s.transaction_at,'%Y-%m-%dT%H:%i:%s') transaction_at,s.verification_state,s.status FROM sales_transactions s JOIN farmers f ON f.id=s.seller_farmer_id JOIN commodities c ON c.id=s.commodity_id JOIN regions r ON r.id=s.region_id JOIN units u ON u.id=s.unit_id WHERE f.user_id=? AND f.deleted_at IS NULL AND s.deleted_at IS NULL ORDER BY s.transaction_at DESC,s.id DESC LIMIT ? OFFSET ?").bind(user_id).bind(limit).bind(offset).fetch_all(pool).await?)
}
#[allow(clippy::too_many_arguments)] // Maps an owned sales record into the schema's normalized foreign keys.
pub async fn create_sale(
    pool: &MySqlPool,
    user_id: u64,
    harvest: Option<u64>,
    commodity: u64,
    market: Option<u64>,
    region: u64,
    quantity: Decimal,
    unit: &str,
    price: Decimal,
    buyer: Option<&str>,
    grade: Option<&str>,
    at: chrono::NaiveDateTime,
    notes: Option<&str>,
) -> Result<u64, AppError> {
    let mut tx = pool.begin().await?;
    if let Some(hid) = harvest {
        let valid:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM harvests h JOIN farmers f ON f.id=h.farmer_id WHERE h.id=? AND f.user_id=? AND h.commodity_id=? AND h.region_id=? AND h.unit_id=(SELECT id FROM units WHERE code=?) AND h.deleted_at IS NULL)").bind(hid).bind(user_id).bind(commodity).bind(region).bind(unit).fetch_one(&mut *tx).await?;
        if !valid {
            return Err(AppError::Validation(
                "Panen tidak ditemukan atau tidak cocok dengan komoditas/wilayah".into(),
            ));
        }
    }
    if let Some(mid) = market {
        let valid: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM markets WHERE id=? AND region_id=? AND is_active=1)",
        )
        .bind(mid)
        .bind(region)
        .fetch_one(&mut *tx)
        .await?;
        if !valid {
            return Err(AppError::Validation(
                "Pasar tidak aktif atau bukan bagian dari wilayah tersebut".into(),
            ));
        }
    }
    let result=sqlx::query("INSERT INTO sales_transactions(seller_farmer_id,harvest_id,commodity_id,market_id,region_id,quantity,unit_id,unit_price,buyer_type,grade,transaction_at,private_notes) SELECT f.id,?,c.id,?,r.id,?,u.id,?,?,?,?,? FROM farmers f JOIN commodities c ON c.id=? AND c.is_active=1 JOIN regions r ON r.id=? AND r.is_active=1 JOIN units u ON u.code=? AND u.is_active=1 WHERE f.user_id=? AND f.deleted_at IS NULL")
        .bind(harvest).bind(market).bind(quantity).bind(price).bind(buyer).bind(grade).bind(at).bind(notes).bind(commodity).bind(region).bind(unit).bind(user_id).execute(&mut *tx).await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Validation(
            "Profil petani, komoditas, wilayah, atau satuan tidak tersedia".into(),
        ));
    }
    let id = result.last_insert_id();
    tx.commit().await?;
    Ok(id)
}
