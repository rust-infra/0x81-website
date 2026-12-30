use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::postgres::PgPool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use crate::repositories::RepositoryError;

const TABLES: &[&str] = &[
    "users",
    "user_settings",
    "decks",
    "cards",
    "card_progress",
    "review_logs_v2",
    "admin_settings",
    "app_configs",
    "coach_usage",
    "sync_history",
    "collect_jobs",
    "user_decks",
    "user_cards",
    "review_logs",
    "type_sessions",
    "type_entries",
    "type_resume",
    "type_mistakes",
    "type_mistake_entries",
];

fn sqlite_dsn(value: &str) -> String {
    if value.starts_with("sqlite:") {
        value.to_string()
    } else {
        format!("sqlite:{value}")
    }
}

#[derive(sqlx::FromRow)]
struct UserSqliteRow {
    id: String,
    email: String,
    name: String,
    avatar: Option<String>,
    provider: String,
    provider_id: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    last_sync_at: Option<DateTime<Utc>>,
    status: String,
    role: String,
    last_login_at: Option<DateTime<Utc>>,
    system_decks_initialized_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct UserSettingsSqliteRow {
    user_id: String,
    theme: Option<String>,
    language: Option<String>,
    speech_provider: Option<String>,
    speech_voice: Option<String>,
    speech_zh_voice: Option<String>,
    speech_model: Option<String>,
    speech_speed: Option<f64>,
    auto_play: Option<i64>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct DeckSqliteRow {
    id: String,
    owner_user_id: String,
    source_key: Option<String>,
    name: String,
    description: String,
    color: Option<String>,
    version: i32,
    sort_order: i32,
    is_active: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct CardSqliteRow {
    id: String,
    deck_id: String,
    front: String,
    back: String,
    pronunciation: Option<String>,
    tags: String,
    examples: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct CardProgressSqliteRow {
    id: String,
    owner_user_id: String,
    card_id: String,
    srs_status: String,
    interval_days: f64,
    repetitions: i32,
    ease_factor: f64,
    due_date: DateTime<Utc>,
    last_reviewed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct ReviewLogSqliteRow {
    id: String,
    owner_user_id: String,
    card_id: String,
    deck_id: String,
    rating: String,
    time_ms: Option<i32>,
    reviewed_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct AdminSettingSqliteRow {
    key: String,
    value: String,
    updated_at: String,
}

#[derive(sqlx::FromRow)]
struct AppConfigSqliteRow {
    key: String,
    value: String,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct CoachUsageSqliteRow {
    user_id: String,
    day: String,
    turns_used: i64,
    updated_at: String,
}

#[derive(sqlx::FromRow)]
struct SyncHistorySqliteRow {
    id: String,
    user_id: String,
    device_id: Option<String>,
    cards_synced: i64,
    decks_synced: i64,
    logs_synced: i64,
    created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct CollectJobSqliteRow {
    id: String,
    url: String,
    proxy: Option<String>,
    status: String,
    step: String,
    error: Option<String>,
    video_id: Option<String>,
    title: Option<String>,
    language: Option<String>,
    source_url: Option<String>,
    caption_text: Option<String>,
    draft_cards_json: Option<String>,
    truncated: i64,
    cancel_requested: i64,
    created_at: String,
    updated_at: String,
    started_at: Option<String>,
    finished_at: Option<String>,
    llm_started_at: Option<String>,
    llm_chunk_done: i64,
    llm_chunk_total: i64,
}

#[derive(sqlx::FromRow)]
struct UserDeckSqliteRow {
    id: String,
    user_id: String,
    name: String,
    description: Option<String>,
    category: Option<String>,
    card_count: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct UserCardSqliteRow {
    id: String,
    user_id: String,
    deck_id: String,
    front: String,
    back: String,
    example: Option<String>,
    pronunciation: Option<String>,
    tags: Option<String>,
    srs_level: i32,
    srs_status: String,
    srs_next_review: Option<DateTime<Utc>>,
    srs_interval: f64,
    srs_ease: f64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct LegacyReviewLogSqliteRow {
    id: String,
    user_id: String,
    card_id: String,
    rating: String,
    reviewed_at: DateTime<Utc>,
    time_ms: Option<i32>,
}

#[derive(sqlx::FromRow)]
struct TypeSessionSqliteRow {
    id: String,
    owner_user_id: String,
    deck_id: Option<String>,
    deck_name: Option<String>,
    mode: String,
    total_cards: i64,
    completed: i64,
    skipped: i64,
    egregious_count: i64,
    avg_accuracy: f64,
    avg_wpm: f64,
    duration_ms: i64,
    created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct TypeEntrySqliteRow {
    id: String,
    owner_user_id: String,
    card_id: String,
    deck_id: String,
    mode: String,
    correct_chars: i64,
    wrong_chars: i64,
    accuracy: f64,
    wpm: f64,
    duration_ms: i64,
    egregious: i64,
    created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct TypeResumeSqliteRow {
    owner_user_id: String,
    deck_id: String,
    deck_name: Option<String>,
    mode: String,
    card_id: String,
    target: String,
    char_index: i64,
    correct_chars: i64,
    wrong_chars: i64,
    typed_states: String,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct TypeMistakeSqliteRow {
    owner_user_id: String,
    card_id: String,
    deck_id: String,
    wrong_count: i64,
    last_entry_id: Option<String>,
    created_at: DateTime<Utc>,
    last_wrong_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct TypeMistakeEntrySqliteRow {
    owner_user_id: String,
    entry_id: String,
    card_id: String,
    created_at: DateTime<Utc>,
}

pub async fn migrate_if_needed(pg: &PgPool) -> Result<(), RepositoryError> {
    let source = std::env::var("MOYAN_SQLITE_PATH").unwrap_or_default();
    if source.trim().is_empty() {
        return Ok(());
    }

    let mut non_empty = Vec::new();
    for table in TABLES {
        let query = format!("SELECT COUNT(*) FROM {table}");
        let count: i64 = sqlx::query_scalar(&query).fetch_one(pg).await?;
        if count > 0 {
            non_empty.push(format!("{table}={count}"));
        }
    }
    if !non_empty.is_empty() {
        tracing::info!(
            tables = %non_empty.join(", "),
            "Postgres already has data; skipping SQLite startup migration"
        );
        return Ok(());
    }

    let sqlite_options = SqliteConnectOptions::from_str(&sqlite_dsn(&source))
        .map_err(|error| RepositoryError::Persistence(format!("parse SQLite source DSN: {error}")))?
        .read_only(true);
    let sqlite = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(sqlite_options)
        .await
        .map_err(|error| {
            RepositoryError::Persistence(format!("connect SQLite source {source}: {error}"))
        })?;

    let users = sqlx::query_as::<_, UserSqliteRow>(
        "SELECT id, email, name, avatar, provider, provider_id, created_at, updated_at,
                last_sync_at, status, role, last_login_at, system_decks_initialized_at
         FROM users ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let settings = sqlx::query_as::<_, UserSettingsSqliteRow>(
        "SELECT user_id, theme, language, speech_provider, speech_voice, speech_zh_voice,
                speech_model, speech_speed, auto_play, updated_at
         FROM user_settings ORDER BY user_id",
    )
    .fetch_all(&sqlite)
    .await?;

    let decks = sqlx::query_as::<_, DeckSqliteRow>(
        "SELECT id, owner_user_id, source_key, name, description, color, version,
                sort_order, is_active, created_at, updated_at
         FROM decks ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let cards = sqlx::query_as::<_, CardSqliteRow>(
        "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
         FROM cards ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let progress = sqlx::query_as::<_, CardProgressSqliteRow>(
        "SELECT id, owner_user_id, card_id, srs_status, interval_days, repetitions,
                ease_factor, due_date, last_reviewed_at, created_at, updated_at
         FROM card_progress ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let review_logs = sqlx::query_as::<_, ReviewLogSqliteRow>(
        "SELECT id, owner_user_id, card_id, deck_id, rating, time_ms, reviewed_at
         FROM review_logs_v2 ORDER BY reviewed_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let admin_settings = sqlx::query_as::<_, AdminSettingSqliteRow>(
        "SELECT key, value, updated_at FROM admin_settings ORDER BY key",
    )
    .fetch_all(&sqlite)
    .await?;

    let app_configs = sqlx::query_as::<_, AppConfigSqliteRow>(
        "SELECT key, value, updated_at FROM app_configs ORDER BY key",
    )
    .fetch_all(&sqlite)
    .await?;

    let coach_usage = sqlx::query_as::<_, CoachUsageSqliteRow>(
        "SELECT user_id, day, turns_used, updated_at FROM coach_usage ORDER BY day, user_id",
    )
    .fetch_all(&sqlite)
    .await?;

    let sync_history = sqlx::query_as::<_, SyncHistorySqliteRow>(
        "SELECT id, user_id, device_id, cards_synced, decks_synced, logs_synced, created_at
         FROM sync_history ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let collect_jobs = sqlx::query_as::<_, CollectJobSqliteRow>(
        "SELECT id, url, proxy, status, step, error, video_id, title, language, source_url,
                caption_text, draft_cards_json, truncated, cancel_requested,
                created_at, updated_at, started_at, finished_at,
                llm_started_at, llm_chunk_done, llm_chunk_total
         FROM collect_jobs ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let user_decks = sqlx::query_as::<_, UserDeckSqliteRow>(
        "SELECT id, user_id, name, description, category, card_count, created_at, updated_at
         FROM user_decks ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let user_cards = sqlx::query_as::<_, UserCardSqliteRow>(
        "SELECT id, user_id, deck_id, front, back, example, pronunciation, tags,
                srs_level, srs_status, srs_next_review, srs_interval, srs_ease,
                created_at, updated_at
         FROM user_cards ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let legacy_review_logs = sqlx::query_as::<_, LegacyReviewLogSqliteRow>(
        "SELECT id, user_id, card_id, rating, reviewed_at, time_ms
         FROM review_logs ORDER BY reviewed_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let type_sessions = sqlx::query_as::<_, TypeSessionSqliteRow>(
        "SELECT id, owner_user_id, deck_id, deck_name, mode, total_cards, completed, skipped,
                egregious_count, avg_accuracy, avg_wpm, duration_ms, created_at
         FROM type_sessions ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let type_entries = sqlx::query_as::<_, TypeEntrySqliteRow>(
        "SELECT id, owner_user_id, card_id, deck_id, mode, correct_chars, wrong_chars,
                accuracy, wpm, duration_ms, egregious, created_at
         FROM type_entries ORDER BY created_at, id",
    )
    .fetch_all(&sqlite)
    .await?;

    let type_resume = sqlx::query_as::<_, TypeResumeSqliteRow>(
        "SELECT owner_user_id, deck_id, deck_name, mode, card_id, target, char_index,
                correct_chars, wrong_chars, typed_states, updated_at
         FROM type_resume ORDER BY owner_user_id, deck_id",
    )
    .fetch_all(&sqlite)
    .await?;

    let type_mistakes = sqlx::query_as::<_, TypeMistakeSqliteRow>(
        "SELECT owner_user_id, card_id, deck_id, wrong_count, last_entry_id,
                created_at, last_wrong_at
         FROM type_mistakes ORDER BY last_wrong_at, card_id",
    )
    .fetch_all(&sqlite)
    .await?;

    let type_mistake_entries = sqlx::query_as::<_, TypeMistakeEntrySqliteRow>(
        "SELECT owner_user_id, entry_id, card_id, created_at
         FROM type_mistake_entries ORDER BY created_at, entry_id",
    )
    .fetch_all(&sqlite)
    .await?;

    let mut tx = pg.begin().await?;

    for row in &users {
        sqlx::query(
            "INSERT INTO users (
                id, email, name, avatar, provider, provider_id, created_at, updated_at,
                last_sync_at, status, role, last_login_at, system_decks_initialized_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(&row.id)
        .bind(&row.email)
        .bind(&row.name)
        .bind(&row.avatar)
        .bind(&row.provider)
        .bind(&row.provider_id)
        .bind(row.created_at)
        .bind(row.updated_at)
        .bind(row.last_sync_at)
        .bind(&row.status)
        .bind(&row.role)
        .bind(row.last_login_at)
        .bind(row.system_decks_initialized_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &settings {
        sqlx::query(
            "INSERT INTO user_settings (
                user_id, theme, language, speech_provider, speech_voice, speech_zh_voice,
                speech_model, speech_speed, auto_play, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&row.user_id)
        .bind(&row.theme)
        .bind(&row.language)
        .bind(&row.speech_provider)
        .bind(&row.speech_voice)
        .bind(&row.speech_zh_voice)
        .bind(&row.speech_model)
        .bind(row.speech_speed)
        .bind(row.auto_play.map(|value| value != 0))
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &decks {
        sqlx::query(
            "INSERT INTO decks (
                id, owner_user_id, source_key, name, description, color, version,
                sort_order, is_active, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(&row.id)
        .bind(&row.owner_user_id)
        .bind(&row.source_key)
        .bind(&row.name)
        .bind(&row.description)
        .bind(&row.color)
        .bind(row.version)
        .bind(row.sort_order)
        .bind(row.is_active != 0)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &cards {
        sqlx::query(
            "INSERT INTO cards (
                id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(&row.id)
        .bind(&row.deck_id)
        .bind(&row.front)
        .bind(&row.back)
        .bind(&row.pronunciation)
        .bind(&row.tags)
        .bind(&row.examples)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &progress {
        sqlx::query(
            "INSERT INTO card_progress (
                id, owner_user_id, card_id, srs_status, interval_days, repetitions,
                ease_factor, due_date, last_reviewed_at, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(&row.id)
        .bind(&row.owner_user_id)
        .bind(&row.card_id)
        .bind(&row.srs_status)
        .bind(row.interval_days)
        .bind(row.repetitions)
        .bind(row.ease_factor)
        .bind(row.due_date)
        .bind(row.last_reviewed_at)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &review_logs {
        sqlx::query(
            "INSERT INTO review_logs_v2 (
                id, owner_user_id, card_id, deck_id, rating, time_ms, reviewed_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&row.id)
        .bind(&row.owner_user_id)
        .bind(&row.card_id)
        .bind(&row.deck_id)
        .bind(&row.rating)
        .bind(row.time_ms)
        .bind(row.reviewed_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &admin_settings {
        sqlx::query("INSERT INTO admin_settings (key, value, updated_at) VALUES ($1, $2, $3)")
            .bind(&row.key)
            .bind(&row.value)
            .bind(&row.updated_at)
            .execute(&mut *tx)
            .await?;
    }

    for row in &app_configs {
        sqlx::query("INSERT INTO app_configs (key, value, updated_at) VALUES ($1, $2, $3)")
            .bind(&row.key)
            .bind(&row.value)
            .bind(row.updated_at)
            .execute(&mut *tx)
            .await?;
    }

    for row in &coach_usage {
        sqlx::query(
            "INSERT INTO coach_usage (user_id, day, turns_used, updated_at)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(&row.user_id)
        .bind(&row.day)
        .bind(row.turns_used)
        .bind(&row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &sync_history {
        sqlx::query(
            "INSERT INTO sync_history (
                id, user_id, device_id, cards_synced, decks_synced, logs_synced, created_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&row.id)
        .bind(&row.user_id)
        .bind(&row.device_id)
        .bind(row.cards_synced)
        .bind(row.decks_synced)
        .bind(row.logs_synced)
        .bind(row.created_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &collect_jobs {
        sqlx::query(
            "INSERT INTO collect_jobs (
                id, url, proxy, status, step, error, video_id, title, language, source_url,
                caption_text, draft_cards_json, truncated, cancel_requested,
                created_at, updated_at, started_at, finished_at,
                llm_started_at, llm_chunk_done, llm_chunk_total
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                       $15, $16, $17, $18, $19, $20, $21)",
        )
        .bind(&row.id)
        .bind(&row.url)
        .bind(&row.proxy)
        .bind(&row.status)
        .bind(&row.step)
        .bind(&row.error)
        .bind(&row.video_id)
        .bind(&row.title)
        .bind(&row.language)
        .bind(&row.source_url)
        .bind(&row.caption_text)
        .bind(&row.draft_cards_json)
        .bind(row.truncated != 0)
        .bind(row.cancel_requested != 0)
        .bind(&row.created_at)
        .bind(&row.updated_at)
        .bind(&row.started_at)
        .bind(&row.finished_at)
        .bind(&row.llm_started_at)
        .bind(row.llm_chunk_done)
        .bind(row.llm_chunk_total)
        .execute(&mut *tx)
        .await?;
    }

    for row in &user_decks {
        sqlx::query(
            "INSERT INTO user_decks (
                id, user_id, name, description, category, card_count, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(&row.id)
        .bind(&row.user_id)
        .bind(&row.name)
        .bind(&row.description)
        .bind(&row.category)
        .bind(row.card_count)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &user_cards {
        sqlx::query(
            "INSERT INTO user_cards (
                id, user_id, deck_id, front, back, example, pronunciation, tags,
                srs_level, srs_status, srs_next_review, srs_interval, srs_ease,
                created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
        )
        .bind(&row.id)
        .bind(&row.user_id)
        .bind(&row.deck_id)
        .bind(&row.front)
        .bind(&row.back)
        .bind(&row.example)
        .bind(&row.pronunciation)
        .bind(&row.tags)
        .bind(row.srs_level)
        .bind(&row.srs_status)
        .bind(row.srs_next_review)
        .bind(row.srs_interval)
        .bind(row.srs_ease)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &legacy_review_logs {
        sqlx::query(
            "INSERT INTO review_logs (id, user_id, card_id, rating, reviewed_at, time_ms)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(&row.id)
        .bind(&row.user_id)
        .bind(&row.card_id)
        .bind(&row.rating)
        .bind(row.reviewed_at)
        .bind(row.time_ms)
        .execute(&mut *tx)
        .await?;
    }

    for row in &type_sessions {
        sqlx::query(
            "INSERT INTO type_sessions (
                id, owner_user_id, deck_id, deck_name, mode, total_cards, completed, skipped,
                egregious_count, avg_accuracy, avg_wpm, duration_ms, created_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(&row.id)
        .bind(&row.owner_user_id)
        .bind(&row.deck_id)
        .bind(&row.deck_name)
        .bind(&row.mode)
        .bind(row.total_cards)
        .bind(row.completed)
        .bind(row.skipped)
        .bind(row.egregious_count)
        .bind(row.avg_accuracy)
        .bind(row.avg_wpm)
        .bind(row.duration_ms)
        .bind(row.created_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &type_entries {
        sqlx::query(
            "INSERT INTO type_entries (
                id, owner_user_id, card_id, deck_id, mode, correct_chars, wrong_chars,
                accuracy, wpm, duration_ms, egregious, created_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(&row.id)
        .bind(&row.owner_user_id)
        .bind(&row.card_id)
        .bind(&row.deck_id)
        .bind(&row.mode)
        .bind(row.correct_chars)
        .bind(row.wrong_chars)
        .bind(row.accuracy)
        .bind(row.wpm)
        .bind(row.duration_ms)
        .bind(row.egregious != 0)
        .bind(row.created_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &type_resume {
        sqlx::query(
            "INSERT INTO type_resume (
                owner_user_id, deck_id, deck_name, mode, card_id, target, char_index,
                correct_chars, wrong_chars, typed_states, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(&row.owner_user_id)
        .bind(&row.deck_id)
        .bind(&row.deck_name)
        .bind(&row.mode)
        .bind(&row.card_id)
        .bind(&row.target)
        .bind(row.char_index)
        .bind(row.correct_chars)
        .bind(row.wrong_chars)
        .bind(&row.typed_states)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &type_mistakes {
        sqlx::query(
            "INSERT INTO type_mistakes (
                owner_user_id, card_id, deck_id, wrong_count, last_entry_id,
                created_at, last_wrong_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&row.owner_user_id)
        .bind(&row.card_id)
        .bind(&row.deck_id)
        .bind(row.wrong_count)
        .bind(&row.last_entry_id)
        .bind(row.created_at)
        .bind(row.last_wrong_at)
        .execute(&mut *tx)
        .await?;
    }

    for row in &type_mistake_entries {
        sqlx::query(
            "INSERT INTO type_mistake_entries (owner_user_id, entry_id, card_id, created_at)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(&row.owner_user_id)
        .bind(&row.entry_id)
        .bind(&row.card_id)
        .bind(row.created_at)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    tracing::info!(
        users = users.len(),
        decks = decks.len(),
        cards = cards.len(),
        review_logs = review_logs.len(),
        collect_jobs = collect_jobs.len(),
        type_sessions = type_sessions.len(),
        type_entries = type_entries.len(),
        "Migrated SQLite data to Postgres on startup"
    );
    Ok(())
}
