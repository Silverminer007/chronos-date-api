package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.application.notifications.templates.RSVPPendingNotificationTemplate;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;

import java.util.Set;

public abstract class RSVPPendingNotification extends AppointmentNotificationDefinition {
    @Override
    public boolean isApplicable(Appointment appointment) {
        return true;
    }

    @Override
    public NotificationType type() {
        return NotificationType.RSVP_PENDING;
    }

    @Override
    public AudienceResolver<Appointment> audience() {
        return appointment ->
                appointment.getParticipants().stream()
                        .filter(participation -> ParticipationStatus.PENDING.equals(participation.getStatus()))
                        .map(participation -> participation.getUser().id)
                        .toList();
    }

    @Override
    public NotificationTemplate<Appointment> template() {
        return new RSVPPendingNotificationTemplate();
    }

    @Override
    public Set<NotificationChannel> channels() {
        return Set.of(NotificationChannel.PUSH);
    }
}
