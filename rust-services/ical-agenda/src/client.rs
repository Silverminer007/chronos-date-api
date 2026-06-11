use reqwest::Client;
use crate::models::{Appointment, PagedResponse};

pub struct ChronosClient {
    client: Client,
    base_url: String,
}

impl ChronosClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn get_appointments(
        &self,
        _user_id: i64,
        token: &String,
    ) -> Result<Vec<Appointment>, reqwest::Error> {
        let url = format!("{}/api/appointments?size=1000", self.base_url);
        println!("{}", format!("Bearer {}", token));

        let response = self.client
            .get(&url)
            .header("Accept", "application/json")
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?
            .json::<PagedResponse<Appointment>>()
            .await?;

        Ok(response.data)
    }
}
