use crate::config::Settings;
use sqlx::{mysql::MySqlPoolOptions, MySqlPool};

pub async fn connect(settings: &Settings) -> Result<MySqlPool, sqlx::Error> {
    let connect = MySqlPoolOptions::new()
        .max_connections(settings.database_max_connections)
        .acquire_timeout(settings.database_acquire_timeout)
        .connect(&settings.database_url);
    tokio::time::timeout(settings.database_connect_timeout, connect)
        .await
        .map_err(|_| sqlx::Error::PoolTimedOut)?
}
