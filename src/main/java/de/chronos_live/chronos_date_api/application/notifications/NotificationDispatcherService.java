package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.channels.ChannelDispatcher;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.templates.RenderedContent;
import de.chronos_live.chronos_date_api.application.notifications.templates.TemplateRenderer;
import de.chronos_live.chronos_date_api.domain.ScheduledNotification;
import de.chronos_live.chronos_date_api.infrastructure.NotificationRepository;
import de.chronos_live.chronos_date_api.domain.Versioned;
import io.quarkus.scheduler.Scheduled;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import jakarta.transaction.Transactional;
import org.jboss.logging.Logger;

import java.util.Objects;

@ApplicationScoped
public class NotificationDispatcherService {
    private static final Logger LOGGER = Logger.getLogger(NotificationDispatcherService.class);

    @Inject
    NotificationRepository notificationRepo;
    @Inject
    NotificationDefinitionRegistry registry; // alle Definitions per CDI
    @Inject
    TemplateRenderer renderer;
    @Inject
    ChannelDispatcher channelDispatcher;

    @Scheduled(every = "30s")
    @Transactional
    void dispatchDue() {
        notificationRepo.pickUpDue(50).forEach(this::process);
    }

    private void process(ScheduledNotification notification) {
        try {
            NotificationDefinition<Object> def =
                    registry.getByType(notification.getDefinitionType());

            // 1. Frischen Payload laden
            Object payload = def.fetchPayload(notification.getReferenceId());

            // 2. Version prüfen (Race-Condition-Schutz)
            if (isOutdated(payload, notification.getReferenceVersion())) {
                notificationRepo.markSuperseded(notification.getId());
                return;
            }

            // 3. Zielgruppe auflösen
            Iterable<Long> recipients = def.audience().resolve(payload);

            // 4. Template rendern
            RenderedContent content = renderer.render(
                    def.template(), payload, def.channels()
            );

            // 5. Pro Empfänger versenden
            recipients.forEach(userId ->
                    channelDispatcher.dispatch(userId, content)
            );

            notificationRepo.markSent(notification.getId());
        } catch (Exception e) {
            LOGGER.errorf(e, "Dispatch failed for notification %s", notification.getId());
            notificationRepo.markFailed(notification.getId(), e.getMessage());
        }
    }

    private boolean isOutdated(Object payload, Long storedVersion) {
        if (payload instanceof Versioned v) {
            return !Objects.equals(v.getVersion(), storedVersion);
        }
        return false;
    }
}
