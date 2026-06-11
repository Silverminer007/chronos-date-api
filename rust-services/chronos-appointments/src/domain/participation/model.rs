use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserRole {
    None = 0,
    Guest = 1,
    Attendant = 2,
    Helper = 3,
    Responsible = 4,
}

impl UserRole {
    pub fn from_str(s: &str) -> Self {
        match s {
            "GUEST" => Self::Guest,
            "ATTENDANT" => Self::Attendant,
            "HELPER" => Self::Helper,
            "RESPONSIBLE" => Self::Responsible,
            _ => Self::None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Guest => "GUEST",
            Self::Attendant => "ATTENDANT",
            Self::Helper => "HELPER",
            Self::Responsible => "RESPONSIBLE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ParticipationStatus {
    Pending,
    Approved,
    Rejected,
}

impl ParticipationStatus {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "PENDING" => Some(Self::Pending),
            "APPROVED" => Some(Self::Approved),
            "REJECTED" => Some(Self::Rejected),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Approved => "APPROVED",
            Self::Rejected => "REJECTED",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserParticipant {
    pub id: i64,
    pub appointment_id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub profile_picture_url: Option<String>,
    pub role: UserRole,
    pub status: ParticipationStatus,
    pub via_group_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupParticipant {
    pub id: i64,
    pub appointment_id: i64,
    pub group_id: i64,
    pub group_name: String,
    pub role: UserRole,
}
