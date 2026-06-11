use crate::domain::appointment::{client::AppointmentClient, model::Appointment};
use crate::domain::token::repository::TokenRepository;
use std::sync::Arc;
use uuid::Uuid;
use crate::domain::token::service::CalendarTokenService;

#[derive(Debug, thiserror::Error)]
pub enum CalendarServiceError {
    #[error("token not found or revoked")]
    TokenNotFound,

    #[error("failed to fetch appointments: {0}")]
    AppointmentFetchError(#[from] anyhow::Error),

    #[error("ical build error: {0}")]
    IcalBuildError(String),
}

pub struct CalendarService {
    token_service: Arc<dyn CalendarTokenService>,
    appointment_client: Arc<dyn AppointmentClient>,
    ical_builder: Arc<dyn CalendarBuilder>
}

impl CalendarService {
    pub fn new(
        token_service: Arc<dyn CalendarTokenService>,
        appointment_client: Arc<dyn AppointmentClient>,
        ical_builder: Arc<dyn CalendarBuilder>
    ) -> Self {
        Self { token_service, appointment_client, ical_builder }
    }

    /// Löst einen Calendar-Token auf, lädt die zugehörigen Appointments
    /// und gibt einen fertigen iCal-String zurück.
    pub async fn build_feed(
        &self,
        raw_token: &str,
    ) -> Result<String, CalendarServiceError> {
        // Token validieren und User ID laden
        let user_id = self.token_service.get_user_id_from_token(raw_token)?;
        // Appointments laden
        let appointments = self.appointment_client.get_appointments(user_id);
        // iCal-String erstellen
        self.ical_builder.build(appointments.as_slice())
    }
}
