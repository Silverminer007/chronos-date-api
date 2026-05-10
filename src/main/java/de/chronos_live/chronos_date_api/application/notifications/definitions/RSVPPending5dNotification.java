package de.chronos_live.chronos_date_api.application.notifications.definitions;

import java.time.Duration;

public class RSVPPending5dNotification extends RSVPPendingNotification {
    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.BeforeAppointment(Duration.ofDays(5));
    }
}
