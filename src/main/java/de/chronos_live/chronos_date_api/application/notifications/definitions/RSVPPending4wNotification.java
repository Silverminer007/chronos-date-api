package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.domain.Appointment;

import java.time.DayOfWeek;
import java.time.Duration;
import java.time.ZoneId;

public class RSVPPending4wNotification extends RSVPPendingNotification {
    @Override
    public boolean isApplicable(Appointment appointment) {
        Duration appointmentDuration = Duration.between(appointment.getStartTime(), appointment.getEndTime());
        if (appointmentDuration.toDays() >= 1) {
            return true;
        }

        DayOfWeek dayOfWeek = appointment.getStartTime().atZone(ZoneId.of("Europe/Berlin")).getDayOfWeek();
        return dayOfWeek == DayOfWeek.FRIDAY || dayOfWeek == DayOfWeek.SATURDAY || dayOfWeek == DayOfWeek.SUNDAY;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.BeforeAppointment(Duration.ofDays(4 * 7));
    }
}
