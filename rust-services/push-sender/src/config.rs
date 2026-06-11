use anyhow::{Context, Result};

pub struct Config {
    pub database_url: String,
    pub vapid_public: String,
    pub vapid_private: String,
    pub vapid_mailto: String,
    pub subscription_service_url: String,
    pub subscription_api_key: String,
    pub api_key: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            database_url: std::env::var("DATABASE_URL").context("DATABASE_URL not set")?,
            vapid_public: std::env::var("VAPID_PUBLIC").context("VAPID_PUBLIC not set")?,
            vapid_private: std::env::var("VAPID_PRIVATE").context("VAPID_PRIVATE not set")?,
            vapid_mailto: std::env::var("VAPID_MAILTO").context("VAPID_MAILTO not set")?,
            subscription_service_url: std::env::var("SUBSCRIPTION_SERVICE_URL")
                .context("SUBSCRIPTION_SERVICE_URL not set")?,
            subscription_api_key: std::env::var("SUBSCRIPTION_API_KEY")
                .context("SUBSCRIPTION_API_KEY not set")?,
            api_key: std::env::var("API_KEY").context("API_KEY not set")?,
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "8082".to_string())
                .parse()
                .context("PORT must be a valid port number")?,
        })
    }
}
