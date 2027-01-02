CREATE TABLE IF NOT EXISTS sync_history (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    device_id TEXT,
    cards_synced BIGINT NOT NULL DEFAULT 0,
    decks_synced BIGINT NOT NULL DEFAULT 0,
    logs_synced BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sync_user ON sync_history(user_id);

CREATE TABLE IF NOT EXISTS collect_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    url TEXT NOT NULL,
    proxy TEXT,
    status TEXT NOT NULL,
    step TEXT NOT NULL,
    error TEXT,
    video_id TEXT,
    title TEXT,
    language TEXT,
    source_url TEXT,
    caption_text TEXT,
    draft_cards_json TEXT,
    truncated BOOLEAN NOT NULL DEFAULT FALSE,
    cancel_requested BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    started_at TEXT,
    finished_at TEXT,
    llm_started_at TEXT,
    llm_chunk_done BIGINT NOT NULL DEFAULT 0,
    llm_chunk_total BIGINT NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_collect_jobs_created_at ON collect_jobs(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_collect_jobs_status ON collect_jobs(status);
