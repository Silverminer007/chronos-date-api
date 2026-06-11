use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct RemoteSubscription {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

pub struct SubscriptionClient {
    client: Client,
    base_url: String,
    api_key: String,
}

impl SubscriptionClient {
    pub fn new(base_url: String, api_key: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            api_key,
        }
    }

    pub async fn get_for_user(&self, user_id: i64) -> Result<Vec<RemoteSubscription>> {
        let url = format!("{}/push/subscriptions/user/{}", self.base_url, user_id);
        let resp = self
            .client
            .get(&url)
            .header("X-Api-Key", &self.api_key)
            .send()
            .await
            .context("Failed to call subscription service")?;

        resp.json::<Vec<RemoteSubscription>>()
            .await
            .context("Failed to parse subscription response")
    }

    pub async fn delete_subscription(&self, endpoint: &str) -> Result<()> {
        let url = format!("{}/push/subscriptions", self.base_url);
        self.client
            .delete(&url)
            .header("X-Api-Key", &self.api_key)
            .query(&[("endpoint", endpoint)])
            .send()
            .await
            .context("Failed to delete subscription")?;
        Ok(())
    }
}
