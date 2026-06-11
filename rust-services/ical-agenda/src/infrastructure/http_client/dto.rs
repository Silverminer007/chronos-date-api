use serde::Deserialize;
use time::OffsetDateTime;

#[derive(Debug, Deserialize)]
pub struct Appointment {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::iso8601")]
    pub start: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub end: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub last_modified: OffsetDateTime,
    pub venue: Option<String>,
    pub status: String,
    pub minimal_attendees: i32,
    pub messages: Vec<Message>,
    pub participants: Vec<UserParticipant>,
    pub group_participants: Vec<Group>,
}

impl From<Appointment> for crate::domain::appointment::model::Appointment {
    fn from(dto: Appointment) -> Self {
        Self {
            ..dto
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub id: i64,
    pub sender_id: i64,
    pub sender_name: String,
    pub timestamp: String,
    pub body: String,
    pub appointment_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct UserParticipant {
    pub user_id: i64,
    pub name: String,
    pub profile_picture_url: String,
    pub role: String,
    pub status: String,
    pub via_group_id: Option<i64>,
    pub via_group_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Group {
    pub id: i64,
    pub name: String,
    pub members: Vec<User>,
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Debug, Deserialize)]
pub struct PagedResponse<T> {
    pub data: Vec<T>,
    pub meta: Meta,
}

#[derive(Debug, Deserialize)]
pub struct Meta {
    pub page: i32,
    pub size: i32,
    pub total: i64,
}
