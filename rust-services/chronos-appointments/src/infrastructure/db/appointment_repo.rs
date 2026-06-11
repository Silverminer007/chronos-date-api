use sqlx::PgPool;
use time::OffsetDateTime;

use crate::domain::appointment::model::{Appointment, AppointmentStatus};
use crate::domain::participation::model::UserRole;

#[derive(sqlx::FromRow)]
pub(crate) struct AppointmentRow {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub start_time: OffsetDateTime,
    pub end_time: OffsetDateTime,
    pub venue: Option<String>,
    pub status: i16,
    pub minimalattendees: Option<i32>,
    pub createdat: OffsetDateTime,
    pub lastupdate: OffsetDateTime,
}

impl From<AppointmentRow> for Appointment {
    fn from(row: AppointmentRow) -> Self {
        Appointment {
            id: row.id,
            name: row.name,
            description: row.description,
            start_time: row.start_time,
            end_time: row.end_time,
            venue: row.venue,
            status: AppointmentStatus::from_i16(row.status).unwrap_or(AppointmentStatus::Planned),
            minimal_attendees: row.minimalattendees,
            created_at: row.createdat,
            last_update: row.lastupdate,
            participants: None,
            messages: None,
            group_participants: None,
        }
    }
}

pub async fn find_by_id(db: &PgPool, id: i64) -> Result<Option<Appointment>, sqlx::Error> {
    let row = sqlx::query_as::<_, AppointmentRow>(
        "SELECT id, name, description, start_time, end_time, venue, status,
                minimalattendees, createdat, lastupdate
         FROM appointment WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(Appointment::from))
}

pub async fn search(
    db: &PgPool,
    user_id: i64,
    after: Option<OffsetDateTime>,
    before: Option<OffsetDateTime>,
    query: Option<&str>,
    page: i64,
    size: i64,
) -> Result<(Vec<Appointment>, i64), sqlx::Error> {
    let rows = sqlx::query_as::<_, AppointmentRow>(
        "SELECT DISTINCT a.id, a.name, a.description, a.start_time, a.end_time, a.venue,
                a.status, a.minimalattendees, a.createdat, a.lastupdate
         FROM appointment a
         JOIN appointment_participation ap ON ap.appointment_id = a.id AND ap.user_id = $1
         WHERE a.status != 2
           AND ($2::timestamptz IS NULL OR a.start_time >= $2)
           AND ($3::timestamptz IS NULL OR a.end_time <= $3)
           AND ($4::text IS NULL OR a.name ILIKE '%' || $4 || '%')
         ORDER BY a.start_time
         LIMIT $5 OFFSET $6",
    )
    .bind(user_id)
    .bind(after)
    .bind(before)
    .bind(query)
    .bind(size)
    .bind(page * size)
    .fetch_all(db)
    .await?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT a.id)
         FROM appointment a
         JOIN appointment_participation ap ON ap.appointment_id = a.id AND ap.user_id = $1
         WHERE a.status != 2
           AND ($2::timestamptz IS NULL OR a.start_time >= $2)
           AND ($3::timestamptz IS NULL OR a.end_time <= $3)
           AND ($4::text IS NULL OR a.name ILIKE '%' || $4 || '%')",
    )
    .bind(user_id)
    .bind(after)
    .bind(before)
    .bind(query)
    .fetch_one(db)
    .await?;

    Ok((rows.into_iter().map(Appointment::from).collect(), total))
}

pub async fn update_fields(
    db: &PgPool,
    id: i64,
    name: Option<&str>,
    description: Option<&str>,
    start_time: Option<OffsetDateTime>,
    end_time: Option<OffsetDateTime>,
    venue: Option<&str>,
    minimal_attendees: Option<i32>,
) -> Result<Appointment, sqlx::Error> {
    let row = sqlx::query_as::<_, AppointmentRow>(
        "UPDATE appointment
         SET name = COALESCE($2, name),
             description = COALESCE($3, description),
             start_time = COALESCE($4, start_time),
             end_time = COALESCE($5, end_time),
             venue = COALESCE($6, venue),
             minimalattendees = COALESCE($7, minimalattendees),
             lastupdate = now()
         WHERE id = $1
         RETURNING id, name, description, start_time, end_time, venue, status,
                   minimalattendees, createdat, lastupdate",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(start_time)
    .bind(end_time)
    .bind(venue)
    .bind(minimal_attendees)
    .fetch_one(db)
    .await?;

    Ok(Appointment::from(row))
}

pub async fn set_status(db: &PgPool, id: i64, status: i16) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE appointment SET status = $2, lastupdate = now() WHERE id = $1")
        .bind(id)
        .bind(status)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn get_user_role(
    db: &PgPool,
    appointment_id: i64,
    user_id: i64,
) -> Result<UserRole, sqlx::Error> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT role FROM appointment_participation WHERE appointment_id = $1 AND user_id = $2",
    )
    .bind(appointment_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(role.as_deref().map(UserRole::from_str).unwrap_or(UserRole::None))
}
