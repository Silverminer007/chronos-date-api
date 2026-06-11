use time::OffsetDateTime;
use uuid::Uuid;

pub struct CalendarToken {
    created_at: OffsetDateTime,
    expires_at: Option<OffsetDateTime>,
    revoked_at: Option<OffsetDateTime>,
    user_id: i64,
    token_hash: String,
    id: Uuid
}

pub struct CreatedCalendarTokenInfo {
    created_at: OffsetDateTime,
    expires_at: Option<OffsetDateTime>,
    id: Uuid,
    token: String
}

pub struct CalendarTokenInfo {
    created_at: OffsetDateTime,
    expires_at: Option<OffsetDateTime>,
    id: Uuid
}
