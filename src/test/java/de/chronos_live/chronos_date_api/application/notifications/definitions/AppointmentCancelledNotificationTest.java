package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.events.AppointmentCancelledEvent;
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
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class AppointmentCancelledNotificationTest {

    @Mock AppointmentQueryService appointmentQueryService;
    @Mock Clock clock;

    @InjectMocks
    AppointmentCancelledNotification def;

    private static final Instant NOW = Instant.parse("2025-06-01T10:00:00Z");

    private Appointment appointment(Instant startTime, Set<AppointmentParticipation> participants) {
        var a = new Appointment();
        a.id = 1L;
        a.setStatus(AppointmentStatus.PLANNED);
        a.setStartTime(startTime);
        a.setParticipants(participants);
        return a;
    }

    private AppointmentParticipation participation(Long userId) {
        var p = new AppointmentParticipation();
        var u = new User();
        u.id = userId;
        p.setUser(u);
        p.setRole(UserRole.ATTENDANT);
        p.setStatus(ParticipationStatus.APPROVED);
        return p;
    }

    // ── isApplicable ──────────────────────────────────────────────────

    @Test
    void isApplicable_false_whenAppointmentIsNull() {
        when(clock.instant()).thenReturn(NOW);
        when(appointmentQueryService.getAppointment(eq(1L), any())).thenReturn(null);

        assertThat(def.isApplicable(1L)).isFalse();
    }

    @Test
    void isApplicable_true_whenNowIsAfterStartTime() {
        when(clock.instant()).thenReturn(NOW);
        // startTime in past → now.isAfter(startTime) = true
        var apt = appointment(NOW.minusSeconds(3600), Set.of());
        when(appointmentQueryService.getAppointment(eq(1L), any())).thenReturn(apt);

        assertThat(def.isApplicable(1L)).isTrue();
    }

    @Test
    void isApplicable_false_whenNowIsBeforeStartTime() {
        when(clock.instant()).thenReturn(NOW);
        // startTime in future → now.isAfter(startTime) = false
        var apt = appointment(NOW.plusSeconds(3600), Set.of());
        when(appointmentQueryService.getAppointment(eq(1L), any())).thenReturn(apt);

        assertThat(def.isApplicable(1L)).isFalse();
    }

    // ── audience ──────────────────────────────────────────────────────

    @Test
    void audience_excludesActingUser() {
        Long actingUserId = 100L;
        var apt = appointment(NOW.minusSeconds(3600),
                Set.of(participation(100L), participation(200L), participation(300L)));
        when(appointmentQueryService.getAppointment(eq(1L), any())).thenReturn(apt);

        var event = new AppointmentCancelledEvent(1L, actingUserId);
        var audience = (Iterable<Long>) def.audience().resolve(event);

        assertThat(audience).containsExactlyInAnyOrder(200L, 300L);
    }

    @Test
    void audience_includesAll_whenActingUserNotAParticipant() {
        Long actingUserId = 999L; // not in participants
        var apt = appointment(NOW.minusSeconds(3600),
                Set.of(participation(100L), participation(200L)));
        when(appointmentQueryService.getAppointment(eq(1L), any())).thenReturn(apt);

        var event = new AppointmentCancelledEvent(1L, actingUserId);
        var audience = (Iterable<Long>) def.audience().resolve(event);

        assertThat(audience).containsExactlyInAnyOrder(100L, 200L);
    }
}
