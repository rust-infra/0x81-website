CREATE TABLE IF NOT EXISTS app_configs (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_app_configs_updated_at ON app_configs(updated_at DESC);
