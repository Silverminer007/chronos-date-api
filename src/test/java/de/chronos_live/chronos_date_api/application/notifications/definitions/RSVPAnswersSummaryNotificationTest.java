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

class RSVPAnswersSummaryNotificationTest {

    private final RSVPAnswersSummaryNotification def = new RSVPAnswersSummaryNotification();

    private Appointment appointment(Set<AppointmentParticipation> participants) {
        var a = new Appointment();
        a.id = 1L;
        a.setStatus(AppointmentStatus.PLANNED);
        a.setStartTime(Instant.now().plusSeconds(3600));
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
    void isApplicable_alwaysTrue() {
        assertThat(def.isApplicable(appointment(Set.of()))).isTrue();
    }

    @Test
    void audience_returnsOnlyResponsibleParticipants() {
        var responsible = participation(10L, UserRole.RESPONSIBLE);
        var member = participation(20L, UserRole.ATTENDANT);
        var guest = participation(30L, UserRole.GUEST);

        var audience = (Iterable<Long>) def.audience().resolve(appointment(Set.of(responsible, member, guest)));

        assertThat(audience).containsExactlyInAnyOrder(10L);
    }

    @Test
    void trigger_isBeforeAppointment_6Days() {
        assertThat(def.trigger())
                .isInstanceOf(TriggerPattern.BeforeAppointment.class);
        assertThat(((TriggerPattern.BeforeAppointment) def.trigger()).offset())
                .isEqualTo(Duration.ofDays(6));
    }
}
