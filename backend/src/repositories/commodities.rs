use crate::errors::AppError;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};
#[derive(Debug, Serialize, FromRow)]
pub struct CommodityRow {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub unit: String,
    pub is_active: bool,
}
pub struct CommodityFilter<'a> {
    pub search: Option<&'a str>,
    pub category: Option<&'a str>,
    pub active: bool,
    pub limit: u32,
    pub offset: u64,
}
pub async fn list(
    pool: &MySqlPool,
    f: CommodityFilter<'_>,
) -> Result<(Vec<CommodityRow>, u64), AppError> {
    let mut q=String::from("SELECT c.id,c.slug,c.name,c.description,cc.name category,u.symbol unit,c.is_active FROM commodities c JOIN commodity_categories cc ON cc.id=c.category_id JOIN units u ON u.id=c.base_unit_id WHERE 1=1");
    let mut count=String::from("SELECT COUNT(*) FROM commodities c JOIN commodity_categories cc ON cc.id=c.category_id WHERE 1=1");
    if f.active {
        q.push_str(" AND c.is_active=1");
        count.push_str(" AND c.is_active=1")
    }
    if f.search.is_some() {
        q.push_str(" AND (c.name LIKE ? OR c.slug LIKE ?)");
        count.push_str(" AND (c.name LIKE ? OR c.slug LIKE ?)")
    }
    if f.category.is_some() {
        q.push_str(" AND cc.code=?");
        count.push_str(" AND cc.code=?")
    }
    q.push_str(" ORDER BY c.name ASC LIMIT ? OFFSET ?");
    let mut qb = sqlx::query_as::<_, CommodityRow>(&q);
    let mut cb = sqlx::query_scalar::<_, i64>(&count);
    if let Some(term) = f.search {
        let p = format!("%{}%", term.trim());
        qb = qb.bind(p.clone()).bind(p.clone());
        cb = cb.bind(p.clone()).bind(p)
    }
    if let Some(cat) = f.category {
        qb = qb.bind(cat);
        cb = cb.bind(cat)
    }
    let total = cb.fetch_one(pool).await?.max(0) as u64;
    let rows = qb.bind(f.limit).bind(f.offset).fetch_all(pool).await?;
    Ok((rows, total))
}
pub async fn by_slug(pool: &MySqlPool, slug: &str) -> Result<Option<CommodityRow>, AppError> {
    Ok(sqlx::query_as("SELECT c.id,c.slug,c.name,c.description,cc.name category,u.symbol unit,c.is_active FROM commodities c JOIN commodity_categories cc ON cc.id=c.category_id JOIN units u ON u.id=c.base_unit_id WHERE c.slug=? AND c.is_active=1").bind(slug).fetch_optional(pool).await?)
}
pub async fn create(
    pool: &MySqlPool,
    slug: &str,
    name: &str,
    description: Option<&str>,
    category: &str,
    unit: &str,
) -> Result<u64, AppError> {
    let result=sqlx::query("INSERT INTO commodities(category_id,base_unit_id,slug,name,description,is_active) SELECT cc.id,u.id,?,?,?,1 FROM commodity_categories cc JOIN units u ON u.code=? WHERE cc.code=?").bind(slug).bind(name).bind(description).bind(unit).bind(category).execute(pool).await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Validation(
            "Kategori atau satuan tidak ditemukan".into(),
        ));
    }
    Ok(result.last_insert_id())
}
pub async fn update(
    pool: &MySqlPool,
    id: u64,
    name: &str,
    description: Option<&str>,
    active: bool,
) -> Result<(), AppError> {
    let result = sqlx::query("UPDATE commodities SET name=?,description=?,is_active=? WHERE id=?")
        .bind(name)
        .bind(description)
        .bind(active)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn deactivate(pool: &MySqlPool, id: u64) -> Result<(), AppError> {
    let result = sqlx::query("UPDATE commodities SET is_active=0 WHERE id=?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}
