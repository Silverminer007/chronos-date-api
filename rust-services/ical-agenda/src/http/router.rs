use axum::{
    routing::{delete, get, post},
    Router,
};
use crate::{
    http::handlers::{feed, token},
    AppState,
};

pub fn build(state: AppState) -> Router {
    Router::new()
        .route("/api/v2/calendar/:token/feed.ics", get(feed::get_feed))
        .route("/api/v2/calendar/tokens", post(token::create_token))
        .route("/api/v2/calendar/tokens", get(token::get_tokens))
        .route("/api/v2/calendar/tokens/:id", delete(token::revoke_token))
        .with_state(state)
}
