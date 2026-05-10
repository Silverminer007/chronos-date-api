package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentParticipation;
import de.chronos_live.chronos_date_api.domain.AppointmentStatus;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;
import de.chronos_live.chronos_date_api.domain.User;
import de.chronos_live.chronos_date_api.domain.UserRole;
import org.junit.jupiter.api.Test;

import java.time.Duration;
import java.time.Instant;
import java.util.Set;

import static org.assertj.core.api.Assertions.assertThat;

class RSVPPendingNotificationTest {

    // Concrete anonymous subclass — only trigger() is abstract
    private final RSVPPendingNotification def = new RSVPPendingNotification() {
        @Override
        public TriggerPattern trigger() {
            return new TriggerPattern.BeforeAppointment(Duration.ofDays(1));
        }
    };

    private Appointment appointment(Set<AppointmentParticipation> participants) {
        var a = new Appointment();
        a.id = 1L;
        a.setStatus(AppointmentStatus.PLANNED);
        a.setStartTime(Instant.now().plusSeconds(3600));
        a.setParticipants(participants);
        return a;
    }

    private AppointmentParticipation participation(Long userId, ParticipationStatus status) {
        var p = new AppointmentParticipation();
        var u = new User();
        u.id = userId;
        p.setUser(u);
        p.setRole(UserRole.ATTENDANT);
        p.setStatus(status);
        return p;
    }

    @Test
    void isApplicable_alwaysTrue() {
        assertThat(def.isApplicable(appointment(Set.of()))).isTrue();
    }

    @Test
    void audience_returnsOnlyPendingParticipants() {
        var pending1 = participation(10L, ParticipationStatus.PENDING);
        var pending2 = participation(20L, ParticipationStatus.PENDING);
        var accepted = participation(30L, ParticipationStatus.APPROVED);

        var audience = (Iterable<Long>) def.audience().resolve(appointment(Set.of(pending1, pending2, accepted)));

        assertThat(audience).containsExactlyInAnyOrder(10L, 20L);
    }
}
