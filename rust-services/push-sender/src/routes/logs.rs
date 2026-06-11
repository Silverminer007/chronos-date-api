use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::{
    auth::api_key::ApiKey,
    error::AppError,
    log::{model::PushNotificationLog, repository},
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/push/logs", get(get_logs))
}

#[derive(Deserialize)]
struct LogQuery {
    user_id: Option<i64>,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
    success: Option<bool>,
    notification_type: Option<String>,
    #[serde(default)]
    page: i64,
    #[serde(default = "default_size")]
    size: i64,
}

fn default_size() -> i64 {
    50
}

async fn get_logs(
    _key: ApiKey,
    State(state): State<AppState>,
    Query(params): Query<LogQuery>,
) -> Result<Json<Vec<PushNotificationLog>>, AppError> {
    let logs = repository::find_filtered(
        &state.db,
        params.user_id,
        params.from,
        params.to,
        params.success,
        params.notification_type.as_deref(),
        params.page,
        params.size,
    )
    .await?;
    Ok(Json(logs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::{Request, StatusCode}};
    use tower::ServiceExt;

    fn make_state(api_key: &str) -> AppState {
        use std::sync::Arc;
        use crate::config::Config;

        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://localhost/test_stub")
            .unwrap();

        AppState {
            db,
            config: Arc::new(Config {
                database_url: String::new(),
                vapid_public: String::new(),
                vapid_private: String::new(),
                vapid_mailto: String::new(),
                subscription_service_url: String::new(),
                subscription_api_key: String::new(),
                api_key: api_key.to_string(),
                port: 8082,
            }),
        }
    }

    #[tokio::test]
    async fn missing_api_key_returns_401() {
        let app = router().with_state(make_state("test-api-key"));
        let response = app
            .oneshot(Request::builder().uri("/push/logs").body(Body::empty()).unwrap())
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
                    .uri("/push/logs")
                    .header("X-Api-Key", "bad-key")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
