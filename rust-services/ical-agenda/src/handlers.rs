use crate::client::ChronosClient;
use crate::models::Appointment;
use axum::{
    extract::{Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use std::sync::Arc;
use time::macros::format_description;
use time::OffsetDateTime;
use axum_auth::AuthBearer;

pub async fn calendar_handler(
    Path(()): Path<()>,
    State(client): State<Arc<ChronosClient>>,
    AuthBearer(token): AuthBearer
) -> impl IntoResponse {
    println!("{:?}", token);
    let user_id = 1;
    let appointments = match client.get_appointments(user_id, &token).await {
        Ok(appointments) => appointments,
        Err(e) => {
            eprintln!("Error fetching appointments: {}", e);
            return (StatusCode::BAD_GATEWAY, "Failed to fetch appointments").into_response();
        }
    };

    let ical = build_ical(appointments);

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/calendar; charset=utf-8")],
        ical,
    )
        .into_response()
}

fn build_ical(appointments: Vec<Appointment>) -> String {
    let mut ical_calender: String = String::from(
        "BEGIN:VCALENDAR\nVERSION:2.0\nMETHOD:PUBLISH\nPRODID:-//Chronos//iCal//EN\nCALSCALE:GREGORIAN\n",
    );
    for appointment in appointments {
        let ical_event = appointment_to_ical(&appointment);
        ical_calender = ical_calender + &ical_event
    }
    ical_calender + "\nEND:VCALENDAR"
}

fn appointment_to_ical(appointment: &Appointment) -> String {
    let description = appointment
        .description
        .clone()
        .unwrap_or_else(|| String::from(""));
    let format = format_description!("[year][month][day]T[hour][minute][second]Z");
    format!(
        "
BEGIN:VEVENT
CREATED:{}
LAST-MODIFIED:{}
DTSTAMP:{}
SUMMARY:{}
DTSTART;TZID=Europe/Berlin:{}
DTEND;TZID=Europe/Berlin:{}
URL:https://chronos-live.de/appointment/{}
DESCRIPTION:{}
STATUS:CONFIRMED
UID:{}@chronos-live.de
END:VEVENT",
        appointment.created_at.format(&format).unwrap(),
        appointment.last_modified.format(&format).unwrap(),
        OffsetDateTime::now_utc(),
        appointment.name,
        appointment.start.format(&format).unwrap(),
        appointment.end.format(&format).unwrap(),
        appointment.id,
        description,
        appointment.id,
    )
}
