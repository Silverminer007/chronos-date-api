package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.events.AppointmentParticipationStatusChangedEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.UserRole;
import jakarta.inject.Inject;

import java.time.Clock;
import java.time.Instant;
import java.util.Set;

public class RSVPAnsweredNotification extends AppointmentNotificationDefinition {
    @Inject
    Clock clock;

    @Override
    public boolean isApplicable(Appointment appointment) {
        Instant now = Instant.now(clock);
        return !appointment.getStartTime().isBefore(now);
    }

    @Override
    public NotificationType type() {
        return NotificationType.RSVP_ANSWERED;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.OnDomainEvent(AppointmentParticipationStatusChangedEvent.class);
    }

    @Override
    public AudienceResolver<Appointment> audience() {
        return appointment ->
                appointment.getParticipants().stream()
                        .filter(participation ->
                                UserRole.RESPONSIBLE.equals(participation.getRole()))
                        .map(participation ->
                                participation.getUser().id)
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
