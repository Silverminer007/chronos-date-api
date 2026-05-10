package de.chronos_live.chronos_date_api.application.notifications.definitions;

import java.time.Duration;

public class RSVPPending2wNotification extends RSVPPendingNotification {
    @Override
    public TriggerPattern trigger() {
        return new TriggerPattern.BeforeAppointment(Duration.ofDays(2 * 7));
    }
}
