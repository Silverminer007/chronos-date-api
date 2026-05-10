package de.chronos_live.chronos_date_api.application.events;

public record AppointmentDeletedEvent(Long deletedAppointmentId, Long actingUserId) implements AppointmentEvent {
    @Override
    public Long appointmentId() {
        return this.deletedAppointmentId();
    }
}
