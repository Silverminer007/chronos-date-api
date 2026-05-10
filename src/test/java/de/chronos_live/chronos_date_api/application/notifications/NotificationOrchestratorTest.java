package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.events.AppointmentCancelledEvent;
import de.chronos_live.chronos_date_api.application.events.AppointmentCreatedEvent;
import de.chronos_live.chronos_date_api.application.events.AppointmentEditedEvent;
import de.chronos_live.chronos_date_api.application.events.GroupCreatedEvent;
import de.chronos_live.chronos_date_api.application.notifications.definitions.AppointmentDomainEventNotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.AppointmentNotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.TriggerPattern;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.infrastructure.NotificationRepository;
import jakarta.enterprise.inject.Instance;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Nested;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.time.Clock;
import java.time.DayOfWeek;
import java.time.Duration;
import java.time.Instant;
import java.time.LocalTime;
import java.util.stream.Stream;

import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyLong;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.inOrder;
import static org.mockito.Mockito.lenient;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.verifyNoInteractions;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class NotificationOrchestratorTest {

    @SuppressWarnings("unchecked")
    @Mock
    Instance<NotificationDefinition<?>> allDefinitions;
    @Mock NotificationPipeline pipeline;
    @Mock NotificationRepository notificationRepo;
    @Mock AppointmentQueryService appointmentQueryService;
    @Mock Clock clock;

    @InjectMocks
    NotificationOrchestrator orchestrator;

    // 2025-06-01 = Sunday
    private static final Instant NOW = Instant.parse("2025-06-01T00:00:00Z");

    @BeforeEach
    void fixClock() {
        lenient().when(clock.instant()).thenReturn(NOW);
    }

    // ── Fixtures ──────────────────────────────────────────────────────

    private Appointment appointment(Instant startTime) {
        var a = new Appointment();
        a.id = 1L;
        a.setStartTime(startTime);
        a.setVersion(1L);
        return a;
    }

    @SuppressWarnings("unchecked")
    private AppointmentNotificationDefinition beforeDef(Duration offset, boolean applicable) {
        var def = mock(AppointmentNotificationDefinition.class);
        when(def.trigger()).thenReturn(new TriggerPattern.BeforeAppointment(offset));
        lenient().when(def.isApplicable(any())).thenReturn(applicable);
        return def;
    }

    @SuppressWarnings("unchecked")
    private NotificationDefinition<Object> onEventDef(Class<?> cls) {
        var def = mock(NotificationDefinition.class);
        when(def.trigger()).thenReturn(new TriggerPattern.OnDomainEvent(cls));
        return def;
    }

    @SuppressWarnings("unchecked")
    private AppointmentDomainEventNotificationDefinition<AppointmentCancelledEvent> appEventDef(
            Class<?> cls, boolean applicable) {
        var def = mock(AppointmentDomainEventNotificationDefinition.class);
        when(def.trigger()).thenReturn(new TriggerPattern.OnDomainEvent(cls));
        lenient().when(def.isApplicable(anyLong())).thenReturn(applicable);
        return def;
    }

    @SuppressWarnings("unchecked")
    private NotificationDefinition<Object> digestDef(DayOfWeek day, LocalTime time) {
        var def = mock(NotificationDefinition.class);
        when(def.trigger()).thenReturn(new TriggerPattern.PeriodicDigest(day, time));
        return def;
    }

    // ── onAppointmentCreated ──────────────────────────────────────────

    @Nested
    class OnAppointmentCreated {

        @Test
        void schedulesFutureNotification() {
            var apt = appointment(NOW.plus(Duration.ofDays(2)));
            var def = beforeDef(Duration.ofDays(1), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verify(pipeline).scheduleAt(eq(def), eq(apt), eq(NOW.plus(Duration.ofDays(1))));
        }

        @Test
        void skipsNotificationWhenFireAtIsInPast() {
            // Appointment in 12h, offset 1d → fireAt = 12h ago → past
            var apt = appointment(NOW.plus(Duration.ofHours(12)));
            var def = beforeDef(Duration.ofDays(1), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verifyNoInteractions(pipeline);
        }

        @Test
        void skipsWhenFireAtExactlyEqualsNow() {
            // Appointment exactly 1d in future → fireAt == NOW → not strictly after
            var apt = appointment(NOW.plus(Duration.ofDays(1)));
            var def = beforeDef(Duration.ofDays(1), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verifyNoInteractions(pipeline);
        }

        @Test
        void schedulesMultipleMatchingDefs() {
            var apt = appointment(NOW.plus(Duration.ofDays(30)));
            var def1 = beforeDef(Duration.ofDays(1), true);
            var def2 = beforeDef(Duration.ofDays(7), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def1, def2));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verify(pipeline, times(2)).scheduleAt(any(), any(), any());
        }

        @Test
        void skipsMixedPastAndFuture() {
            // Appointment in 3 days
            // def1: offset 1d → fireAt in 2d → future → scheduled
            // def2: offset 7d → fireAt 4d ago → past → skipped
            var apt = appointment(NOW.plus(Duration.ofDays(3)));
            var def1 = beforeDef(Duration.ofDays(1), true);
            var def2 = beforeDef(Duration.ofDays(7), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def1, def2));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verify(pipeline, times(1)).scheduleAt(any(), any(), any());
            verify(pipeline).scheduleAt(eq(def1), any(), any());
        }

        @Test
        void skipsNonBeforeAppointmentDefs() {
            var apt = appointment(NOW.plus(Duration.ofDays(30)));
            var def = onEventDef(AppointmentCreatedEvent.class);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verifyNoInteractions(pipeline);
        }

        @Test
        void skipsNonApplicableDefs() {
            var apt = appointment(NOW.plus(Duration.ofDays(30)));
            var def = beforeDef(Duration.ofDays(1), false); // isApplicable = false
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verifyNoInteractions(pipeline);
        }

        @Test
        void doesNothingWhenNoDefs() {
            var apt = appointment(NOW.plus(Duration.ofDays(30)));
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of());

            orchestrator.onAppointmentCreated(new AppointmentCreatedEvent(1L, 99L));

            verifyNoInteractions(pipeline);
        }
    }

    // ── onAppointmentUpdated ──────────────────────────────────────────

    @Nested
    class OnAppointmentUpdated {

        @Test
        void cancelsPendingBeforeScheduling() {
            var apt = appointment(NOW.plus(Duration.ofDays(30)));
            var def = beforeDef(Duration.ofDays(1), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentUpdated(new AppointmentEditedEvent(1L));

            var order = inOrder(notificationRepo, pipeline);
            order.verify(notificationRepo).cancelPendingByReferenceId(1L);
            order.verify(pipeline).scheduleAt(any(), any(), any());
        }

        @Test
        void cancelsThenReschedulesWithFutureFireAt() {
            var apt = appointment(NOW.plus(Duration.ofDays(30)));
            var def = beforeDef(Duration.ofDays(1), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentUpdated(new AppointmentEditedEvent(1L));

            verify(notificationRepo).cancelPendingByReferenceId(1L);
            verify(pipeline).scheduleAt(eq(def), eq(apt), eq(NOW.plus(Duration.ofDays(29))));
        }

        @Test
        void cancelStillHappensEvenIfAllFireAtsArePast() {
            // Appointment in 12h, offset 1d → fireAt in the past → no schedule
            var apt = appointment(NOW.plus(Duration.ofHours(12)));
            var def = beforeDef(Duration.ofDays(1), true);
            when(appointmentQueryService.getAppointment(1L)).thenReturn(apt);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onAppointmentUpdated(new AppointmentEditedEvent(1L));

            verify(notificationRepo).cancelPendingByReferenceId(1L);
            verifyNoInteractions(pipeline);
        }
    }

    // ── onAppointmentCancelled ────────────────────────────────────────

    @Nested
    class OnAppointmentCancelled {

        @Test
        void cancelsPendingByReferenceId() {
            orchestrator.onAppointmentCancelled(new AppointmentCancelledEvent(1L, 99L));
            verify(notificationRepo).cancelPendingByReferenceId(1L);
        }

        @Test
        void doesNotScheduleAnyNotifications() {
            orchestrator.onAppointmentCancelled(new AppointmentCancelledEvent(1L, 99L));
            verifyNoInteractions(pipeline);
        }
    }

    // ── onDomainEvent ─────────────────────────────────────────────────

    @Nested
    class OnDomainEvent {

        @Test
        void dispatchesToMatchingOnDomainEventDef() {
            var event = new GroupCreatedEvent(5L, 99L);
            var def = onEventDef(GroupCreatedEvent.class);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onDomainEvent(event);

            verify(pipeline).dispatchNow(any(), eq(event));
        }

        @Test
        void skipsDefWithNonMatchingEventClass() {
            var event = new GroupCreatedEvent(5L, 99L);
            var def = onEventDef(AppointmentCancelledEvent.class);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onDomainEvent(event);

            verifyNoInteractions(pipeline);
        }

        @Test
        void dispatchesToAllMatchingDefs() {
            var event = new GroupCreatedEvent(5L, 99L);
            var def1 = onEventDef(GroupCreatedEvent.class);
            var def2 = onEventDef(GroupCreatedEvent.class);
            when(allDefinitions.stream()).thenReturn(Stream.of(def1, def2));

            orchestrator.onDomainEvent(event);

            verify(pipeline, times(2)).dispatchNow(any(), eq(event));
        }

        @Test
        void appEventDef_dispatchesWhenIsApplicableTrue() {
            var event = new AppointmentCancelledEvent(1L, 99L);
            var def = appEventDef(AppointmentCancelledEvent.class, true);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onDomainEvent(event);

            verify(pipeline).dispatchNow(any(), eq(event));
        }

        @Test
        void appEventDef_skipsWhenIsApplicableFalse() {
            var event = new AppointmentCancelledEvent(1L, 99L);
            var def = appEventDef(AppointmentCancelledEvent.class, false);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onDomainEvent(event);

            verifyNoInteractions(pipeline);
        }

        @Test
        void nonAppEventDef_alwaysDispatches() {
            // GroupCreatedEvent is CDIEvent but NOT AppointmentEvent
            var event = new GroupCreatedEvent(5L, 99L);
            var def = onEventDef(GroupCreatedEvent.class);
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.onDomainEvent(event);

            // No isApplicable check — always dispatches
            verify(pipeline).dispatchNow(any(), eq(event));
        }

        @Test
        void doesNothingWhenNoDefs() {
            when(allDefinitions.stream()).thenReturn(Stream.of());
            orchestrator.onDomainEvent(new GroupCreatedEvent(5L, 99L));
            verifyNoInteractions(pipeline);
        }
    }

    // ── sendWeeklyDigests ─────────────────────────────────────────────

    @Nested
    class SendWeeklyDigests {

        // 2025-06-02 = Monday 08:05 UTC
        private static final Instant MONDAY = Instant.parse("2025-06-02T08:05:00Z");

        @BeforeEach
        void useMondayClock() {
            when(clock.instant()).thenReturn(MONDAY);
        }

        @Test
        void dispatchesWhenDayAndTimeMatch() {
            var def = digestDef(DayOfWeek.MONDAY, LocalTime.of(8, 5));
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.sendWeeklyDigests();

            verify(pipeline).dispatchDigest(def);
        }

        @Test
        void skipsWhenDayDoesNotMatch() {
            var def = digestDef(DayOfWeek.TUESDAY, LocalTime.of(8, 5));
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.sendWeeklyDigests();

            verifyNoInteractions(pipeline);
        }

        @Test
        void skipsWhenHourDoesNotMatch() {
            var def = digestDef(DayOfWeek.MONDAY, LocalTime.of(9, 5));
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.sendWeeklyDigests();

            verifyNoInteractions(pipeline);
        }

        @Test
        void skipsWhenMinuteDoesNotMatch() {
            var def = digestDef(DayOfWeek.MONDAY, LocalTime.of(8, 6));
            when(allDefinitions.stream()).thenReturn(Stream.of(def));

            orchestrator.sendWeeklyDigests();

            verifyNoInteractions(pipeline);
        }

        @Test
        void dispatchesAllMatchingDigestDefs() {
            var def1 = digestDef(DayOfWeek.MONDAY, LocalTime.of(8, 5));
            var def2 = digestDef(DayOfWeek.MONDAY, LocalTime.of(8, 5));
            when(allDefinitions.stream()).thenReturn(Stream.of(def1, def2));

            orchestrator.sendWeeklyDigests();

            verify(pipeline, times(2)).dispatchDigest(any());
        }

        @Test
        void doesNothingWhenNoDefs() {
            when(allDefinitions.stream()).thenReturn(Stream.of());
            orchestrator.sendWeeklyDigests();
            verifyNoInteractions(pipeline);
        }
    }
}
