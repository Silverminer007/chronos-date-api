package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.UserRole;

import java.time.Duration;
import java.util.Set;

public class RSVPAnswersSummaryNotification extends AppointmentNotificationDefinition {
    @Override
    public boolean isApplicable(Appointment appointment) {
        return true;
    }

    @Override
    public NotificationType type() {
        return NotificationType.RSVP_ANSWERS_SUMMARY;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.BeforeAppointment(Duration.ofDays(6));
    }

    @Override
    public AudienceResolver<Appointment> audience() {
        return appointment ->
                appointment.getParticipants().stream()
                        .filter(participation -> UserRole.RESPONSIBLE.equals(participation.getRole()))
                        .map(participation -> participation.getUser().id)
                        .toList();
    }

    @Override
    public NotificationTemplate<Appointment> template() {
        return null;
    }

    @Override
    public Set<NotificationChannel> channels() {
        return Set.of(NotificationChannel.PUSH);
    }
}
