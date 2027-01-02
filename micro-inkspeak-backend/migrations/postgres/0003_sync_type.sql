CREATE TABLE IF NOT EXISTS user_decks (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    category TEXT,
    card_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_decks_user ON user_decks(user_id);

CREATE TABLE IF NOT EXISTS user_cards (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    deck_id TEXT NOT NULL REFERENCES user_decks(id) ON DELETE CASCADE,
    front TEXT NOT NULL,
    back TEXT NOT NULL,
    example TEXT,
    pronunciation TEXT,
    tags TEXT,
    srs_level INTEGER NOT NULL DEFAULT 0,
    srs_status TEXT NOT NULL DEFAULT 'new',
    srs_next_review TIMESTAMPTZ,
    srs_interval DOUBLE PRECISION NOT NULL DEFAULT 0,
    srs_ease DOUBLE PRECISION NOT NULL DEFAULT 2.5,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_cards_user ON user_cards(user_id);
CREATE INDEX IF NOT EXISTS idx_user_cards_deck ON user_cards(deck_id);
CREATE INDEX IF NOT EXISTS idx_cards_review ON user_cards(user_id, srs_next_review);

CREATE TABLE IF NOT EXISTS review_logs (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    card_id TEXT NOT NULL REFERENCES user_cards(id) ON DELETE CASCADE,
    rating TEXT NOT NULL,
    reviewed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    time_ms INTEGER
);

CREATE INDEX IF NOT EXISTS idx_reviews_user ON review_logs(user_id);
CREATE INDEX IF NOT EXISTS idx_reviews_card ON review_logs(card_id);
CREATE INDEX IF NOT EXISTS idx_reviews_date ON review_logs(user_id, reviewed_at);

CREATE TABLE IF NOT EXISTS type_entries (
    id TEXT PRIMARY KEY NOT NULL,
    owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    card_id TEXT NOT NULL,
    deck_id TEXT NOT NULL,
    mode TEXT NOT NULL,
    correct_chars BIGINT NOT NULL,
    wrong_chars BIGINT NOT NULL,
    accuracy DOUBLE PRECISION NOT NULL,
    wpm DOUBLE PRECISION NOT NULL,
    duration_ms BIGINT NOT NULL,
    egregious BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_type_entries_user_created ON type_entries(owner_user_id, created_at);
CREATE INDEX IF NOT EXISTS idx_type_entries_card ON type_entries(owner_user_id, card_id);

CREATE TABLE IF NOT EXISTS type_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    deck_id TEXT,
    deck_name TEXT,
    mode TEXT NOT NULL,
    total_cards BIGINT NOT NULL,
    completed BIGINT NOT NULL,
    skipped BIGINT NOT NULL,
    egregious_count BIGINT NOT NULL DEFAULT 0,
    avg_accuracy DOUBLE PRECISION NOT NULL,
    avg_wpm DOUBLE PRECISION NOT NULL,
    duration_ms BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_type_sessions_user_created ON type_sessions(owner_user_id, created_at);

CREATE TABLE IF NOT EXISTS type_resume (
    owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    deck_id TEXT NOT NULL,
    deck_name TEXT,
    mode TEXT NOT NULL,
    card_id TEXT NOT NULL,
    target TEXT NOT NULL,
    char_index BIGINT NOT NULL,
    correct_chars BIGINT NOT NULL,
    wrong_chars BIGINT NOT NULL,
    typed_states TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (owner_user_id, deck_id)
);

CREATE TABLE IF NOT EXISTS type_mistakes (
    owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    deck_id TEXT NOT NULL,
    wrong_count BIGINT NOT NULL DEFAULT 0,
    last_entry_id TEXT,
    created_at TIMESTAMPTZ NOT NULL,
    last_wrong_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (owner_user_id, card_id)
);

CREATE INDEX IF NOT EXISTS idx_type_mistakes_user_last
    ON type_mistakes(owner_user_id, last_wrong_at DESC);

CREATE TABLE IF NOT EXISTS type_mistake_entries (
    owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    entry_id TEXT NOT NULL,
    card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (owner_user_id, entry_id)
);

CREATE INDEX IF NOT EXISTS idx_type_mistake_entries_user_card
    ON type_mistake_entries(owner_user_id, card_id);
