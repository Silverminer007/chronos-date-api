package de.chronos_live.chronos_date_api.application.ports;

import de.chronos_live.chronos_date_api.application.events.AppointmentParticipationStatusPendingReminderEvent;
import de.chronos_live.chronos_date_api.application.events.AppointmentParticipationSummaryEvent;
import de.chronos_live.chronos_date_api.application.events.AppointmentReminderEvent;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.event.Event;
import jakarta.inject.Inject;

@ApplicationScoped
public class ReminderEventCDIAdapter implements ReminderEventPort {
    @Inject
    Event<AppointmentParticipationStatusPendingReminderEvent> appointmentParticipationStatusPendingReminderEvent;

    @Inject
    Event<AppointmentReminderEvent> appointmentReminderEventEvent;

    @Inject
    Event<AppointmentParticipationSummaryEvent> appointmentParticipationSummaryEvent;

    @Override
    public void sendReminder(long appointmentId) {
        appointmentReminderEventEvent.fire(
                new AppointmentReminderEvent(appointmentId)
        );
    }

    @Override
    public void sendRSVPReminder(long appointmentId) {
        appointmentParticipationStatusPendingReminderEvent.fire(
                new AppointmentParticipationStatusPendingReminderEvent(appointmentId)
        );
    }

    @Override
    public void sendParticipationSummary(long appointmentId) {
        appointmentParticipationSummaryEvent.fire(
                new AppointmentParticipationSummaryEvent(appointmentId)
        );
    }
}
