package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.domain.Appointment;

import java.time.Duration;

public class RSVPPending16wNotification extends RSVPPendingNotification {

    @Override
    public boolean isApplicable(Appointment appointment) {
        Duration appointmentDuration = Duration.between(appointment.getStartTime(), appointment.getEndTime());
        return appointmentDuration.toDays() >= 2;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.BeforeAppointment(Duration.ofDays(16 * 7));
    }
}
