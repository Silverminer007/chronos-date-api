use jsonwebtoken::{DecodingKey, Algorithm};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct JwksResponse {
    keys: Vec<Jwk>,
}

#[derive(Debug, Deserialize)]
struct Jwk {
    kid: String,   // Key ID — steht auch im JWT-Header
    n: String,     // RSA modulus (base64)
    e: String,     // RSA exponent (base64)
}

pub struct JwksCache {
    keys: Vec<(String, DecodingKey)>,  // (kid, key)
}

impl JwksCache {
    pub async fn load(jwks_url: &str) -> anyhow::Result<Self> {
        let response: JwksResponse = reqwest::get(jwks_url)
            .await?
            .json()
            .await?;

        let keys = response.keys
            .into_iter()
            .map(|jwk| {
                let key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e)?;
                Ok((jwk.kid, key))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        Ok(Self { keys })
    }

    pub fn get(&self, kid: &str) -> Option<&DecodingKey> {
        self.keys
            .iter()
            .find(|(k, _)| k == kid)
            .map(|(_, key)| key)
    }
}
