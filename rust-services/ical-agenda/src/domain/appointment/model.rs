use time::OffsetDateTime;

pub struct Appointment {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub start: OffsetDateTime,
    pub end: OffsetDateTime,
    pub created_at: OffsetDateTime,
    pub last_modified: OffsetDateTime,
    pub venue: Option<String>,
    pub status: String,
    pub version: i64,
}
