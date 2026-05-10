package de.chronos_live.chronos_date_api.application.events;

public interface AppointmentEvent extends CDIEvent {
    Long appointmentId();
}
