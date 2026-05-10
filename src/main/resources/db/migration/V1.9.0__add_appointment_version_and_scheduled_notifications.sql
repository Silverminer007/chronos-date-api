-- V1.9.0: Add optimistic-locking version to appointment and create scheduled_notifications table

-- Optimistic-locking version column (nullable for existing rows; Hibernate initialises it on first write)
ALTER TABLE appointment
    ADD COLUMN IF NOT EXISTS version BIGINT;

-- Scheduled notifications table for the push-notification pipeline
CREATE TABLE IF NOT EXISTS scheduled_notifications
(
    id                UUID         PRIMARY KEY NOT NULL,
    idempotency_key   VARCHAR(255) UNIQUE      NOT NULL,
    reference_id      BIGINT                   NOT NULL,
    reference_version BIGINT                   NOT NULL,
    definition_type   VARCHAR(64)              NOT NULL,
    fire_at           TIMESTAMP(6) WITH TIME ZONE NOT NULL,
    status            VARCHAR(32)              NOT NULL DEFAULT 'PENDING',
    created_at        TIMESTAMP(6) WITH TIME ZONE NOT NULL DEFAULT now(),
    sent_at           TIMESTAMP(6) WITH TIME ZONE,
    retry_count       INTEGER                  NOT NULL DEFAULT 0,
    last_error        TEXT,
    next_retry_at     TIMESTAMP(6) WITH TIME ZONE
);

CREATE INDEX IF NOT EXISTS idx_notif_fire_at_status
    ON scheduled_notifications (fire_at, status);

CREATE INDEX IF NOT EXISTS idx_notif_reference_status
    ON scheduled_notifications (reference_id, status);
