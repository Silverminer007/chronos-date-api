package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;

import java.util.Set;

// Das Interface, das du für JEDE neue Benachrichtigung genau EINMAL implementierst
public interface NotificationDefinition<P> {

    // Eindeutiger Name für Idempotency Keys und Logging
    NotificationType type();

    // Wann wird ausgelöst?
    TriggerPattern trigger();

    // Wer bekommt die Benachrichtigung?
    AudienceResolver<P> audience();

    // Was steht drin? (typsicher, kein String-Bingo)
    NotificationTemplate<P> template();

    // Über welche Kanäle?
    Set<NotificationChannel> channels();

    P fetchPayload(Long referenceId);
}
