use jsonwebtoken::{decode, decode_header, Algorithm, Validation};
use crate::{
    claims::Claims,
    jwks::JwksCache,
};

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("missing or malformed authorization header")]
    MissingToken,
    #[error("unknown key id")]
    UnknownKid,
    #[error("token invalid: {0}")]
    Invalid(#[from] jsonwebtoken::errors::Error),
}

pub trait HasJwtValidator {
    fn jwt_validator(&self) -> &JwtValidator;
}

pub struct JwtValidator {
    jwks: JwksCache,
    issuer: String,
}

impl JwtValidator {
    pub fn new(jwks: JwksCache, issuer: String) -> Self {
        Self { jwks, issuer }
    }

    pub fn validate(&self, token: &str) -> Result<Claims, AuthError> {
        // kid aus dem Header lesen um den richtigen Public Key zu wählen
        let header = decode_header(token)
            .map_err(|_| AuthError::MissingToken)?;

        let kid = header.kid
            .ok_or(AuthError::MissingToken)?;

        let key = self.jwks.get(&kid)
            .ok_or(AuthError::UnknownKid)?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[&self.issuer]);

        let data = decode::<Claims>(token, key, &validation)?;
        Ok(data.claims)
    }
}
