use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::domain::message::model::Message;
use crate::domain::participation::model::{GroupParticipant, UserParticipant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppointmentStatus {
    Planned,
    Cancelled,
    Deleted,
    NotEnoughAttendees,
}

impl AppointmentStatus {
    pub fn from_i16(v: i16) -> Option<Self> {
        match v {
            0 => Some(Self::Planned),
            1 => Some(Self::Cancelled),
            2 => Some(Self::Deleted),
            3 => Some(Self::NotEnoughAttendees),
            _ => None,
        }
    }

    pub fn as_i16(self) -> i16 {
        match self {
            Self::Planned => 0,
            Self::Cancelled => 1,
            Self::Deleted => 2,
            Self::NotEnoughAttendees => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Appointment {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub start_time: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub end_time: OffsetDateTime,
    pub venue: Option<String>,
    pub status: AppointmentStatus,
    pub minimal_attendees: Option<i32>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub last_update: OffsetDateTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participants: Option<Vec<UserParticipant>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<Message>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_participants: Option<Vec<GroupParticipant>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAppointment {
    pub name: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub start_time: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub end_time: OffsetDateTime,
    pub venue: Option<String>,
    pub minimal_attendees: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAppointment {
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub start_time: Option<OffsetDateTime>,
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub end_time: Option<OffsetDateTime>,
    pub venue: Option<String>,
    pub minimal_attendees: Option<i32>,
}

pub struct AppointmentQuery {
    pub user_id: i64,
    pub after: Option<OffsetDateTime>,
    pub before: Option<OffsetDateTime>,
    pub search: Option<String>,
    pub page: i64,
    pub size: i64,
}

pub struct PagedResult<T> {
    pub items: Vec<T>,
    pub total: i64,
}
