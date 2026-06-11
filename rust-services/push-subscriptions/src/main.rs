use std::sync::Arc;
use tokio::sync::RwLock;

mod auth;
mod config;
mod error;
mod routes;
mod subscription;

use auth::jwt::JwksCache;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub config: Arc<config::Config>,
    pub jwks_cache: Arc<RwLock<JwksCache>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let config = Arc::new(config::Config::from_env()?);

    let db = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let jwks_cache = Arc::new(RwLock::new(JwksCache::new()));
    {
        let mut cache = jwks_cache.write().await;
        cache.refresh(&config.jwks_url).await?;
    }

    let state = AppState {
        db,
        config: config.clone(),
        jwks_cache,
    };
    let app = routes::build_router(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("push-subscriptions listening on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
