use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use chronos_auth::AuthenticatedUser;

use crate::domain::participation::model::UserRole;
use crate::http::errors::AppError;
use crate::http::handlers::resolve_user_id;
use crate::AppState;

pub async fn list_participants(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let participants = state
        .participation_service
        .list_users(id, user_id)
        .await
        .map_err(AppError::from)?;
    Ok(Json(participants))
}

pub async fn get_status(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let status = state
        .participation_service
        .get_user_status(id, user_id)
        .await
        .map_err(AppError::from)?;
    Ok(Json(status))
}

pub async fn approve(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .approve(id, user_id)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reject(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .reject(id, user_id)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct AddUserRequest {
    pub user_id: i64,
    pub user_role: UserRole,
}

pub async fn add_user(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<AddUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    let acting_user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .add_user(id, acting_user_id, body.user_id, body.user_role)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct AddGroupRequest {
    pub group_id: i64,
    pub user_role: UserRole,
}

pub async fn add_group(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<AddGroupRequest>,
) -> Result<impl IntoResponse, AppError> {
    let acting_user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .add_group(id, acting_user_id, body.group_id, body.user_role)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ChangeRoleRequest {
    pub role: UserRole,
}

pub async fn change_role(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path((id, target_user_id)): Path<(i64, i64)>,
    Json(body): Json<ChangeRoleRequest>,
) -> Result<impl IntoResponse, AppError> {
    let acting_user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .change_role(id, acting_user_id, target_user_id, body.role)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_user(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path((id, target_user_id)): Path<(i64, i64)>,
) -> Result<impl IntoResponse, AppError> {
    let acting_user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .remove_user(id, acting_user_id, target_user_id)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_group(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path((id, group_id)): Path<(i64, i64)>,
) -> Result<impl IntoResponse, AppError> {
    let acting_user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .remove_group(id, acting_user_id, group_id)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}
