package de.chronos_live.chronos_date_api.application.notifications.templates;


import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.UserService;
import de.chronos_live.chronos_date_api.application.events.AppointmentCancelledEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.User;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

import java.time.Clock;
import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.util.Optional;

@ApplicationScoped
public class AppointmentCancelledNotificationTemplate implements NotificationTemplate<AppointmentCancelledEvent> {
    @Inject
    Clock clock;

    @Inject
    UserService userService;

    @Inject
    AppointmentQueryService appointmentQueryService;

    @Override
    public Optional<PushContent> push(AppointmentCancelledEvent payload) {
        Instant now = Instant.now(clock);
        Appointment appointment = this.appointmentQueryService.getAppointment(payload.appointmentId());
        Optional<User> optionalUser = this.userService.getUser(payload.actingUserId());
        if (optionalUser.isEmpty()) {
            return Optional.empty();
        }
        User user = optionalUser.get();
        String formattedCurrentTime = now.atZone(ZoneId.of("Europe/Berlin"))
                .format(DateTimeFormatter.ofLocalizedTime(java.time.format.FormatStyle.SHORT));

        PushContent pushContent = new PushContent();
        pushContent.setTitle("%s FINDET NICHT STATT".formatted(appointment.getName()));
        pushContent.setBody("%s hat %s abgesagt (%s)".formatted(user.getName(), appointment.getName(), formattedCurrentTime));

        return Optional.of(pushContent);
    }
}
