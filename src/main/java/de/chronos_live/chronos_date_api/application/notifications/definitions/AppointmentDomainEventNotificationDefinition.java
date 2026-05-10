package de.chronos_live.chronos_date_api.application.notifications.definitions;


import de.chronos_live.chronos_date_api.application.AppointmentQueryService;
import de.chronos_live.chronos_date_api.application.events.AppointmentEvent;
import de.chronos_live.chronos_date_api.domain.Appointment;
import de.chronos_live.chronos_date_api.domain.AppointmentQuerySettings;
import jakarta.inject.Inject;

public abstract class AppointmentDomainEventNotificationDefinition<A extends AppointmentEvent> implements NotificationDefinition<A> {
    @Inject
    AppointmentQueryService appointmentQueryService;

    public abstract boolean isApplicable(Long appointmentId);

    public Appointment getAppointment(Long appointmentId) {
        AppointmentQuerySettings settings = new AppointmentQuerySettings();
        settings.setIncludeMessages(true);
        settings.setIncludeParticipants(true);
        settings.setIncludeGroups(true);
        return this.appointmentQueryService.getAppointment(appointmentId, settings);
    }
}
