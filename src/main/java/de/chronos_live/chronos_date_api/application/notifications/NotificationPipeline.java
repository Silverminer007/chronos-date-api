package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.events.CDIEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.ChannelDispatcher;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.templates.TemplateRenderer;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.ScheduledNotification;
import de.chronos_live.chronos_date_api.infrastructure.NotificationRepository;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import org.jboss.logging.Logger;

import java.time.Instant;

@ApplicationScoped
public class NotificationPipeline {
    private static final Logger LOGGER = Logger.getLogger(NotificationPipeline.class);

    @Inject
    NotificationRepository repo;
    @Inject
    TemplateRenderer renderer;
    @Inject
    ChannelDispatcher dispatcher;

    public void scheduleAt(NotificationDefinition<Appointment> def, Appointment appointmentPayload, Instant fireAt) {
        // Idempotency Key: Typ + Payload-ID + Zeitpunkt
        String key = IdempotencyKey.of(def.type(), appointmentPayload.id, fireAt).value();

        repo.saveIfNotExists(ScheduledNotification.builder()
                .idempotencyKey(key)
                .referenceId(appointmentPayload.id)
                .referenceVersion(appointmentPayload.getVersion())
                .definitionType(def.type())
                .fireAt(fireAt)
                .build());
    }

    public <P extends CDIEvent> void dispatchNow(NotificationDefinition<P> def, P payload) {
        var audiences = def.audience().resolve(payload);
        var content = renderer.render(def.template(), payload, def.channels());

        audiences.forEach(userId ->
                def.channels().forEach(channel ->
                        dispatcher.dispatch(channel, userId, content)
                )
        );
    }

    public <P> void dispatchDigest(NotificationDefinition<P> def) {
       /* var payload = digestCollector.collectSince(Duration.ofDays(7));
        var audiences = def.audience().resolve((P) payload);
        var content = renderer.render(def.template(), (P) payload, def.channels());

        audiences.forEach(userId ->
                def.channels().forEach(channel ->
                        dispatcher.dispatch(channel, userId, content)
                )
        );*/
    }
}
