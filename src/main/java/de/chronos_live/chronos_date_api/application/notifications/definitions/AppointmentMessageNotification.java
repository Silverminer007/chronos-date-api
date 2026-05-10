package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.events.MessageSentEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.AppointmentMessageNotificationTemplate;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.domain.Appointment;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

import java.time.Clock;
import java.time.Instant;
import java.util.Objects;
import java.util.Set;

@ApplicationScoped
public class AppointmentMessageNotification extends AppointmentDomainEventNotificationDefinition<MessageSentEvent> {
    @Inject
    Clock clock;

    @Override
    public boolean isApplicable(Long appointmentId) {
        Instant now = Instant.now(clock);

        Appointment appointment = this.getAppointment(appointmentId);
        if (appointment == null) {
            return false;
        }

        return now.isAfter(appointment.getStartTime());
    }

    @Override
    public NotificationType type() {
        return NotificationType.APPOINTMENT_MESSAGE;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.OnDomainEvent(MessageSentEvent.class);
    }

    @Override
    public AudienceResolver<MessageSentEvent> audience() {
        return payload -> {
            Appointment appointment = this.getAppointment(payload.appointmentId());
            return appointment.getParticipants().stream()
                    .map(participation -> participation.getUser().id)
                    .filter(userId -> !Objects.equals(userId, payload.actingUserId()))
                    .toList();
        };
    }

    @Override
    public NotificationTemplate<MessageSentEvent> template() {
        return new AppointmentMessageNotificationTemplate();
    }

    @Override
    public Set<NotificationChannel> channels() {
        return Set.of(NotificationChannel.PUSH);
    }

    @Override
    public MessageSentEvent fetchPayload(Long referenceId) {
        return null;
    }
}
