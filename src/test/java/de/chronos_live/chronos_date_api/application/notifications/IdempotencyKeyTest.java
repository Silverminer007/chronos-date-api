package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import org.junit.jupiter.api.Test;

import java.time.Instant;

import static org.assertj.core.api.Assertions.assertThat;

class IdempotencyKeyTest {

    private static final NotificationType TYPE_A = NotificationType.APPOINTMENT_DUE;
    private static final NotificationType TYPE_B = NotificationType.RSVP_ANSWERED;

    @Test
    void format_isTypeColonRefIdColonEpochSecond() {
        IdempotencyKey key = IdempotencyKey.of(TYPE_A, 42L, Instant.ofEpochSecond(1000));
        assertThat(key.value()).isEqualTo("APPOINTMENT_DUE:42:1000");
    }

    @Test
    void sameInputs_produceIdenticalKey() {
        IdempotencyKey k1 = IdempotencyKey.of(TYPE_A, 42L, Instant.ofEpochSecond(1000));
        IdempotencyKey k2 = IdempotencyKey.of(TYPE_A, 42L, Instant.ofEpochSecond(1000));
        assertThat(k1.value()).isEqualTo(k2.value());
    }

    @Test
    void differentType_producesDifferentKey() {
        IdempotencyKey k1 = IdempotencyKey.of(TYPE_A, 42L, Instant.ofEpochSecond(1000));
        IdempotencyKey k2 = IdempotencyKey.of(TYPE_B, 42L, Instant.ofEpochSecond(1000));
        assertThat(k1.value()).isNotEqualTo(k2.value());
    }

    @Test
    void differentReferenceId_producesDifferentKey() {
        IdempotencyKey k1 = IdempotencyKey.of(TYPE_A, 1L, Instant.ofEpochSecond(1000));
        IdempotencyKey k2 = IdempotencyKey.of(TYPE_A, 2L, Instant.ofEpochSecond(1000));
        assertThat(k1.value()).isNotEqualTo(k2.value());
    }

    @Test
    void differentFireAt_producesDifferentKey() {
        IdempotencyKey k1 = IdempotencyKey.of(TYPE_A, 42L, Instant.ofEpochSecond(100));
        IdempotencyKey k2 = IdempotencyKey.of(TYPE_A, 42L, Instant.ofEpochSecond(200));
        assertThat(k1.value()).isNotEqualTo(k2.value());
    }
}
