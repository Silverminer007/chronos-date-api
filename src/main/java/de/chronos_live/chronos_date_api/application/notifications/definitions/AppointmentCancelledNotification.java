package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.events.AppointmentCancelledEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.AppointmentCancelledNotificationTemplate;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.domain.Appointment;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

import java.time.Clock;
import java.time.Instant;
import java.util.Set;

@ApplicationScoped
public class AppointmentCancelledNotification extends AppointmentDomainEventNotificationDefinition<AppointmentCancelledEvent> {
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
        return NotificationType.APPOINTMENT_CANCELLED;
    }

    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.OnDomainEvent(AppointmentCancelledEvent.class);
    }

    @Override
    public AudienceResolver<AppointmentCancelledEvent> audience() {
        return appointmentCancelledEvent -> {
            Appointment appointment = this.getAppointment(appointmentCancelledEvent.appointmentId());
            return appointment.getParticipants().stream()
                    .map(participation -> participation.getUser().id)
                    .filter(userId -> !userId.equals(appointmentCancelledEvent.actingUserId()))
                    .toList();
        };
    }

    @Override
    public NotificationTemplate<AppointmentCancelledEvent> template() {
        return new AppointmentCancelledNotificationTemplate();
    }

    @Override
    public Set<NotificationChannel> channels() {
        return Set.of(NotificationChannel.PUSH);
    }

    @Override
    public AppointmentCancelledEvent fetchPayload(Long referenceId) {
        return null;
    }
}
