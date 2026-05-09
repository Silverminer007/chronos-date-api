package de.chronos_live.chronos_date_api.dto;

import java.util.List;

public record AppointmentParticipationSummary(List<String> approved, List<String> rejected, List<String> pending) {
}
