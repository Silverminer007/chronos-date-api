package de.chronos_live.chronos_date_api.application.notifications.channels;

import lombok.AllArgsConstructor;
import lombok.Data;
import lombok.NoArgsConstructor;

import java.util.HashSet;
import java.util.Set;

@Data
@AllArgsConstructor
@NoArgsConstructor
public class PushContent {
    private String title;
    private String body;
    private final Set<PushAction> actions = new HashSet<>();

    public String toString() {
        return title +
                "\n" +
                body +
                "\n" +
                actions;
    }
}
