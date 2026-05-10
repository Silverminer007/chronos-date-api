package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.domain.Appointment;

import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.time.format.FormatStyle;
import java.util.Optional;

public class RSVPPendingNotificationTemplate implements NotificationTemplate<Appointment> {
    @Override
    public Optional<PushContent> push(Appointment appointment) {
        String formattedStartTime = appointment.getStartTime().atZone(ZoneId.of("Europe/Berlin"))
                .format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM));

        PushContent content = new PushContent();
        content.setTitle("Deine Rückmeldung fehlt noch");
        content.setBody("Bist du bei %s am %s?".formatted(appointment.getName(), formattedStartTime));

        // TODO Add Actions
        return Optional.of(content);
    }

}
