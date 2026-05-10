package de.chronos_live.chronos_date_api.application.notifications.channels;

import de.chronos_live.chronos_date_api.application.notifications.templates.RenderedContent;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

@ApplicationScoped
public class ChannelDispatcher {

    @Inject
    WebPushService webPushService;

    public void dispatch(long userId, RenderedContent content) {
        content.push().ifPresent(c -> webPushService.send(userId, c));
    }

    public void dispatch(NotificationChannel channel, long userId, RenderedContent content) {
        if (channel == NotificationChannel.PUSH) {
            content.push().ifPresent(c -> webPushService.send(userId, c));
        }
    }
}
