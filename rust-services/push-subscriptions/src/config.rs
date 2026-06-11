use anyhow::{Context, Result};

pub struct Config {
    pub database_url: String,
    pub vapid_public_key: String,
    pub jwks_url: String,
    pub internal_api_key: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            database_url: std::env::var("DATABASE_URL").context("DATABASE_URL not set")?,
            vapid_public_key: std::env::var("VAPID_PUBLIC").context("VAPID_PUBLIC not set")?,
            jwks_url: std::env::var("JWKS_URL").context("JWKS_URL not set")?,
            internal_api_key: std::env::var("INTERNAL_API_KEY")
                .context("INTERNAL_API_KEY not set")?,
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "8081".to_string())
                .parse()
                .context("PORT must be a valid port number")?,
        })
    }
}
