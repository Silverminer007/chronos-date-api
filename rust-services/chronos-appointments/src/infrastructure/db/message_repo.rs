use sqlx::PgPool;

use crate::domain::message::model::Message;

pub async fn list_for_appointment(
    db: &PgPool,
    appointment_id: i64,
) -> Result<Vec<Message>, sqlx::Error> {
    let messages = sqlx::query_as::<_, Message>(
        "SELECT id, sender_id, sender_name, appointment_id, body, timestamp
         FROM message WHERE appointment_id = $1
         ORDER BY timestamp",
    )
    .bind(appointment_id)
    .fetch_all(db)
    .await?;
    Ok(messages)
}

pub async fn insert(
    db: &PgPool,
    appointment_id: i64,
    sender_id: i64,
    sender_name: &str,
    body: &str,
) -> Result<Message, sqlx::Error> {
    let message = sqlx::query_as::<_, Message>(
        "INSERT INTO message (sender_id, sender_name, appointment_id, body, timestamp)
         VALUES ($1, $2, $3, $4, now())
         RETURNING id, sender_id, sender_name, appointment_id, body, timestamp",
    )
    .bind(sender_id)
    .bind(sender_name)
    .bind(appointment_id)
    .bind(body)
    .fetch_one(db)
    .await?;
    Ok(message)
}
