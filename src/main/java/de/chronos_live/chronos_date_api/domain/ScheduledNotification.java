package de.chronos_live.chronos_date_api.domain;

import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import io.quarkus.hibernate.orm.panache.PanacheEntityBase;
import jakarta.persistence.*;
import lombok.*;

import java.time.Instant;
import java.util.UUID;

@EqualsAndHashCode(callSuper = true)
@Data
@Builder
@NoArgsConstructor
@AllArgsConstructor
@Entity
@Table(
        name = "scheduled_notifications",
        indexes = {
                // Der kritische Index: alle PENDING-Abfragen laufen hierüber
                @Index(name = "idx_notif_fire_at_status",
                        columnList = "fire_at, status"),
                // Für cancelPendingByReferenceId()
                @Index(name = "idx_notif_reference_status",
                        columnList = "reference_id, status")
        }
)
public class ScheduledNotification extends PanacheEntityBase {
    @Id
    private UUID id = UUID.randomUUID();

    // Verhindert Duplikate bei wiederholtem scheduleAt()-Aufruf
    @Column(name = "idempotency_key", unique = true, nullable = false)
    private String idempotencyKey;

    // Welcher Termin/welches Entity hat diese Notification ausgelöst
    @Column(name = "reference_id", nullable = false)
    private Long referenceId;

    // Welche Version des Termins war beim Anlegen aktuell (Race-Condition-Schutz)
    @Column(name = "reference_version", nullable = false)
    private Long referenceVersion;

    // Welche NotificationDefinition ist zuständig
    @Column(name = "definition_type", nullable = false)
    @Enumerated(EnumType.STRING)
    private NotificationType definitionType;

    // Wann soll die Notification feuern
    @Column(name = "fire_at", nullable = false)
    private Instant fireAt;

    @Column(name = "status", nullable = false)
    @Enumerated(EnumType.STRING)
    private NotificationStatus status = NotificationStatus.PENDING;

    @Column(name = "created_at", nullable = false)
    private Instant createdAt = Instant.now();

    @Column(name = "sent_at")
    private Instant sentAt;

    @Column(name = "retry_count", nullable = false)
    private int retryCount = 0;

    // Stacktrace oder Fehlermeldung des letzten Fehlversuchs
    @Column(name = "last_error", columnDefinition = "TEXT")
    private String lastError;

    // Wann darf der nächste Retry-Versuch stattfinden
    @Column(name = "next_retry_at")
    private Instant nextRetryAt;
}
