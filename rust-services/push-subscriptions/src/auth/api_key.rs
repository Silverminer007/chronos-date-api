use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
};

use crate::{error::AppError, AppState};

pub struct InternalApiKey;

#[async_trait]
impl<S> FromRequestParts<S> for InternalApiKey
where
    S: Send + Sync,
    AppState: axum::extract::FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);

        let provided = parts
            .headers
            .get("X-Api-Key")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing X-Api-Key header".to_string()))?;

        if provided != app_state.config.internal_api_key {
            return Err(AppError::Unauthorized("Invalid API key".to_string()));
        }

        Ok(InternalApiKey)
    }
}
