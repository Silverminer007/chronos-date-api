use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use crate::domain::{
    calendar::service::CalendarServiceError,
    token::service::TokenServiceError,
};

#[derive(Debug)]
pub enum AppError {
    Calendar(CalendarServiceError),
    Token(TokenServiceError),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Calendar(CalendarServiceError::TokenNotFound) => {
                (StatusCode::NOT_FOUND, "token not found")
            }
            AppError::Calendar(CalendarServiceError::AppointmentFetchError(_)) => {
                (StatusCode::BAD_GATEWAY, "upstream service unavailable")
            }
            AppError::Calendar(CalendarServiceError::IcalBuildError(_)) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "failed to build calendar")
            }
            AppError::Token(TokenServiceError::NotFound) => {
                (StatusCode::NOT_FOUND, "token not found")
            }
            AppError::Token(TokenServiceError::AlreadyRevoked) => {
                (StatusCode::CONFLICT, "token already revoked")
            }
        };

        tracing::error!(error = ?self, "request failed");

        (status, Json(ErrorBody { error: message.to_string() })).into_response()
    }
}

impl From<CalendarServiceError> for AppError {
    fn from(e: CalendarServiceError) -> Self {
        AppError::Calendar(e)
    }
}

impl From<TokenServiceError> for AppError {
    fn from(e: TokenServiceError) -> Self {
        AppError::Token(e)
    }
}
