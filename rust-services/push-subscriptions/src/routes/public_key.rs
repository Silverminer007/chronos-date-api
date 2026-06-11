use axum::{extract::State, routing::get, Router};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/push/public-key", get(get_public_key))
}

async fn get_public_key(State(state): State<AppState>) -> String {
    state.config.vapid_public_key.clone()
}
