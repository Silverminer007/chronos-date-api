package de.chronos_live.chronos_date_api.application.notifications.definitions;

public interface AudienceResolver<P> {
    /**
     *
     * @param parameter The type depends on the NotificationDefinition. Can either be an Appointment or a Group or something else
     * @return an Iterable of user ids
     */
    Iterable<Long> resolve(P parameter);
}
