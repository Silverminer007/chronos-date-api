use anyhow::{anyhow, Context, Result};
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use jsonwebtoken::{
    decode, decode_header,
    jwk::{AlgorithmParameters, JwkSet},
    Algorithm, DecodingKey, Validation,
};
use serde::Deserialize;

use crate::{error::AppError, AppState};

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
}

#[derive(Debug)]
pub struct AuthUser {
    pub sub: String,
}

pub struct JwksCache {
    jwks: Option<JwkSet>,
}

impl JwksCache {
    pub fn new() -> Self {
        Self { jwks: None }
    }

    pub async fn refresh(&mut self, jwks_url: &str) -> Result<()> {
        let resp = reqwest::get(jwks_url)
            .await
            .context("Failed to fetch JWKS")?
            .json::<JwkSet>()
            .await
            .context("Failed to parse JWKS")?;
        self.jwks = Some(resp);
        Ok(())
    }

    pub fn validate_token(&self, token: &str) -> Result<String> {
        let jwks = self.jwks.as_ref().ok_or_else(|| anyhow!("JWKS not loaded"))?;
        let header = decode_header(token).context("Failed to decode JWT header")?;
        let kid = header.kid.ok_or_else(|| anyhow!("No kid in JWT header"))?;

        let jwk = jwks
            .find(&kid)
            .ok_or_else(|| anyhow!("No JWK found for kid: {kid}"))?;

        let decoding_key = match &jwk.algorithm {
            AlgorithmParameters::RSA(rsa) => DecodingKey::from_rsa_components(&rsa.n, &rsa.e)
                .context("Failed to build RSA decoding key")?,
            _ => return Err(anyhow!("Unsupported JWK algorithm")),
        };

        let mut validation = Validation::new(Algorithm::RS256);
        validation.validate_aud = false;

        let token_data = decode::<Claims>(token, &decoding_key, &validation)
            .context("JWT validation failed")?;

        Ok(token_data.claims.sub)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
    use rsa::{
        pkcs1::{EncodeRsaPrivateKey, LineEnding},
        traits::PublicKeyParts,
        RsaPrivateKey,
    };
    use serde_json::json;
    use std::sync::OnceLock;

    struct TestKey {
        encoding_key: EncodingKey,
        n_b64: String,
        e_b64: String,
    }

    // Generate once per test binary run to keep the suite fast.
    static TEST_KEY: OnceLock<TestKey> = OnceLock::new();

    fn test_key() -> &'static TestKey {
        TEST_KEY.get_or_init(|| {
            let mut rng = rand::thread_rng();
            let private = RsaPrivateKey::new(&mut rng, 2048).unwrap();
            let pem = private.to_pkcs1_pem(LineEnding::LF).unwrap();
            let encoding_key = EncodingKey::from_rsa_pem(pem.as_bytes()).unwrap();
            let public = private.to_public_key();
            let n_b64 = URL_SAFE_NO_PAD.encode(public.n().to_bytes_be());
            let e_b64 = URL_SAFE_NO_PAD.encode(public.e().to_bytes_be());
            TestKey { encoding_key, n_b64, e_b64 }
        })
    }

    fn cache_with_kid(kid: &str) -> JwksCache {
        let key = test_key();
        let jwks_json = json!({
            "keys": [{"kty": "RSA", "use": "sig", "kid": kid,
                      "alg": "RS256", "n": key.n_b64, "e": key.e_b64}]
        });
        JwksCache { jwks: Some(serde_json::from_value(jwks_json).unwrap()) }
    }

    fn signed_token(kid: &str, exp_offset_secs: i64) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(kid.to_string());
        encode(
            &header,
            &json!({"sub": "user-42", "exp": now + exp_offset_secs, "iat": now}),
            &test_key().encoding_key,
        )
        .unwrap()
    }

    #[test]
    fn valid_token_returns_sub() {
        let cache = cache_with_kid("k1");
        let token = signed_token("k1", 3600);
        assert_eq!(cache.validate_token(&token).unwrap(), "user-42");
    }

    #[test]
    fn expired_token_is_rejected() {
        let cache = cache_with_kid("k1");
        let token = signed_token("k1", -3600);
        assert!(cache.validate_token(&token).is_err());
    }

    #[test]
    fn unknown_kid_is_rejected() {
        let cache = cache_with_kid("k1");
        let token = signed_token("other-kid", 3600);
        let err = cache.validate_token(&token).unwrap_err().to_string();
        assert!(err.contains("No JWK found"), "unexpected error: {err}");
    }

    #[test]
    fn jwks_not_loaded_rejects_any_token() {
        let cache = JwksCache { jwks: None };
        let err = cache.validate_token("anything").unwrap_err().to_string();
        assert!(err.contains("JWKS not loaded"), "unexpected error: {err}");
    }

    #[test]
    fn malformed_token_is_rejected() {
        let cache =
            JwksCache { jwks: Some(serde_json::from_value(json!({"keys": []})).unwrap()) };
        assert!(cache.validate_token("not.a.jwt").is_err());
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
    AppState: axum::extract::FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);

        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or_else(|| AppError::Unauthorized("Missing Bearer token".to_string()))?;

        let cache = app_state.jwks_cache.read().await;
        let sub = cache
            .validate_token(token)
            .map_err(|e| AppError::Unauthorized(e.to_string()))?;

        Ok(AuthUser { sub })
    }
}
