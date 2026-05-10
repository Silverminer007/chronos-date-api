package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.UserService;
import de.chronos_live.chronos_date_api.application.events.AppointmentParticipationStatusChangedEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;
import de.chronos_live.chronos_date_api.domain.User;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.time.format.FormatStyle;
import java.util.Optional;

@ApplicationScoped
public class RSVPAnsweredNotificationTemplate implements NotificationTemplate<AppointmentParticipationStatusChangedEvent> {
    @Inject
    AppointmentQueryService appointmentQueryService;
    @Inject
    UserService userService;

    @Override
    public Optional<PushContent> push(AppointmentParticipationStatusChangedEvent payload) {
        boolean approved = ParticipationStatus.APPROVED.equals(payload.newParticipationStatus());
        String newStatusText = approved ? "Zugesagt" : "Abgesagt";
        Appointment appointment = this.appointmentQueryService.getAppointment(payload.appointmentId());
                Optional<User> optionalUser = this.userService.getUser(payload.actingUserId());
        if (optionalUser.isEmpty()) {
            return Optional.empty();
        }
        User user = optionalUser.get();
        String startTimeFormatted = appointment.getStartTime().atZone(ZoneId.of("Europe/Berlin"))
                .format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT));

        PushContent pushContent = new PushContent();

        pushContent.setTitle("%s: %s".formatted(newStatusText, appointment.getName()));
        pushContent.setBody("%s hat zu %s am %s %s".formatted(user.getName(), appointment.getName(), startTimeFormatted, newStatusText));

        return Optional.of(pushContent);
    }
}
