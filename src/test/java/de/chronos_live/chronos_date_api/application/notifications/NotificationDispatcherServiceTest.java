package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.channels.ChannelDispatcher;
import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.definitions.AudienceResolver;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import de.chronos_live.chronos_date_api.application.notifications.templates.RenderedContent;
import de.chronos_live.chronos_date_api.application.notifications.templates.TemplateRenderer;
import de.chronos_live.chronos_date_api.domain.ScheduledNotification;
import de.chronos_live.chronos_date_api.domain.Versioned;
import de.chronos_live.chronos_date_api.infrastructure.NotificationRepository;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.time.Instant;
import java.util.EnumMap;
import java.util.List;
import java.util.Set;

import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyLong;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.doThrow;
import static org.mockito.Mockito.lenient;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class NotificationDispatcherServiceTest {

    @Mock NotificationRepository notificationRepo;
    @Mock NotificationDefinitionRegistry registry;
    @Mock TemplateRenderer renderer;
    @Mock ChannelDispatcher channelDispatcher;

    @InjectMocks
    NotificationDispatcherService service;

    private static final Long REF_ID = 1L;

    private ScheduledNotification notification(Long referenceVersion) {
        return ScheduledNotification.builder()
                .idempotencyKey("key")
                .referenceId(REF_ID)
                .referenceVersion(referenceVersion)
                .definitionType(NotificationType.APPOINTMENT_DUE)
                .fireAt(Instant.now())
                .build();
    }

    private RenderedContent emptyContent() {
        return new RenderedContent(new EnumMap<>(NotificationChannel.class));
    }

    @SuppressWarnings("unchecked")
    private NotificationDefinition<Object> defWith(Object payload, List<Long> audience) {
        var def = mock(NotificationDefinition.class);
        when(def.fetchPayload(REF_ID)).thenReturn(payload);
        // These stubs are unused when version mismatches (early return) — lenient to allow that path
        lenient().when(def.audience()).thenReturn((AudienceResolver<Object>) p -> audience);
        lenient().when(def.channels()).thenReturn(Set.of());
        lenient().when(renderer.render(any(), any(), any())).thenReturn(emptyContent());
        return def;
    }

    // payload that implements Versioned
    private static class VersionedPayload implements Versioned {
        private final Long version;

        VersionedPayload(Long version) {
            this.version = version;
        }

        @Override
        public Long getVersion() {
            return version;
        }
    }

    // ── process / dispatchDue ─────────────────────────────────────────

    @Test
    void successPath_matchingVersion_dispatches_marksSent() {
        var notif = notification(1L);
        var payload = new VersionedPayload(1L); // same version → not outdated
        var def = defWith(payload, List.of(100L));
        when(registry.getByType(NotificationType.APPOINTMENT_DUE)).thenReturn(def);
        when(notificationRepo.pickUpDue(50)).thenReturn(List.of(notif));

        service.dispatchDue();

        verify(channelDispatcher).dispatch(eq(100L), any());
        verify(notificationRepo).markSent(notif.getId());
    }

    @Test
    void versionMismatch_marksSuperseded_doesNotDispatch() {
        var notif = notification(1L);
        var payload = new VersionedPayload(2L); // different version → outdated
        var def = defWith(payload, List.of(100L));
        when(registry.getByType(NotificationType.APPOINTMENT_DUE)).thenReturn(def);
        when(notificationRepo.pickUpDue(50)).thenReturn(List.of(notif));

        service.dispatchDue();

        verify(notificationRepo).markSuperseded(notif.getId());
        verify(channelDispatcher, never()).dispatch(anyLong(), any());
        verify(notificationRepo, never()).markSent(any());
    }

    @Test
    void nonVersionedPayload_alwaysDispatches() {
        var notif = notification(1L);
        // plain Object — does not implement Versioned → isOutdated = false
        var def = defWith("plainPayload", List.of(100L));
        when(registry.getByType(NotificationType.APPOINTMENT_DUE)).thenReturn(def);
        when(notificationRepo.pickUpDue(50)).thenReturn(List.of(notif));

        service.dispatchDue();

        verify(channelDispatcher).dispatch(eq(100L), any());
        verify(notificationRepo).markSent(notif.getId());
        verify(notificationRepo, never()).markSuperseded(any());
    }

    @Test
    @SuppressWarnings("unchecked")
    void exceptionDuringDispatch_callsMarkFailed() {
        var notif = notification(1L);
        var def = mock(NotificationDefinition.class);
        when(def.fetchPayload(REF_ID)).thenReturn("payload");
        when(def.audience()).thenReturn((AudienceResolver) p -> List.of(100L));
        when(def.channels()).thenReturn(Set.of());
        when(renderer.render(any(), any(), any())).thenReturn(emptyContent());
        doThrow(new RuntimeException("push failed")).when(channelDispatcher).dispatch(anyLong(), any());
        when(registry.getByType(NotificationType.APPOINTMENT_DUE)).thenReturn(def);
        when(notificationRepo.pickUpDue(50)).thenReturn(List.of(notif));

        service.dispatchDue();

        verify(notificationRepo).markFailed(eq(notif.getId()), eq("push failed"));
        verify(notificationRepo, never()).markSent(any());
    }

    @Test
    @SuppressWarnings("unchecked")
    void exceptionDuringFetchPayload_callsMarkFailed() {
        var notif = notification(1L);
        var def = mock(NotificationDefinition.class);
        when(def.fetchPayload(REF_ID)).thenThrow(new RuntimeException("DB error"));
        when(registry.getByType(NotificationType.APPOINTMENT_DUE)).thenReturn(def);
        when(notificationRepo.pickUpDue(50)).thenReturn(List.of(notif));

        service.dispatchDue();

        verify(notificationRepo).markFailed(eq(notif.getId()), eq("DB error"));
        verify(channelDispatcher, never()).dispatch(anyLong(), any());
    }

    @Test
    void dispatchDue_processesBatchOf50() {
        when(notificationRepo.pickUpDue(50)).thenReturn(List.of());

        service.dispatchDue();

        verify(notificationRepo).pickUpDue(50);
    }
}
