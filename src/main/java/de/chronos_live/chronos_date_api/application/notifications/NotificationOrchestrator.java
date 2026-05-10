package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.events.*;
import de.chronos_live.chronos_date_api.application.notifications.definitions.AppointmentDomainEventNotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.AppointmentNotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.TriggerPattern;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.infrastructure.NotificationRepository;
import io.quarkus.scheduler.Scheduled;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.Instance;
import jakarta.inject.Inject;
import org.jboss.logging.Logger;

import java.time.*;

public class NotificationOrchestrator {
    private static final Logger LOGGER = Logger.getLogger(NotificationOrchestrator.class);
    @Inject
    Instance<NotificationDefinition<?>> allDefinitions; // CDI entdeckt alle automatisch

    @Inject
    NotificationPipeline pipeline;

    @Inject
    NotificationRepository notificationRepo;

    @Inject
    AppointmentQueryService appointmentQueryService;

    @Inject
    Clock clock;

    // ── Trigger 1: Termin wird gespeichert → BeforeEvent-Definitionen aktivieren ──
    void onAppointmentCreated(@Observes AppointmentCreatedEvent event) {
        Appointment appointment = this.appointmentQueryService.getAppointment(event.appointmentId());
        scheduleNotificationsFor(appointment);
    }

    void onAppointmentUpdated(@Observes AppointmentEditedEvent event) {
        Appointment appointment = this.appointmentQueryService.getAppointment(event.appointmentId());

        // Schritt 1: Alle noch nicht versendeten Notifications canceln
        int cancelled = notificationRepo.cancelPendingByReferenceId(appointment.id);
        LOGGER.debugf("Cancelled %d notifications for appointment %s", cancelled, appointment.id);

        // Schritt 2: Neu anlegen – aber nur für Zeitpunkte in der Zukunft
        scheduleNotificationsFor(appointment);
    }

    void onAppointmentCancelled(@Observes AppointmentCancelledEvent event) {
        // Alle pending Notifications löschen, fertig
        notificationRepo.cancelPendingByReferenceId(event.cancelledAppointmentId());
    }

    private void scheduleNotificationsFor(Appointment appointment) {
        Instant now = Instant.now(clock);

        allDefinitions.stream()
                .filter(d -> d.trigger() instanceof TriggerPattern.BeforeAppointment)
                .filter(d ->
                        d instanceof AppointmentNotificationDefinition appointmentNotificationDefinition
                                && appointmentNotificationDefinition.isApplicable(appointment)
                )
                .map(d -> (AppointmentNotificationDefinition) d)
                .forEach(def -> {
                    Duration offset = ((TriggerPattern.BeforeAppointment) def.trigger()).offset();
                    Instant fireAt = appointment.getStartTime().minus(offset);

                    // Keine Notification für vergangene Zeitpunkte anlegen
                    if (fireAt.isAfter(now)) {
                        pipeline.scheduleAt(def, appointment, fireAt);
                    }
                });
    }

    // ── Trigger 2: Domain-Event feuert → passende OnDomainEvent-Definition finden ──

    <P extends CDIEvent> void onDomainEvent(@Observes P domainEvent) {
        allDefinitions.stream()
                .filter(d -> d.trigger() instanceof TriggerPattern.OnDomainEvent(Class<?> eventClass)
                        && eventClass.isInstance(domainEvent))
                .filter(d -> {
                            if (d instanceof AppointmentDomainEventNotificationDefinition<?> ade) {
                                return domainEvent instanceof AppointmentEvent appointmentEvent
                                        && ade.isApplicable(appointmentEvent.appointmentId());
                            }
                            return true;
                        }
                )
                .forEach(def -> {
                    @SuppressWarnings("unchecked")
                    NotificationDefinition<P> d = (NotificationDefinition<P>) def;
                    pipeline.dispatchNow(d, domainEvent);
                });
    }

    @Scheduled(cron = "0 * * ? * *")
    void sendWeeklyDigests() {
        Instant now = Instant.now(clock);
        allDefinitions.stream()
                .filter(d -> d.trigger() instanceof TriggerPattern.PeriodicDigest(DayOfWeek day, LocalTime time)
                        && day == now.atZone(ZoneOffset.UTC).getDayOfWeek()
                        && time.getHour() == now.atZone(ZoneOffset.UTC).getHour()
                        && time.getMinute() == now.atZone(ZoneOffset.UTC).getMinute()
                )
                .forEach(def -> pipeline.dispatchDigest(def));
    }
}
