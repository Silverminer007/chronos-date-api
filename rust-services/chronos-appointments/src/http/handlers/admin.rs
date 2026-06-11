use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use chronos_auth::AuthenticatedUser;

use crate::domain::appointment::model::CreateAppointment;
use crate::domain::participation::model::{ParticipationStatus, UserRole};
use crate::http::errors::AppError;
use crate::http::handlers::resolve_user_id;
use crate::infrastructure::db::message_repo;
use crate::AppState;

fn require_admin(claims: &chronos_auth::Claims) -> Result<(), AppError> {
    if claims.has_role("ADMIN_API") {
        Ok(())
    } else {
        Err(AppError::Forbidden("ADMIN_API role required".to_string()))
    }
}

pub async fn admin_create_appointment(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Json(body): Json<CreateAppointment>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&claims)?;
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let appt = state
        .appointment_service
        .create(user_id, body)
        .await
        .map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(appt)))
}

#[derive(Deserialize)]
pub struct AdminAddGroupRequest {
    pub group_id: i64,
    pub user_role: UserRole,
}

pub async fn admin_add_group(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<AdminAddGroupRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&claims)?;
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .participation_service
        .add_group(id, user_id, body.group_id, body.user_role)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct AdminChangeStatusRequest {
    pub user_id: i64,
    pub appointment_id: i64,
    pub status: ParticipationStatus,
}

pub async fn admin_change_participation_status(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Json(body): Json<AdminChangeStatusRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&claims)?;
    state
        .participation_service
        .admin_change_status(body.user_id, body.appointment_id, body.status)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct SendMessageRequest {
    pub appointment_id: i64,
    pub sender_id: i64,
    pub sender_name: String,
    pub body: String,
}

pub async fn admin_send_message(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Json(body): Json<SendMessageRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&claims)?;
    let message = message_repo::insert(
        &state.db,
        body.appointment_id,
        body.sender_id,
        &body.sender_name,
        &body.body,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(message)))
}
