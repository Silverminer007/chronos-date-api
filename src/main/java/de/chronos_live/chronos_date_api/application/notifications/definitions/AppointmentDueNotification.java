package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.AppointmentDueNotificationTemplate;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentStatus;

import java.time.Duration;
import java.util.Set;

public class AppointmentDueNotification extends AppointmentNotificationDefinition {
    @Override
    public NotificationType type() {
        return NotificationType.APPOINTMENT_DUE;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.BeforeAppointment(Duration.ofMinutes(30));
    }

    @Override
    public AudienceResolver<Appointment> audience() {
        return appointment ->
                appointment.getParticipants().stream()
                        .map(participation ->
                                participation.getUser().id)
                        .toList();
    }

    @Override
    public NotificationTemplate<Appointment> template() {
        return new AppointmentDueNotificationTemplate();
    }

    @Override
    public Set<NotificationChannel> channels() {
        return Set.of(NotificationChannel.PUSH);
    }

    @Override
    public boolean isApplicable(Appointment appointment) {
        return AppointmentStatus.PLANNED.equals(appointment.getStatus())
                || AppointmentStatus.NOT_ENOUGH_ATTENDEES.equals(appointment.getStatus());
    }
}
