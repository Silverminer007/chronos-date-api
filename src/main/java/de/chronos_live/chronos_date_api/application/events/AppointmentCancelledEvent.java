package de.chronos_live.chronos_date_api.application.events;

public record AppointmentCancelledEvent(Long cancelledAppointmentId, Long actingUserId) implements AppointmentEvent {
    @Override
    public Long appointmentId() {
        return this.cancelledAppointmentId();
    }
}
