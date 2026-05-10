package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;

import java.time.Instant;

public record IdempotencyKey(String value) {
    public static IdempotencyKey of(NotificationType type,
                                    Long referenceId,
                                    Instant fireAt) {
        return new IdempotencyKey(
                type.name() + ":" + referenceId + ":" + fireAt.getEpochSecond()
        );
    }
}
