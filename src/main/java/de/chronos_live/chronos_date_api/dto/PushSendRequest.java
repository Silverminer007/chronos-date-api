package de.chronos_live.chronos_date_api.dto;

import com.fasterxml.jackson.annotation.JsonProperty;

public record PushSendRequest(
        @JsonProperty("user_id") Long userId,
        String payload
) {
}
