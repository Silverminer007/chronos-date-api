package de.chronos_live.chronos_date_api.application.events;

public record AppointmentParticipationSummaryEvent(Long appointmentId) implements AppointmentEvent {
}
