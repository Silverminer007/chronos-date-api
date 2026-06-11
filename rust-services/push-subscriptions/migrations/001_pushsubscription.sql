CREATE TABLE IF NOT EXISTS pushsubscription (
    id       BIGSERIAL PRIMARY KEY,
    auth     VARCHAR(255)   NOT NULL,
    endpoint VARCHAR(2048)  NOT NULL UNIQUE,
    p256dh   VARCHAR(255)   NOT NULL,
    user_id  BIGINT         NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_pushsubscription_user ON pushsubscription (user_id);
