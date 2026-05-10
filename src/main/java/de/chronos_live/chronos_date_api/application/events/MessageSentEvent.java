package de.chronos_live.chronos_date_api.application.events;

public record MessageSentEvent(Long appointmentId, Long actingUserId, Long messageId) implements AppointmentEvent {
}
