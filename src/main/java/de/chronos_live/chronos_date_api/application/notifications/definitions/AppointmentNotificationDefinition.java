package de.chronos_live.chronos_date_api.application.notifications.definitions;

import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentQuerySettings;
import jakarta.inject.Inject;

public abstract class AppointmentNotificationDefinition implements NotificationDefinition<Appointment> {
    @Inject
    AppointmentQueryService appointmentQueryService;

    @Override
    public Appointment fetchPayload(Long referenceId) {
        AppointmentQuerySettings settings = new AppointmentQuerySettings();
        settings.setIncludeMessages(true);
        settings.setIncludeParticipants(true);
        settings.setIncludeGroups(true);
        return this.appointmentQueryService.getAppointment(referenceId, settings);
    }

    public abstract boolean isApplicable(Appointment appointment);
}
