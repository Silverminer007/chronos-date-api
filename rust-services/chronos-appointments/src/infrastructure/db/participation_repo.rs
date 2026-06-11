use sqlx::PgPool;

use crate::domain::participation::model::{
    GroupParticipant, ParticipationStatus, UserParticipant, UserRole,
};

#[derive(sqlx::FromRow)]
struct UserParticipantRow {
    id: i64,
    appointment_id: i64,
    user_id: i64,
    user_name: String,
    profile_picture_url: Option<String>,
    role: String,
    status: String,
    via_group_name: Option<String>,
}

impl From<UserParticipantRow> for UserParticipant {
    fn from(row: UserParticipantRow) -> Self {
        UserParticipant {
            id: row.id,
            appointment_id: row.appointment_id,
            user_id: row.user_id,
            user_name: row.user_name,
            profile_picture_url: row.profile_picture_url,
            role: UserRole::from_str(&row.role),
            status: ParticipationStatus::from_str(&row.status)
                .unwrap_or(ParticipationStatus::Pending),
            via_group_name: row.via_group_name,
        }
    }
}

#[derive(sqlx::FromRow)]
struct GroupParticipantRow {
    id: i64,
    appointment_id: i64,
    group_id: i64,
    group_name: String,
    role: String,
}

impl From<GroupParticipantRow> for GroupParticipant {
    fn from(row: GroupParticipantRow) -> Self {
        GroupParticipant {
            id: row.id,
            appointment_id: row.appointment_id,
            group_id: row.group_id,
            group_name: row.group_name,
            role: UserRole::from_str(&row.role),
        }
    }
}

pub async fn list_participants(
    db: &PgPool,
    appointment_id: i64,
) -> Result<Vec<UserParticipant>, sqlx::Error> {
    let rows = sqlx::query_as::<_, UserParticipantRow>(
        "SELECT ap.id, ap.appointment_id, ap.user_id,
                CONCAT(u.firstname, ' ', u.lastname) AS user_name,
                u.profilepictureurl AS profile_picture_url,
                ap.role, ap.status,
                g.groupname AS via_group_name
         FROM appointment_participation ap
         JOIN users u ON u.id = ap.user_id
         LEFT JOIN appointment_group_participations agp ON agp.id = ap.group_participation_id
         LEFT JOIN groups g ON g.id = agp.group_id
         WHERE ap.appointment_id = $1",
    )
    .bind(appointment_id)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(UserParticipant::from).collect())
}

pub async fn list_groups(
    db: &PgPool,
    appointment_id: i64,
) -> Result<Vec<GroupParticipant>, sqlx::Error> {
    let rows = sqlx::query_as::<_, GroupParticipantRow>(
        "SELECT agp.id, agp.appointment_id, agp.group_id,
                g.groupname AS group_name, agp.role
         FROM appointment_group_participations agp
         JOIN groups g ON g.id = agp.group_id
         WHERE agp.appointment_id = $1",
    )
    .bind(appointment_id)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(GroupParticipant::from).collect())
}

pub async fn find_user_participation(
    db: &PgPool,
    appointment_id: i64,
    user_id: i64,
) -> Result<Option<UserParticipant>, sqlx::Error> {
    let row = sqlx::query_as::<_, UserParticipantRow>(
        "SELECT ap.id, ap.appointment_id, ap.user_id,
                CONCAT(u.firstname, ' ', u.lastname) AS user_name,
                u.profilepictureurl AS profile_picture_url,
                ap.role, ap.status,
                g.groupname AS via_group_name
         FROM appointment_participation ap
         JOIN users u ON u.id = ap.user_id
         LEFT JOIN appointment_group_participations agp ON agp.id = ap.group_participation_id
         LEFT JOIN groups g ON g.id = agp.group_id
         WHERE ap.appointment_id = $1 AND ap.user_id = $2",
    )
    .bind(appointment_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(UserParticipant::from))
}

pub async fn insert_user<'e>(
    executor: impl sqlx::Executor<'e, Database = sqlx::Postgres>,
    appointment_id: i64,
    user_id: i64,
    role: &str,
    status: &str,
    group_participation_id: Option<i64>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO appointment_participation
             (id, appointment_id, user_id, role, status, group_participation_id)
         VALUES (nextval('appointment_participation_seq'), $1, $2, $3, $4, $5)",
    )
    .bind(appointment_id)
    .bind(user_id)
    .bind(role)
    .bind(status)
    .bind(group_participation_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn insert_group<'e>(
    executor: impl sqlx::Executor<'e, Database = sqlx::Postgres>,
    appointment_id: i64,
    group_id: i64,
    role: &str,
) -> Result<i64, sqlx::Error> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO appointment_group_participations (id, appointment_id, group_id, role)
         VALUES (nextval('appointment_group_participations_seq'), $1, $2, $3)
         RETURNING id",
    )
    .bind(appointment_id)
    .bind(group_id)
    .bind(role)
    .fetch_one(executor)
    .await?;
    Ok(id)
}

pub async fn get_group_members(db: &PgPool, group_id: i64) -> Result<Vec<i64>, sqlx::Error> {
    let ids: Vec<i64> =
        sqlx::query_scalar("SELECT user_id FROM group_member WHERE group_id = $1")
            .bind(group_id)
            .fetch_all(db)
            .await?;
    Ok(ids)
}

pub async fn user_already_participates(
    db: &PgPool,
    appointment_id: i64,
    user_id: i64,
) -> Result<bool, sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM appointment_participation
          WHERE appointment_id = $1 AND user_id = $2)",
    )
    .bind(appointment_id)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    Ok(exists)
}

pub async fn group_already_participates(
    db: &PgPool,
    appointment_id: i64,
    group_id: i64,
) -> Result<bool, sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM appointment_group_participations
          WHERE appointment_id = $1 AND group_id = $2)",
    )
    .bind(appointment_id)
    .bind(group_id)
    .fetch_one(db)
    .await?;
    Ok(exists)
}

pub async fn update_participation_status(
    db: &PgPool,
    appointment_id: i64,
    user_id: i64,
    status: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE appointment_participation SET status = $3
         WHERE appointment_id = $1 AND user_id = $2",
    )
    .bind(appointment_id)
    .bind(user_id)
    .bind(status)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn update_user_role(
    db: &PgPool,
    appointment_id: i64,
    user_id: i64,
    role: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE appointment_participation SET role = $3
         WHERE appointment_id = $1 AND user_id = $2",
    )
    .bind(appointment_id)
    .bind(user_id)
    .bind(role)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_user(
    db: &PgPool,
    appointment_id: i64,
    user_id: i64,
) -> Result<u64, sqlx::Error> {
    let result =
        sqlx::query("DELETE FROM appointment_participation WHERE appointment_id = $1 AND user_id = $2")
            .bind(appointment_id)
            .bind(user_id)
            .execute(db)
            .await?;
    Ok(result.rows_affected())
}

pub async fn delete_group(
    db: &PgPool,
    appointment_id: i64,
    group_id: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM appointment_group_participations
         WHERE appointment_id = $1 AND group_id = $2",
    )
    .bind(appointment_id)
    .bind(group_id)
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

pub async fn delete_group_members(
    db: &PgPool,
    appointment_id: i64,
    group_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM appointment_participation
         WHERE appointment_id = $1
           AND group_participation_id IN (
               SELECT id FROM appointment_group_participations
               WHERE appointment_id = $1 AND group_id = $2
           )",
    )
    .bind(appointment_id)
    .bind(group_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn is_friend(db: &PgPool, user_a: i64, user_b: i64) -> Result<bool, sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM friendship_requests
             WHERE ((requester_id = $1 AND addressee_id = $2)
                 OR (requester_id = $2 AND addressee_id = $1))
               AND status = 'ACCEPTED'
         )",
    )
    .bind(user_a)
    .bind(user_b)
    .fetch_one(db)
    .await?;
    Ok(exists)
}

pub async fn is_group_member(
    db: &PgPool,
    group_id: i64,
    user_id: i64,
) -> Result<bool, sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM group_member WHERE group_id = $1 AND user_id = $2)",
    )
    .bind(group_id)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    Ok(exists)
}
