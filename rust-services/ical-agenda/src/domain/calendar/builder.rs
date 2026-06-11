use time::macros::format_description;
use time::OffsetDateTime;
use crate::models::Appointment;

fn build_ical(appointments: Vec<Appointment>) -> String {
    let mut ical_calender: String = String::from(
        "
BEGIN:VCALENDAR
VERSION:2.0
METHOD:PUBLISH
PRODID:-//Chronos//iCal//DE
CALSCALE:GREGORIAN
CALNAME:Termine KjG St Barbara Oberhausen
X-WR-CALNAME:Termine KjG St Barbara Oberhausen
",
    );
    for appointment in appointments {
        let ical_event = appointment_to_ical(&appointment);
        ical_calender = ical_calender + &ical_event
    }
    ical_calender + "\nEND:VCALENDAR";
    trim_ical_to_75chars_per_line(&ical_calender)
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

fn trim_ical_to_75chars_per_line(ical: &String) -> String {
    todo!()
}

use crate::domain::appointment::model::Appointment;
use icalendar::{Calendar, Component, Event, EventLike};
use time::format_description::well_known::Iso8601;

#[derive(Debug, thiserror::Error)]
pub enum BuilderError {
    #[error("failed to format datetime for event {event_id}: {reason}")]
    DateTimeFormat { event_id: i64, reason: String },
}

pub struct CalendarBuilder {
    name: String,
}

impl CalendarBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    pub fn build(&self, appointments: &[Appointment]) -> Result<String, BuilderError> {
        let mut calendar = Calendar::new();
        calendar
            .name(&self.name)
            .timezone("Europe/Berlin");

        for appointment in appointments {
            let event = self.build_event(appointment)?;
            calendar.push(event);
        }

        Ok(calendar.to_string())
    }

    fn build_event(&self, appointment: &Appointment) -> Result<Event, BuilderError> {
        let format_err = |reason: &str| BuilderError::DateTimeFormat {
            event_id: appointment.id,
            reason: reason.to_string(),
        };

        let dtstart = appointment.start
            .format(&Iso8601::DEFAULT)
            .map_err(|e| format_err(&e.to_string()))?;

        let dtend = appointment.end
            .format(&Iso8601::DEFAULT)
            .map_err(|e| format_err(&e.to_string()))?;

        let last_modified = appointment.last_modified
            .format(&Iso8601::DEFAULT)
            .map_err(|e| format_err(&e.to_string()))?;

        let mut event = Event::new();

        event
            .uid(&format!("appointment-{}@chronos", appointment.id))
            .summary(&appointment.name)
            .starts(dtstart.parse::<icalendar::DatePerhapsTime>()
                .map_err(|e| format_err(&e.to_string()))?)
            .ends(dtend.parse::<icalendar::DatePerhapsTime>()
                .map_err(|e| format_err(&e.to_string()))?)
            .sequence(appointment.version)
            .last_modified(appointment.last_modified)
            .url(format!("https://chronos-live.de/appointment/{}", appointment.id))
            .created(appointment.created_at)
            .add_property("DTSTAMP", OffsetDateTime::now_utc())
            .add_property("STATUS", &appointment.status.to_uppercase());

        if let Some(desc) = &appointment.description {
            event.description(desc);
        }

        if let Some(venue) = &appointment.venue {
            event.location(venue);
        }

        Ok(event)
    }
}
