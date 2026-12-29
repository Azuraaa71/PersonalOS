-- PersonalOS foundation schema.
-- Domain tables are introduced by their owning feature milestones.

CREATE TABLE IF NOT EXISTS app_metadata (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at_epoch_seconds INTEGER NOT NULL
);

INSERT INTO app_metadata (key, value, updated_at_epoch_seconds)
VALUES ('last_started_at_epoch_seconds', '0', 0)
ON CONFLICT(key) DO NOTHING;
