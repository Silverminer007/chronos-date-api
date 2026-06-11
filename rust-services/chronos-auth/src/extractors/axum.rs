use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
};
use crate::{AuthError, Claims, validator::HasJwtValidator};

pub struct AuthenticatedUser(pub Claims);

// Rejection-Typ lebt im axum-Feature, implementiert IntoResponse
// AuthError bleibt sauber ohne axum-Abhängigkeit
pub struct AuthRejection(pub AuthError);

impl IntoResponse for AuthRejection {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            AuthError::MissingToken => StatusCode::UNAUTHORIZED,
            AuthError::UnknownKid  => StatusCode::UNAUTHORIZED,
            AuthError::Invalid(_)  => StatusCode::UNAUTHORIZED,
        };
        (status, self.0.to_string()).into_response()
    }
}

impl From<AuthError> for AuthRejection {
    fn from(e: AuthError) -> Self {
        AuthRejection(e)
    }
}

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: HasJwtValidator + Send + Sync,
{
    type Rejection = AuthRejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let token = parts.headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AuthRejection(AuthError::MissingToken))?;

        let claims = state
            .jwt_validator()
            .validate(token)
            .map_err(AuthRejection::from)?;

        Ok(AuthenticatedUser(claims))
    }
}
