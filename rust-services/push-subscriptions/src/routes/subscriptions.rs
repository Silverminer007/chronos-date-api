use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::jwt::AuthUser,
    error::AppError,
    subscription::repository,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/push/subscriptions", post(subscribe))
        .route("/push/subscriptions/status", get(status))
        .route("/push/subscriptions", delete(delete_subscription))
}

#[derive(Deserialize)]
struct SubscribeRequest {
    user_id: i64,
    endpoint: String,
    keys: Keys,
}

#[derive(Deserialize)]
struct Keys {
    p256dh: String,
    auth: String,
}

async fn subscribe(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<SubscribeRequest>,
) -> Result<StatusCode, AppError> {
    repository::upsert(&state.db, req.user_id, &req.endpoint, &req.keys.p256dh, &req.keys.auth)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct EndpointQuery {
    endpoint: String,
}

#[derive(Serialize)]
struct StatusResponse {
    exists: bool,
}

async fn status(
    State(state): State<AppState>,
    Query(params): Query<EndpointQuery>,
) -> Result<Json<StatusResponse>, AppError> {
    let exists = repository::find_by_endpoint(&state.db, &params.endpoint)
        .await?
        .is_some();
    Ok(Json(StatusResponse { exists }))
}

async fn delete_subscription(
    State(state): State<AppState>,
    Query(params): Query<EndpointQuery>,
) -> Result<StatusCode, AppError> {
    repository::delete_by_endpoint(&state.db, &params.endpoint).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::{Request, StatusCode}};
    use tower::ServiceExt;

    fn make_state() -> AppState {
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
                internal_api_key: "test-internal-api-key".to_string(), // pragma: allowlist secret
                port: 8081,
            }),
            jwks_cache: Arc::new(RwLock::new(JwksCache::new())),
        }
    }

    #[tokio::test]
    async fn subscribe_without_authorization_returns_401() {
        let app = router().with_state(make_state());
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/push/subscriptions")
                    .header("Content-Type", "application/json")
                    .body(Body::from(
                        r#"{"user_id":1,"endpoint":"https://e.com","keys":{"p256dh":"p","auth":"a"}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn subscribe_with_malformed_token_returns_401() {
        let app = router().with_state(make_state());
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/push/subscriptions")
                    .header("Authorization", "Bearer not.a.real.jwt")
                    .header("Content-Type", "application/json")
                    .body(Body::from(
                        r#"{"user_id":1,"endpoint":"https://e.com","keys":{"p256dh":"p","auth":"a"}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
