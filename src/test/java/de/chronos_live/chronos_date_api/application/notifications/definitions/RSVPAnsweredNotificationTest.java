package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentParticipation;
import de.chronos_live.chronos_date_api.domain.AppointmentStatus;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;
import de.chronos_live.chronos_date_api.domain.User;
import de.chronos_live.chronos_date_api.domain.UserRole;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.time.Clock;
import java.time.Instant;
import java.util.Set;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class RSVPAnsweredNotificationTest {

    @Mock Clock clock;
    @InjectMocks RSVPAnsweredNotification def;

    private static final Instant NOW = Instant.parse("2025-06-01T10:00:00Z");

    private Appointment appointment(Instant startTime, Set<AppointmentParticipation> participants) {
        var a = new Appointment();
        a.id = 1L;
        a.setStatus(AppointmentStatus.PLANNED);
        a.setStartTime(startTime);
        a.setParticipants(participants);
        return a;
    }

    private AppointmentParticipation participation(Long userId, UserRole role) {
        var p = new AppointmentParticipation();
        var u = new User();
        u.id = userId;
        p.setUser(u);
        p.setRole(role);
        p.setStatus(ParticipationStatus.APPROVED);
        return p;
    }

    @Test
    void isApplicable_true_whenStartTimeIsInFuture() {
        when(clock.instant()).thenReturn(NOW);
        var a = appointment(NOW.plusSeconds(3600), Set.of());
        assertThat(def.isApplicable(a)).isTrue();
    }

    @Test
    void isApplicable_false_whenStartTimeIsInPast() {
        when(clock.instant()).thenReturn(NOW);
        var a = appointment(NOW.minusSeconds(3600), Set.of());
        assertThat(def.isApplicable(a)).isFalse();
    }

    @Test
    void isApplicable_true_whenStartTimeIsExactlyNow() {
        when(clock.instant()).thenReturn(NOW);
        // startTime == now → not isBefore(now) → true
        var a = appointment(NOW, Set.of());
        assertThat(def.isApplicable(a)).isTrue();
    }

    @Test
    void audience_returnsOnlyResponsibleParticipants() {
        var responsible1 = participation(10L, UserRole.RESPONSIBLE);
        var responsible2 = participation(20L, UserRole.RESPONSIBLE);
        var member = participation(30L, UserRole.ATTENDANT);
        var a = appointment(NOW.plusSeconds(3600), Set.of(responsible1, responsible2, member));

        var audience = (Iterable<Long>) def.audience().resolve(a);

        assertThat(audience).containsExactlyInAnyOrder(10L, 20L);
    }
}
