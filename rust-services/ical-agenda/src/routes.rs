use crate::client::ChronosClient;
use crate::handlers::calendar_handler; // crate:: = absoluter Pfad vom Crate-Root
use axum::{Router, routing::get};
use std::sync::Arc;

pub fn create_router(client: Arc<ChronosClient>) -> Router {
    Router::new()
        .route("/calendar.ics", get(calendar_handler))
        .with_state(client)
}
