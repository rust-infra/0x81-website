CREATE TABLE IF NOT EXISTS inkspeak_podcast_translations (
    episode_id   TEXT        NOT NULL,
    turn_index   INTEGER     NOT NULL,
    source_hash  TEXT        NOT NULL,
    speaker      TEXT        NOT NULL DEFAULT '',
    source_text  TEXT        NOT NULL,
    translation  TEXT        NOT NULL,
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (episode_id, turn_index)
);

CREATE INDEX IF NOT EXISTS idx_inkspeak_podcast_translations_hash
    ON inkspeak_podcast_translations (episode_id, source_hash);
