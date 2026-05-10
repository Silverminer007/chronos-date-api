package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import de.chronos_live.chronos_date_api.application.notifications.definitions.TriggerPattern;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.inject.Instance;
import jakarta.inject.Inject;
import org.jboss.logging.Logger;

import java.util.*;

@ApplicationScoped
public class NotificationDefinitionRegistry {

    private static final Logger LOG = Logger.getLogger(NotificationDefinitionRegistry.class);

    // Unmodifiable nach dem Startup – danach nur noch lesend zugegriffen
    private final Map<NotificationType, NotificationDefinition<?>> byType;

    // CDI liefert alle Beans die NotificationDefinition implementieren automatisch
    @Inject
    public NotificationDefinitionRegistry(Instance<NotificationDefinition<?>> definitions) {
        this.byType = buildAndValidate(definitions);
    }

    // ── Lookup ────────────────────────────────────────────────────────

    // Unchecked cast ist hier sicher: die Definition<P> wurde mit genau diesem
    // NotificationType registriert und fetchPayload() gibt immer P zurück.
    // Der Aufrufer (Dispatcher) benutzt def.fetchPayload() → das generische P
    // bleibt intern konsistent.
    @SuppressWarnings("unchecked")
    public <P> NotificationDefinition<P> getByType(NotificationType type) {
        var def = byType.get(type);
        if (def == null) {
            throw new NoSuchElementException(
                    "Keine NotificationDefinition für Typ: " + type
                            + " – wurde die Klasse mit @ApplicationScoped annotiert?"
            );
        }
        return (NotificationDefinition<P>) def;
    }

    // Alle Definitionen – für den Orchestrator (filter nach TriggerPattern)
    public Collection<NotificationDefinition<?>> all() {
        return byType.values();
    }

    // Convenience: direkt nach TriggerPattern-Typ filtern
    public <T extends TriggerPattern> List<NotificationDefinition<?>> allByTrigger(
            Class<T> triggerType) {
        return byType.values().stream()
                .filter(def -> triggerType.isInstance(def.trigger()))
                .toList();
    }

    // ── Startup-Aufbau ────────────────────────────────────────────────

    private Map<NotificationType, NotificationDefinition<?>> buildAndValidate(
            Instance<NotificationDefinition<?>> definitions) {

        var map = new EnumMap<NotificationType, NotificationDefinition<?>>(NotificationType.class);

        definitions.forEach(def -> {
            var duplicate = map.put(def.type(), def);
            if (duplicate != null) {
                // Fail-fast: zwei Klassen für denselben Typ ist immer ein Programmierfehler
                throw new IllegalStateException(
                        "Doppelte NotificationDefinition für Typ %s: %s und %s"
                                .formatted(
                                        def.type(),
                                        duplicate.getClass().getSimpleName(),
                                        def.getClass().getSimpleName()
                                )
                );
            }
            LOG.debugf("Registriert: %s → %s",
                    def.type(), def.getClass().getSimpleName());
        });

        // Prüfen ob alle NotificationType-Enum-Werte abgedeckt sind
        var missing = Arrays.stream(NotificationType.values())
                .filter(type -> !map.containsKey(type))
                .toList();

        if (!missing.isEmpty()) {
            throw new IllegalStateException(
                    "Keine NotificationDefinition gefunden für: " + missing
                            + " – @ApplicationScoped vergessen?"
            );
        }

        LOG.infof("NotificationDefinitionRegistry bereit: %d Definitionen", map.size());
        return Collections.unmodifiableMap(map);
    }
}
