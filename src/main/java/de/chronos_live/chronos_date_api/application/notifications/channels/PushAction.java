package de.chronos_live.chronos_date_api.application.notifications.channels;

import lombok.Data;

@Data
public class PushAction {
    private String actionName;
    private String actionUrl;

    public String toString() {
        return "[" + actionName + "]";
    }
}
