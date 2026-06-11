use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
};
use crate::{
    domain::calendar::service::{CalendarService, CalendarServiceError},
    http::errors::AppError,
    AppState,
};

pub async fn get_feed(
    Path(raw_token): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let ical = state.calendar_service
        .build_feed(&raw_token)
        .await
        .map_err(AppError::from)?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/calendar; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache, no-store"),
        ],
        ical,
    ))
}
