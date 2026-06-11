use anyhow::{Context, Result};

pub struct Config {
    pub database_url: String,
    pub jwks_url: String,
    pub jwt_issuer: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            database_url: std::env::var("DATABASE_URL").context("DATABASE_URL not set")?,
            jwks_url: std::env::var("JWKS_URL").context("JWKS_URL not set")?,
            jwt_issuer: std::env::var("JWT_ISSUER").context("JWT_ISSUER not set")?,
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "8082".to_string())
                .parse()
                .context("PORT must be a valid port number")?,
        })
    }
}
