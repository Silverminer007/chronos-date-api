package de.chronos_live.chronos_date_api.application.notifications.templates;

import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentParticipation;
import de.chronos_live.chronos_date_api.domain.ParticipationStatus;
import jakarta.enterprise.context.ApplicationScoped;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;

@ApplicationScoped
public class RSVPAnswersSummaryNotificationTemplate implements NotificationTemplate<Appointment> {

    @Override
    public Optional<PushContent> push(Appointment appointment) {
        List<String> approved = new ArrayList<>();
        List<String> rejected = new ArrayList<>();
        List<String> pending = new ArrayList<>();
        for (AppointmentParticipation participation : appointment.getParticipants()) {
            if (ParticipationStatus.APPROVED.equals(participation.getStatus())) {
                approved.add(participation.getUser().getName());
            } else if (ParticipationStatus.REJECTED.equals(participation.getStatus())) {
                rejected.add(participation.getUser().getName());
            } else {
                pending.add(participation.getUser().getName());
            }
        }

        PushContent pushContent = new PushContent();
        pushContent.setTitle("Zwischenstand der Rückmeldungen zu %s".formatted(appointment.getName()));

        StringBuilder sb = new StringBuilder();
        sb.append(approved.size()).append(" Zusagen, ")
                .append(rejected.size()).append(" Absagen, ")
                .append(pending.size()).append(" Offen\n");
        if (approved.isEmpty()) {
            sb.append("Keine Zusagen\n");
        } else {
            sb.append("Zusagen: \n").append(String.join("\n- ", approved)).append("\n");
        }
        if (rejected.isEmpty()) {
            sb.append("Keine Absagen\n");
        } else {
            sb.append("Absagen: \n").append(String.join("\n- ", rejected)).append("\n");
        }
        if (!pending.isEmpty()) {
            sb.append("Offen: ").append(String.join("\n- ", pending)).append("\n");
        }

        pushContent.setBody(sb.toString());

        return Optional.of(pushContent);
    }
}
