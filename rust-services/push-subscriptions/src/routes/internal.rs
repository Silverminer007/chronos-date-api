use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use serde::Serialize;

use crate::{
    auth::api_key::InternalApiKey,
    error::AppError,
    subscription::repository,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/push/subscriptions/user/{user_id}", get(get_for_user))
}

#[derive(Serialize)]
pub struct SubscriptionResponse {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

async fn get_for_user(
    _key: InternalApiKey,
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> Result<Json<Vec<SubscriptionResponse>>, AppError> {
    let subs = repository::find_by_user_id(&state.db, user_id).await?;
    let response = subs
        .into_iter()
        .map(|s| SubscriptionResponse {
            endpoint: s.endpoint,
            p256dh: s.p256dh,
            auth: s.auth,
        })
        .collect();
    Ok(Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::{Request, StatusCode}};
    use tower::ServiceExt;

    fn make_state(internal_api_key: &str) -> AppState {
        use std::sync::Arc;
        use tokio::sync::RwLock;
        use crate::auth::jwt::JwksCache;
        use crate::config::Config;

        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://localhost/test_stub")
            .unwrap();

        AppState {
            db,
            config: Arc::new(Config {
                database_url: String::new(),
                vapid_public_key: String::new(),
                jwks_url: String::new(),
                internal_api_key: internal_api_key.to_string(),
                port: 8081,
            }),
            jwks_cache: Arc::new(RwLock::new(JwksCache::new())),
        }
    }

    #[tokio::test]
    async fn missing_api_key_returns_401() {
        let app = router().with_state(make_state("test-api-key"));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/push/subscriptions/user/1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn wrong_api_key_returns_401() {
        let app = router().with_state(make_state("test-api-key"));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/push/subscriptions/user/1")
                    .header("X-Api-Key", "bad-key")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
