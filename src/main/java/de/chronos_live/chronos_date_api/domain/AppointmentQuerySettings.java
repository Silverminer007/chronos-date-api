package de.chronos_live.chronos_date_api.domain;

import lombok.Data;

@Data
public class AppointmentQuerySettings {
    private boolean includeMessages = false;
    private boolean includeParticipants = false;
    private boolean includeGroups = false;
}
