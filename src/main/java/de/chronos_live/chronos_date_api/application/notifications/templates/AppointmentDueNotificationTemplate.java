package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;

import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.time.format.FormatStyle;
import java.util.Optional;

@ApplicationScoped
public class AppointmentDueNotificationTemplate implements NotificationTemplate<Appointment> {
    @Inject
    Clock clock;

    public Optional<PushContent> push(Appointment payload) {
        Instant now = Instant.now(clock);
        Duration remainingTime = Duration.between(now, payload.getStartTime());
        String formattedStartTime = payload.getStartTime().atZone(ZoneId.of("Europe/Berlin"))
                .format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM));
        String formattedEndTime = payload.getEndTime().atZone(ZoneId.of("Europe/Berlin"))
                .format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM));
        long attendeeCount = payload.getParticipants().stream()
                .filter(participation ->
                        ParticipationStatus.APPROVED.equals(participation.getStatus()))
                .count();

        PushContent content = new PushContent();

        content.setTitle("%s in %s Minuten".formatted(payload.getName(), remainingTime.toMinutes()));

        StringBuilder body = new StringBuilder();
        body.append(formattedStartTime).append(" bis ").append(formattedEndTime).append("\n");
        if (payload.getVenue() != null) {
            body.append("Ort: ").append(payload.getVenue()).append("\n");
        }
        body.append("Teilnehmer: ").append(attendeeCount);

        content.setBody(body.toString());

        return Optional.of(content);
    }
}
