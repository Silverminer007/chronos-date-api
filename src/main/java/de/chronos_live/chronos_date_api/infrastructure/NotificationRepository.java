package de.chronos_live.chronos_date_api.infrastructure;

import de.chronos_live.chronos_date_api.domain.NotificationStatus;
import de.chronos_live.chronos_date_api.domain.ScheduledNotification;
import io.quarkus.hibernate.orm.panache.PanacheRepositoryBase;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import jakarta.persistence.EntityManager;
import jakarta.transaction.Transactional;

import java.time.Duration;
import java.time.Instant;
import java.util.List;
import java.util.UUID;

@ApplicationScoped
public class NotificationRepository
        implements PanacheRepositoryBase<ScheduledNotification, UUID> {

    @Inject
    EntityManager em;

    // ── Anlegen (mit Idempotenz-Schutz) ──────────────────────────────

    @Transactional
    public boolean saveIfNotExists(ScheduledNotification notification) {
        // count statt existsById: kein Flush nötig, DB-round-trip reicht
        boolean exists = count("idempotencyKey", notification.getIdempotencyKey()) > 0;
        if (exists) return false;

        persist(notification);
        return true;
    }

    // ── Atomisches Pickup (Herzstück des Schedulers) ──────────────────
    //
    // SELECT FOR UPDATE SKIP LOCKED verhindert, dass zwei Nodes
    // dieselbe Notification gleichzeitig verarbeiten, ohne Deadlocks.

    @Transactional
    @SuppressWarnings("unchecked")
    public List<ScheduledNotification> pickUpDue(int batchSize) {
        List<ScheduledNotification> due = em.createNativeQuery("""
                        SELECT *
                        FROM   scheduled_notifications
                        WHERE  status = 'PENDING'
                          AND  fire_at <= NOW()
                          AND  (next_retry_at IS NULL OR next_retry_at <= NOW())
                        ORDER  BY fire_at
                        LIMIT  :limit
                        FOR UPDATE SKIP LOCKED
                        """, ScheduledNotification.class)
                .setParameter("limit", batchSize)
                .getResultList();

        // Status-Übergang innerhalb derselben Transaktion → atomisch
        due.forEach(n -> n.setStatus(NotificationStatus.PROCESSING));

        return due;
    }

    // ── Termin verschoben/gelöscht ────────────────────────────────────

    @Transactional
    public int cancelPendingByReferenceId(Long referenceId) {
        // Gibt die Anzahl der gecancelten Notifications zurück (nützlich fürs Logging)
        return (int) update(
                "status = ?1 WHERE referenceId = ?2 AND status = ?3",
                NotificationStatus.CANCELLED, referenceId, NotificationStatus.PENDING
        );
    }

    // ── Statusübergänge nach dem Dispatch ────────────────────────────

    @Transactional
    public void markSent(UUID id) {
        update("status = ?1, sentAt = ?2 WHERE id = ?3",
                NotificationStatus.SENT, Instant.now(), id);
    }

    @Transactional
    public void markSuperseded(UUID id) {
        update("status = ?1 WHERE id = ?2", NotificationStatus.SUPERSEDED, id);
    }

    @Transactional
    public void markFailed(UUID id, String error) {// TODO Das ist eigentlich Business logic und gehört hier nicht rein
        ScheduledNotification n = findById(id);
        n.setRetryCount(n.getRetryCount() + 1);
        n.setLastError(error);

        if (n.getRetryCount() >= 5) {
            n.setStatus(NotificationStatus.FAILED); // terminal, kein weiterer Versuch
        } else {
            n.setStatus(NotificationStatus.PENDING);
            // Exponentielles Backoff: 1min, 2min, 4min, 8min, 16min
            n.setNextRetryAt(Instant.now().plus(
                    Duration.ofMinutes((long) Math.pow(2, n.getRetryCount()))
            ));
        }
    }

    // ── Monitoring ────────────────────────────────────────────────────

    // PROCESSING-Notifications die zu lange hängen (Node abgestürzt?)
    public List<ScheduledNotification> findStuck(Duration threshold) {
        Instant stuckBefore = Instant.now().minus(threshold);
        return list("status = ?1 AND createdAt < ?2", NotificationStatus.PROCESSING, stuckBefore);
    }

    public long countByStatus(NotificationStatus status) {
        return count("status", status);
    }
}
