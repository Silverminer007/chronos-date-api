use crate::models::Appointment;

pub trait AppointmentClient {
    fn get_appointments(&self, user_id: i64) -> Vec<Appointment>;
}
