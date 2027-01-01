#[tokio::test]
async fn database_pool_connects_when_test_database_is_configured() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipped: set TEST_DATABASE_URL to an isolated development/test DB");
        return;
    };
    let pool = sqlx::MySqlPool::connect(&url)
        .await
        .expect("connect to isolated test DB");
    let value: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(value, 1);
    pool.close().await;
}
