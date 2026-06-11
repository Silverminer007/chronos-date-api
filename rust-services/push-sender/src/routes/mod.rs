pub mod logs;
pub mod send;

use axum::Router;

use crate::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(send::router())
        .merge(logs::router())
        .with_state(state)
}
