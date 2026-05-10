package de.chronos_live.chronos_date_api.infrastructure;

import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import de.chronos_live.chronos_date_api.domain.NotificationStatus;
import de.chronos_live.chronos_date_api.domain.ScheduledNotification;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Spy;
import org.mockito.junit.jupiter.MockitoExtension;

import java.time.Duration;
import java.time.Instant;
import java.util.UUID;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.doReturn;

@ExtendWith(MockitoExtension.class)
class NotificationRepositoryTest {

    @Spy
    NotificationRepository repo;

    private ScheduledNotification notificationWithRetryCount(int retryCount) {
        ScheduledNotification n = ScheduledNotification.builder()
                .idempotencyKey("key")
                .referenceId(1L)
                .referenceVersion(1L)
                .definitionType(NotificationType.APPOINTMENT_DUE)
                .fireAt(Instant.now())
                .build();
        n.setRetryCount(retryCount);
        return n;
    }

    private void stubFindById(UUID id, ScheduledNotification notification) {
        doReturn(notification).when(repo).findById(id);
    }

    @Test
    void markFailed_firstAttempt_setsPendingAndSchedulesRetry() {
        UUID id = UUID.randomUUID();
        ScheduledNotification n = notificationWithRetryCount(0);
        stubFindById(id, n);

        repo.markFailed(id, "error");

        assertThat(n.getRetryCount()).isEqualTo(1);
        assertThat(n.getStatus()).isEqualTo(NotificationStatus.PENDING);
        // 2^1 = 2 minutes backoff
        assertThat(n.getNextRetryAt())
                .isAfter(Instant.now().minus(Duration.ofSeconds(5)))
                .isBefore(Instant.now().plus(Duration.ofMinutes(3)));
    }

    @Test
    void markFailed_secondAttempt_exponentialBackoff() {
        UUID id = UUID.randomUUID();
        ScheduledNotification n = notificationWithRetryCount(1);
        stubFindById(id, n);

        repo.markFailed(id, "error");

        assertThat(n.getRetryCount()).isEqualTo(2);
        assertThat(n.getStatus()).isEqualTo(NotificationStatus.PENDING);
        // 2^2 = 4 minutes backoff
        assertThat(n.getNextRetryAt())
                .isAfter(Instant.now().plus(Duration.ofMinutes(3)))
                .isBefore(Instant.now().plus(Duration.ofMinutes(5)));
    }

    @Test
    void markFailed_thirdAttempt_exponentialBackoff() {
        UUID id = UUID.randomUUID();
        ScheduledNotification n = notificationWithRetryCount(2);
        stubFindById(id, n);

        repo.markFailed(id, "error");

        assertThat(n.getRetryCount()).isEqualTo(3);
        assertThat(n.getStatus()).isEqualTo(NotificationStatus.PENDING);
        // 2^3 = 8 minutes backoff
        assertThat(n.getNextRetryAt())
                .isAfter(Instant.now().plus(Duration.ofMinutes(7)))
                .isBefore(Instant.now().plus(Duration.ofMinutes(9)));
    }

    @Test
    void markFailed_fifthAttempt_setsTerminalFailed() {
        UUID id = UUID.randomUUID();
        ScheduledNotification n = notificationWithRetryCount(4);
        stubFindById(id, n);

        repo.markFailed(id, "final error");

        assertThat(n.getRetryCount()).isEqualTo(5);
        assertThat(n.getStatus()).isEqualTo(NotificationStatus.FAILED);
        assertThat(n.getNextRetryAt()).isNull();
    }

    @Test
    void markFailed_storesLastError() {
        UUID id = UUID.randomUUID();
        ScheduledNotification n = notificationWithRetryCount(0);
        stubFindById(id, n);

        repo.markFailed(id, "something went wrong");

        assertThat(n.getLastError()).isEqualTo("something went wrong");
    }
}
