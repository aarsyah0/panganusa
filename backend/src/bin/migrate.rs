use sqlx::{migrate::Migrator, MySqlPool};
use std::env;

static MIGRATOR: Migrator = sqlx::migrate!("../database/migrations");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL must be set in backend/.env")?;
    let pool = MySqlPool::connect(&url)
        .await
        .map_err(|_| "database connection failed; check XAMPP and local credentials")?;
    let has_migration_table=sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM information_schema.tables WHERE table_schema=DATABASE() AND table_name='_sqlx_migrations'").fetch_one(&pool).await? > 0;
    if !has_migration_table {
        let table_count=sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM information_schema.tables WHERE table_schema=DATABASE() AND table_type='BASE TABLE'").fetch_one(&pool).await?;
        if table_count != 0 {
            eprintln!("Refusing to migrate: database already has {table_count} tables but no SQLx migration ledger. Schema may have been applied manually. Reconcile the baseline explicitly; no schema changes were made.");
            std::process::exit(2);
        }
    }
    MIGRATOR.run(&pool).await?;
    println!("SQLx migrations are up to date.");
    pool.close().await;
    Ok(())
}
