package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;

import java.util.Map;
import java.util.Optional;

public record RenderedContent(
        Map<NotificationChannel, Object> contentByChannel
) {
    public Optional<PushContent> push() {
        return Optional.ofNullable((PushContent) contentByChannel.get(NotificationChannel.PUSH));
    }
}
