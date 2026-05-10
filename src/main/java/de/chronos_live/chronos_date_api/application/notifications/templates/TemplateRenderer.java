package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import jakarta.enterprise.context.ApplicationScoped;

import java.util.EnumMap;
import java.util.Objects;
import java.util.Set;

@ApplicationScoped
public class TemplateRenderer {

    // Rendert alle Kanäle für einen Payload auf einmal
    public <P> RenderedContent render(NotificationTemplate<P> template,
                                      P payload,
                                      Set<NotificationChannel> channels) {
        EnumMap<NotificationChannel, Object> content = new EnumMap<>(NotificationChannel.class);

        for (NotificationChannel channel : channels) {
            if (Objects.requireNonNull(channel) == NotificationChannel.PUSH) {
                template.push(payload).ifPresent(c -> content.put(NotificationChannel.PUSH, c));
            }
        }

        return new RenderedContent(content);
    }
}
