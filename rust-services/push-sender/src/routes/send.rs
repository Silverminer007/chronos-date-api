use axum::{
    extract::State,
    http::StatusCode,
    routing::post,
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;

use crate::{
    auth::api_key::ApiKey,
    error::AppError,
    log::repository as log_repo,
    sender::{subscription_client::SubscriptionClient, vapid::VapidSender},
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/push/send", post(send))
}

#[derive(Deserialize)]
struct SendRequest {
    user_id: i64,
    title: Option<String>,
    body: Option<String>,
    payload: Option<String>,
}

async fn send(
    _key: ApiKey,
    State(state): State<AppState>,
    Json(req): Json<SendRequest>,
) -> Result<StatusCode, AppError> {
    let payload = build_payload(&req);

    let sub_client = SubscriptionClient::new(
        state.config.subscription_service_url.clone(),
        state.config.subscription_api_key.clone(),
    );

    let subscriptions = sub_client
        .get_for_user(req.user_id)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to fetch subscriptions: {e}")))?;

    if subscriptions.is_empty() {
        return Ok(StatusCode::NO_CONTENT);
    }

    let sender = VapidSender::new(
        state.config.vapid_private.clone(),
        state.config.vapid_mailto.clone(),
    );

    let notification_type = extract_type(&payload);

    for sub in &subscriptions {
        match sender
            .send(&sub.endpoint, &sub.p256dh, &sub.auth, &payload)
            .await
        {
            Ok(status_code) => {
                let success = (200..300).contains(&status_code);
                let _ = log_repo::insert_log(
                    &state.db,
                    req.user_id,
                    notification_type.as_deref(),
                    &payload,
                    &sub.endpoint,
                    Some(status_code as i32),
                    success,
                    None,
                )
                .await;

                if status_code == 410 || status_code == 404 {
                    tracing::info!(
                        endpoint = %sub.endpoint,
                        status = status_code,
                        "Subscription expired, removing"
                    );
                    let _ = sub_client.delete_subscription(&sub.endpoint).await;
                } else if !success {
                    tracing::warn!(
                        endpoint = %sub.endpoint,
                        status = status_code,
                        "Push service returned non-success status"
                    );
                }
            }
            Err(e) => {
                tracing::error!(
                    endpoint = %sub.endpoint,
                    error = %e,
                    "Failed to send push notification"
                );
                let error_msg = e.to_string();
                let truncated = if error_msg.len() > 1000 {
                    &error_msg[..1000]
                } else {
                    &error_msg
                };
                let _ = log_repo::insert_log(
                    &state.db,
                    req.user_id,
                    notification_type.as_deref(),
                    &payload,
                    &sub.endpoint,
                    None,
                    false,
                    Some(truncated),
                )
                .await;
                let _ = sub_client.delete_subscription(&sub.endpoint).await;
            }
        }
    }

    Ok(StatusCode::NO_CONTENT)
}

fn build_payload(req: &SendRequest) -> String {
    if let Some(raw) = &req.payload {
        return raw.clone();
    }
    serde_json::json!({
        "title": req.title.as_deref().unwrap_or(""),
        "body": req.body.as_deref().unwrap_or("")
    })
    .to_string()
}

fn extract_type(payload: &str) -> Option<String> {
    serde_json::from_str::<Value>(payload)
        .ok()
        .and_then(|v| v.get("type")?.as_str().map(str::to_string))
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

    fn send_request(api_key: Option<&str>) -> Request<Body> {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/push/send")
            .header("Content-Type", "application/json");
        if let Some(key) = api_key {
            builder = builder.header("X-Api-Key", key);
        }
        builder.body(Body::from(r#"{"user_id":1,"payload":"test"}"#)).unwrap()
    }

    #[tokio::test]
    async fn missing_api_key_returns_401() {
        let app = router().with_state(make_state("test-api-key"));
        let response = app.oneshot(send_request(None)).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn wrong_api_key_returns_401() {
        let app = router().with_state(make_state("test-api-key"));
        let response = app.oneshot(send_request(Some("bad-key"))).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
