package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.events.CDIEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.ChannelDispatcher;
import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.definitions.AudienceResolver;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.application.notifications.templates.RenderedContent;
import de.chronos_live.chronos_date_api.application.notifications.templates.TemplateRenderer;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.ScheduledNotification;
import de.chronos_live.chronos_date_api.infrastructure.NotificationRepository;
import org.junit.jupiter.api.Nested;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.ArgumentCaptor;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.time.Instant;
import java.util.EnumMap;
import java.util.List;
import java.util.Set;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatCode;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyLong;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class NotificationPipelineTest {

    @Mock NotificationRepository repo;
    @Mock TemplateRenderer renderer;
    @Mock ChannelDispatcher dispatcher;

    @InjectMocks
    NotificationPipeline pipeline;

    private static final Instant FIRE_AT = Instant.parse("2025-07-01T10:00:00Z");

    private Appointment appointment(Long id, Long version) {
        var a = new Appointment();
        a.id = id;
        a.setVersion(version);
        a.setStartTime(FIRE_AT.plusSeconds(3600));
        return a;
    }

    private RenderedContent emptyContent() {
        return new RenderedContent(new EnumMap<>(NotificationChannel.class));
    }

    // ── scheduleAt ────────────────────────────────────────────────────

    @Nested
    class ScheduleAt {

        @SuppressWarnings("unchecked")
        private NotificationDefinition<Appointment> defWithType(NotificationType type) {
            var def = mock(NotificationDefinition.class);
            when(def.type()).thenReturn(type);
            return def;
        }

        @Test
        void savesScheduledNotificationWithCorrectFields() {
            var apt = appointment(42L, 3L);
            var def = defWithType(NotificationType.APPOINTMENT_DUE);

            pipeline.scheduleAt(def, apt, FIRE_AT);

            var captor = ArgumentCaptor.forClass(ScheduledNotification.class);
            verify(repo).saveIfNotExists(captor.capture());
            ScheduledNotification saved = captor.getValue();
            assertThat(saved.getReferenceId()).isEqualTo(42L);
            assertThat(saved.getReferenceVersion()).isEqualTo(3L);
            assertThat(saved.getDefinitionType()).isEqualTo(NotificationType.APPOINTMENT_DUE);
            assertThat(saved.getFireAt()).isEqualTo(FIRE_AT);
        }

        @Test
        void idempotencyKeyIsTypeColonRefIdColonEpochSecond() {
            var apt = appointment(7L, 1L);
            var def = defWithType(NotificationType.RSVP_PENDING);

            pipeline.scheduleAt(def, apt, FIRE_AT);

            var captor = ArgumentCaptor.forClass(ScheduledNotification.class);
            verify(repo).saveIfNotExists(captor.capture());
            String expectedKey = "RSVP_PENDING:7:" + FIRE_AT.getEpochSecond();
            assertThat(captor.getValue().getIdempotencyKey()).isEqualTo(expectedKey);
        }

        @Test
        void callsSaveIfNotExistsExactlyOnce() {
            var apt = appointment(1L, 1L);
            var def = defWithType(NotificationType.APPOINTMENT_DUE);

            pipeline.scheduleAt(def, apt, FIRE_AT);

            verify(repo, times(1)).saveIfNotExists(any());
        }
    }

    // ── dispatchNow ───────────────────────────────────────────────────

    @Nested
    class DispatchNow {

        record TestEvent(Long appointmentId) implements CDIEvent {}

        @SuppressWarnings("unchecked")
        private NotificationDefinition<TestEvent> def(List<Long> audience,
                                                      NotificationChannel... channels) {
            var def = mock(NotificationDefinition.class);
            var template = mock(NotificationTemplate.class);
            when(def.audience()).thenReturn((AudienceResolver<TestEvent>) payload -> audience);
            when(def.template()).thenReturn(template);
            when(def.channels()).thenReturn(Set.of(channels));
            when(renderer.render(eq(template), any(), eq(Set.of(channels)))).thenReturn(emptyContent());
            return def;
        }

        @Test
        void dispatchesToSingleRecipientWithSingleChannel() {
            var d = def(List.of(100L), NotificationChannel.PUSH);

            pipeline.dispatchNow(d, new TestEvent(1L));

            verify(dispatcher, times(1)).dispatch(eq(NotificationChannel.PUSH), eq(100L), any());
        }

        @Test
        @SuppressWarnings("unchecked")
        void dispatchesToAllRecipientsForEachChannel() {
            // 2 users × 1 channel = 2 dispatch calls
            var template = mock(NotificationTemplate.class);
            var d = mock(NotificationDefinition.class);
            when(d.audience()).thenReturn((AudienceResolver) p -> List.of(1L, 2L));
            when(d.template()).thenReturn(template);
            when(d.channels()).thenReturn(Set.of(NotificationChannel.PUSH));
            when(renderer.render(any(), any(), any())).thenReturn(emptyContent());

            pipeline.dispatchNow(d, new TestEvent(1L));

            verify(dispatcher, times(2)).dispatch(eq(NotificationChannel.PUSH), anyLong(), any());
        }

        @Test
        void doesNothingWhenAudienceIsEmpty() {
            var d = def(List.of(), NotificationChannel.PUSH);

            pipeline.dispatchNow(d, new TestEvent(1L));

            verify(dispatcher, never()).dispatch(any(), anyLong(), any());
        }

        @Test
        @SuppressWarnings("unchecked")
        void rendersTemplateWithCorrectArgs() {
            var template = mock(NotificationTemplate.class);
            var event = new TestEvent(1L);
            var channels = Set.of(NotificationChannel.PUSH);
            var def = mock(NotificationDefinition.class);
            when(def.audience()).thenReturn((AudienceResolver) p -> List.of(1L));
            when(def.template()).thenReturn(template);
            when(def.channels()).thenReturn(channels);
            when(renderer.render(any(), any(), any())).thenReturn(emptyContent());

            pipeline.dispatchNow(def, event);

            verify(renderer).render(eq(template), eq(event), eq(channels));
        }
    }

    // ── dispatchDigest ────────────────────────────────────────────────

    @Nested
    class DispatchDigest {

        @Test
        @SuppressWarnings("unchecked")
        void isNoOpAndDoesNotThrow() {
            var def = mock(NotificationDefinition.class);

            assertThatCode(() -> pipeline.dispatchDigest(def)).doesNotThrowAnyException();

            verify(repo, never()).saveIfNotExists(any());
            verify(renderer, never()).render(any(), any(), any());
            verify(dispatcher, never()).dispatch(any(), anyLong(), any());
        }
    }
}
