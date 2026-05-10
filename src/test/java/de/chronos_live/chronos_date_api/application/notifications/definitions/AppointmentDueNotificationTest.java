package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentParticipation;
import de.chronos_live.chronos_date_api.domain.AppointmentStatus;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;
import de.chronos_live.chronos_date_api.domain.User;
import de.chronos_live.chronos_date_api.domain.UserRole;
import org.junit.jupiter.api.Test;

import java.time.Instant;
import java.util.Set;

import static org.assertj.core.api.Assertions.assertThat;

class AppointmentDueNotificationTest {

    private final AppointmentDueNotification def = new AppointmentDueNotification();

    private Appointment appointment(AppointmentStatus status) {
        var a = new Appointment();
        a.id = 1L;
        a.setStatus(status);
        a.setStartTime(Instant.now().plusSeconds(3600));
        a.setParticipants(Set.of());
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

    @Test
    void isApplicable_true_whenStatusIsPlanned() {
        assertThat(def.isApplicable(appointment(AppointmentStatus.PLANNED))).isTrue();
    }

    @Test
    void isApplicable_true_whenStatusIsNotEnoughAttendees() {
        assertThat(def.isApplicable(appointment(AppointmentStatus.NOT_ENOUGH_ATTENDEES))).isTrue();
    }

    @Test
    void isApplicable_false_forOtherStatus() {
        assertThat(def.isApplicable(appointment(AppointmentStatus.CANCELLED))).isFalse();
    }

    @Test
    void audience_returnsAllParticipants() {
        var a = new Appointment();
        a.id = 1L;
        a.setStatus(AppointmentStatus.PLANNED);
        a.setStartTime(Instant.now().plusSeconds(3600));
        a.setParticipants(Set.of(participation(10L), participation(20L), participation(30L)));

        var audience = (Iterable<Long>) def.audience().resolve(a);

        assertThat(audience).containsExactlyInAnyOrder(10L, 20L, 30L);
    }
}
