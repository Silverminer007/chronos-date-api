use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use chronos_auth::AuthenticatedUser;

use crate::domain::appointment::model::{
    AppointmentQuery, CreateAppointment, UpdateAppointment,
};
use crate::http::errors::AppError;
use crate::http::handlers::resolve_user_id;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GetQuery {
    pub participants: Option<bool>,
    pub messages: Option<bool>,
    pub group_participants: Option<bool>,
}

fn parse_optional_time(s: Option<String>) -> Result<Option<OffsetDateTime>, AppError> {
    s.map(|s| {
        OffsetDateTime::parse(&s, &Rfc3339)
            .map_err(|_| AppError::BadRequest(format!("invalid datetime: {s}")))
    })
    .transpose()
}

#[derive(Serialize)]
pub struct PagedResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub size: i64,
}

pub async fn search_appointments(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Query(params): Query<ListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let page = params.page.unwrap_or(0).max(0);
    let size = params.size.unwrap_or(20).clamp(1, 100);
    let after = parse_optional_time(params.start)?;
    let before = parse_optional_time(params.end)?;

    let result = state
        .appointment_service
        .search(AppointmentQuery {
            user_id,
            after,
            before,
            search: params.search,
            page,
            size,
        })
        .await
        .map_err(AppError::from)?;

    Ok(Json(PagedResponse {
        items: result.items,
        total: result.total,
        page,
        size,
    }))
}

pub async fn get_appointment(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(params): Query<GetQuery>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let appt = state
        .appointment_service
        .get_by_id(
            id,
            user_id,
            params.participants.unwrap_or(false),
            params.messages.unwrap_or(false),
            params.group_participants.unwrap_or(false),
        )
        .await
        .map_err(AppError::from)?;
    Ok(Json(appt))
}

pub async fn create_appointment(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Json(body): Json<CreateAppointment>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let appt = state
        .appointment_service
        .create(user_id, body)
        .await
        .map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(appt)))
}

pub async fn update_appointment(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<UpdateAppointment>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    let appt = state
        .appointment_service
        .update(id, user_id, body)
        .await
        .map_err(AppError::from)?;
    Ok(Json(appt))
}

pub async fn delete_appointment(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .appointment_service
        .delete(id, user_id)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn cancel_appointment(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = resolve_user_id(&state.db, &claims.sub).await?;
    state
        .appointment_service
        .cancel(id, user_id)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}
