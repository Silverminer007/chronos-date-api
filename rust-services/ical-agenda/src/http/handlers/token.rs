use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{
    http::errors::AppError,
    AppState,
};
use chronos_auth::AuthenticatedUser;

#[derive(Debug, Deserialize)]
pub struct CreateTokenRequest {
    pub user_id: i64,
}

#[derive(Debug, Serialize)]
pub struct CreateTokenResponse {
    pub id: Uuid,
    pub token: String,
}

pub async fn create_token(
    AuthenticatedUser(token): AuthenticatedUser,
    State(state): State<AppState>,
    Json(body): Json<CreateTokenRequest>,
) -> Result<impl IntoResponse, AppError> {
    let token = state.token_service
        .generate_token(body.user_id)
        .await
        .map_err(AppError::from)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateTokenResponse {
            id: token.id,
            token: token.token,  // einziges Mal dass raw_token zurückgegeben wird
        }),
    ))
}

pub async fn revoke_token(
    Path(token_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    state.token_service
        .revoke(token_id)
        .await
        .map_err(AppError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_tokens(
    Path(user_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    state.token_service
        .revoke(token_id)
        .await
        .map_err(AppError::from)?;

    Ok(StatusCode::NO_CONTENT)
}
