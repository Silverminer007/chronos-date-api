package de.chronos_live.chronos_date_api.application.reminder;

import de.chronos_live.chronos_date_api.application.ports.ReminderEventPort;
import de.chronos_live.chronos_date_api.application.utils.AppointmentTimeUtil;
import de.chronos_live.chronos_date_api.domain.Appointment;

import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;

public class ParticipationSummaryRule implements ReminderRule {
    @Override
    public boolean appliesTo(Appointment appointment) {
        return AppointmentTimeUtil.durationHours(appointment) >= 24
                || AppointmentTimeUtil.isWeekend(appointment.getStartTime());
    }

    @Override
    public List<Instant> computeTriggerTimes(Appointment appointment) {
        return List.of(
                appointment.getStartTime().minus(7, ChronoUnit.DAYS)
        );
    }

    @Override
    public void execute(Appointment appointment, ReminderEventPort reminderEventPort) {
        reminderEventPort.sendRSVPReminder(appointment.id);
    }
}
