package de.chronos_live.chronos_date_api.domain;

public enum NotificationStatus {
    PENDING,      // wartet auf Ausführung
    PROCESSING,   // gerade vom Scheduler gepickt
    SENT,         // erfolgreich versendet (terminal)
    CANCELLED,    // Termin verschoben/gelöscht (terminal)
    SUPERSEDED,   // Version veraltet beim Dispatch (terminal)
    FAILED        // max. Retries überschritten (terminal)
}
