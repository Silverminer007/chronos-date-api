mod config;
mod domain;
mod http;
mod infrastructure;

use std::sync::Arc;

use chronos_auth::{JwksCache, JwtValidator};
use chronos_auth::validator::HasJwtValidator;
use tracing_subscriber::prelude::*;

use crate::{
    config::Config,
    domain::{
        appointment::service::{AppointmentService, AppointmentServiceImpl},
        participation::service::{ParticipationService, ParticipationServiceImpl},
    },
};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub config: Arc<Config>,
    pub jwt_validator: Arc<JwtValidator>,
    pub appointment_service: Arc<dyn AppointmentService>,
    pub participation_service: Arc<dyn ParticipationService>,
}

impl HasJwtValidator for AppState {
    fn jwt_validator(&self) -> &JwtValidator {
        &self.jwt_validator
    }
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

    let config = Arc::new(Config::from_env()?);

    let db = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    let jwks = JwksCache::load(&config.jwks_url).await?;
    let jwt_validator = Arc::new(JwtValidator::new(jwks, config.jwt_issuer.clone()));

    let db_arc = Arc::new(db.clone());
    let appointment_service: Arc<dyn AppointmentService> =
        Arc::new(AppointmentServiceImpl::new(db_arc.clone()));
    let participation_service: Arc<dyn ParticipationService> =
        Arc::new(ParticipationServiceImpl::new(db_arc));

    let state = AppState {
        db,
        config: config.clone(),
        jwt_validator,
        appointment_service,
        participation_service,
    };

    let app = http::router::build(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("chronos-appointments listening on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
