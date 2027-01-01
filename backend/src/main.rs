use panganusa_backend::middleware::security::RateLimiter;
use panganusa_backend::{config::Settings, database::connection, AppState};
use std::{net::SocketAddr, sync::Arc};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();
    let settings = Settings::from_env()?;
    tracing::info!(app=%settings.app_name,environment=%settings.app_env,bind=%settings.bind_addr,"starting PANGANUSA API");
    let pool = connection::connect(&settings)
        .await
        .map_err(|_| "database connection failed; check XAMPP, DATABASE_URL and database grants")?;
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await?;
    tracing::info!("database connection ready");
    let state = AppState {
        pool: pool.clone(),
        rate_limit: Arc::new(RateLimiter::new(
            settings.rate_limit_requests,
            settings.rate_limit_window,
        )),
        secure_cookies: settings.app_env == "production",
    };
    let app = panganusa_backend::app(state, &settings);
    let listener = tokio::net::TcpListener::bind(settings.bind_addr).await?;
    tracing::info!(address=%listener.local_addr()?,"HTTP server listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    pool.close().await;
    tracing::info!("PANGANUSA API stopped gracefully");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {_ = ctrl_c=>{},_ = terminate=>{}}
}
