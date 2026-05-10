package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;

import java.util.Optional;

public interface NotificationTemplate<P> {
    default Optional<PushContent> push(P payload) {
        return Optional.empty();
    }
}
