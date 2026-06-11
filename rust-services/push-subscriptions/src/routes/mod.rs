pub mod internal;
pub mod public_key;
pub mod subscriptions;

use axum::Router;

use crate::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(public_key::router())
        .merge(subscriptions::router())
        .merge(internal::router())
        .with_state(state)
}
