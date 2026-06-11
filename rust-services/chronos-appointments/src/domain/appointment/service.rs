use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::appointment::model::{
    Appointment, AppointmentQuery, AppointmentStatus, CreateAppointment, PagedResult,
    UpdateAppointment,
};
use crate::domain::participation::model::UserRole;
use crate::infrastructure::db::{appointment_repo, message_repo, participation_repo};
use crate::infrastructure::db::appointment_repo::AppointmentRow;

#[derive(Debug, thiserror::Error)]
pub enum AppointmentServiceError {
    #[error("appointment not found")]
    NotFound,
    #[error("forbidden: {0}")]
    Forbidden(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("validation error: {0}")]
    Validation(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[async_trait]
pub trait AppointmentService: Send + Sync {
    async fn search(
        &self,
        query: AppointmentQuery,
    ) -> Result<PagedResult<Appointment>, AppointmentServiceError>;

    async fn get_by_id(
        &self,
        id: i64,
        user_id: i64,
        with_participants: bool,
        with_messages: bool,
        with_groups: bool,
    ) -> Result<Appointment, AppointmentServiceError>;

    async fn create(
        &self,
        user_id: i64,
        input: CreateAppointment,
    ) -> Result<Appointment, AppointmentServiceError>;

    async fn update(
        &self,
        id: i64,
        user_id: i64,
        input: UpdateAppointment,
    ) -> Result<Appointment, AppointmentServiceError>;

    async fn delete(&self, id: i64, user_id: i64) -> Result<(), AppointmentServiceError>;

    async fn cancel(&self, id: i64, user_id: i64) -> Result<(), AppointmentServiceError>;
}

pub struct AppointmentServiceImpl {
    db: Arc<PgPool>,
}

impl AppointmentServiceImpl {
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }
}

#[async_trait]
impl AppointmentService for AppointmentServiceImpl {
    async fn search(
        &self,
        query: AppointmentQuery,
    ) -> Result<PagedResult<Appointment>, AppointmentServiceError> {
        let (items, total) = appointment_repo::search(
            &self.db,
            query.user_id,
            query.after,
            query.before,
            query.search.as_deref(),
            query.page,
            query.size,
        )
        .await?;
        Ok(PagedResult { items, total })
    }

    async fn get_by_id(
        &self,
        id: i64,
        user_id: i64,
        with_participants: bool,
        with_messages: bool,
        with_groups: bool,
    ) -> Result<Appointment, AppointmentServiceError> {
        let role = appointment_repo::get_user_role(&self.db, id, user_id).await?;
        if role == UserRole::None {
            return Err(AppointmentServiceError::Forbidden(
                "not a participant".to_string(),
            ));
        }

        let mut appt = appointment_repo::find_by_id(&self.db, id)
            .await?
            .ok_or(AppointmentServiceError::NotFound)?;

        if with_participants {
            appt.participants = Some(participation_repo::list_participants(&self.db, id).await?);
        }
        if with_messages {
            appt.messages = Some(message_repo::list_for_appointment(&self.db, id).await?);
        }
        if with_groups {
            appt.group_participants = Some(participation_repo::list_groups(&self.db, id).await?);
        }

        Ok(appt)
    }

    async fn create(
        &self,
        user_id: i64,
        input: CreateAppointment,
    ) -> Result<Appointment, AppointmentServiceError> {
        if input.name.trim().is_empty() {
            return Err(AppointmentServiceError::Validation(
                "name is required".to_string(),
            ));
        }
        if input.start_time >= input.end_time {
            return Err(AppointmentServiceError::Validation(
                "start_time must be before end_time".to_string(),
            ));
        }

        let mut tx = self.db.begin().await?;

        let row = sqlx::query_as::<_, AppointmentRow>(
            "INSERT INTO appointment
                 (id, name, description, start_time, end_time, venue, status,
                  minimalattendees, createdat, lastupdate)
             VALUES (nextval('appointment_seq'), $1, $2, $3, $4, $5, 0, $6, now(), now())
             RETURNING id, name, description, start_time, end_time, venue, status,
                       minimalattendees, createdat, lastupdate",
        )
        .bind(&input.name)
        .bind(input.description.as_deref())
        .bind(input.start_time)
        .bind(input.end_time)
        .bind(input.venue.as_deref())
        .bind(input.minimal_attendees)
        .fetch_one(&mut *tx)
        .await?;

        let appt_id = row.id;

        participation_repo::insert_user(
            &mut *tx,
            appt_id,
            user_id,
            UserRole::Responsible.as_str(),
            "PENDING",
            None,
        )
        .await?;

        tx.commit().await?;

        Ok(Appointment::from(row))
    }

    async fn update(
        &self,
        id: i64,
        user_id: i64,
        input: UpdateAppointment,
    ) -> Result<Appointment, AppointmentServiceError> {
        let role = appointment_repo::get_user_role(&self.db, id, user_id).await?;
        if role < UserRole::Attendant {
            return Err(AppointmentServiceError::Forbidden(
                "requires at least ATTENDANT role".to_string(),
            ));
        }

        appointment_repo::find_by_id(&self.db, id)
            .await?
            .ok_or(AppointmentServiceError::NotFound)?;

        let appt = appointment_repo::update_fields(
            &self.db,
            id,
            input.name.as_deref(),
            input.description.as_deref(),
            input.start_time,
            input.end_time,
            input.venue.as_deref(),
            input.minimal_attendees,
        )
        .await?;

        Ok(appt)
    }

    async fn delete(&self, id: i64, user_id: i64) -> Result<(), AppointmentServiceError> {
        let role = appointment_repo::get_user_role(&self.db, id, user_id).await?;
        if role < UserRole::Responsible {
            return Err(AppointmentServiceError::Forbidden(
                "requires RESPONSIBLE role".to_string(),
            ));
        }

        appointment_repo::find_by_id(&self.db, id)
            .await?
            .ok_or(AppointmentServiceError::NotFound)?;

        appointment_repo::set_status(&self.db, id, AppointmentStatus::Deleted.as_i16()).await?;
        Ok(())
    }

    async fn cancel(&self, id: i64, user_id: i64) -> Result<(), AppointmentServiceError> {
        let role = appointment_repo::get_user_role(&self.db, id, user_id).await?;
        if role < UserRole::Responsible {
            return Err(AppointmentServiceError::Forbidden(
                "requires RESPONSIBLE role".to_string(),
            ));
        }

        appointment_repo::find_by_id(&self.db, id)
            .await?
            .ok_or(AppointmentServiceError::NotFound)?;

        appointment_repo::set_status(&self.db, id, AppointmentStatus::Cancelled.as_i16()).await?;
        Ok(())
    }
}
