use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Serialize, de::DeserializeOwned};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

use crate::models::{
    AdminVocabularyImportCard, AdminVocabularyImportDeck, Card, CardData, CardExample,
    CardProgress, CollectJob, ConfigEntry, CreateCardRequest, CreateDeckRequest,
    CreateReviewLogRequest, DailyTrendPoint, Deck, DeckData, DraftCard, ImportMode, ImportResult,
    ReviewLog, ReviewLogData, SYSTEM_OWNER_ID, StudyCard, StudyQueue, SyncData, SyncStatusResponse,
    TypeDailyTrend, TypeDeckAccuracy, TypeEntry, TypeMasteryRow, TypeMistakeAdd, TypeMistakeRow,
    TypeResume, TypeSession, UpdateCardRequest, UpdateDeckRequest, UpsertCardProgressRequest, User,
    UserIdentity, UserSettings, UserStats,
};
use crate::repositories::{
    CoachRepository, ConfigRepository, HealthRepository, LearningRepository, RepositoryError,
    SettingsRepository, SyncCounts, TypeRepository, UserRepository, VocabularyRepository,
};

#[derive(Clone)]
pub struct PostgresRepositories {
    pool: PgPool,
}

#[derive(sqlx::FromRow)]
struct UserRow {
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

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: row.id,
            email: row.email,
            name: row.name,
            avatar: row.avatar,
            provider: row.provider,
            provider_id: row.provider_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_sync_at: row.last_sync_at,
            status: row.status,
            role: row.role,
            last_login_at: row.last_login_at,
            system_decks_initialized_at: row.system_decks_initialized_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct UserSettingsRow {
    theme: Option<String>,
    language: Option<String>,
    speech_provider: Option<String>,
    speech_voice: Option<String>,
    speech_zh_voice: Option<String>,
    speech_model: Option<String>,
    speech_speed: Option<f64>,
    auto_play: Option<bool>,
}

impl From<UserSettingsRow> for UserSettings {
    fn from(row: UserSettingsRow) -> Self {
        Self {
            theme: row.theme,
            language: row.language,
            speech_provider: row.speech_provider,
            speech_voice: row.speech_voice,
            speech_zh_voice: row.speech_zh_voice,
            speech_model: row.speech_model,
            speech_speed: row.speech_speed,
            auto_play: row.auto_play,
        }
    }
}

#[derive(sqlx::FromRow)]
struct VocabDeckRow {
    id: String,
    owner_user_id: String,
    source_key: Option<String>,
    name: String,
    description: String,
    color: Option<String>,
    version: i32,
    sort_order: i32,
    is_active: bool,
    card_count: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<VocabDeckRow> for Deck {
    fn from(row: VocabDeckRow) -> Self {
        Self {
            id: row.id,
            owner_user_id: row.owner_user_id,
            source_key: row.source_key,
            name: row.name,
            description: row.description,
            color: row.color,
            version: row.version,
            sort_order: row.sort_order,
            is_active: row.is_active,
            card_count: row.card_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct VocabCardRow {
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

impl TryFrom<VocabCardRow> for Card {
    type Error = RepositoryError;

    fn try_from(row: VocabCardRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            deck_id: row.deck_id,
            front: row.front,
            back: row.back,
            pronunciation: row.pronunciation,
            tags: parse_json_vec(&row.tags)?,
            examples: parse_json_vec(&row.examples)?,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(sqlx::FromRow)]
struct CardProgressRow {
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

impl From<CardProgressRow> for CardProgress {
    fn from(row: CardProgressRow) -> Self {
        Self {
            id: row.id,
            owner_user_id: row.owner_user_id,
            card_id: row.card_id,
            srs_status: row.srs_status,
            interval: row.interval_days,
            repetitions: row.repetitions,
            ease_factor: row.ease_factor,
            due_date: row.due_date,
            last_reviewed_at: row.last_reviewed_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct StudyCardRow {
    id: String,
    deck_id: String,
    front: String,
    back: String,
    pronunciation: Option<String>,
    tags: String,
    examples: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    progress_id: Option<String>,
    progress_owner_user_id: Option<String>,
    progress_card_id: Option<String>,
    progress_srs_status: Option<String>,
    progress_interval_days: Option<f64>,
    progress_repetitions: Option<i32>,
    progress_ease_factor: Option<f64>,
    progress_due_date: Option<DateTime<Utc>>,
    progress_last_reviewed_at: Option<DateTime<Utc>>,
    progress_created_at: Option<DateTime<Utc>>,
    progress_updated_at: Option<DateTime<Utc>>,
}

impl TryFrom<StudyCardRow> for StudyCard {
    type Error = RepositoryError;

    fn try_from(row: StudyCardRow) -> Result<Self, Self::Error> {
        let card = Card {
            id: row.id,
            deck_id: row.deck_id,
            front: row.front,
            back: row.back,
            pronunciation: row.pronunciation,
            tags: parse_json_vec(&row.tags)?,
            examples: parse_json_vec(&row.examples)?,
            created_at: row.created_at,
            updated_at: row.updated_at,
        };
        let progress = match (
            row.progress_id,
            row.progress_owner_user_id,
            row.progress_card_id,
            row.progress_srs_status,
            row.progress_interval_days,
            row.progress_repetitions,
            row.progress_ease_factor,
            row.progress_due_date,
            row.progress_created_at,
            row.progress_updated_at,
        ) {
            (
                Some(id),
                Some(owner_user_id),
                Some(card_id),
                Some(srs_status),
                Some(interval),
                Some(repetitions),
                Some(ease_factor),
                Some(due_date),
                Some(created_at),
                Some(updated_at),
            ) => Some(CardProgress {
                id,
                owner_user_id,
                card_id,
                srs_status,
                interval,
                repetitions,
                ease_factor,
                due_date,
                last_reviewed_at: row.progress_last_reviewed_at,
                created_at,
                updated_at,
            }),
            _ => None,
        };
        Ok(StudyCard { card, progress })
    }
}

#[derive(sqlx::FromRow)]
struct ReviewLogV2Row {
    id: String,
    owner_user_id: String,
    card_id: String,
    deck_id: String,
    rating: String,
    time_ms: Option<i32>,
    reviewed_at: DateTime<Utc>,
}

impl From<ReviewLogV2Row> for ReviewLog {
    fn from(row: ReviewLogV2Row) -> Self {
        Self {
            id: row.id,
            owner_user_id: row.owner_user_id,
            card_id: row.card_id,
            deck_id: row.deck_id,
            rating: row.rating,
            time_ms: row.time_ms,
            reviewed_at: row.reviewed_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct LegacyDeckRow {
    id: String,
    name: String,
    description: Option<String>,
    category: Option<String>,
    card_count: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<LegacyDeckRow> for DeckData {
    fn from(row: LegacyDeckRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            description: row.description,
            category: row.category,
            card_count: row.card_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct LegacyCardRow {
    id: String,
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

impl From<LegacyCardRow> for CardData {
    fn from(row: LegacyCardRow) -> Self {
        Self {
            id: row.id,
            deck_id: row.deck_id,
            front: row.front,
            back: row.back,
            example: row.example,
            pronunciation: row.pronunciation,
            tags: row.tags,
            srs_level: row.srs_level,
            srs_status: row.srs_status,
            srs_next_review: row.srs_next_review,
            srs_interval: row.srs_interval,
            srs_ease: row.srs_ease,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct LegacyReviewLogRow {
    id: String,
    card_id: String,
    rating: String,
    reviewed_at: DateTime<Utc>,
    time_ms: Option<i32>,
}

impl From<LegacyReviewLogRow> for ReviewLogData {
    fn from(row: LegacyReviewLogRow) -> Self {
        Self {
            id: row.id,
            card_id: row.card_id,
            rating: row.rating,
            reviewed_at: row.reviewed_at,
            time_ms: row.time_ms,
        }
    }
}

#[derive(sqlx::FromRow)]
struct TypeSessionRow {
    id: String,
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

impl From<TypeSessionRow> for TypeSession {
    fn from(row: TypeSessionRow) -> Self {
        Self {
            id: row.id,
            deck_id: row.deck_id,
            deck_name: row.deck_name,
            mode: row.mode,
            total_cards: row.total_cards,
            completed: row.completed,
            skipped: row.skipped,
            egregious_count: row.egregious_count,
            avg_accuracy: row.avg_accuracy,
            avg_wpm: row.avg_wpm,
            duration_ms: row.duration_ms,
            created_at: row.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct TypeDailyTrendRow {
    date: String,
    sessions: i64,
    avg_accuracy: f64,
    avg_wpm: f64,
}

impl From<TypeDailyTrendRow> for TypeDailyTrend {
    fn from(row: TypeDailyTrendRow) -> Self {
        Self {
            date: row.date,
            sessions: row.sessions,
            avg_accuracy: row.avg_accuracy,
            avg_wpm: row.avg_wpm,
        }
    }
}

#[derive(sqlx::FromRow)]
struct TypeMasteryRowDb {
    card_id: String,
    correct_chars: i64,
    wrong_chars: i64,
    egregious_count: i64,
    last_practiced_at: Option<DateTime<Utc>>,
    front: Option<String>,
}

impl From<TypeMasteryRowDb> for TypeMasteryRow {
    fn from(row: TypeMasteryRowDb) -> Self {
        let total = row.correct_chars + row.wrong_chars;
        let accuracy = if total > 0 {
            row.correct_chars as f64 / total as f64
        } else {
            1.0
        };
        let (correct_chars, wrong_chars) = (row.correct_chars, row.wrong_chars);
        Self {
            card_id: row.card_id,
            accuracy,
            egregious_count: row.egregious_count,
            last_practiced_at: row.last_practiced_at,
            front: row.front,
            correct_chars,
            wrong_chars,
        }
    }
}

#[derive(sqlx::FromRow)]
struct TypeDeckAccuracyDb {
    deck_id: String,
    correct_chars: i64,
    wrong_chars: i64,
    entries: i64,
}

impl From<TypeDeckAccuracyDb> for TypeDeckAccuracy {
    fn from(row: TypeDeckAccuracyDb) -> Self {
        let total = row.correct_chars + row.wrong_chars;
        Self {
            deck_id: row.deck_id,
            accuracy: if total > 0 {
                row.correct_chars as f64 / total as f64
            } else {
                1.0
            },
            correct_chars: row.correct_chars,
            wrong_chars: row.wrong_chars,
            entries: row.entries,
        }
    }
}

#[derive(sqlx::FromRow)]
struct TypeMistakeRowDb {
    card_id: String,
    deck_id: String,
    wrong_count: i64,
    created_at: DateTime<Utc>,
    last_wrong_at: DateTime<Utc>,
    correct_chars: i64,
    wrong_chars: i64,
    egregious_count: i64,
    front: String,
    back: String,
    pronunciation: Option<String>,
    tags: String,
    examples: String,
    card_created_at: DateTime<Utc>,
    card_updated_at: DateTime<Utc>,
    progress_id: Option<String>,
    progress_owner_user_id: Option<String>,
    progress_card_id: Option<String>,
    progress_srs_status: Option<String>,
    progress_interval_days: Option<f64>,
    progress_repetitions: Option<i32>,
    progress_ease_factor: Option<f64>,
    progress_due_date: Option<DateTime<Utc>>,
    progress_last_reviewed_at: Option<DateTime<Utc>>,
    progress_created_at: Option<DateTime<Utc>>,
    progress_updated_at: Option<DateTime<Utc>>,
}

impl TryFrom<TypeMistakeRowDb> for TypeMistakeRow {
    type Error = RepositoryError;

    fn try_from(row: TypeMistakeRowDb) -> Result<Self, Self::Error> {
        let card = Card {
            id: row.card_id.clone(),
            deck_id: row.deck_id.clone(),
            front: row.front,
            back: row.back,
            pronunciation: row.pronunciation,
            tags: parse_json_vec(&row.tags)?,
            examples: parse_json_vec(&row.examples)?,
            created_at: row.card_created_at,
            updated_at: row.card_updated_at,
        };
        let progress = match (
            row.progress_id,
            row.progress_owner_user_id,
            row.progress_card_id,
            row.progress_srs_status,
            row.progress_interval_days,
            row.progress_repetitions,
            row.progress_ease_factor,
            row.progress_due_date,
            row.progress_created_at,
            row.progress_updated_at,
        ) {
            (
                Some(id),
                Some(owner_user_id),
                Some(card_id),
                Some(srs_status),
                Some(interval),
                Some(repetitions),
                Some(ease_factor),
                Some(due_date),
                Some(created_at),
                Some(updated_at),
            ) => Some(CardProgress {
                id,
                owner_user_id,
                card_id,
                srs_status,
                interval,
                repetitions,
                ease_factor,
                due_date,
                last_reviewed_at: row.progress_last_reviewed_at,
                created_at,
                updated_at,
            }),
            _ => None,
        };
        Ok(TypeMistakeRow {
            card_id: row.card_id,
            deck_id: row.deck_id,
            wrong_count: row.wrong_count,
            created_at: row.created_at,
            last_wrong_at: row.last_wrong_at,
            correct_chars: row.correct_chars,
            wrong_chars: row.wrong_chars,
            egregious_count: row.egregious_count,
            card,
            progress,
        })
    }
}

#[derive(sqlx::FromRow)]
struct TypeResumeRow {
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

impl From<TypeResumeRow> for TypeResume {
    fn from(row: TypeResumeRow) -> Self {
        Self {
            deck_id: row.deck_id,
            deck_name: row.deck_name,
            mode: row.mode,
            card_id: row.card_id,
            target: row.target,
            char_index: row.char_index,
            correct_chars: row.correct_chars,
            wrong_chars: row.wrong_chars,
            typed_states: serde_json::from_str(&row.typed_states).unwrap_or_default(),
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct AppConfigRow {
    key: String,
    value: String,
    updated_at: DateTime<Utc>,
}

impl TryFrom<AppConfigRow> for ConfigEntry {
    type Error = RepositoryError;

    fn try_from(row: AppConfigRow) -> Result<Self, Self::Error> {
        let value = serde_json::from_str(&row.value).map_err(|error| {
            RepositoryError::Persistence(format!("decode config '{}': {error}", row.key))
        })?;
        Ok(Self {
            key: row.key,
            value,
            updated_at: row.updated_at,
        })
    }
}

#[derive(sqlx::FromRow)]
struct CollectJobRow {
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
    truncated: bool,
    cancel_requested: bool,
    created_at: String,
    updated_at: String,
    started_at: Option<String>,
    finished_at: Option<String>,
    llm_started_at: Option<String>,
    llm_chunk_done: i64,
    llm_chunk_total: i64,
}

impl From<CollectJobRow> for CollectJob {
    fn from(row: CollectJobRow) -> Self {
        let draft_cards = row
            .draft_cards_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Vec<DraftCard>>(raw).ok())
            .unwrap_or_default();
        Self {
            id: row.id,
            url: row.url,
            proxy: row.proxy,
            status: row.status,
            step: row.step,
            error: row.error,
            video_id: row.video_id,
            title: row.title,
            language: row.language,
            source_url: row.source_url,
            caption_text: row.caption_text,
            draft_cards,
            truncated: row.truncated,
            cancel_requested: row.cancel_requested,
            created_at: row.created_at,
            updated_at: row.updated_at,
            started_at: row.started_at,
            finished_at: row.finished_at,
            llm_started_at: row.llm_started_at,
            llm_chunk_done: row.llm_chunk_done.max(0) as u32,
            llm_chunk_total: row.llm_chunk_total.max(0) as u32,
        }
    }
}

fn parse_json_vec<T: DeserializeOwned>(raw: &str) -> Result<Vec<T>, RepositoryError> {
    serde_json::from_str(raw).map_err(|error| RepositoryError::Persistence(error.to_string()))
}

fn to_json_string<T: Serialize + ?Sized>(value: &T) -> Result<String, RepositoryError> {
    serde_json::to_string(value).map_err(|error| RepositoryError::Persistence(error.to_string()))
}

fn new_prefixed_id(prefix: &str) -> String {
    format!("{prefix}{}", Uuid::new_v4().simple())
}

const DECK_SELECT_WITH_COUNT: &str = "SELECT d.id, d.owner_user_id, d.source_key, d.name,
    d.description, d.color, d.version, d.sort_order, d.is_active,
    (SELECT COUNT(*) FROM cards c WHERE c.deck_id = d.id) AS card_count,
    d.created_at, d.updated_at
 FROM decks d";

impl PostgresRepositories {
    pub async fn connect(database_url: &str) -> Result<Self, RepositoryError> {
        let options = database_url
            .parse::<PgConnectOptions>()?
            .statement_cache_capacity(0);
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations/postgres").run(&pool).await?;
        super::sqlite_migration::migrate_if_needed(&pool).await?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl UserRepository for PostgresRepositories {
    async fn find_or_create(&self, identity: UserIdentity<'_>) -> Result<User, RepositoryError> {
        let now = Utc::now();
        sqlx::query(
            "INSERT INTO users (id, email, name, avatar, provider, provider_id, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (provider, provider_id) DO UPDATE SET
             email = EXCLUDED.email, name = EXCLUDED.name, avatar = EXCLUDED.avatar,
             updated_at = EXCLUDED.updated_at",
        )
        .bind(format!("usr_{}", Uuid::new_v4().simple()))
        .bind(identity.email)
        .bind(identity.name)
        .bind(identity.avatar)
        .bind(identity.provider)
        .bind(identity.provider_id)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(sqlx::query_as::<_, UserRow>(
            "SELECT * FROM users WHERE provider = $1 AND provider_id = $2",
        )
        .bind(identity.provider)
        .bind(identity.provider_id)
        .fetch_one(&self.pool)
        .await?
        .into())
    }

    async fn find_by_id(&self, user_id: &str) -> Result<Option<User>, RepositoryError> {
        Ok(
            sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = $1")
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?
                .map(Into::into),
        )
    }

    async fn find_by_provider(
        &self,
        provider: &str,
        provider_id: &str,
    ) -> Result<Option<User>, RepositoryError> {
        Ok(sqlx::query_as::<_, UserRow>(
            "SELECT * FROM users WHERE provider = $1 AND provider_id = $2",
        )
        .bind(provider)
        .bind(provider_id)
        .fetch_optional(&self.pool)
        .await?
        .map(Into::into))
    }

    async fn admin_list_users(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        role: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<User>, i64), RepositoryError> {
        let pattern = q.map(|value| format!("%{value}%"));
        let rows = sqlx::query_as::<_, UserRow>(
            "SELECT u.* FROM users u
             WHERE ($1::text IS NULL OR u.email ILIKE $2 OR u.name ILIKE $2 OR u.id ILIKE $2)
               AND ($3::text IS NULL OR u.status = $3)
               AND ($4::text IS NULL OR u.role = $4)
             ORDER BY u.created_at DESC, u.id LIMIT $5 OFFSET $6",
        )
        .bind(&pattern)
        .bind(&pattern)
        .bind(status)
        .bind(role)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users u
             WHERE ($1::text IS NULL OR u.email ILIKE $2 OR u.name ILIKE $2 OR u.id ILIKE $2)
               AND ($3::text IS NULL OR u.status = $3)
               AND ($4::text IS NULL OR u.role = $4)",
        )
        .bind(&pattern)
        .bind(&pattern)
        .bind(status)
        .bind(role)
        .fetch_one(&self.pool)
        .await?;

        Ok((rows.into_iter().map(Into::into).collect(), total))
    }

    async fn admin_update_user(
        &self,
        user_id: &str,
        status: Option<&str>,
        role: Option<&str>,
    ) -> Result<Option<User>, RepositoryError> {
        let Some(existing) = self.find_by_id(user_id).await? else {
            return Ok(None);
        };
        let status = status.unwrap_or(&existing.status);
        let role = role.unwrap_or(&existing.role);

        sqlx::query("UPDATE users SET status = $1, role = $2, updated_at = $3 WHERE id = $4")
            .bind(status)
            .bind(role)
            .bind(Utc::now())
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        self.find_by_id(user_id).await
    }

    async fn admin_user_deck_summaries(
        &self,
        user_id: &str,
    ) -> Result<Vec<(Deck, i64)>, RepositoryError> {
        let rows = sqlx::query_as::<_, VocabDeckRow>(&format!(
            "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = $1 ORDER BY d.created_at, d.id"
        ))
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let deck: Deck = row.into();
                let card_count = deck.card_count;
                (deck, card_count)
            })
            .collect())
    }

    async fn admin_recent_sync_count(&self, user_id: &str) -> Result<i64, RepositoryError> {
        let since = Utc::now() - Duration::days(30);
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM sync_history WHERE user_id = $1 AND created_at >= $2",
        )
        .bind(user_id)
        .bind(since)
        .fetch_one(&self.pool)
        .await?)
    }
}

#[async_trait]
impl LearningRepository for PostgresRepositories {
    async fn upload(
        &self,
        user_id: &str,
        data: &SyncData,
        synced_at: DateTime<Utc>,
    ) -> Result<SyncCounts, RepositoryError> {
        let mut tx = self.pool.begin().await?;

        for deck in &data.decks {
            sqlx::query(
                "INSERT INTO user_decks (id, user_id, name, description, category, card_count, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                 ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name,
                    description = EXCLUDED.description, category = EXCLUDED.category,
                    card_count = EXCLUDED.card_count, updated_at = EXCLUDED.updated_at
                 WHERE user_decks.user_id = EXCLUDED.user_id",
            )
            .bind(&deck.id)
            .bind(user_id)
            .bind(&deck.name)
            .bind(&deck.description)
            .bind(&deck.category)
            .bind(deck.card_count)
            .bind(deck.created_at)
            .bind(deck.updated_at)
            .execute(&mut *tx)
            .await?;
        }

        for card in &data.cards {
            sqlx::query(
                "INSERT INTO user_cards (id, user_id, deck_id, front, back, example, pronunciation, tags,
                 srs_level, srs_status, srs_next_review, srs_interval, srs_ease, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
                 ON CONFLICT (id) DO UPDATE SET front = EXCLUDED.front, back = EXCLUDED.back,
                 example = EXCLUDED.example, pronunciation = EXCLUDED.pronunciation,
                 tags = EXCLUDED.tags, srs_level = EXCLUDED.srs_level,
                 srs_status = EXCLUDED.srs_status, srs_next_review = EXCLUDED.srs_next_review,
                 srs_interval = EXCLUDED.srs_interval, srs_ease = EXCLUDED.srs_ease,
                 updated_at = EXCLUDED.updated_at
                 WHERE user_cards.user_id = EXCLUDED.user_id",
            )
            .bind(&card.id)
            .bind(user_id)
            .bind(&card.deck_id)
            .bind(&card.front)
            .bind(&card.back)
            .bind(&card.example)
            .bind(&card.pronunciation)
            .bind(&card.tags)
            .bind(card.srs_level)
            .bind(&card.srs_status)
            .bind(card.srs_next_review)
            .bind(card.srs_interval)
            .bind(card.srs_ease)
            .bind(card.created_at)
            .bind(card.updated_at)
            .execute(&mut *tx)
            .await?;
        }

        for log in &data.review_logs {
            sqlx::query(
                "INSERT INTO review_logs (id, user_id, card_id, rating, reviewed_at, time_ms)
                 VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (id) DO NOTHING",
            )
            .bind(&log.id)
            .bind(user_id)
            .bind(&log.card_id)
            .bind(&log.rating)
            .bind(log.reviewed_at)
            .bind(log.time_ms)
            .execute(&mut *tx)
            .await?;
        }

        sqlx::query("UPDATE users SET last_sync_at = $1 WHERE id = $2")
            .bind(synced_at)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;

        Ok(SyncCounts {
            decks: data.decks.len(),
            cards: data.cards.len(),
            logs: data.review_logs.len(),
        })
    }

    async fn download(&self, user_id: &str) -> Result<SyncData, RepositoryError> {
        let decks = sqlx::query_as::<_, LegacyDeckRow>(
            "SELECT id, name, description, category, card_count, created_at, updated_at
             FROM user_decks WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
        let cards = sqlx::query_as::<_, LegacyCardRow>(
            "SELECT id, deck_id, front, back, example, pronunciation, tags, srs_level, srs_status,
                    srs_next_review, srs_interval, srs_ease, created_at, updated_at
             FROM user_cards WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
        let review_logs = sqlx::query_as::<_, LegacyReviewLogRow>(
            "SELECT id, card_id, rating, reviewed_at, time_ms FROM review_logs WHERE user_id = $1
             UNION
             SELECT id, card_id, rating, reviewed_at, time_ms FROM review_logs_v2 WHERE owner_user_id = $2",
        )
        .bind(user_id)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

        Ok(SyncData {
            decks,
            cards,
            review_logs,
            settings: None,
            sync_timestamp: Some(Utc::now()),
        })
    }

    async fn status(&self, user_id: &str) -> Result<SyncStatusResponse, RepositoryError> {
        let last_sync_at = sqlx::query_scalar("SELECT last_sync_at FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .flatten();
        let cards_count = count_pg(&self.pool, "user_cards", user_id).await?;
        let decks_count = count_pg(&self.pool, "user_decks", user_id).await?;
        Ok(SyncStatusResponse {
            last_sync_at,
            has_data: cards_count > 0,
            cards_count,
            decks_count,
        })
    }

    async fn stats(&self, user_id: &str) -> Result<UserStats, RepositoryError> {
        Ok(UserStats {
            cards_count: count_pg(&self.pool, "user_cards", user_id).await?,
            decks_count: count_pg(&self.pool, "user_decks", user_id).await?,
            reviews_count: sqlx::query_scalar(
                "SELECT COUNT(*) FROM (
                    SELECT id FROM review_logs WHERE user_id = $1
                    UNION
                    SELECT id FROM review_logs_v2 WHERE owner_user_id = $2
                 ) logs",
            )
            .bind(user_id)
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?,
        })
    }

    async fn study_daily_trend(
        &self,
        user_id: &str,
        days: i64,
    ) -> Result<Vec<DailyTrendPoint>, RepositoryError> {
        let since = Utc::now() - Duration::days(days);
        let rows = sqlx::query_as::<_, (String, i64, f64)>(
            "SELECT TO_CHAR(reviewed_at AT TIME ZONE 'UTC', 'YYYY-MM-DD') AS date,
                    COUNT(*) AS reviews,
                    AVG(CASE WHEN rating IN ('good','easy') THEN 1.0 ELSE 0.0 END)::double precision AS accuracy
             FROM review_logs_v2
             WHERE owner_user_id = $1 AND reviewed_at >= $2
             GROUP BY 1
             ORDER BY 1",
        )
        .bind(user_id)
        .bind(since)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(date, reviews, accuracy)| DailyTrendPoint {
                date,
                reviews,
                accuracy,
            })
            .collect())
    }
}

#[async_trait]
impl CoachRepository for PostgresRepositories {
    async fn coach_usage_get(&self, user_id: &str, day: &str) -> Result<u32, RepositoryError> {
        let row: Option<(i64,)> =
            sqlx::query_as("SELECT turns_used FROM coach_usage WHERE user_id = $1 AND day = $2")
                .bind(user_id)
                .bind(day)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(value,)| value.max(0) as u32).unwrap_or(0))
    }

    async fn coach_usage_try_consume(
        &self,
        user_id: &str,
        day: &str,
        limit: u32,
    ) -> Result<Option<u32>, RepositoryError> {
        if limit == 0 {
            return self.coach_usage_increment(user_id, day).await.map(Some);
        }
        let now = Utc::now().to_rfc3339();
        let row: Option<(i64,)> = sqlx::query_as(
            "INSERT INTO coach_usage (user_id, day, turns_used, updated_at)
             VALUES ($1, $2, 1, $3)
             ON CONFLICT (user_id, day)
             DO UPDATE SET turns_used = coach_usage.turns_used + 1, updated_at = EXCLUDED.updated_at
             WHERE coach_usage.turns_used < $4
             RETURNING turns_used",
        )
        .bind(user_id)
        .bind(day)
        .bind(now)
        .bind(limit as i64)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|(value,)| value.max(0) as u32))
    }

    async fn coach_usage_increment(
        &self,
        user_id: &str,
        day: &str,
    ) -> Result<u32, RepositoryError> {
        let now = Utc::now().to_rfc3339();
        let row: (i64,) = sqlx::query_as(
            "INSERT INTO coach_usage (user_id, day, turns_used, updated_at)
             VALUES ($1, $2, 1, $3)
             ON CONFLICT (user_id, day)
             DO UPDATE SET turns_used = coach_usage.turns_used + 1, updated_at = EXCLUDED.updated_at
             RETURNING turns_used",
        )
        .bind(user_id)
        .bind(day)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.0.max(0) as u32)
    }
}

#[async_trait]
impl SettingsRepository for PostgresRepositories {
    async fn get_settings(&self, user_id: &str) -> Result<UserSettings, RepositoryError> {
        Ok(sqlx::query_as::<_, UserSettingsRow>(
            "SELECT theme, language, speech_provider, speech_voice, speech_zh_voice,
                    speech_model, speech_speed, auto_play
             FROM user_settings WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?
        .map(Into::into)
        .unwrap_or_default())
    }

    async fn save_settings(
        &self,
        user_id: &str,
        settings: &UserSettings,
    ) -> Result<UserSettings, RepositoryError> {
        sqlx::query(
            "INSERT INTO user_settings (
                user_id, theme, language, speech_provider, speech_voice, speech_zh_voice,
                speech_model, speech_speed, auto_play, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
             ON CONFLICT (user_id) DO UPDATE SET
                theme = EXCLUDED.theme,
                language = EXCLUDED.language,
                speech_provider = EXCLUDED.speech_provider,
                speech_voice = EXCLUDED.speech_voice,
                speech_zh_voice = EXCLUDED.speech_zh_voice,
                speech_model = EXCLUDED.speech_model,
                speech_speed = EXCLUDED.speech_speed,
                auto_play = EXCLUDED.auto_play,
                updated_at = EXCLUDED.updated_at",
        )
        .bind(user_id)
        .bind(&settings.theme)
        .bind(&settings.language)
        .bind(&settings.speech_provider)
        .bind(&settings.speech_voice)
        .bind(&settings.speech_zh_voice)
        .bind(&settings.speech_model)
        .bind(settings.speech_speed)
        .bind(settings.auto_play)
        .bind(Utc::now())
        .execute(&self.pool)
        .await?;

        self.get_settings(user_id).await
    }
}

#[async_trait]
impl ConfigRepository for PostgresRepositories {
    async fn config_list(&self) -> Result<Vec<ConfigEntry>, RepositoryError> {
        let rows = sqlx::query_as::<_, AppConfigRow>(
            "SELECT key, value, updated_at FROM app_configs ORDER BY key ASC",
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn config_get(&self, key: &str) -> Result<Option<ConfigEntry>, RepositoryError> {
        let row = sqlx::query_as::<_, AppConfigRow>(
            "SELECT key, value, updated_at FROM app_configs WHERE key = $1",
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn config_put(&self, entry: &ConfigEntry) -> Result<(), RepositoryError> {
        let value = serde_json::to_string(&entry.value).map_err(|error| {
            RepositoryError::Persistence(format!("encode config value: {error}"))
        })?;
        sqlx::query(
            "INSERT INTO app_configs (key, value, updated_at) VALUES ($1, $2, $3)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
        )
        .bind(&entry.key)
        .bind(value)
        .bind(entry.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn config_delete(&self, key: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM app_configs WHERE key = $1")
            .bind(key)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}

#[async_trait]
impl VocabularyRepository for PostgresRepositories {
    async fn list_decks_for_user(&self, user_id: &str) -> Result<Vec<Deck>, RepositoryError> {
        let rows = sqlx::query_as::<_, VocabDeckRow>(&format!(
            "{DECK_SELECT_WITH_COUNT}
             WHERE (d.owner_user_id = $1 AND d.is_active) OR d.owner_user_id = $2
             ORDER BY (d.owner_user_id = $1) DESC, d.sort_order, d.name"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn get_deck(&self, deck_id: &str) -> Result<Option<Deck>, RepositoryError> {
        Ok(
            sqlx::query_as::<_, VocabDeckRow>(&format!("{DECK_SELECT_WITH_COUNT} WHERE d.id = $1"))
                .bind(deck_id)
                .fetch_optional(&self.pool)
                .await?
                .map(Into::into),
        )
    }

    async fn create_user_deck(
        &self,
        user_id: &str,
        req: &CreateDeckRequest,
    ) -> Result<Deck, RepositoryError> {
        let now = Utc::now();
        let id = new_prefixed_id("deck_");
        sqlx::query(
            "INSERT INTO decks (
                id, owner_user_id, source_key, name, description, color,
                version, sort_order, is_active, created_at, updated_at
             ) VALUES ($1, $2, NULL, $3, $4, $5, 1, 0, TRUE, $6, $7)",
        )
        .bind(&id)
        .bind(user_id)
        .bind(&req.name)
        .bind(req.description.as_deref().unwrap_or(""))
        .bind(req.color.as_deref())
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_deck(&id)
            .await?
            .ok_or_else(|| RepositoryError::Persistence("created deck missing".to_string()))
    }

    async fn update_user_deck(
        &self,
        user_id: &str,
        deck_id: &str,
        req: &UpdateDeckRequest,
    ) -> Result<Option<Deck>, RepositoryError> {
        let Some(existing) = self.get_deck(deck_id).await? else {
            return Ok(None);
        };
        if existing.owner_user_id != user_id {
            return Ok(None);
        }

        let now = Utc::now();
        let name = req.name.as_deref().unwrap_or(&existing.name);
        let description = req.description.as_deref().unwrap_or(&existing.description);
        let color = req.color.as_ref().or(existing.color.as_ref());

        let result = sqlx::query(
            "UPDATE decks SET name = $1, description = $2, color = $3, updated_at = $4
             WHERE id = $5 AND owner_user_id = $6",
        )
        .bind(name)
        .bind(description)
        .bind(color)
        .bind(now)
        .bind(deck_id)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }
        self.get_deck(deck_id).await
    }

    async fn delete_user_deck(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM decks WHERE id = $1 AND owner_user_id = $2")
            .bind(deck_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn list_cards(&self, deck_id: &str) -> Result<Vec<Card>, RepositoryError> {
        let rows = sqlx::query_as::<_, VocabCardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE deck_id = $1 ORDER BY created_at, id",
        )
        .bind(deck_id)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn get_card(&self, card_id: &str) -> Result<Option<Card>, RepositoryError> {
        let row = sqlx::query_as::<_, VocabCardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE id = $1",
        )
        .bind(card_id)
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn create_card(
        &self,
        deck_id: &str,
        req: &CreateCardRequest,
        examples: Vec<CardExample>,
    ) -> Result<Card, RepositoryError> {
        let now = Utc::now();
        let id = new_prefixed_id("card_");
        let empty_tags: Vec<String> = Vec::new();
        let tags = to_json_string(req.tags.as_ref().unwrap_or(&empty_tags))?;
        let examples_json = to_json_string(&examples)?;

        sqlx::query(
            "INSERT INTO cards (
                id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(&id)
        .bind(deck_id)
        .bind(&req.front)
        .bind(&req.back)
        .bind(&req.pronunciation)
        .bind(tags)
        .bind(examples_json)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_card(&id)
            .await?
            .ok_or_else(|| RepositoryError::Persistence("created card missing".to_string()))
    }

    async fn update_card(
        &self,
        card_id: &str,
        req: &UpdateCardRequest,
        examples: Option<Vec<CardExample>>,
    ) -> Result<Option<Card>, RepositoryError> {
        let Some(existing) = self.get_card(card_id).await? else {
            return Ok(None);
        };

        let now = Utc::now();
        let front = req.front.as_deref().unwrap_or(&existing.front);
        let back = req.back.as_deref().unwrap_or(&existing.back);
        let pronunciation = match &req.pronunciation {
            Some(value) => Some(value.as_str()),
            None => existing.pronunciation.as_deref(),
        };
        let tags = to_json_string(req.tags.as_ref().unwrap_or(&existing.tags))?;
        let examples_json = to_json_string(examples.as_ref().unwrap_or(&existing.examples))?;

        let result = sqlx::query(
            "UPDATE cards SET front = $1, back = $2, pronunciation = $3, tags = $4,
                    examples = $5, updated_at = $6
             WHERE id = $7",
        )
        .bind(front)
        .bind(back)
        .bind(pronunciation)
        .bind(tags)
        .bind(examples_json)
        .bind(now)
        .bind(card_id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }
        self.get_card(card_id).await
    }

    async fn delete_card(&self, card_id: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM cards WHERE id = $1")
            .bind(card_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn list_study_cards(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<Vec<StudyCard>, RepositoryError> {
        let rows = if deck_id == "all" {
            sqlx::query_as::<_, StudyCardRow>(
                "SELECT c.id, c.deck_id, c.front, c.back, c.pronunciation, c.tags, c.examples,
                        c.created_at, c.updated_at,
                        p.id AS progress_id,
                        p.owner_user_id AS progress_owner_user_id,
                        p.card_id AS progress_card_id,
                        p.srs_status AS progress_srs_status,
                        p.interval_days AS progress_interval_days,
                        p.repetitions AS progress_repetitions,
                        p.ease_factor AS progress_ease_factor,
                        p.due_date AS progress_due_date,
                        p.last_reviewed_at AS progress_last_reviewed_at,
                        p.created_at AS progress_created_at,
                        p.updated_at AS progress_updated_at
                 FROM cards c
                 JOIN decks d ON d.id = c.deck_id
                 LEFT JOIN card_progress p
                    ON p.card_id = c.id AND p.owner_user_id = $1
                 WHERE (d.owner_user_id = $2 AND d.is_active) OR d.owner_user_id = $3
                 ORDER BY c.created_at, c.id",
            )
            .bind(user_id)
            .bind(SYSTEM_OWNER_ID)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, StudyCardRow>(
                "SELECT c.id, c.deck_id, c.front, c.back, c.pronunciation, c.tags, c.examples,
                        c.created_at, c.updated_at,
                        p.id AS progress_id,
                        p.owner_user_id AS progress_owner_user_id,
                        p.card_id AS progress_card_id,
                        p.srs_status AS progress_srs_status,
                        p.interval_days AS progress_interval_days,
                        p.repetitions AS progress_repetitions,
                        p.ease_factor AS progress_ease_factor,
                        p.due_date AS progress_due_date,
                        p.last_reviewed_at AS progress_last_reviewed_at,
                        p.created_at AS progress_created_at,
                        p.updated_at AS progress_updated_at
                 FROM cards c
                 LEFT JOIN card_progress p
                    ON p.card_id = c.id AND p.owner_user_id = $1
                 WHERE c.deck_id = $2
                 ORDER BY c.created_at, c.id",
            )
            .bind(user_id)
            .bind(deck_id)
            .fetch_all(&self.pool)
            .await?
        };
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn study_queue(&self, user_id: &str, limit: i64) -> Result<StudyQueue, RepositoryError> {
        let now = Utc::now();
        let day_start = now
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .expect("midnight is a valid time")
            .and_utc();

        let rows = sqlx::query_as::<_, StudyCardRow>(
            "SELECT c.id, c.deck_id, c.front, c.back, c.pronunciation, c.tags, c.examples,
                    c.created_at, c.updated_at,
                    p.id AS progress_id, p.owner_user_id AS progress_owner_user_id,
                    p.card_id AS progress_card_id, p.srs_status AS progress_srs_status,
                    p.interval_days AS progress_interval_days, p.repetitions AS progress_repetitions,
                    p.ease_factor AS progress_ease_factor, p.due_date AS progress_due_date,
                    p.last_reviewed_at AS progress_last_reviewed_at,
                    p.created_at AS progress_created_at, p.updated_at AS progress_updated_at
             FROM cards c
             JOIN decks d ON d.id = c.deck_id
             LEFT JOIN card_progress p ON p.card_id = c.id AND p.owner_user_id = $1
             WHERE (d.owner_user_id = $2 AND d.is_active) OR d.owner_user_id = $3
             ORDER BY
               CASE WHEN p.due_date IS NOT NULL AND p.due_date <= $4 THEN 0 ELSE 1 END,
               CASE WHEN d.owner_user_id = $5 THEN 0 ELSE 1 END,
               COALESCE(p.due_date, c.created_at),
               c.id
             LIMIT $6",
        )
        .bind(user_id)
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .bind(now)
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        let cards = rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<StudyCard>, _>>()?;

        let due_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM cards c
             JOIN decks d ON d.id = c.deck_id
             LEFT JOIN card_progress p ON p.card_id = c.id AND p.owner_user_id = $1
             WHERE ((d.owner_user_id = $2 AND d.is_active) OR d.owner_user_id = $3)
               AND p.due_date IS NOT NULL AND p.due_date <= $4",
        )
        .bind(user_id)
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        let new_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM cards c
             JOIN decks d ON d.id = c.deck_id
             LEFT JOIN card_progress p ON p.card_id = c.id AND p.owner_user_id = $1
             WHERE ((d.owner_user_id = $2 AND d.is_active) OR d.owner_user_id = $3)
               AND p.id IS NULL",
        )
        .bind(user_id)
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        let total_cards: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM cards c
             JOIN decks d ON d.id = c.deck_id
             WHERE (d.owner_user_id = $1 AND d.is_active) OR d.owner_user_id = $2",
        )
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        let today_reviewed: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM review_logs_v2 WHERE owner_user_id = $1 AND reviewed_at >= $2",
        )
        .bind(user_id)
        .bind(day_start)
        .fetch_one(&self.pool)
        .await?;

        Ok(StudyQueue {
            cards,
            due_count,
            new_count,
            total_cards,
            today_reviewed,
        })
    }

    async fn upsert_card_progress(
        &self,
        user_id: &str,
        card_id: &str,
        req: &UpsertCardProgressRequest,
    ) -> Result<CardProgress, RepositoryError> {
        let now = Utc::now();
        let id = new_prefixed_id("prog_");
        sqlx::query(
            "INSERT INTO card_progress (
                id, owner_user_id, card_id, srs_status, interval_days, repetitions,
                ease_factor, due_date, last_reviewed_at, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (owner_user_id, card_id) DO UPDATE SET
                srs_status = EXCLUDED.srs_status,
                interval_days = EXCLUDED.interval_days,
                repetitions = EXCLUDED.repetitions,
                ease_factor = EXCLUDED.ease_factor,
                due_date = EXCLUDED.due_date,
                last_reviewed_at = EXCLUDED.last_reviewed_at,
                updated_at = EXCLUDED.updated_at",
        )
        .bind(&id)
        .bind(user_id)
        .bind(card_id)
        .bind(&req.srs_status)
        .bind(req.interval)
        .bind(req.repetitions)
        .bind(req.ease_factor)
        .bind(req.due_date)
        .bind(req.last_reviewed_at)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(sqlx::query_as::<_, CardProgressRow>(
            "SELECT id, owner_user_id, card_id, srs_status, interval_days, repetitions,
                    ease_factor, due_date, last_reviewed_at, created_at, updated_at
             FROM card_progress WHERE owner_user_id = $1 AND card_id = $2",
        )
        .bind(user_id)
        .bind(card_id)
        .fetch_one(&self.pool)
        .await?
        .into())
    }

    async fn create_review_log(
        &self,
        user_id: &str,
        req: &CreateReviewLogRequest,
    ) -> Result<ReviewLog, RepositoryError> {
        let id = new_prefixed_id("rev_");
        let reviewed_at = req.reviewed_at.unwrap_or_else(Utc::now);
        sqlx::query(
            "INSERT INTO review_logs_v2 (
                id, owner_user_id, card_id, deck_id, rating, time_ms, reviewed_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&id)
        .bind(user_id)
        .bind(&req.card_id)
        .bind(&req.deck_id)
        .bind(&req.rating)
        .bind(req.time_ms)
        .bind(reviewed_at)
        .execute(&self.pool)
        .await?;

        Ok(sqlx::query_as::<_, ReviewLogV2Row>(
            "SELECT id, owner_user_id, card_id, deck_id, rating, time_ms, reviewed_at
             FROM review_logs_v2 WHERE id = $1",
        )
        .bind(&id)
        .fetch_one(&self.pool)
        .await?
        .into())
    }

    async fn count_system_decks(&self) -> Result<i64, RepositoryError> {
        Ok(
            sqlx::query_scalar("SELECT COUNT(*) FROM decks WHERE owner_user_id = $1")
                .bind(SYSTEM_OWNER_ID)
                .fetch_one(&self.pool)
                .await?,
        )
    }

    async fn insert_system_deck(&self, deck: &Deck) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO decks (
                id, owner_user_id, source_key, name, description, color,
                version, sort_order, is_active, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(&deck.id)
        .bind(&deck.owner_user_id)
        .bind(&deck.source_key)
        .bind(&deck.name)
        .bind(&deck.description)
        .bind(&deck.color)
        .bind(deck.version)
        .bind(deck.sort_order)
        .bind(deck.is_active)
        .bind(deck.created_at)
        .bind(deck.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn insert_system_card(&self, card: &Card) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO cards (
                id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(&card.id)
        .bind(&card.deck_id)
        .bind(&card.front)
        .bind(&card.back)
        .bind(&card.pronunciation)
        .bind(to_json_string(&card.tags)?)
        .bind(to_json_string(&card.examples)?)
        .bind(card.created_at)
        .bind(card.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn mark_system_decks_initialized(
        &self,
        user_id: &str,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        sqlx::query("UPDATE users SET system_decks_initialized_at = $1 WHERE id = $2")
            .bind(at)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn get_system_decks_initialized_at(
        &self,
        user_id: &str,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        Ok(
            sqlx::query_scalar("SELECT system_decks_initialized_at FROM users WHERE id = $1")
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?
                .flatten(),
        )
    }

    async fn touch_last_login(
        &self,
        user_id: &str,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        sqlx::query("UPDATE users SET last_login_at = $1 WHERE id = $2")
            .bind(at)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn admin_list_system_decks(
        &self,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Deck>, i64), RepositoryError> {
        let pattern = q.map(|value| format!("%{value}%"));
        let rows = sqlx::query_as::<_, VocabDeckRow>(&format!(
            "{DECK_SELECT_WITH_COUNT}
             WHERE d.owner_user_id = $1
               AND ($2::text IS NULL OR d.name ILIKE $3 OR d.description ILIKE $3
                    OR COALESCE(d.source_key, '') ILIKE $3)
             ORDER BY d.sort_order, d.name LIMIT $4 OFFSET $5"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(&pattern)
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decks d
             WHERE d.owner_user_id = $1
               AND ($2::text IS NULL OR d.name ILIKE $3 OR d.description ILIKE $3
                    OR COALESCE(d.source_key, '') ILIKE $3)",
        )
        .bind(SYSTEM_OWNER_ID)
        .bind(&pattern)
        .bind(&pattern)
        .fetch_one(&self.pool)
        .await?;

        Ok((rows.into_iter().map(Into::into).collect(), total))
    }

    async fn admin_list_cards(
        &self,
        deck_id: &str,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Card>, i64), RepositoryError> {
        let pattern = q.map(|value| format!("%{value}%"));
        let rows = sqlx::query_as::<_, VocabCardRow>(
            "SELECT c.id, c.deck_id, c.front, c.back, c.pronunciation, c.tags, c.examples,
                    c.created_at, c.updated_at
             FROM cards c
             WHERE c.deck_id = $1
               AND ($2::text IS NULL OR c.front ILIKE $3 OR c.back ILIKE $3 OR c.tags ILIKE $3)
             ORDER BY c.created_at, c.id LIMIT $4 OFFSET $5",
        )
        .bind(deck_id)
        .bind(&pattern)
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM cards c
             WHERE c.deck_id = $1
               AND ($2::text IS NULL OR c.front ILIKE $3 OR c.back ILIKE $3 OR c.tags ILIKE $3)",
        )
        .bind(deck_id)
        .bind(&pattern)
        .bind(&pattern)
        .fetch_one(&self.pool)
        .await?;

        let cards = rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<Card>, RepositoryError>>()?;
        Ok((cards, total))
    }

    async fn admin_find_system_deck_by_source_key(
        &self,
        source_key: &str,
    ) -> Result<Option<Deck>, RepositoryError> {
        Ok(sqlx::query_as::<_, VocabDeckRow>(&format!(
            "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = $1 AND d.source_key = $2"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(source_key)
        .fetch_optional(&self.pool)
        .await?
        .map(Into::into))
    }

    async fn admin_find_system_deck_by_name(
        &self,
        name: &str,
    ) -> Result<Option<Deck>, RepositoryError> {
        Ok(sqlx::query_as::<_, VocabDeckRow>(&format!(
            "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = $1 AND d.name = $2"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(name)
        .fetch_optional(&self.pool)
        .await?
        .map(Into::into))
    }

    async fn admin_upsert_system_deck(&self, deck: &Deck) -> Result<Deck, RepositoryError> {
        sqlx::query(
            "INSERT INTO decks (
                id, owner_user_id, source_key, name, description, color,
                version, sort_order, is_active, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (id) DO UPDATE SET
                source_key = EXCLUDED.source_key,
                name = EXCLUDED.name,
                description = EXCLUDED.description,
                color = EXCLUDED.color,
                version = EXCLUDED.version,
                sort_order = EXCLUDED.sort_order,
                is_active = EXCLUDED.is_active,
                updated_at = EXCLUDED.updated_at",
        )
        .bind(&deck.id)
        .bind(&deck.owner_user_id)
        .bind(&deck.source_key)
        .bind(&deck.name)
        .bind(&deck.description)
        .bind(&deck.color)
        .bind(deck.version)
        .bind(deck.sort_order)
        .bind(deck.is_active)
        .bind(deck.created_at)
        .bind(deck.updated_at)
        .execute(&self.pool)
        .await?;

        self.get_deck(&deck.id)
            .await?
            .ok_or_else(|| RepositoryError::Persistence("upserted deck missing".to_string()))
    }

    async fn admin_delete_cards_in_deck(&self, deck_id: &str) -> Result<u64, RepositoryError> {
        let result = sqlx::query("DELETE FROM cards WHERE deck_id = $1")
            .bind(deck_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    async fn admin_delete_system_deck(&self, deck_id: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM decks WHERE id = $1 AND owner_user_id = $2")
            .bind(deck_id)
            .bind(SYSTEM_OWNER_ID)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn admin_find_card_by_front(
        &self,
        deck_id: &str,
        front: &str,
    ) -> Result<Option<Card>, RepositoryError> {
        let row = sqlx::query_as::<_, VocabCardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE deck_id = $1 AND front = $2",
        )
        .bind(deck_id)
        .bind(front)
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn admin_apply_vocabulary_import(
        &self,
        mode: ImportMode,
        decks: &[AdminVocabularyImportDeck],
        cards: &[AdminVocabularyImportCard],
    ) -> Result<ImportResult, RepositoryError> {
        let mut tx = self.pool.begin().await?;
        let result = apply_vocabulary_import_in_tx(&mut tx, mode, decks, cards).await?;
        tx.commit().await?;
        Ok(result)
    }

    async fn admin_get_setting(&self, key: &str) -> Result<Option<String>, RepositoryError> {
        let value: Option<(String,)> =
            sqlx::query_as("SELECT value FROM admin_settings WHERE key = $1")
                .bind(key)
                .fetch_optional(&self.pool)
                .await?;
        Ok(value.map(|(value,)| value))
    }

    async fn admin_put_setting(&self, key: &str, value: &str) -> Result<(), RepositoryError> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO admin_settings (key, value, updated_at) VALUES ($1, $2, $3)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
        )
        .bind(key)
        .bind(value)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn collect_job_insert(&self, job: &CollectJob) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO collect_jobs (
                id, url, proxy, status, step, error, video_id, title, language, source_url,
                caption_text, draft_cards_json, truncated, cancel_requested,
                created_at, updated_at, started_at, finished_at,
                llm_started_at, llm_chunk_done, llm_chunk_total
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                       $15, $16, $17, $18, $19, $20, $21)",
        )
        .bind(&job.id)
        .bind(&job.url)
        .bind(&job.proxy)
        .bind(&job.status)
        .bind(&job.step)
        .bind(&job.error)
        .bind(&job.video_id)
        .bind(&job.title)
        .bind(&job.language)
        .bind(&job.source_url)
        .bind(&job.caption_text)
        .bind(serde_json::to_string(&job.draft_cards).unwrap_or_else(|_| "[]".into()))
        .bind(job.truncated)
        .bind(job.cancel_requested)
        .bind(&job.created_at)
        .bind(&job.updated_at)
        .bind(&job.started_at)
        .bind(&job.finished_at)
        .bind(&job.llm_started_at)
        .bind(job.llm_chunk_done as i64)
        .bind(job.llm_chunk_total as i64)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn collect_job_update(&self, job: &CollectJob) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE collect_jobs SET
                url = $1, proxy = $2, status = $3, step = $4, error = $5, video_id = $6,
                title = $7, language = $8, source_url = $9, caption_text = $10,
                draft_cards_json = $11, truncated = $12, cancel_requested = $13,
                updated_at = $14, started_at = $15, finished_at = $16,
                llm_started_at = $17, llm_chunk_done = $18, llm_chunk_total = $19
             WHERE id = $20",
        )
        .bind(&job.url)
        .bind(&job.proxy)
        .bind(&job.status)
        .bind(&job.step)
        .bind(&job.error)
        .bind(&job.video_id)
        .bind(&job.title)
        .bind(&job.language)
        .bind(&job.source_url)
        .bind(&job.caption_text)
        .bind(serde_json::to_string(&job.draft_cards).unwrap_or_else(|_| "[]".into()))
        .bind(job.truncated)
        .bind(job.cancel_requested)
        .bind(&job.updated_at)
        .bind(&job.started_at)
        .bind(&job.finished_at)
        .bind(&job.llm_started_at)
        .bind(job.llm_chunk_done as i64)
        .bind(job.llm_chunk_total as i64)
        .bind(&job.id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn collect_job_get(&self, id: &str) -> Result<Option<CollectJob>, RepositoryError> {
        let row = sqlx::query_as::<_, CollectJobRow>(
            "SELECT id, url, proxy, status, step, error, video_id, title, language, source_url,
                    caption_text, draft_cards_json, truncated, cancel_requested,
                    created_at, updated_at, started_at, finished_at,
                    llm_started_at, llm_chunk_done, llm_chunk_total
             FROM collect_jobs WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(CollectJob::from))
    }

    async fn collect_job_delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM collect_jobs WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn collect_job_list(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<CollectJob>, i64), RepositoryError> {
        let like = q.map(|value| format!("%{value}%"));
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM collect_jobs
             WHERE ($1::text IS NULL OR status = $1)
               AND ($2::text IS NULL OR url ILIKE $3 OR COALESCE(title, '') ILIKE $3
                    OR COALESCE(video_id, '') ILIKE $3 OR id ILIKE $3)",
        )
        .bind(status)
        .bind(&like)
        .bind(&like)
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query_as::<_, CollectJobRow>(
            "SELECT id, url, proxy, status, step, error, video_id, title, language, source_url,
                    caption_text, draft_cards_json, truncated, cancel_requested,
                    created_at, updated_at, started_at, finished_at,
                    llm_started_at, llm_chunk_done, llm_chunk_total
             FROM collect_jobs
             WHERE ($1::text IS NULL OR status = $1)
               AND ($2::text IS NULL OR url ILIKE $3 OR COALESCE(title, '') ILIKE $3
                    OR COALESCE(video_id, '') ILIKE $3 OR id ILIKE $3)
             ORDER BY created_at DESC
             LIMIT $4 OFFSET $5",
        )
        .bind(status)
        .bind(&like)
        .bind(&like)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok((rows.into_iter().map(CollectJob::from).collect(), total))
    }
}

#[async_trait]
impl TypeRepository for PostgresRepositories {
    async fn type_session_insert(
        &self,
        user_id: &str,
        session: &TypeSession,
    ) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            "INSERT INTO type_sessions (
                id, owner_user_id, deck_id, deck_name, mode, total_cards, completed, skipped,
                egregious_count, avg_accuracy, avg_wpm, duration_ms, created_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&session.id)
        .bind(user_id)
        .bind(&session.deck_id)
        .bind(&session.deck_name)
        .bind(&session.mode)
        .bind(session.total_cards)
        .bind(session.completed)
        .bind(session.skipped)
        .bind(session.egregious_count)
        .bind(session.avg_accuracy)
        .bind(session.avg_wpm)
        .bind(session.duration_ms)
        .bind(session.created_at)
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn type_entries_insert(
        &self,
        user_id: &str,
        entries: &[TypeEntry],
    ) -> Result<usize, RepositoryError> {
        let mut saved = 0usize;
        for entry in entries {
            let result = sqlx::query(
                "INSERT INTO type_entries (
                    id, owner_user_id, card_id, deck_id, mode, correct_chars, wrong_chars,
                    accuracy, wpm, duration_ms, egregious, created_at
                 ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                 ON CONFLICT (id) DO NOTHING",
            )
            .bind(&entry.id)
            .bind(user_id)
            .bind(&entry.card_id)
            .bind(&entry.deck_id)
            .bind(&entry.mode)
            .bind(entry.correct_chars)
            .bind(entry.wrong_chars)
            .bind(entry.accuracy)
            .bind(entry.wpm)
            .bind(entry.duration_ms)
            .bind(entry.egregious)
            .bind(entry.created_at)
            .execute(&self.pool)
            .await?;
            if result.rows_affected() > 0 {
                saved += 1;
            }
        }
        Ok(saved)
    }

    async fn type_recent_sessions(
        &self,
        user_id: &str,
        limit: i64,
    ) -> Result<Vec<TypeSession>, RepositoryError> {
        let rows = sqlx::query_as::<_, TypeSessionRow>(
            "SELECT id, deck_id, deck_name, mode, total_cards, completed, skipped,
                    egregious_count, avg_accuracy, avg_wpm, duration_ms, created_at
             FROM type_sessions WHERE owner_user_id = $1
             ORDER BY created_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TypeSession::from).collect())
    }

    async fn type_daily_trend(
        &self,
        user_id: &str,
        days: i64,
    ) -> Result<Vec<TypeDailyTrend>, RepositoryError> {
        let since = Utc::now() - Duration::days(days);
        let rows = sqlx::query_as::<_, TypeDailyTrendRow>(
            "SELECT TO_CHAR(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD') AS date,
                    COUNT(*) AS sessions,
                    AVG(avg_accuracy)::double precision AS avg_accuracy,
                    AVG(avg_wpm)::double precision AS avg_wpm
             FROM type_sessions
             WHERE owner_user_id = $1 AND created_at >= $2
             GROUP BY 1
             ORDER BY 1",
        )
        .bind(user_id)
        .bind(since)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TypeDailyTrend::from).collect())
    }

    async fn type_mastery_rows(
        &self,
        user_id: &str,
    ) -> Result<Vec<TypeMasteryRow>, RepositoryError> {
        let rows = sqlx::query_as::<_, TypeMasteryRowDb>(
            "SELECT te.card_id,
                    SUM(te.correct_chars)::bigint AS correct_chars,
                    SUM(te.wrong_chars)::bigint AS wrong_chars,
                    SUM(CASE WHEN te.egregious THEN 1 ELSE 0 END)::bigint AS egregious_count,
                    MAX(te.created_at) AS last_practiced_at,
                    MAX(c.front) AS front
             FROM type_entries te
             LEFT JOIN cards c ON c.id = te.card_id
             WHERE te.owner_user_id = $1
             GROUP BY te.card_id",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TypeMasteryRow::from).collect())
    }

    async fn type_resume_upsert(
        &self,
        user_id: &str,
        resume: &TypeResume,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO type_resume (
                owner_user_id, deck_id, deck_name, mode, card_id, target, char_index,
                correct_chars, wrong_chars, typed_states, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (owner_user_id, deck_id) DO UPDATE SET
                deck_name = EXCLUDED.deck_name,
                mode = EXCLUDED.mode,
                card_id = EXCLUDED.card_id,
                target = EXCLUDED.target,
                char_index = EXCLUDED.char_index,
                correct_chars = EXCLUDED.correct_chars,
                wrong_chars = EXCLUDED.wrong_chars,
                typed_states = EXCLUDED.typed_states,
                updated_at = EXCLUDED.updated_at
             WHERE EXCLUDED.updated_at >= type_resume.updated_at",
        )
        .bind(user_id)
        .bind(&resume.deck_id)
        .bind(&resume.deck_name)
        .bind(&resume.mode)
        .bind(&resume.card_id)
        .bind(&resume.target)
        .bind(resume.char_index)
        .bind(resume.correct_chars)
        .bind(resume.wrong_chars)
        .bind(serde_json::to_string(&resume.typed_states).unwrap_or_else(|_| "[]".to_string()))
        .bind(resume.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn type_resume_get(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<Option<TypeResume>, RepositoryError> {
        let row = sqlx::query_as::<_, TypeResumeRow>(
            "SELECT deck_id, deck_name, mode, card_id, target, char_index,
                    correct_chars, wrong_chars, typed_states, updated_at
             FROM type_resume WHERE owner_user_id = $1 AND deck_id = $2",
        )
        .bind(user_id)
        .bind(deck_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(TypeResume::from))
    }

    async fn type_resume_delete(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<bool, RepositoryError> {
        let result =
            sqlx::query("DELETE FROM type_resume WHERE owner_user_id = $1 AND deck_id = $2")
                .bind(user_id)
                .bind(deck_id)
                .execute(&self.pool)
                .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn type_mistakes_apply(
        &self,
        user_id: &str,
        adds: &[TypeMistakeAdd],
        removes: &[String],
    ) -> Result<(usize, usize, usize), RepositoryError> {
        let now = Utc::now();
        let mut transaction = self.pool.begin().await?;
        let mut added = 0usize;
        let mut deduplicated = 0usize;

        let mut removed = 0usize;
        if !removes.is_empty() {
            let mut placeholders = Vec::with_capacity(removes.len());
            for index in 0..removes.len() {
                placeholders.push(format!("${}", index + 2));
            }
            let sql = format!(
                "DELETE FROM type_mistakes WHERE owner_user_id = $1 AND card_id IN ({})",
                placeholders.join(",")
            );
            let mut query = sqlx::query(&sql).bind(user_id);
            for card_id in removes {
                query = query.bind(card_id);
            }
            removed = query.execute(&mut *transaction).await?.rows_affected() as usize;
        }

        for add in adds {
            if let Some(entry_id) = add.entry_id.as_deref() {
                let claimed = sqlx::query(
                    "INSERT INTO type_mistake_entries (owner_user_id, entry_id, card_id, created_at)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (owner_user_id, entry_id) DO NOTHING",
                )
                .bind(user_id)
                .bind(entry_id)
                .bind(&add.card_id)
                .bind(now)
                .execute(&mut *transaction)
                .await?;
                if claimed.rows_affected() == 0 {
                    deduplicated += 1;
                    continue;
                }
            }

            let result = sqlx::query(
                "INSERT INTO type_mistakes (
                    owner_user_id, card_id, deck_id, wrong_count, last_entry_id,
                    created_at, last_wrong_at
                 ) VALUES ($1, $2, $3, 1, $4, $5, $6)
                 ON CONFLICT (owner_user_id, card_id) DO UPDATE SET
                    deck_id = EXCLUDED.deck_id,
                    wrong_count = type_mistakes.wrong_count + 1,
                    last_entry_id = EXCLUDED.last_entry_id,
                    last_wrong_at = EXCLUDED.last_wrong_at",
            )
            .bind(user_id)
            .bind(&add.card_id)
            .bind(&add.deck_id)
            .bind(add.entry_id.as_deref())
            .bind(now)
            .bind(now)
            .execute(&mut *transaction)
            .await?;
            if result.rows_affected() > 0 {
                added += 1;
            }
        }

        transaction.commit().await?;
        Ok((added, removed, deduplicated))
    }

    async fn type_mistake_list(
        &self,
        user_id: &str,
    ) -> Result<Vec<TypeMistakeRow>, RepositoryError> {
        let rows = sqlx::query_as::<_, TypeMistakeRowDb>(
            "SELECT m.card_id, m.deck_id, m.wrong_count, m.created_at, m.last_wrong_at,
                    c.front, c.back, c.pronunciation, c.tags, c.examples,
                    c.created_at AS card_created_at, c.updated_at AS card_updated_at,
                    p.id AS progress_id,
                    p.owner_user_id AS progress_owner_user_id,
                    p.card_id AS progress_card_id,
                    p.srs_status AS progress_srs_status,
                    p.interval_days AS progress_interval_days,
                    p.repetitions AS progress_repetitions,
                    p.ease_factor AS progress_ease_factor,
                    p.due_date AS progress_due_date,
                    p.last_reviewed_at AS progress_last_reviewed_at,
                    p.created_at AS progress_created_at,
                    p.updated_at AS progress_updated_at,
                    COALESCE(te.correct_chars, 0)::bigint AS correct_chars,
                    COALESCE(te.wrong_chars, 0)::bigint AS wrong_chars,
                    COALESCE(te.egregious_count, 0)::bigint AS egregious_count
             FROM type_mistakes m
             JOIN cards c ON c.id = m.card_id
             LEFT JOIN card_progress p
                ON p.card_id = c.id AND p.owner_user_id = m.owner_user_id
             LEFT JOIN (
                SELECT card_id,
                       SUM(correct_chars)::bigint AS correct_chars,
                       SUM(wrong_chars)::bigint AS wrong_chars,
                       SUM(CASE WHEN egregious THEN 1 ELSE 0 END)::bigint AS egregious_count
                FROM type_entries
                WHERE owner_user_id = $1
                GROUP BY card_id
             ) te ON te.card_id = m.card_id
             WHERE m.owner_user_id = $2
             ORDER BY m.last_wrong_at DESC, m.card_id",
        )
        .bind(user_id)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn type_mistake_count(&self, user_id: &str) -> Result<i64, RepositoryError> {
        let row: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM type_mistakes WHERE owner_user_id = $1")
                .bind(user_id)
                .fetch_one(&self.pool)
                .await?;
        Ok(row.0)
    }

    async fn type_deck_accuracy(
        &self,
        user_id: &str,
    ) -> Result<Vec<TypeDeckAccuracy>, RepositoryError> {
        let rows = sqlx::query_as::<_, TypeDeckAccuracyDb>(
            "SELECT deck_id,
                    SUM(correct_chars)::bigint AS correct_chars,
                    SUM(wrong_chars)::bigint AS wrong_chars,
                    COUNT(*) AS entries
             FROM type_entries
             WHERE owner_user_id = $1
             GROUP BY deck_id",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TypeDeckAccuracy::from).collect())
    }
}

#[async_trait]
impl HealthRepository for PostgresRepositories {
    async fn is_healthy(&self) -> bool {
        sqlx::query("SELECT 1").fetch_one(&self.pool).await.is_ok()
    }

    fn backend_name(&self) -> &'static str {
        "postgres"
    }
}

async fn count_pg(pool: &PgPool, table: &str, user_id: &str) -> Result<i64, RepositoryError> {
    let query = match table {
        "user_cards" => "SELECT COUNT(*) FROM user_cards WHERE user_id = $1",
        "user_decks" => "SELECT COUNT(*) FROM user_decks WHERE user_id = $1",
        "review_logs" => "SELECT COUNT(*) FROM review_logs WHERE user_id = $1",
        _ => {
            return Err(RepositoryError::Configuration(
                "unsupported count table".to_string(),
            ));
        }
    };
    Ok(sqlx::query_scalar(query)
        .bind(user_id)
        .fetch_one(pool)
        .await?)
}

fn import_slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut last_hyphen = false;
    for ch in name.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_hyphen = false;
        } else if !last_hyphen && !slug.is_empty() {
            slug.push('-');
            last_hyphen = true;
        }
    }
    slug.trim_matches('-').to_string()
}

async fn apply_vocabulary_import_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    mode: ImportMode,
    decks: &[AdminVocabularyImportDeck],
    cards: &[AdminVocabularyImportCard],
) -> Result<ImportResult, RepositoryError> {
    let mut result = ImportResult {
        created_decks: 0,
        updated_decks: 0,
        created_cards: 0,
        updated_cards: 0,
    };

    let mut deck_id_by_name = std::collections::HashMap::new();
    for row in decks {
        let (deck, created) = upsert_import_deck_in_tx(tx, row).await?;
        deck_id_by_name.insert(deck.name.clone(), deck.id.clone());
        if created {
            result.created_decks += 1;
        } else {
            result.updated_decks += 1;
        }
    }

    if mode == ImportMode::ReplaceDeck {
        for deck_id in deck_id_by_name.values() {
            delete_cards_in_deck_in_tx(tx, deck_id).await?;
        }
    }

    for card in cards {
        let deck_id = deck_id_by_name.get(&card.deck_name).ok_or_else(|| {
            RepositoryError::Persistence("validated deck_name missing during import".into())
        })?;

        if mode == ImportMode::Merge {
            if let Some(existing) = find_card_by_front_in_tx(tx, deck_id, &card.front).await? {
                update_card_in_tx(
                    tx,
                    &existing.id,
                    None,
                    Some(&card.back),
                    card.pronunciation.as_deref(),
                    Some(&card.tags),
                    Some(&card.examples),
                )
                .await?;
                result.updated_cards += 1;
                continue;
            }
        }

        insert_card_in_tx(
            tx,
            deck_id,
            &card.front,
            &card.back,
            card.pronunciation.as_deref(),
            &card.tags,
            &card.examples,
        )
        .await?;
        result.created_cards += 1;
    }

    Ok(result)
}

async fn find_system_deck_by_source_key_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    source_key: &str,
) -> Result<Option<Deck>, RepositoryError> {
    Ok(sqlx::query_as::<_, VocabDeckRow>(&format!(
        "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = $1 AND d.source_key = $2"
    ))
    .bind(SYSTEM_OWNER_ID)
    .bind(source_key)
    .fetch_optional(&mut **tx)
    .await?
    .map(Into::into))
}

async fn find_system_deck_by_name_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    name: &str,
) -> Result<Option<Deck>, RepositoryError> {
    Ok(sqlx::query_as::<_, VocabDeckRow>(&format!(
        "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = $1 AND d.name = $2"
    ))
    .bind(SYSTEM_OWNER_ID)
    .bind(name)
    .fetch_optional(&mut **tx)
    .await?
    .map(Into::into))
}

async fn upsert_import_deck_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    row: &AdminVocabularyImportDeck,
) -> Result<(Deck, bool), RepositoryError> {
    let existing = if let Some(source_key) = row.source_key.as_deref() {
        find_system_deck_by_source_key_in_tx(tx, source_key).await?
    } else {
        find_system_deck_by_name_in_tx(tx, &row.name).await?
    };

    let now = Utc::now();
    let (deck, created) = if let Some(mut deck) = existing {
        deck.name = row.name.clone();
        deck.description = row.description.clone();
        deck.color = row.color.clone();
        if row.source_key.is_some() {
            deck.source_key = row.source_key.clone();
        } else if deck.source_key.is_none() {
            deck.source_key = Some(import_slugify(&row.name));
        }
        deck.version += 1;
        deck.updated_at = now;
        (deck, false)
    } else {
        let source_key = row
            .source_key
            .clone()
            .or_else(|| Some(import_slugify(&row.name)));
        (
            Deck {
                id: format!("deck_{}", Uuid::new_v4().simple()),
                owner_user_id: SYSTEM_OWNER_ID.to_string(),
                source_key,
                name: row.name.clone(),
                description: row.description.clone(),
                color: row.color.clone(),
                version: 1,
                sort_order: 0,
                is_active: true,
                card_count: 0,
                created_at: now,
                updated_at: now,
            },
            true,
        )
    };

    sqlx::query(
        "INSERT INTO decks (
            id, owner_user_id, source_key, name, description, color,
            version, sort_order, is_active, created_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (id) DO UPDATE SET
            source_key = EXCLUDED.source_key,
            name = EXCLUDED.name,
            description = EXCLUDED.description,
            color = EXCLUDED.color,
            version = EXCLUDED.version,
            sort_order = EXCLUDED.sort_order,
            is_active = EXCLUDED.is_active,
            updated_at = EXCLUDED.updated_at",
    )
    .bind(&deck.id)
    .bind(&deck.owner_user_id)
    .bind(&deck.source_key)
    .bind(&deck.name)
    .bind(&deck.description)
    .bind(&deck.color)
    .bind(deck.version)
    .bind(deck.sort_order)
    .bind(deck.is_active)
    .bind(deck.created_at)
    .bind(deck.updated_at)
    .execute(&mut **tx)
    .await?;

    Ok((deck, created))
}

async fn delete_cards_in_deck_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    deck_id: &str,
) -> Result<(), RepositoryError> {
    sqlx::query("DELETE FROM cards WHERE deck_id = $1")
        .bind(deck_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn find_card_by_front_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    deck_id: &str,
    front: &str,
) -> Result<Option<Card>, RepositoryError> {
    let row = sqlx::query_as::<_, VocabCardRow>(
        "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
         FROM cards WHERE deck_id = $1 AND front = $2",
    )
    .bind(deck_id)
    .bind(front)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(TryInto::try_into).transpose()
}

async fn insert_card_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    deck_id: &str,
    front: &str,
    back: &str,
    pronunciation: Option<&str>,
    tags: &[String],
    examples: &[CardExample],
) -> Result<(), RepositoryError> {
    let now = Utc::now();
    let id = new_prefixed_id("card_");
    let tags_json = to_json_string(&tags)?;
    let examples_json = to_json_string(examples)?;

    sqlx::query(
        "INSERT INTO cards (
            id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(&id)
    .bind(deck_id)
    .bind(front)
    .bind(back)
    .bind(pronunciation)
    .bind(tags_json)
    .bind(examples_json)
    .bind(now)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn update_card_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    card_id: &str,
    front: Option<&str>,
    back: Option<&str>,
    pronunciation: Option<&str>,
    tags: Option<&[String]>,
    examples: Option<&[CardExample]>,
) -> Result<(), RepositoryError> {
    let existing = sqlx::query_as::<_, VocabCardRow>(
        "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
         FROM cards WHERE id = $1",
    )
    .bind(card_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| RepositoryError::Persistence("card missing during import update".into()))?;

    let existing_card: Card = existing.try_into()?;
    let now = Utc::now();
    let front = front.unwrap_or(&existing_card.front);
    let back = back.unwrap_or(&existing_card.back);
    let pronunciation = pronunciation.or(existing_card.pronunciation.as_deref());
    let tags = tags.unwrap_or(&existing_card.tags);
    let examples = examples.unwrap_or(&existing_card.examples);
    let tags_json = to_json_string(tags)?;
    let examples_json = to_json_string(examples)?;

    sqlx::query(
        "UPDATE cards SET front = $1, back = $2, pronunciation = $3, tags = $4,
                examples = $5, updated_at = $6
         WHERE id = $7",
    )
    .bind(front)
    .bind(back)
    .bind(pronunciation)
    .bind(tags_json)
    .bind(examples_json)
    .bind(now)
    .bind(card_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        CardData, CardExample, CreateCardRequest, CreateDeckRequest, CreateReviewLogRequest, Deck,
        DeckData, ReviewLogData, SyncData, TypeEntry, TypeResume, TypeSession, TypedCharState,
        UpsertCardProgressRequest, UserSettings,
    };

    static PG_TEST_MUTEX: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    #[tokio::test]
    async fn ink_speak_round_trip() -> Result<(), RepositoryError> {
        let _guard = PG_TEST_MUTEX.lock().await;
        let Ok(database_url) = std::env::var("MOYAN_TEST_DATABASE_URL") else {
            return Ok(());
        };
        let repo = PostgresRepositories::connect(&database_url).await?;
        let suffix = Uuid::new_v4().simple().to_string();
        let provider_id = format!("test_{suffix}");
        let email = format!("{suffix}@example.com");
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: &provider_id,
                name: "InkSpeak Test",
                email: &email,
                avatar: None,
            })
            .await?;

        assert_eq!(
            repo.find_by_id(&user.id).await?.map(|value| value.id),
            Some(user.id.clone())
        );
        assert_eq!(
            repo.find_by_provider("test", &provider_id)
                .await?
                .map(|value| value.id),
            Some(user.id.clone())
        );

        let settings = UserSettings {
            theme: Some("dusk".to_string()),
            language: Some("zh-CN".to_string()),
            speech_provider: Some("edge".to_string()),
            speech_voice: Some("en-US".to_string()),
            speech_zh_voice: None,
            speech_model: None,
            speech_speed: Some(1.1),
            auto_play: Some(true),
        };
        assert_eq!(repo.save_settings(&user.id, &settings).await?, settings);
        assert_eq!(repo.get_settings(&user.id).await?, settings);

        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: format!("Deck {suffix}"),
                    description: Some("InkSpeak test deck".to_string()),
                    color: Some("#d9573f".to_string()),
                },
            )
            .await?;
        let decks = repo.list_decks_for_user(&user.id).await?;
        assert!(decks.iter().any(|value| value.id == deck.id));

        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "quiet".to_string(),
                    back: "安静的".to_string(),
                    pronunciation: Some("/ˈkwaɪət/".to_string()),
                    tags: Some(vec!["test".to_string()]),
                    examples: None,
                },
                vec![CardExample {
                    id: format!("ex_{suffix}"),
                    sentence_en: "A quieter way to learn.".to_string(),
                    translation_zh: "更安静的学习方式。".to_string(),
                }],
            )
            .await?;
        assert_eq!(repo.list_cards(&deck.id).await?.len(), 1);

        let now = Utc::now();
        let progress = repo
            .upsert_card_progress(
                &user.id,
                &card.id,
                &UpsertCardProgressRequest {
                    srs_status: "review".to_string(),
                    interval: 3.0,
                    repetitions: 2,
                    ease_factor: 2.5,
                    due_date: now - Duration::days(1),
                    last_reviewed_at: Some(now),
                },
            )
            .await?;
        assert_eq!(progress.card_id, card.id);

        let review = repo
            .create_review_log(
                &user.id,
                &CreateReviewLogRequest {
                    card_id: card.id.clone(),
                    deck_id: deck.id.clone(),
                    rating: "good".to_string(),
                    time_ms: Some(1200),
                    reviewed_at: Some(now),
                },
            )
            .await?;
        assert_eq!(review.rating, "good");

        let queue = repo.study_queue(&user.id, 50).await?;
        assert_eq!(queue.total_cards, 1);
        assert_eq!(queue.due_count, 1);
        assert_eq!(queue.today_reviewed, 1);
        assert_eq!(queue.cards.len(), 1);
        assert_eq!(
            queue.cards[0]
                .progress
                .as_ref()
                .map(|value| value.card_id.clone()),
            Some(card.id.clone())
        );

        let trend = repo.study_daily_trend(&user.id, 7).await?;
        assert_eq!(trend.len(), 1);
        assert_eq!(trend[0].reviews, 1);
        assert_eq!(trend[0].accuracy, 1.0);

        assert_eq!(repo.coach_usage_get(&user.id, "2026-12-30").await?, 0);
        assert_eq!(
            repo.coach_usage_try_consume(&user.id, "2026-12-30", 2)
                .await?,
            Some(1)
        );
        assert_eq!(
            repo.coach_usage_try_consume(&user.id, "2026-12-30", 2)
                .await?,
            Some(2)
        );
        assert_eq!(
            repo.coach_usage_try_consume(&user.id, "2026-12-30", 2)
                .await?,
            None
        );
        assert_eq!(repo.coach_usage_increment(&user.id, "2026-12-30").await?, 3);

        let setting_key = format!("test_setting_{suffix}");
        repo.admin_put_setting(&setting_key, "1").await?;
        assert_eq!(
            repo.admin_get_setting(&setting_key).await?,
            Some("1".to_string())
        );

        let config_key = format!("test_config_{suffix}");
        let entry = ConfigEntry {
            key: config_key.clone(),
            value: serde_json::json!({"enabled": true}),
            updated_at: now,
        };
        repo.config_put(&entry).await?;
        assert_eq!(
            repo.config_get(&config_key).await?.map(|value| value.value),
            Some(entry.value.clone())
        );
        assert!(
            repo.config_list()
                .await?
                .iter()
                .any(|value| value.key == config_key)
        );
        assert!(repo.config_delete(&config_key).await?);

        let system_deck_id = format!("deck_system_{suffix}");
        let system_deck = Deck {
            id: system_deck_id.clone(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some(format!("source_{suffix}")),
            name: "System test".to_string(),
            description: String::new(),
            color: None,
            version: 1,
            sort_order: 0,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        };
        let system_count = repo.count_system_decks().await?;
        repo.insert_system_deck(&system_deck).await?;
        assert_eq!(repo.count_system_decks().await?, system_count + 1);
        repo.insert_system_card(&Card {
            id: format!("card_system_{suffix}"),
            deck_id: system_deck_id.clone(),
            front: "system".to_string(),
            back: "系统".to_string(),
            pronunciation: None,
            tags: Vec::new(),
            examples: Vec::new(),
            created_at: now,
            updated_at: now,
        })
        .await?;
        assert_eq!(repo.list_cards(&system_deck_id).await?.len(), 1);

        sqlx::query("DELETE FROM decks WHERE id = $1")
            .bind(&system_deck_id)
            .execute(&repo.pool)
            .await?;
        sqlx::query("DELETE FROM decks WHERE owner_user_id = $1")
            .bind(&user.id)
            .execute(&repo.pool)
            .await?;
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(&user.id)
            .execute(&repo.pool)
            .await?;
        sqlx::query("DELETE FROM admin_settings WHERE key = $1")
            .bind(&setting_key)
            .execute(&repo.pool)
            .await?;

        Ok(())
    }

    #[tokio::test]
    async fn admin_round_trip() -> Result<(), RepositoryError> {
        let _guard = PG_TEST_MUTEX.lock().await;
        let Ok(database_url) = std::env::var("MOYAN_TEST_DATABASE_URL") else {
            return Ok(());
        };
        let repo = PostgresRepositories::connect(&database_url).await?;
        let suffix = Uuid::new_v4().simple().to_string();
        let provider_id = format!("admin_test_{suffix}");
        let email = format!("admin_{suffix}@example.com");
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: &provider_id,
                name: "Admin Test",
                email: &email,
                avatar: None,
            })
            .await?;

        let listed = repo
            .admin_list_users(Some(&email), None, None, 0, 10)
            .await?;
        assert!(listed.0.iter().any(|value| value.id == user.id));

        let updated = repo
            .admin_update_user(&user.id, Some("disabled"), Some("admin"))
            .await?
            .expect("user should exist");
        assert_eq!(updated.status, "disabled");
        assert_eq!(updated.role, "admin");
        let filtered = repo
            .admin_list_users(None, Some("disabled"), Some("admin"), 0, 10)
            .await?;
        assert!(filtered.0.iter().any(|value| value.id == user.id));

        let user_deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: format!("Admin user deck {suffix}"),
                    description: Some("owned by user".to_string()),
                    color: None,
                },
            )
            .await?;
        let user_card = repo
            .create_card(
                &user_deck.id,
                &CreateCardRequest {
                    front: "owner".to_string(),
                    back: "所有者".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;
        assert_eq!(
            repo.get_card(&user_card.id).await?.map(|card| card.id),
            Some(user_card.id.clone())
        );
        let summaries = repo.admin_user_deck_summaries(&user.id).await?;
        let summary = summaries
            .iter()
            .find(|(deck, _)| deck.id == user_deck.id)
            .expect("user deck summary");
        assert_eq!(summary.1, 1);

        let now = Utc::now();
        sqlx::query(
            "INSERT INTO sync_history (
                id, user_id, device_id, cards_synced, decks_synced, logs_synced, created_at
             ) VALUES ($1, $2, $3, 1, 1, 0, $4)",
        )
        .bind(format!("sync_{suffix}"))
        .bind(&user.id)
        .bind("test-device")
        .bind(now)
        .execute(&repo.pool)
        .await?;
        assert_eq!(repo.admin_recent_sync_count(&user.id).await?, 1);

        let system_deck = Deck {
            id: format!("deck_admin_{suffix}"),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some(format!("admin_source_{suffix}")),
            name: format!("Admin Deck {suffix}"),
            description: "admin deck".to_string(),
            color: Some("#d9573f".to_string()),
            version: 1,
            sort_order: 0,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        };
        repo.admin_upsert_system_deck(&system_deck).await?;
        assert_eq!(
            repo.admin_find_system_deck_by_source_key(system_deck.source_key.as_deref().unwrap())
                .await?
                .map(|deck| deck.id),
            Some(system_deck.id.clone())
        );
        assert_eq!(
            repo.admin_find_system_deck_by_name(&system_deck.name)
                .await?
                .map(|deck| deck.id),
            Some(system_deck.id.clone())
        );
        let listed_decks = repo
            .admin_list_system_decks(Some(&system_deck.name), 0, 10)
            .await?;
        assert!(listed_decks.0.iter().any(|deck| deck.id == system_deck.id));

        let system_card = repo
            .create_card(
                &system_deck.id,
                &CreateCardRequest {
                    front: format!("front_{suffix}"),
                    back: "系统卡片".to_string(),
                    pronunciation: None,
                    tags: Some(vec!["admin".to_string()]),
                    examples: None,
                },
                Vec::new(),
            )
            .await?;
        let listed_cards = repo
            .admin_list_cards(&system_deck.id, Some(&system_card.front), 0, 10)
            .await?;
        assert_eq!(listed_cards.0.len(), 1);
        assert_eq!(
            repo.admin_find_card_by_front(&system_deck.id, &system_card.front)
                .await?
                .map(|card| card.id),
            Some(system_card.id.clone())
        );
        assert_eq!(repo.admin_delete_cards_in_deck(&system_deck.id).await?, 1);
        assert!(repo.admin_delete_system_deck(&system_deck.id).await?);

        let import_source = format!("import_source_{suffix}");
        let import_name = format!("Import Deck {suffix}");
        let import_deck = AdminVocabularyImportDeck {
            name: import_name.clone(),
            description: "imported".to_string(),
            color: None,
            source_key: Some(import_source.clone()),
        };
        let import_card = AdminVocabularyImportCard {
            deck_name: import_name.clone(),
            front: format!("import_{suffix}"),
            back: "导入".to_string(),
            pronunciation: None,
            tags: vec!["import".to_string()],
            examples: Vec::new(),
        };
        let created = repo
            .admin_apply_vocabulary_import(
                ImportMode::Merge,
                std::slice::from_ref(&import_deck),
                std::slice::from_ref(&import_card),
            )
            .await?;
        assert_eq!(created.created_decks, 1);
        assert_eq!(created.created_cards, 1);

        let mut updated_card = import_card.clone();
        updated_card.back = "更新".to_string();
        let merged = repo
            .admin_apply_vocabulary_import(
                ImportMode::Merge,
                std::slice::from_ref(&import_deck),
                std::slice::from_ref(&updated_card),
            )
            .await?;
        assert_eq!(merged.updated_decks, 1);
        assert_eq!(merged.updated_cards, 1);

        let mut replacement = import_card.clone();
        replacement.front = format!("replacement_{suffix}");
        let replaced = repo
            .admin_apply_vocabulary_import(
                ImportMode::ReplaceDeck,
                std::slice::from_ref(&import_deck),
                std::slice::from_ref(&replacement),
            )
            .await?;
        assert_eq!(replaced.updated_decks, 1);
        assert_eq!(replaced.created_cards, 1);
        let imported_deck = repo
            .admin_find_system_deck_by_source_key(&import_source)
            .await?
            .expect("imported deck");
        let imported_cards = repo.list_cards(&imported_deck.id).await?;
        assert_eq!(imported_cards.len(), 1);
        assert_eq!(imported_cards[0].front, replacement.front);

        let collect_job = CollectJob {
            id: format!("job_{suffix}"),
            url: "https://example.com/video".to_string(),
            proxy: None,
            status: "queued".to_string(),
            step: "queued".to_string(),
            error: None,
            video_id: Some("video".to_string()),
            title: Some("Collect Job".to_string()),
            language: Some("en".to_string()),
            source_url: None,
            caption_text: Some("caption".to_string()),
            draft_cards: vec![DraftCard {
                front: "draft".to_string(),
                back: "草稿".to_string(),
                pronunciation: None,
                tags: vec!["collect".to_string()],
                examples: Vec::new(),
            }],
            truncated: false,
            cancel_requested: false,
            created_at: now.to_rfc3339(),
            updated_at: now.to_rfc3339(),
            started_at: None,
            finished_at: None,
            llm_started_at: None,
            llm_chunk_done: 0,
            llm_chunk_total: 2,
        };
        repo.collect_job_insert(&collect_job).await?;
        assert_eq!(
            repo.collect_job_get(&collect_job.id)
                .await?
                .map(|job| job.draft_cards.len()),
            Some(1)
        );
        let listed_jobs = repo
            .collect_job_list(Some("Collect Job"), Some("queued"), 0, 10)
            .await?;
        assert!(listed_jobs.0.iter().any(|job| job.id == collect_job.id));
        let mut finished_job = collect_job.clone();
        finished_job.status = "done".to_string();
        finished_job.step = "done".to_string();
        finished_job.cancel_requested = true;
        repo.collect_job_update(&finished_job).await?;
        let fetched_job = repo
            .collect_job_get(&collect_job.id)
            .await?
            .expect("collect job");
        assert_eq!(fetched_job.status, "done");
        assert!(fetched_job.cancel_requested);
        assert!(repo.collect_job_delete(&collect_job.id).await?);

        sqlx::query("DELETE FROM decks WHERE owner_user_id = $1")
            .bind(&user.id)
            .execute(&repo.pool)
            .await?;
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(&user.id)
            .execute(&repo.pool)
            .await?;
        sqlx::query("DELETE FROM decks WHERE id = $1")
            .bind(&imported_deck.id)
            .execute(&repo.pool)
            .await?;

        Ok(())
    }

    #[tokio::test]
    async fn legacy_sync_and_typing_round_trip() -> Result<(), RepositoryError> {
        let _guard = PG_TEST_MUTEX.lock().await;
        let Ok(database_url) = std::env::var("MOYAN_TEST_DATABASE_URL") else {
            return Ok(());
        };
        let repo = PostgresRepositories::connect(&database_url).await?;
        let suffix = Uuid::new_v4().simple().to_string();
        let provider_id = format!("sync_test_{suffix}");
        let email = format!("sync_{suffix}@example.com");
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: &provider_id,
                name: "Sync Test",
                email: &email,
                avatar: None,
            })
            .await?;
        let now = Utc::now();

        let sync_deck_id = format!("sync_deck_{suffix}");
        let sync_card_id = format!("sync_card_{suffix}");
        let sync = SyncData {
            decks: vec![DeckData {
                id: sync_deck_id.clone(),
                name: "Legacy Deck".to_string(),
                description: Some("legacy".to_string()),
                category: Some("test".to_string()),
                card_count: 1,
                created_at: now,
                updated_at: now,
            }],
            cards: vec![CardData {
                id: sync_card_id.clone(),
                deck_id: sync_deck_id.clone(),
                front: "legacy".to_string(),
                back: "旧版".to_string(),
                example: Some("Legacy example".to_string()),
                pronunciation: None,
                tags: Some("[\"legacy\"]".to_string()),
                srs_level: 1,
                srs_status: "review".to_string(),
                srs_next_review: Some(now),
                srs_interval: 2.5,
                srs_ease: 2.4,
                created_at: now,
                updated_at: now,
            }],
            review_logs: vec![ReviewLogData {
                id: format!("sync_log_{suffix}"),
                card_id: sync_card_id.clone(),
                rating: "good".to_string(),
                reviewed_at: now,
                time_ms: Some(900),
            }],
            settings: None,
            sync_timestamp: None,
        };
        let counts = repo.upload(&user.id, &sync, now).await?;
        assert_eq!((counts.decks, counts.cards, counts.logs), (1, 1, 1));
        let downloaded = repo.download(&user.id).await?;
        assert_eq!(downloaded.decks.len(), 1);
        assert_eq!(downloaded.cards.len(), 1);
        assert_eq!(downloaded.review_logs.len(), 1);
        assert_eq!(downloaded.decks[0].id, sync_deck_id);
        assert_eq!(downloaded.cards[0].id, sync_card_id);

        let status = repo.status(&user.id).await?;
        assert!(status.has_data);
        assert_eq!(status.cards_count, 1);
        assert_eq!(status.decks_count, 1);
        assert!(status.last_sync_at.is_some());
        let stats = repo.stats(&user.id).await?;
        assert_eq!(stats.cards_count, 1);
        assert_eq!(stats.decks_count, 1);
        assert_eq!(stats.reviews_count, 1);

        let vocab_deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: format!("Typing Deck {suffix}"),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let vocab_card = repo
            .create_card(
                &vocab_deck.id,
                &CreateCardRequest {
                    front: "typing".to_string(),
                    back: "打字".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;

        let session = TypeSession {
            id: format!("type_session_{suffix}"),
            deck_id: Some(vocab_deck.id.clone()),
            deck_name: Some(vocab_deck.name.clone()),
            mode: "typing".to_string(),
            total_cards: 1,
            completed: 1,
            skipped: 0,
            egregious_count: 0,
            avg_accuracy: 0.9,
            avg_wpm: 45.0,
            duration_ms: 12000,
            created_at: now,
        };
        assert!(repo.type_session_insert(&user.id, &session).await?);
        assert!(!repo.type_session_insert(&user.id, &session).await?);

        let entry = TypeEntry {
            id: format!("type_entry_{suffix}"),
            card_id: vocab_card.id.clone(),
            deck_id: vocab_deck.id.clone(),
            mode: "typing".to_string(),
            correct_chars: 9,
            wrong_chars: 1,
            accuracy: 0.9,
            wpm: 45.0,
            duration_ms: 1000,
            egregious: false,
            created_at: now,
        };
        assert_eq!(
            repo.type_entries_insert(&user.id, std::slice::from_ref(&entry))
                .await?,
            1
        );
        assert_eq!(
            repo.type_entries_insert(&user.id, std::slice::from_ref(&entry))
                .await?,
            0
        );

        let sessions = repo.type_recent_sessions(&user.id, 10).await?;
        assert_eq!(sessions.len(), 1);
        let trend = repo.type_daily_trend(&user.id, 7).await?;
        assert_eq!(trend.len(), 1);
        assert_eq!(trend[0].sessions, 1);
        assert!((trend[0].avg_accuracy - 0.9).abs() < 1e-9);
        let mastery = repo.type_mastery_rows(&user.id).await?;
        assert_eq!(mastery.len(), 1);
        assert_eq!(mastery[0].card_id, vocab_card.id);
        assert_eq!(mastery[0].correct_chars, 9);
        assert_eq!(mastery[0].wrong_chars, 1);
        assert_eq!(mastery[0].front.as_deref(), Some("typing"));
        let accuracy = repo.type_deck_accuracy(&user.id).await?;
        assert_eq!(accuracy.len(), 1);
        assert_eq!(accuracy[0].deck_id, vocab_deck.id);
        assert_eq!(accuracy[0].entries, 1);

        let resume = TypeResume {
            deck_id: vocab_deck.id.clone(),
            deck_name: Some(vocab_deck.name.clone()),
            mode: "typing".to_string(),
            card_id: vocab_card.id.clone(),
            target: "typing".to_string(),
            char_index: 3,
            correct_chars: 3,
            wrong_chars: 0,
            typed_states: vec![TypedCharState {
                state: "correct".to_string(),
                input_char: Some("t".to_string()),
            }],
            updated_at: now,
        };
        repo.type_resume_upsert(&user.id, &resume).await?;
        let fetched_resume = repo
            .type_resume_get(&user.id, &vocab_deck.id)
            .await?
            .expect("typing resume");
        assert_eq!(fetched_resume.char_index, 3);
        assert_eq!(fetched_resume.typed_states.len(), 1);
        assert!(repo.type_resume_delete(&user.id, &vocab_deck.id).await?);

        let add = TypeMistakeAdd {
            card_id: vocab_card.id.clone(),
            deck_id: vocab_deck.id.clone(),
            entry_id: Some(entry.id.clone()),
        };
        assert_eq!(
            repo.type_mistakes_apply(&user.id, std::slice::from_ref(&add), &[])
                .await?,
            (1, 0, 0)
        );
        assert_eq!(
            repo.type_mistakes_apply(&user.id, std::slice::from_ref(&add), &[])
                .await?,
            (0, 0, 1)
        );
        let mistakes = repo.type_mistake_list(&user.id).await?;
        assert_eq!(mistakes.len(), 1);
        assert_eq!(mistakes[0].card.id, vocab_card.id);
        assert_eq!(mistakes[0].wrong_count, 1);
        assert_eq!(mistakes[0].correct_chars, 9);
        assert_eq!(repo.type_mistake_count(&user.id).await?, 1);
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[], std::slice::from_ref(&vocab_card.id))
                .await?,
            (0, 1, 0)
        );
        assert_eq!(repo.type_mistake_count(&user.id).await?, 0);

        sqlx::query("DELETE FROM decks WHERE owner_user_id = $1")
            .bind(&user.id)
            .execute(&repo.pool)
            .await?;
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(&user.id)
            .execute(&repo.pool)
            .await?;

        Ok(())
    }
}
