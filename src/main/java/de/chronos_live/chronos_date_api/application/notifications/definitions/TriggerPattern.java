package de.chronos_live.chronos_date_api.application.notifications.definitions;

import java.time.DayOfWeek;
import java.time.Duration;
import java.time.LocalTime;

public sealed interface TriggerPattern {

    // "1 Tag vor Termin", "1 Woche vor Termin", etc.
    record BeforeAppointment(Duration offset) implements TriggerPattern {
    }

    // Ausgelöst sobald ein bestimmtes CDI-Event gefeuert wird
    record OnDomainEvent(Class<?> eventClass) implements TriggerPattern {
    }

    // Sammelt über eine Periode und sendet gesammelt
    record PeriodicDigest(DayOfWeek day, LocalTime time) implements TriggerPattern {
    }
}
