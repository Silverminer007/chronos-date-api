use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct PushNotificationLog {
    pub id: i64,
    pub user_id: i64,
    pub notification_type: Option<String>,
    pub payload: String,
    pub endpoint: String,
    pub http_status_code: Option<i32>,
    pub success: bool,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
}
