use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

use crate::domain::appointment::service::AppointmentServiceError;
use crate::domain::participation::service::ParticipationServiceError;

#[derive(Debug)]
pub enum AppError {
    NotFound,
    Forbidden(String),
    Conflict(String),
    BadRequest(String),
    Internal(anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not found".to_string()),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg.clone()),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg.clone()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Internal(e) => {
                tracing::error!(error = ?e, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_string())
            }
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

impl From<AppointmentServiceError> for AppError {
    fn from(e: AppointmentServiceError) -> Self {
        match e {
            AppointmentServiceError::NotFound => AppError::NotFound,
            AppointmentServiceError::Forbidden(msg) => AppError::Forbidden(msg),
            AppointmentServiceError::Conflict(msg) => AppError::Conflict(msg),
            AppointmentServiceError::Validation(msg) => AppError::BadRequest(msg),
            AppointmentServiceError::Database(e) => AppError::Internal(anyhow::anyhow!(e)),
        }
    }
}

impl From<ParticipationServiceError> for AppError {
    fn from(e: ParticipationServiceError) -> Self {
        match e {
            ParticipationServiceError::NotFound => AppError::NotFound,
            ParticipationServiceError::Forbidden(msg) => AppError::Forbidden(msg),
            ParticipationServiceError::Conflict(msg) => AppError::Conflict(msg),
            ParticipationServiceError::Database(e) => AppError::Internal(anyhow::anyhow!(e)),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Internal(anyhow::anyhow!(e))
    }
}
