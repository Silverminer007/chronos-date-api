package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.MessageQueryService;
import de.chronos_live.chronos_date_api.application.UserService;
import de.chronos_live.chronos_date_api.application.events.MessageSentEvent;
import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.Message;
import de.chronos_live.chronos_date_api.domain.User;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.time.format.FormatStyle;
import java.util.Optional;

@ApplicationScoped
public class AppointmentMessageNotificationTemplate implements NotificationTemplate<MessageSentEvent> {
    @Inject
    MessageQueryService messageQueryService;
    @Inject
    UserService userService;
    @Inject
    AppointmentQueryService appointmentQueryService;

    @Override
    public Optional<PushContent> push(MessageSentEvent payload) {
        Appointment appointment = this.appointmentQueryService.getAppointment(payload.appointmentId());
        Optional<User> optionalUser = this.userService.getUser(payload.actingUserId());
        if (optionalUser.isEmpty()) {
            return Optional.empty();
        }
        User user = optionalUser.get();
        Message message = this.messageQueryService.getMessage(payload.messageId());
        String formattedStartTime = appointment.getStartTime().atZone(ZoneId.of("Europe/Berlin"))
                .format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT));

        PushContent pushContent = new PushContent();
        pushContent.setTitle("%s schreibt zu %s am %s".formatted(user.getName(), appointment.getName(), formattedStartTime));
        pushContent.setBody(message.getBody());

        return Optional.of(pushContent);
    }
}
