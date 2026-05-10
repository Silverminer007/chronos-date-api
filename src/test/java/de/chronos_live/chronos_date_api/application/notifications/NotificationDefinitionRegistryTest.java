package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationDefinition;
import de.chronos_live.chronos_date_api.application.notifications.definitions.NotificationType;
import de.chronos_live.chronos_date_api.application.notifications.definitions.TriggerPattern;
import jakarta.enterprise.inject.Instance;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.time.Duration;
import java.util.function.Consumer;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatCode;
import static org.assertj.core.api.Assertions.assertThatThrownBy;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.doAnswer;
import static org.mockito.Mockito.lenient;
import static org.mockito.Mockito.mock;

@ExtendWith(MockitoExtension.class)
class NotificationDefinitionRegistryTest {

    @SuppressWarnings("unchecked")
    @Mock
    Instance<NotificationDefinition<?>> mockInstance;

    @SuppressWarnings("unchecked")
    private NotificationDefinition<?> mockDef(NotificationType type, TriggerPattern trigger) {
        NotificationDefinition<?> def = mock(NotificationDefinition.class);
        // Both stubs are lenient: some tests only use a subset of the created defs
        lenient().when(def.type()).thenReturn(type);
        lenient().when(def.trigger()).thenReturn(trigger);
        return def;
    }

    private NotificationDefinitionRegistry buildRegistry(NotificationDefinition<?>... defs) {
        doAnswer(inv -> {
            Consumer<NotificationDefinition<?>> c = inv.getArgument(0);
            for (NotificationDefinition<?> def : defs) {
                c.accept(def);
            }
            return null;
        }).when(mockInstance).forEach(any());
        return new NotificationDefinitionRegistry(mockInstance);
    }

    /** Returns one definition per NotificationType, indexed in enum ordinal order. */
    private NotificationDefinition<?>[] allDefs() {
        return new NotificationDefinition<?>[]{
                mockDef(NotificationType.APPOINTMENT_DUE,       new TriggerPattern.BeforeAppointment(Duration.ofMinutes(30))),
                mockDef(NotificationType.RSVP_ANSWERED,         new TriggerPattern.OnDomainEvent(Object.class)),
                mockDef(NotificationType.APPOINTMENT_MESSAGE,   new TriggerPattern.OnDomainEvent(Object.class)),
                mockDef(NotificationType.APPOINTMENT_CANCELLED, new TriggerPattern.OnDomainEvent(Object.class)),
                mockDef(NotificationType.RSVP_ANSWERS_SUMMARY,  new TriggerPattern.BeforeAppointment(Duration.ofDays(6))),
                mockDef(NotificationType.RSVP_PENDING,          new TriggerPattern.BeforeAppointment(Duration.ofDays(1))),
        };
    }

    @Test
    void constructor_registersAllDefinitions_whenAllTypesPresent() {
        assertThatCode(() -> buildRegistry(allDefs())).doesNotThrowAnyException();
    }

    @Test
    void constructor_throwsIllegalState_onDuplicateType() {
        NotificationDefinition<?>[] defs = allDefs();
        NotificationDefinition<?> duplicate = mockDef(NotificationType.APPOINTMENT_DUE,
                new TriggerPattern.BeforeAppointment(Duration.ofHours(1)));

        NotificationDefinition<?>[] withDuplicate = new NotificationDefinition<?>[defs.length + 1];
        System.arraycopy(defs, 0, withDuplicate, 0, defs.length);
        withDuplicate[defs.length] = duplicate;

        assertThatThrownBy(() -> buildRegistry(withDuplicate))
                .isInstanceOf(IllegalStateException.class)
                .hasMessageContaining("Doppelte");
    }

    @Test
    void constructor_throwsIllegalState_whenTypeMissing() {
        NotificationDefinition<?>[] defs = allDefs();
        NotificationDefinition<?>[] incomplete = new NotificationDefinition<?>[defs.length - 1];
        System.arraycopy(defs, 0, incomplete, 0, incomplete.length);

        assertThatThrownBy(() -> buildRegistry(incomplete))
                .isInstanceOf(IllegalStateException.class)
                .hasMessageContaining("@ApplicationScoped");
    }

    @Test
    void getByType_returnsCorrectDefinition() {
        NotificationDefinition<?>[] defs = allDefs();
        NotificationDefinitionRegistry registry = buildRegistry(defs);

        // spot-check two entries
        assertThat(registry.getByType(NotificationType.APPOINTMENT_DUE)).isSameAs(defs[0]);
        assertThat(registry.getByType(NotificationType.RSVP_PENDING)).isSameAs(defs[5]);
    }

    @Test
    void getByType_returnsEachDistinctDefinition() {
        NotificationDefinition<?>[] defs = allDefs();
        NotificationDefinitionRegistry registry = buildRegistry(defs);

        NotificationType[] types = NotificationType.values();
        for (int i = 0; i < types.length; i++) {
            assertThat(registry.getByType(types[i])).isSameAs(defs[i]);
        }
    }

    @Test
    void allByTrigger_returnsOnlyMatchingTriggerType() {
        NotificationDefinitionRegistry registry = buildRegistry(allDefs());
        // allDefs has 3 BeforeAppointment (DUE, ANSWERS_SUMMARY, PENDING) and 3 OnDomainEvent
        var result = registry.allByTrigger(TriggerPattern.BeforeAppointment.class);
        assertThat(result).hasSize(3);
    }

    @Test
    void allByTrigger_returnsEmpty_whenNoneMatch() {
        NotificationDefinitionRegistry registry = buildRegistry(allDefs());
        var result = registry.allByTrigger(TriggerPattern.PeriodicDigest.class);
        assertThat(result).isEmpty();
    }

    @Test
    void all_returnsAllRegisteredDefinitions() {
        NotificationDefinitionRegistry registry = buildRegistry(allDefs());
        assertThat(registry.all()).hasSize(NotificationType.values().length);
    }
}
