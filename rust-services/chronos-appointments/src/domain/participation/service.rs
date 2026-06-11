use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::participation::model::{
    GroupParticipant, ParticipationStatus, UserParticipant, UserRole,
};
use crate::infrastructure::db::{appointment_repo, participation_repo};

#[derive(Debug, thiserror::Error)]
pub enum ParticipationServiceError {
    #[error("appointment not found")]
    NotFound,
    #[error("forbidden: {0}")]
    Forbidden(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[async_trait]
pub trait ParticipationService: Send + Sync {
    async fn list_users(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<Vec<UserParticipant>, ParticipationServiceError>;

    async fn list_groups(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<Vec<GroupParticipant>, ParticipationServiceError>;

    async fn get_user_status(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<UserParticipant, ParticipationServiceError>;

    async fn approve(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<(), ParticipationServiceError>;

    async fn reject(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<(), ParticipationServiceError>;

    async fn add_user(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        target_user_id: i64,
        role: UserRole,
    ) -> Result<(), ParticipationServiceError>;

    async fn add_group(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        group_id: i64,
        role: UserRole,
    ) -> Result<(), ParticipationServiceError>;

    async fn change_role(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        target_user_id: i64,
        role: UserRole,
    ) -> Result<(), ParticipationServiceError>;

    async fn remove_user(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        target_user_id: i64,
    ) -> Result<(), ParticipationServiceError>;

    async fn remove_group(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        group_id: i64,
    ) -> Result<(), ParticipationServiceError>;

    async fn admin_change_status(
        &self,
        user_id: i64,
        appointment_id: i64,
        status: ParticipationStatus,
    ) -> Result<(), ParticipationServiceError>;
}

pub struct ParticipationServiceImpl {
    db: Arc<PgPool>,
}

impl ParticipationServiceImpl {
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }
}

impl ParticipationServiceImpl {
    async fn require_responsible(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<(), ParticipationServiceError> {
        let role = appointment_repo::get_user_role(&self.db, appointment_id, user_id).await?;
        if role < UserRole::Responsible {
            return Err(ParticipationServiceError::Forbidden(
                "requires RESPONSIBLE role".to_string(),
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl ParticipationService for ParticipationServiceImpl {
    async fn list_users(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<Vec<UserParticipant>, ParticipationServiceError> {
        let role = appointment_repo::get_user_role(&self.db, appointment_id, user_id).await?;
        if role == UserRole::None {
            return Err(ParticipationServiceError::Forbidden(
                "not a participant".to_string(),
            ));
        }
        Ok(participation_repo::list_participants(&self.db, appointment_id).await?)
    }

    async fn list_groups(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<Vec<GroupParticipant>, ParticipationServiceError> {
        let role = appointment_repo::get_user_role(&self.db, appointment_id, user_id).await?;
        if role == UserRole::None {
            return Err(ParticipationServiceError::Forbidden(
                "not a participant".to_string(),
            ));
        }
        Ok(participation_repo::list_groups(&self.db, appointment_id).await?)
    }

    async fn get_user_status(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<UserParticipant, ParticipationServiceError> {
        participation_repo::find_user_participation(&self.db, appointment_id, user_id)
            .await?
            .ok_or(ParticipationServiceError::NotFound)
    }

    async fn approve(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<(), ParticipationServiceError> {
        let updated = participation_repo::update_participation_status(
            &self.db,
            appointment_id,
            user_id,
            ParticipationStatus::Approved.as_str(),
        )
        .await?;
        if !updated {
            return Err(ParticipationServiceError::NotFound);
        }
        Ok(())
    }

    async fn reject(
        &self,
        appointment_id: i64,
        user_id: i64,
    ) -> Result<(), ParticipationServiceError> {
        let updated = participation_repo::update_participation_status(
            &self.db,
            appointment_id,
            user_id,
            ParticipationStatus::Rejected.as_str(),
        )
        .await?;
        if !updated {
            return Err(ParticipationServiceError::NotFound);
        }
        Ok(())
    }

    async fn add_user(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        target_user_id: i64,
        role: UserRole,
    ) -> Result<(), ParticipationServiceError> {
        self.require_responsible(appointment_id, acting_user_id)
            .await?;

        let friends =
            participation_repo::is_friend(&self.db, acting_user_id, target_user_id).await?;
        if !friends {
            return Err(ParticipationServiceError::Forbidden(
                "acting user must be friends with target user".to_string(),
            ));
        }

        let already =
            participation_repo::user_already_participates(&self.db, appointment_id, target_user_id)
                .await?;
        if already {
            return Err(ParticipationServiceError::Conflict(
                "user already participates".to_string(),
            ));
        }

        participation_repo::insert_user(
            &*self.db,
            appointment_id,
            target_user_id,
            role.as_str(),
            ParticipationStatus::Pending.as_str(),
            None,
        )
        .await?;
        Ok(())
    }

    async fn add_group(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        group_id: i64,
        role: UserRole,
    ) -> Result<(), ParticipationServiceError> {
        self.require_responsible(appointment_id, acting_user_id)
            .await?;

        let member =
            participation_repo::is_group_member(&self.db, group_id, acting_user_id).await?;
        if !member {
            return Err(ParticipationServiceError::Forbidden(
                "acting user must be a member of the group".to_string(),
            ));
        }

        let already =
            participation_repo::group_already_participates(&self.db, appointment_id, group_id)
                .await?;
        if already {
            return Err(ParticipationServiceError::Conflict(
                "group already participates".to_string(),
            ));
        }

        let mut tx = self.db.begin().await?;

        let gp_id =
            participation_repo::insert_group(&mut *tx, appointment_id, group_id, role.as_str())
                .await?;

        let members = participation_repo::get_group_members(&self.db, group_id).await?;
        for member_id in members {
            let already = participation_repo::user_already_participates(
                &self.db,
                appointment_id,
                member_id,
            )
            .await?;
            if !already {
                participation_repo::insert_user(
                    &mut *tx,
                    appointment_id,
                    member_id,
                    role.as_str(),
                    ParticipationStatus::Pending.as_str(),
                    Some(gp_id),
                )
                .await?;
            }
        }

        tx.commit().await?;
        Ok(())
    }

    async fn change_role(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        target_user_id: i64,
        role: UserRole,
    ) -> Result<(), ParticipationServiceError> {
        self.require_responsible(appointment_id, acting_user_id)
            .await?;

        let updated =
            participation_repo::update_user_role(&self.db, appointment_id, target_user_id, role.as_str())
                .await?;
        if !updated {
            return Err(ParticipationServiceError::NotFound);
        }
        Ok(())
    }

    async fn remove_user(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        target_user_id: i64,
    ) -> Result<(), ParticipationServiceError> {
        self.require_responsible(appointment_id, acting_user_id)
            .await?;

        let deleted =
            participation_repo::delete_user(&self.db, appointment_id, target_user_id).await?;
        if deleted == 0 {
            return Err(ParticipationServiceError::NotFound);
        }
        Ok(())
    }

    async fn remove_group(
        &self,
        appointment_id: i64,
        acting_user_id: i64,
        group_id: i64,
    ) -> Result<(), ParticipationServiceError> {
        self.require_responsible(appointment_id, acting_user_id)
            .await?;

        // Remove individual members first (FK constraint), then the group record
        participation_repo::delete_group_members(&self.db, appointment_id, group_id).await?;

        let deleted =
            participation_repo::delete_group(&self.db, appointment_id, group_id).await?;
        if deleted == 0 {
            return Err(ParticipationServiceError::NotFound);
        }
        Ok(())
    }

    async fn admin_change_status(
        &self,
        user_id: i64,
        appointment_id: i64,
        status: ParticipationStatus,
    ) -> Result<(), ParticipationServiceError> {
        let updated = participation_repo::update_participation_status(
            &self.db,
            appointment_id,
            user_id,
            status.as_str(),
        )
        .await?;
        if !updated {
            return Err(ParticipationServiceError::NotFound);
        }
        Ok(())
    }
}
