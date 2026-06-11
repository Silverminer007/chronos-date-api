pub mod admin;
pub mod appointments;
pub mod participation;

use crate::http::errors::AppError;

pub async fn resolve_user_id(db: &sqlx::PgPool, sub: &str) -> Result<i64, AppError> {
    let row: Option<(i64,)> = sqlx::query_as("SELECT id FROM users WHERE oidcid = $1")
        .bind(sub)
        .fetch_optional(db)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
    row.map(|(id,)| id).ok_or(AppError::NotFound)
}
