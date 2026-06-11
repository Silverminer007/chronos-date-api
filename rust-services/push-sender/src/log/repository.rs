use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::model::PushNotificationLog;

#[allow(clippy::too_many_arguments)]
pub async fn insert_log(
    db: &PgPool,
    user_id: i64,
    notification_type: Option<&str>,
    payload: &str,
    endpoint: &str,
    http_status_code: Option<i32>,
    success: bool,
    error_message: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO push_notification_log
         (user_id, notification_type, payload, endpoint, http_status_code, success, error_message)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(user_id)
    .bind(notification_type)
    .bind(payload)
    .bind(endpoint)
    .bind(http_status_code)
    .bind(success)
    .bind(error_message)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_filtered(
    db: &PgPool,
    user_id: Option<i64>,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
    success: Option<bool>,
    notification_type: Option<&str>,
    page: i64,
    size: i64,
) -> Result<Vec<PushNotificationLog>, sqlx::Error> {
    // Build dynamic query with positional parameters
    let mut conditions: Vec<String> = Vec::new();
    let mut param_idx = 1i32;

    let mut user_id_param = None;
    let mut from_param = None;
    let mut to_param = None;
    let mut success_param = None;
    let mut notification_type_param = None;

    if let Some(uid) = user_id {
        conditions.push(format!("user_id = ${param_idx}"));
        user_id_param = Some(uid);
        param_idx += 1;
    }
    if let Some(f) = from {
        conditions.push(format!("created_at >= ${param_idx}"));
        from_param = Some(f);
        param_idx += 1;
    }
    if let Some(t) = to {
        conditions.push(format!("created_at <= ${param_idx}"));
        to_param = Some(t);
        param_idx += 1;
    }
    if let Some(s) = success {
        conditions.push(format!("success = ${param_idx}"));
        success_param = Some(s);
        param_idx += 1;
    }
    if let Some(nt) = notification_type {
        conditions.push(format!("notification_type = ${param_idx}"));
        notification_type_param = Some(nt.to_string());
        param_idx += 1;
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let offset_idx = param_idx;
    let limit_idx = param_idx + 1;
    let sql = format!(
        "SELECT id, user_id, notification_type, payload, endpoint, http_status_code,
                success, error_message, created_at
         FROM push_notification_log
         {where_clause}
         ORDER BY created_at DESC
         LIMIT ${limit_idx} OFFSET ${offset_idx}"
    );

    let mut query = sqlx::query_as::<_, PushNotificationLog>(&sql);

    if let Some(uid) = user_id_param {
        query = query.bind(uid);
    }
    if let Some(f) = from_param {
        query = query.bind(f);
    }
    if let Some(t) = to_param {
        query = query.bind(t);
    }
    if let Some(s) = success_param {
        query = query.bind(s);
    }
    if let Some(nt) = notification_type_param {
        query = query.bind(nt);
    }

    query
        .bind(page * size) // OFFSET
        .bind(size)        // LIMIT
        .fetch_all(db)
        .await
}
