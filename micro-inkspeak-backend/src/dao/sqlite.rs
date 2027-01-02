use chrono::{DateTime, Duration, Utc};
use serde::{Serialize, de::DeserializeOwned};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use uuid::Uuid;

use async_trait::async_trait;

use crate::dao::{
    AdminVocabularyImportCard, AdminVocabularyImportDeck, Card, CardData, CardExample,
    CardProgress, CollectJob, ConfigEntry, CreateCardRequest, CreateDeckRequest,
    CreateReviewLogRequest, DailyTrendPoint, Deck, DeckData, DraftCard, ImportMode, ImportResult,
    ReviewLog, ReviewLogData, SYSTEM_OWNER_ID, StudyCard, StudyQueue, SyncData, SyncStatusResponse,
    TypeDailyTrend, TypeDeckAccuracy, TypeEntry, TypeMasteryRow, TypeMistakeAdd, TypeMistakeRow,
    TypeResume, TypeSession, UpdateCardRequest, UpdateDeckRequest, UpsertCardProgressRequest, User,
    UserIdentity, UserSettings, UserStats,
};
use crate::dao::{
    CoachRepository, ConfigRepository, HealthRepository, LearningRepository, RepositoryError,
    SettingsRepository, SyncCounts, TypeRepository, UserRepository, VocabularyRepository,
};

#[derive(Clone)]
pub struct SqliteRepositories {
    pool: SqlitePool,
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
struct DeckRow {
    id: String,
    name: String,
    description: Option<String>,
    category: Option<String>,
    card_count: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<DeckRow> for DeckData {
    fn from(row: DeckRow) -> Self {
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
struct CardRow {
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

impl From<CardRow> for CardData {
    fn from(row: CardRow) -> Self {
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
struct ReviewLogRow {
    id: String,
    card_id: String,
    rating: String,
    reviewed_at: DateTime<Utc>,
    time_ms: Option<i32>,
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

impl From<ReviewLogRow> for ReviewLogData {
    fn from(row: ReviewLogRow) -> Self {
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
struct VocabDeckRow {
    id: String,
    owner_user_id: String,
    source_key: Option<String>,
    name: String,
    description: String,
    color: Option<String>,
    version: i32,
    sort_order: i32,
    is_active: i64,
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
            is_active: row.is_active != 0,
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

const ADMIN_DECK_FILTER: &str = "d.owner_user_id = ?
    AND (? IS NULL OR d.name LIKE ? OR d.description LIKE ? OR d.source_key LIKE ?)";

const ADMIN_CARD_FILTER: &str = "c.deck_id = ?
    AND (? IS NULL OR c.front LIKE ? OR c.back LIKE ? OR c.tags LIKE ?)";

const ADMIN_USER_FILTER: &str = "(? IS NULL OR u.email LIKE ? OR u.name LIKE ? OR u.id LIKE ?)
    AND (? IS NULL OR u.status = ?)
    AND (? IS NULL OR u.role = ?)";

impl SqliteRepositories {
    pub async fn connect(database_url: &str) -> Result<Self, RepositoryError> {
        let mut options = database_url
            .parse::<SqliteConnectOptions>()?
            .create_if_missing(true);

        let filename = options.get_filename().to_path_buf();
        let is_in_memory = database_url.contains(":memory:");
        if !filename.as_os_str().is_empty() && filename != std::path::Path::new(":memory:") {
            let path = filename.as_path();
            if !path.is_absolute() {
                options = options.filename(std::env::current_dir()?.join(path));
            }
            if let Some(parent) = options.get_filename().parent() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let pool = SqlitePoolOptions::new()
            .max_connections(if is_in_memory { 1 } else { 5 })
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations_sqlite").run(&pool).await?;
        Ok(Self { pool })
    }
}

impl From<std::io::Error> for RepositoryError {
    fn from(error: std::io::Error) -> Self {
        Self::Persistence(error.to_string())
    }
}

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        Self::Persistence(error.to_string())
    }
}

impl From<sqlx::migrate::MigrateError> for RepositoryError {
    fn from(error: sqlx::migrate::MigrateError) -> Self {
        Self::Persistence(error.to_string())
    }
}

#[async_trait]
impl UserRepository for SqliteRepositories {
    async fn find_or_create(&self, identity: UserIdentity<'_>) -> Result<User, RepositoryError> {
        let now = Utc::now();
        sqlx::query(
            "INSERT INTO users (id, email, name, avatar, provider, provider_id, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(provider, provider_id) DO UPDATE SET
             email = excluded.email, name = excluded.name, avatar = excluded.avatar,
             updated_at = excluded.updated_at",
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
            "SELECT * FROM users WHERE provider = ? AND provider_id = ?",
        )
        .bind(identity.provider)
        .bind(identity.provider_id)
        .fetch_one(&self.pool)
        .await?
        .into())
    }

    async fn find_by_id(&self, user_id: &str) -> Result<Option<User>, RepositoryError> {
        Ok(
            sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = ?")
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
            "SELECT * FROM users WHERE provider = ? AND provider_id = ?",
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
        let rows = sqlx::query_as::<_, UserRow>(&format!(
            "SELECT u.* FROM users u WHERE {ADMIN_USER_FILTER}
             ORDER BY u.created_at DESC, u.id LIMIT ? OFFSET ?"
        ))
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(status)
        .bind(status)
        .bind(role)
        .bind(role)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM users u WHERE {ADMIN_USER_FILTER}"
        ))
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(status)
        .bind(status)
        .bind(role)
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

        sqlx::query("UPDATE users SET status = ?, role = ?, updated_at = ? WHERE id = ?")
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
            "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = ? ORDER BY d.created_at, d.id"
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
            "SELECT COUNT(*) FROM sync_history WHERE user_id = ? AND created_at >= ?",
        )
        .bind(user_id)
        .bind(since)
        .fetch_one(&self.pool)
        .await?)
    }
}

#[async_trait]
impl LearningRepository for SqliteRepositories {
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
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT(id) DO UPDATE SET name = excluded.name, description = excluded.description,
                 category = excluded.category, card_count = excluded.card_count, updated_at = excluded.updated_at
                 WHERE user_decks.user_id = excluded.user_id",
            )
            .bind(&deck.id).bind(user_id).bind(&deck.name).bind(&deck.description)
            .bind(&deck.category).bind(deck.card_count).bind(deck.created_at).bind(deck.updated_at)
            .execute(&mut *tx).await?;
        }

        for card in &data.cards {
            sqlx::query(
                "INSERT INTO user_cards (id, user_id, deck_id, front, back, example, pronunciation, tags,
                 srs_level, srs_status, srs_next_review, srs_interval, srs_ease, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT(id) DO UPDATE SET front = excluded.front, back = excluded.back,
                 example = excluded.example, pronunciation = excluded.pronunciation, tags = excluded.tags,
                 srs_level = excluded.srs_level, srs_status = excluded.srs_status,
                 srs_next_review = excluded.srs_next_review, srs_interval = excluded.srs_interval,
                 srs_ease = excluded.srs_ease, updated_at = excluded.updated_at
                 WHERE user_cards.user_id = excluded.user_id",
            )
            .bind(&card.id).bind(user_id).bind(&card.deck_id).bind(&card.front).bind(&card.back)
            .bind(&card.example).bind(&card.pronunciation).bind(&card.tags).bind(card.srs_level)
            .bind(&card.srs_status).bind(card.srs_next_review).bind(card.srs_interval)
            .bind(card.srs_ease).bind(card.created_at).bind(card.updated_at)
            .execute(&mut *tx).await?;
        }

        for log in &data.review_logs {
            sqlx::query(
                "INSERT INTO review_logs (id, user_id, card_id, rating, reviewed_at, time_ms)
                 VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO NOTHING",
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

        sqlx::query("UPDATE users SET last_sync_at = ? WHERE id = ?")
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
        let decks = sqlx::query_as::<_, DeckRow>(
            "SELECT id, name, description, category, card_count, created_at, updated_at FROM user_decks WHERE user_id = ?",
        ).bind(user_id).fetch_all(&self.pool).await?.into_iter().map(Into::into).collect();
        let cards = sqlx::query_as::<_, CardRow>(
            "SELECT id, deck_id, front, back, example, pronunciation, tags, srs_level, srs_status,
             srs_next_review, srs_interval, srs_ease, created_at, updated_at FROM user_cards WHERE user_id = ?",
        ).bind(user_id).fetch_all(&self.pool).await?.into_iter().map(Into::into).collect();
        let review_logs = sqlx::query_as::<_, ReviewLogRow>(
            "SELECT id, card_id, rating, reviewed_at, time_ms FROM review_logs WHERE user_id = ?
             UNION
             SELECT id, card_id, rating, reviewed_at, time_ms FROM review_logs_v2 WHERE owner_user_id = ?",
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
        let last_sync_at = sqlx::query_scalar("SELECT last_sync_at FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .flatten();
        let cards_count = count(&self.pool, "user_cards", user_id).await?;
        let decks_count = count(&self.pool, "user_decks", user_id).await?;
        Ok(SyncStatusResponse {
            last_sync_at,
            has_data: cards_count > 0,
            cards_count,
            decks_count,
        })
    }

    async fn stats(&self, user_id: &str) -> Result<UserStats, RepositoryError> {
        Ok(UserStats {
            cards_count: count(&self.pool, "user_cards", user_id).await?,
            decks_count: count(&self.pool, "user_decks", user_id).await?,
            reviews_count: sqlx::query_scalar(
                "SELECT COUNT(*) FROM (
                    SELECT id FROM review_logs WHERE user_id = ?
                    UNION
                    SELECT id FROM review_logs_v2 WHERE owner_user_id = ?
                 )",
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
            "SELECT date(reviewed_at) AS date, COUNT(*) AS reviews,
                    AVG(CASE WHEN rating IN ('good','easy') THEN 1.0 ELSE 0.0 END) AS accuracy
             FROM review_logs_v2
             WHERE owner_user_id = ? AND reviewed_at >= ?
             GROUP BY date(reviewed_at)
             ORDER BY date",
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
impl CoachRepository for SqliteRepositories {
    async fn coach_usage_get(&self, user_id: &str, day: &str) -> Result<u32, RepositoryError> {
        let row: Option<(i64,)> =
            sqlx::query_as("SELECT turns_used FROM coach_usage WHERE user_id = ? AND day = ?")
                .bind(user_id)
                .bind(day)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(v,)| v.max(0) as u32).unwrap_or(0))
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
             VALUES (?, ?, 1, ?)
             ON CONFLICT(user_id, day)
             DO UPDATE SET turns_used = turns_used + 1, updated_at = excluded.updated_at
             WHERE coach_usage.turns_used < ?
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
             VALUES (?, ?, 1, ?)
             ON CONFLICT(user_id, day)
             DO UPDATE SET turns_used = turns_used + 1, updated_at = excluded.updated_at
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
impl SettingsRepository for SqliteRepositories {
    async fn get_settings(&self, user_id: &str) -> Result<UserSettings, RepositoryError> {
        Ok(sqlx::query_as::<_, UserSettingsRow>(
            "SELECT theme, language, speech_provider, speech_voice, speech_zh_voice,
             speech_model, speech_speed, auto_play
             FROM user_settings WHERE user_id = ?",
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(user_id) DO UPDATE SET
                theme = excluded.theme,
                language = excluded.language,
                speech_provider = excluded.speech_provider,
                speech_voice = excluded.speech_voice,
                speech_zh_voice = excluded.speech_zh_voice,
                speech_model = excluded.speech_model,
                speech_speed = excluded.speech_speed,
                auto_play = excluded.auto_play,
                updated_at = excluded.updated_at",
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
impl VocabularyRepository for SqliteRepositories {
    async fn list_decks_for_user(&self, user_id: &str) -> Result<Vec<Deck>, RepositoryError> {
        let rows = sqlx::query_as::<_, VocabDeckRow>(&format!(
            "{DECK_SELECT_WITH_COUNT}
             WHERE (d.owner_user_id = ? AND d.is_active = 1) OR d.owner_user_id = ?
             ORDER BY (d.owner_user_id = ?) DESC, d.sort_order, d.name"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .bind(SYSTEM_OWNER_ID)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn get_deck(&self, deck_id: &str) -> Result<Option<Deck>, RepositoryError> {
        Ok(
            sqlx::query_as::<_, VocabDeckRow>(&format!("{DECK_SELECT_WITH_COUNT} WHERE d.id = ?"))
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
             ) VALUES (?, ?, NULL, ?, ?, ?, 1, 0, 1, ?, ?)",
        )
        .bind(&id)
        .bind(user_id)
        .bind(&req.name)
        .bind(req.description.as_deref().unwrap_or(""))
        .bind(&req.color)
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
            "UPDATE decks SET name = ?, description = ?, color = ?, updated_at = ?
             WHERE id = ? AND owner_user_id = ?",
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
        let result = sqlx::query("DELETE FROM decks WHERE id = ? AND owner_user_id = ?")
            .bind(deck_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        // Clean up sync shadow tables; the deck/card rows there have no FK to the
        // vocabulary catalog, so they would otherwise survive as orphans.
        sqlx::query("DELETE FROM user_decks WHERE id = ?")
            .bind(deck_id)
            .execute(&self.pool)
            .await?;
        sqlx::query("DELETE FROM user_cards WHERE deck_id = ?")
            .bind(deck_id)
            .execute(&self.pool)
            .await?;
        Ok(true)
    }

    async fn list_cards(&self, deck_id: &str) -> Result<Vec<Card>, RepositoryError> {
        let rows = sqlx::query_as::<_, VocabCardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE deck_id = ? ORDER BY created_at, id",
        )
        .bind(deck_id)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn get_card(&self, card_id: &str) -> Result<Option<Card>, RepositoryError> {
        let row = sqlx::query_as::<_, VocabCardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE id = ?",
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
        let tags = to_json_string(req.tags.as_ref().unwrap_or(&Vec::new()))?;
        let examples_json = to_json_string(&examples)?;

        sqlx::query(
            "INSERT INTO cards (
                id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
            "UPDATE cards SET front = ?, back = ?, pronunciation = ?, tags = ?, examples = ?,
             updated_at = ? WHERE id = ?",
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
        let result = sqlx::query("DELETE FROM cards WHERE id = ?")
            .bind(card_id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        sqlx::query("DELETE FROM user_cards WHERE id = ?")
            .bind(card_id)
            .execute(&self.pool)
            .await?;
        Ok(true)
    }

    async fn list_study_cards(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<Vec<StudyCard>, RepositoryError> {
        let rows = if deck_id == "all" {
            // "全部"模式：与日常练习词库一致（系统词库 + 用户启用的 deck）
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
                    ON p.card_id = c.id AND p.owner_user_id = ?
                 WHERE (d.owner_user_id = ? AND d.is_active = 1) OR d.owner_user_id = ?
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
                    ON p.card_id = c.id AND p.owner_user_id = ?
                 WHERE c.deck_id = ?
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
             LEFT JOIN card_progress p ON p.card_id = c.id AND p.owner_user_id = ?
             WHERE (d.owner_user_id = ? AND d.is_active = 1) OR d.owner_user_id = ?
             ORDER BY
               CASE WHEN p.due_date IS NOT NULL AND p.due_date <= ? THEN 0 ELSE 1 END,
               CASE WHEN d.owner_user_id = ? THEN 0 ELSE 1 END,
               COALESCE(p.due_date, c.created_at),
               c.id
             LIMIT ?",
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
             LEFT JOIN card_progress p ON p.card_id = c.id AND p.owner_user_id = ?
             WHERE ((d.owner_user_id = ? AND d.is_active = 1) OR d.owner_user_id = ?)
               AND p.due_date IS NOT NULL AND p.due_date <= ?",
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
             LEFT JOIN card_progress p ON p.card_id = c.id AND p.owner_user_id = ?
             WHERE ((d.owner_user_id = ? AND d.is_active = 1) OR d.owner_user_id = ?)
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
             WHERE (d.owner_user_id = ? AND d.is_active = 1) OR d.owner_user_id = ?",
        )
        .bind(SYSTEM_OWNER_ID)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        let today_reviewed: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM review_logs_v2 WHERE owner_user_id = ? AND reviewed_at >= ?",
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(owner_user_id, card_id) DO UPDATE SET
                srs_status = excluded.srs_status,
                interval_days = excluded.interval_days,
                repetitions = excluded.repetitions,
                ease_factor = excluded.ease_factor,
                due_date = excluded.due_date,
                last_reviewed_at = excluded.last_reviewed_at,
                updated_at = excluded.updated_at",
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
             FROM card_progress WHERE owner_user_id = ? AND card_id = ?",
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?)",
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
             FROM review_logs_v2 WHERE id = ?",
        )
        .bind(&id)
        .fetch_one(&self.pool)
        .await?
        .into())
    }

    async fn count_system_decks(&self) -> Result<i64, RepositoryError> {
        Ok(
            sqlx::query_scalar("SELECT COUNT(*) FROM decks WHERE owner_user_id = ?")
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&deck.id)
        .bind(&deck.owner_user_id)
        .bind(&deck.source_key)
        .bind(&deck.name)
        .bind(&deck.description)
        .bind(&deck.color)
        .bind(deck.version)
        .bind(deck.sort_order)
        .bind(if deck.is_active { 1 } else { 0 })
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
        sqlx::query("UPDATE users SET system_decks_initialized_at = ? WHERE id = ?")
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
            sqlx::query_scalar("SELECT system_decks_initialized_at FROM users WHERE id = ?")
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
        sqlx::query("UPDATE users SET last_login_at = ? WHERE id = ?")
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
            "{DECK_SELECT_WITH_COUNT} WHERE {ADMIN_DECK_FILTER}
             ORDER BY d.sort_order, d.name LIMIT ? OFFSET ?"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM decks d WHERE {ADMIN_DECK_FILTER}"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(&pattern)
        .bind(&pattern)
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
        let rows = sqlx::query_as::<_, VocabCardRow>(&format!(
            "SELECT c.id, c.deck_id, c.front, c.back, c.pronunciation, c.tags, c.examples,
                    c.created_at, c.updated_at
             FROM cards c WHERE {ADMIN_CARD_FILTER}
             ORDER BY c.created_at, c.id LIMIT ? OFFSET ?"
        ))
        .bind(deck_id)
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM cards c WHERE {ADMIN_CARD_FILTER}"
        ))
        .bind(deck_id)
        .bind(&pattern)
        .bind(&pattern)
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
            "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = ? AND d.source_key = ?"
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
            "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = ? AND d.name = ?"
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                source_key = excluded.source_key,
                name = excluded.name,
                description = excluded.description,
                color = excluded.color,
                version = excluded.version,
                sort_order = excluded.sort_order,
                is_active = excluded.is_active,
                updated_at = excluded.updated_at",
        )
        .bind(&deck.id)
        .bind(&deck.owner_user_id)
        .bind(&deck.source_key)
        .bind(&deck.name)
        .bind(&deck.description)
        .bind(&deck.color)
        .bind(deck.version)
        .bind(deck.sort_order)
        .bind(if deck.is_active { 1 } else { 0 })
        .bind(deck.created_at)
        .bind(deck.updated_at)
        .execute(&self.pool)
        .await?;

        self.get_deck(&deck.id)
            .await?
            .ok_or_else(|| RepositoryError::Persistence("upserted deck missing".to_string()))
    }

    async fn admin_delete_cards_in_deck(&self, deck_id: &str) -> Result<u64, RepositoryError> {
        let result = sqlx::query("DELETE FROM cards WHERE deck_id = ?")
            .bind(deck_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    async fn admin_delete_system_deck(&self, deck_id: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM decks WHERE id = ? AND owner_user_id = ?")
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
             FROM cards WHERE deck_id = ? AND front = ?",
        )
        .bind(deck_id)
        .bind(front)
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    /// Applies validated vocabulary import inside a single SQLite transaction.
    /// All deck upserts, replace_deck deletes, and card writes commit together or roll back.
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
            sqlx::query_as("SELECT value FROM admin_settings WHERE key = ?")
                .bind(key)
                .fetch_optional(&self.pool)
                .await?;
        Ok(value.map(|(v,)| v))
    }

    async fn admin_put_setting(&self, key: &str, value: &str) -> Result<(), RepositoryError> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO admin_settings (key, value, updated_at) VALUES (?, ?, ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
        .bind(if job.truncated { 1 } else { 0 })
        .bind(if job.cancel_requested { 1 } else { 0 })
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
                url = ?, proxy = ?, status = ?, step = ?, error = ?, video_id = ?, title = ?,
                language = ?, source_url = ?, caption_text = ?, draft_cards_json = ?,
                truncated = ?, cancel_requested = ?, updated_at = ?, started_at = ?, finished_at = ?,
                llm_started_at = ?, llm_chunk_done = ?, llm_chunk_total = ?
             WHERE id = ?",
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
        .bind(if job.truncated { 1 } else { 0 })
        .bind(if job.cancel_requested { 1 } else { 0 })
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
             FROM collect_jobs WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(CollectJob::from))
    }

    async fn collect_job_delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM collect_jobs WHERE id = ?")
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
        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM collect_jobs
             WHERE (? IS NULL OR status = ?)
               AND (? IS NULL OR url LIKE ? OR IFNULL(title,'') LIKE ? OR IFNULL(video_id,'') LIKE ? OR id LIKE ?)",
        )
        .bind(status)
        .bind(status)
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(like.as_deref())
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query_as::<_, CollectJobRow>(
            "SELECT id, url, proxy, status, step, error, video_id, title, language, source_url,
                    caption_text, draft_cards_json, truncated, cancel_requested,
                    created_at, updated_at, started_at, finished_at,
                    llm_started_at, llm_chunk_done, llm_chunk_total
             FROM collect_jobs
             WHERE (? IS NULL OR status = ?)
               AND (? IS NULL OR url LIKE ? OR IFNULL(title,'') LIKE ? OR IFNULL(video_id,'') LIKE ? OR id LIKE ?)
             ORDER BY created_at DESC
             LIMIT ? OFFSET ?",
        )
        .bind(status)
        .bind(status)
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(like.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok((rows.into_iter().map(CollectJob::from).collect(), total.0))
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
        // 字符数原样带出：都为 0 说明只有"跳过"记录，accuracy=1.0 不代表练对了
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

/// Row shape for the mistakes-book query (card + optional progress + aggregates).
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
struct AppConfigRow {
    key: String,
    value: String,
    updated_at: DateTime<Utc>,
}

impl TryFrom<AppConfigRow> for ConfigEntry {
    type Error = RepositoryError;

    fn try_from(row: AppConfigRow) -> Result<Self, Self::Error> {
        let value = serde_json::from_str(&row.value).map_err(|err| {
            RepositoryError::Persistence(format!("decode config '{}': {err}", row.key))
        })?;
        Ok(Self {
            key: row.key,
            value,
            updated_at: row.updated_at,
        })
    }
}

#[async_trait]
impl ConfigRepository for SqliteRepositories {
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
            "SELECT key, value, updated_at FROM app_configs WHERE key = ?",
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn config_put(&self, entry: &ConfigEntry) -> Result<(), RepositoryError> {
        let value = serde_json::to_string(&entry.value)
            .map_err(|err| RepositoryError::Persistence(format!("encode config value: {err}")))?;
        sqlx::query(
            "INSERT INTO app_configs (key, value, updated_at) VALUES (?, ?, ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        )
        .bind(&entry.key)
        .bind(value)
        .bind(entry.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn config_delete(&self, key: &str) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM app_configs WHERE key = ?")
            .bind(key)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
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

#[async_trait]
impl TypeRepository for SqliteRepositories {
    async fn type_session_insert(
        &self,
        user_id: &str,
        session: &TypeSession,
    ) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            "INSERT INTO type_sessions (
                id, owner_user_id, deck_id, deck_name, mode, total_cards, completed, skipped,
                egregious_count, avg_accuracy, avg_wpm, duration_ms, created_at
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO NOTHING",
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
                 ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT(id) DO NOTHING",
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
            .bind(if entry.egregious { 1 } else { 0 })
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
             FROM type_sessions WHERE owner_user_id = ?
             ORDER BY created_at DESC LIMIT ?",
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
            "SELECT substr(created_at, 1, 10) AS date,
                    COUNT(*) AS sessions,
                    AVG(avg_accuracy) AS avg_accuracy,
                    AVG(avg_wpm) AS avg_wpm
             FROM type_sessions
             WHERE owner_user_id = ? AND created_at >= ?
             GROUP BY substr(created_at, 1, 10)
             ORDER BY date",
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
                    SUM(te.correct_chars) AS correct_chars,
                    SUM(te.wrong_chars) AS wrong_chars,
                    SUM(te.egregious) AS egregious_count,
                    MAX(te.created_at) AS last_practiced_at,
                    MAX(c.front) AS front
             FROM type_entries te
             LEFT JOIN cards c ON c.id = te.card_id
             WHERE te.owner_user_id = ?
             GROUP BY te.card_id",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TypeMasteryRow::from).collect())
    }

    async fn type_deck_accuracy(
        &self,
        user_id: &str,
    ) -> Result<Vec<TypeDeckAccuracy>, RepositoryError> {
        let rows = sqlx::query_as::<_, TypeDeckAccuracyDb>(
            "SELECT deck_id,
                    SUM(correct_chars) AS correct_chars,
                    SUM(wrong_chars) AS wrong_chars,
                    COUNT(*) AS entries
             FROM type_entries
             WHERE owner_user_id = ?
             GROUP BY deck_id",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TypeDeckAccuracy::from).collect())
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
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(owner_user_id, deck_id) DO UPDATE SET
                deck_name = excluded.deck_name,
                mode = excluded.mode,
                card_id = excluded.card_id,
                target = excluded.target,
                char_index = excluded.char_index,
                correct_chars = excluded.correct_chars,
                wrong_chars = excluded.wrong_chars,
                typed_states = excluded.typed_states,
                updated_at = excluded.updated_at
             WHERE excluded.updated_at >= type_resume.updated_at",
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
             FROM type_resume WHERE owner_user_id = ? AND deck_id = ?",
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
        let result = sqlx::query("DELETE FROM type_resume WHERE owner_user_id = ? AND deck_id = ?")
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

        // 先移出（幂等：删除不存在的行只是 0 行），一次批量 DELETE 而不是逐条往返
        let mut removed = 0usize;
        if !removes.is_empty() {
            let placeholders = vec!["?"; removes.len()].join(",");
            let sql = format!(
                "DELETE FROM type_mistakes WHERE owner_user_id = ? AND card_id IN ({placeholders})"
            );
            let mut query = sqlx::query(&sql).bind(user_id);
            for card_id in removes {
                query = query.bind(card_id);
            }
            removed = query.execute(&mut *transaction).await?.rows_affected() as usize;
        }

        for add in adds {
            // entry_id 是"这条打字记录已经计过数"的凭据：(owner, entry_id) 主键
            // 保证同一条记录只允许计数一次，重复提交变成 no-op。
            if let Some(entry_id) = add.entry_id.as_deref() {
                let claimed = sqlx::query(
                    "INSERT INTO type_mistake_entries (owner_user_id, entry_id, card_id, created_at)
                     VALUES (?, ?, ?, ?)
                     ON CONFLICT(owner_user_id, entry_id) DO NOTHING",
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
                 ) VALUES (?, ?, ?, 1, ?, ?, ?)
                 ON CONFLICT(owner_user_id, card_id) DO UPDATE SET
                    deck_id = excluded.deck_id,
                    wrong_count = type_mistakes.wrong_count + 1,
                    last_entry_id = excluded.last_entry_id,
                    last_wrong_at = excluded.last_wrong_at",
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
                    COALESCE(te.correct_chars, 0) AS correct_chars,
                    COALESCE(te.wrong_chars, 0) AS wrong_chars,
                    COALESCE(te.egregious_count, 0) AS egregious_count
             FROM type_mistakes m
             JOIN cards c ON c.id = m.card_id
             LEFT JOIN card_progress p
                ON p.card_id = c.id AND p.owner_user_id = m.owner_user_id
             LEFT JOIN (
                SELECT card_id,
                       SUM(correct_chars) AS correct_chars,
                       SUM(wrong_chars) AS wrong_chars,
                       SUM(egregious) AS egregious_count
                FROM type_entries
                WHERE owner_user_id = ?
                GROUP BY card_id
             ) te ON te.card_id = m.card_id
             WHERE m.owner_user_id = ?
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
            sqlx::query_as("SELECT COUNT(*) FROM type_mistakes WHERE owner_user_id = ?")
                .bind(user_id)
                .fetch_one(&self.pool)
                .await?;
        Ok(row.0)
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
            truncated: row.truncated != 0,
            cancel_requested: row.cancel_requested != 0,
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

#[cfg(test)]
pub(crate) const TEST_FORCE_IMPORT_FAIL_FRONT: &str = "__test_force_import_fail__";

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
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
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
        #[cfg(test)]
        if card.front == TEST_FORCE_IMPORT_FAIL_FRONT {
            return Err(RepositoryError::Persistence(
                "forced import failure for tests".into(),
            ));
        }

        let deck_id = deck_id_by_name.get(&card.deck_name).ok_or_else(|| {
            RepositoryError::Persistence("validated deck_name missing during import".into())
        })?;

        if mode == ImportMode::Merge
            && let Some(existing) = find_card_by_front_in_tx(tx, deck_id, &card.front).await?
        {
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
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    source_key: &str,
) -> Result<Option<Deck>, RepositoryError> {
    Ok(sqlx::query_as::<_, VocabDeckRow>(&format!(
        "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = ? AND d.source_key = ?"
    ))
    .bind(SYSTEM_OWNER_ID)
    .bind(source_key)
    .fetch_optional(&mut **tx)
    .await?
    .map(Into::into))
}

async fn find_system_deck_by_name_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    name: &str,
) -> Result<Option<Deck>, RepositoryError> {
    Ok(sqlx::query_as::<_, VocabDeckRow>(&format!(
        "{DECK_SELECT_WITH_COUNT} WHERE d.owner_user_id = ? AND d.name = ?"
    ))
    .bind(SYSTEM_OWNER_ID)
    .bind(name)
    .fetch_optional(&mut **tx)
    .await?
    .map(Into::into))
}

async fn upsert_import_deck_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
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
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET
            source_key = excluded.source_key,
            name = excluded.name,
            description = excluded.description,
            color = excluded.color,
            version = excluded.version,
            sort_order = excluded.sort_order,
            is_active = excluded.is_active,
            updated_at = excluded.updated_at",
    )
    .bind(&deck.id)
    .bind(&deck.owner_user_id)
    .bind(&deck.source_key)
    .bind(&deck.name)
    .bind(&deck.description)
    .bind(&deck.color)
    .bind(deck.version)
    .bind(deck.sort_order)
    .bind(if deck.is_active { 1 } else { 0 })
    .bind(deck.created_at)
    .bind(deck.updated_at)
    .execute(&mut **tx)
    .await?;

    Ok((deck, created))
}

async fn delete_cards_in_deck_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    deck_id: &str,
) -> Result<(), RepositoryError> {
    sqlx::query("DELETE FROM cards WHERE deck_id = ?")
        .bind(deck_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn find_card_by_front_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    deck_id: &str,
    front: &str,
) -> Result<Option<Card>, RepositoryError> {
    let row = sqlx::query_as::<_, VocabCardRow>(
        "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
         FROM cards WHERE deck_id = ? AND front = ?",
    )
    .bind(deck_id)
    .bind(front)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(TryInto::try_into).transpose()
}

async fn insert_card_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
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
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    card_id: &str,
    front: Option<&str>,
    back: Option<&str>,
    pronunciation: Option<&str>,
    tags: Option<&[String]>,
    examples: Option<&[CardExample]>,
) -> Result<(), RepositoryError> {
    let existing = sqlx::query_as::<_, VocabCardRow>(
        "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
         FROM cards WHERE id = ?",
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
        "UPDATE cards SET front = ?, back = ?, pronunciation = ?, tags = ?, examples = ?,
         updated_at = ? WHERE id = ?",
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

async fn count(pool: &SqlitePool, table: &str, user_id: &str) -> Result<i64, RepositoryError> {
    let query = match table {
        "user_cards" => "SELECT COUNT(*) FROM user_cards WHERE user_id = ?",
        "user_decks" => "SELECT COUNT(*) FROM user_decks WHERE user_id = ?",
        "review_logs" => "SELECT COUNT(*) FROM review_logs WHERE user_id = ?",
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

#[async_trait]
impl HealthRepository for SqliteRepositories {
    async fn is_healthy(&self) -> bool {
        sqlx::query("SELECT 1").fetch_one(&self.pool).await.is_ok()
    }

    fn backend_name(&self) -> &'static str {
        "sqlite"
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::dao::TypedCharState;
    use chrono::Timelike;

    #[tokio::test]
    async fn persists_user_learning_data_and_stats() -> Result<(), RepositoryError> {
        let repository = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repository
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "provider-1",
                name: "First Name",
                email: "first@example.com",
                avatar: None,
            })
            .await?;
        let updated = repository
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "provider-1",
                name: "Updated Name",
                email: "updated@example.com",
                avatar: Some("https://example.com/avatar.png"),
            })
            .await?;
        assert_eq!(updated.id, user.id);
        assert_eq!(updated.name, "Updated Name");

        let now = Utc::now();
        let data = SyncData {
            decks: vec![DeckData {
                id: "deck-1".to_string(),
                name: "Deck".to_string(),
                description: None,
                category: None,
                card_count: 1,
                created_at: now,
                updated_at: now,
            }],
            cards: vec![CardData {
                id: "card-1".to_string(),
                deck_id: "deck-1".to_string(),
                front: "repository".to_string(),
                back: "仓库".to_string(),
                example: None,
                pronunciation: None,
                tags: None,
                srs_level: 0,
                srs_status: "new".to_string(),
                srs_next_review: None,
                srs_interval: 0.0,
                srs_ease: 2.5,
                created_at: now,
                updated_at: now,
            }],
            review_logs: vec![ReviewLogData {
                id: "review-1".to_string(),
                card_id: "card-1".to_string(),
                rating: "good".to_string(),
                reviewed_at: now,
                time_ms: Some(1200),
            }],
            settings: None,
            sync_timestamp: Some(now),
        };

        let counts = repository.upload(&user.id, &data, now).await?;
        assert_eq!(counts.cards, 1);
        assert_eq!(repository.download(&user.id).await?.cards.len(), 1);
        assert_eq!(repository.stats(&user.id).await?.reviews_count, 1);
        assert!(repository.status(&user.id).await?.has_data);
        Ok(())
    }

    #[tokio::test]
    async fn review_log_created_via_vocabulary_api_is_counted_in_stats_and_download()
    -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "review-v2-1",
                name: "Review V2 User",
                email: "review-v2@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "Review Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "hello".to_string(),
                    back: "你好".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;
        let card_id = card.id.clone();
        repo.create_review_log(
            &user.id,
            &CreateReviewLogRequest {
                card_id: card.id,
                deck_id: deck.id,
                rating: "good".to_string(),
                time_ms: Some(1200),
                reviewed_at: None,
            },
        )
        .await?;

        let stats = repo.stats(&user.id).await?;
        assert_eq!(stats.reviews_count, 1);

        let download = repo.download(&user.id).await?;
        assert_eq!(download.review_logs.len(), 1);
        assert_eq!(download.review_logs[0].card_id, card_id);
        assert_eq!(download.review_logs[0].rating, "good");
        Ok(())
    }

    #[tokio::test]
    async fn delete_user_deck_cleans_sync_shadow_tables() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "delete-deck-sync-1",
                name: "Delete Deck Sync",
                email: "delete-deck-sync@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "Sync Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "hello".to_string(),
                    back: "你好".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;

        let now = Utc::now();
        repo.upload(
            &user.id,
            &SyncData {
                decks: vec![DeckData {
                    id: deck.id.clone(),
                    name: "Sync Deck".to_string(),
                    description: None,
                    category: None,
                    card_count: 1,
                    created_at: now,
                    updated_at: now,
                }],
                cards: vec![CardData {
                    id: card.id.clone(),
                    deck_id: deck.id.clone(),
                    front: "hello".to_string(),
                    back: "你好".to_string(),
                    example: None,
                    pronunciation: None,
                    tags: None,
                    srs_level: 0,
                    srs_status: "new".to_string(),
                    srs_next_review: None,
                    srs_interval: 0.0,
                    srs_ease: 2.5,
                    created_at: now,
                    updated_at: now,
                }],
                review_logs: Vec::new(),
                settings: None,
                sync_timestamp: Some(now),
            },
            now,
        )
        .await?;

        assert!(repo.delete_user_deck(&user.id, &deck.id).await?);

        let download = repo.download(&user.id).await?;
        assert!(
            download.decks.is_empty(),
            "download should not return deleted deck"
        );
        assert!(
            download.cards.is_empty(),
            "download should not return cards of deleted deck"
        );
        let stats = repo.stats(&user.id).await?;
        assert_eq!(stats.decks_count, 0);
        assert_eq!(stats.cards_count, 0);
        assert!(!repo.status(&user.id).await?.has_data);
        Ok(())
    }

    #[tokio::test]
    async fn delete_card_cleans_sync_shadow_table() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "delete-card-sync-1",
                name: "Delete Card Sync",
                email: "delete-card-sync@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "Sync Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "world".to_string(),
                    back: "世界".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;

        let now = Utc::now();
        repo.upload(
            &user.id,
            &SyncData {
                decks: vec![DeckData {
                    id: deck.id.clone(),
                    name: "Sync Deck".to_string(),
                    description: None,
                    category: None,
                    card_count: 1,
                    created_at: now,
                    updated_at: now,
                }],
                cards: vec![CardData {
                    id: card.id.clone(),
                    deck_id: deck.id.clone(),
                    front: "world".to_string(),
                    back: "世界".to_string(),
                    example: None,
                    pronunciation: None,
                    tags: None,
                    srs_level: 0,
                    srs_status: "new".to_string(),
                    srs_next_review: None,
                    srs_interval: 0.0,
                    srs_ease: 2.5,
                    created_at: now,
                    updated_at: now,
                }],
                review_logs: Vec::new(),
                settings: None,
                sync_timestamp: Some(now),
            },
            now,
        )
        .await?;

        assert!(repo.delete_card(&card.id).await?);

        let download = repo.download(&user.id).await?;
        assert!(
            download.cards.is_empty(),
            "download should not return deleted card"
        );
        assert_eq!(repo.stats(&user.id).await?.cards_count, 0);
        Ok(())
    }

    #[tokio::test]
    async fn persists_settings_per_user() -> Result<(), RepositoryError> {
        let repository = SqliteRepositories::connect("sqlite::memory:").await?;
        let first_user = repository
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "provider-settings-1",
                name: "Settings One",
                email: "settings-one@example.com",
                avatar: None,
            })
            .await?;
        let second_user = repository
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "provider-settings-2",
                name: "Settings Two",
                email: "settings-two@example.com",
                avatar: None,
            })
            .await?;

        let saved = repository
            .save_settings(
                &first_user.id,
                &UserSettings {
                    theme: Some("zhuqing".to_string()),
                    language: Some("en".to_string()),
                    speech_provider: Some("google".to_string()),
                    speech_voice: Some("en-US-Neural2-F".to_string()),
                    speech_zh_voice: Some("cmn-CN-Neural2-A".to_string()),
                    speech_model: Some("neural2".to_string()),
                    speech_speed: Some(1.1),
                    auto_play: Some(true),
                },
            )
            .await?;

        assert_eq!(saved.theme.as_deref(), Some("zhuqing"));
        assert_eq!(
            repository
                .get_settings(&first_user.id)
                .await?
                .speech_provider,
            Some("google".to_string())
        );
        assert_eq!(
            repository.get_settings(&second_user.id).await?,
            UserSettings::default()
        );

        Ok(())
    }

    #[tokio::test]
    async fn system_and_user_decks_are_listed_together() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "vocab-decks-1",
                name: "Vocab User",
                email: "vocab-decks@example.com",
                avatar: None,
            })
            .await?;

        let now = Utc::now();
        repo.insert_system_deck(&Deck {
            id: "deck_system_a".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("core".to_string()),
            name: "System Deck".to_string(),
            description: "shared".to_string(),
            color: None,
            version: 1,
            sort_order: 1,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        })
        .await?;
        repo.insert_system_deck(&Deck {
            id: "deck_system_inactive".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("legacy".to_string()),
            name: "Inactive System".to_string(),
            description: "".to_string(),
            color: None,
            version: 1,
            sort_order: 99,
            is_active: false,
            card_count: 0,
            created_at: now,
            updated_at: now,
        })
        .await?;

        let user_deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "My Deck".to_string(),
                    description: Some("personal".to_string()),
                    color: Some("#112233".to_string()),
                },
            )
            .await?;

        let decks = repo.list_decks_for_user(&user.id).await?;
        assert_eq!(decks.len(), 2);
        assert_eq!(decks[0].id, "deck_system_a");
        assert_eq!(decks[0].owner_user_id, SYSTEM_OWNER_ID);
        assert_eq!(decks[1].id, user_deck.id);
        assert_eq!(decks[1].owner_user_id, user.id);
        assert_eq!(decks[1].card_count, 0);

        Ok(())
    }

    #[tokio::test]
    async fn card_progress_is_isolated_per_user() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let first = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "vocab-progress-1",
                name: "Progress One",
                email: "progress-one@example.com",
                avatar: None,
            })
            .await?;
        let second = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "vocab-progress-2",
                name: "Progress Two",
                email: "progress-two@example.com",
                avatar: None,
            })
            .await?;

        let deck = repo
            .create_user_deck(
                &first.id,
                &CreateDeckRequest {
                    name: "Shared Content Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "hello".to_string(),
                    back: "你好".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                vec![],
            )
            .await?;

        let due = Utc::now();
        repo.upsert_card_progress(
            &first.id,
            &card.id,
            &UpsertCardProgressRequest {
                srs_status: "learning".to_string(),
                interval: 1.0,
                repetitions: 1,
                ease_factor: 2.5,
                due_date: due,
                last_reviewed_at: Some(due),
            },
        )
        .await?;
        repo.upsert_card_progress(
            &second.id,
            &card.id,
            &UpsertCardProgressRequest {
                srs_status: "review".to_string(),
                interval: 7.0,
                repetitions: 3,
                ease_factor: 2.6,
                due_date: due,
                last_reviewed_at: None,
            },
        )
        .await?;

        let first_study = repo.list_study_cards(&first.id, &deck.id).await?;
        let second_study = repo.list_study_cards(&second.id, &deck.id).await?;
        assert_eq!(first_study.len(), 1);
        assert_eq!(second_study.len(), 1);
        assert_eq!(
            first_study[0]
                .progress
                .as_ref()
                .map(|p| p.srs_status.as_str()),
            Some("learning")
        );
        assert_eq!(
            first_study[0].progress.as_ref().map(|p| p.interval),
            Some(1.0)
        );
        assert_eq!(
            second_study[0]
                .progress
                .as_ref()
                .map(|p| p.srs_status.as_str()),
            Some("review")
        );
        assert_eq!(
            second_study[0].progress.as_ref().map(|p| p.interval),
            Some(7.0)
        );
        assert_ne!(
            first_study[0].progress.as_ref().map(|p| p.id.as_str()),
            second_study[0].progress.as_ref().map(|p| p.id.as_str())
        );

        Ok(())
    }

    #[tokio::test]
    async fn tags_and_examples_round_trip_as_json_arrays() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "vocab-json-1",
                name: "Json User",
                email: "vocab-json@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "JSON Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;

        let examples = vec![CardExample {
            id: "ex_1".to_string(),
            sentence_en: "Hello world".to_string(),
            translation_zh: "你好世界".to_string(),
        }];
        let created = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "world".to_string(),
                    back: "世界".to_string(),
                    pronunciation: Some("/wɜːrld/".to_string()),
                    tags: Some(vec!["noun".to_string(), "basic".to_string()]),
                    examples: None,
                },
                examples.clone(),
            )
            .await?;

        let fetched = repo
            .get_card(&created.id)
            .await?
            .expect("card should exist");
        assert_eq!(fetched.tags, vec!["noun".to_string(), "basic".to_string()]);
        assert_eq!(fetched.examples, examples);
        assert_eq!(fetched.examples[0].sentence_en, "Hello world");

        let listed = repo.list_cards(&deck.id).await?;
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].tags.len(), 2);
        assert_eq!(listed[0].examples.len(), 1);

        Ok(())
    }

    #[tokio::test]
    async fn admin_list_system_decks_filters_by_q() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "admin-decks-1",
                name: "Admin Decks User",
                email: "admin-decks@example.com",
                avatar: None,
            })
            .await?;

        let now = Utc::now();
        repo.insert_system_deck(&Deck {
            id: "deck_admin_a".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("core-vocab".to_string()),
            name: "Core Vocabulary".to_string(),
            description: "Everyday words".to_string(),
            color: None,
            version: 1,
            sort_order: 1,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        })
        .await?;
        repo.insert_system_deck(&Deck {
            id: "deck_admin_b".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("business".to_string()),
            name: "Business English".to_string(),
            description: "Work related terms".to_string(),
            color: None,
            version: 1,
            sort_order: 2,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        })
        .await?;
        // A user-owned deck matching the query text must never leak into system results.
        repo.create_user_deck(
            &user.id,
            &CreateDeckRequest {
                name: "My Core List".to_string(),
                description: None,
                color: None,
            },
        )
        .await?;

        let (all, total_all) = repo.admin_list_system_decks(None, 0, 10).await?;
        assert_eq!(total_all, 2);
        assert_eq!(all.len(), 2);

        let (filtered, total_filtered) = repo.admin_list_system_decks(Some("core"), 0, 10).await?;
        assert_eq!(total_filtered, 1);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "deck_admin_a");

        let (paged, total_paged) = repo.admin_list_system_decks(None, 1, 1).await?;
        assert_eq!(total_paged, 2);
        assert_eq!(paged.len(), 1);
        assert_eq!(paged[0].id, "deck_admin_b");

        Ok(())
    }

    #[tokio::test]
    async fn admin_list_users_paginates() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        for index in 0..3 {
            repo.find_or_create(UserIdentity {
                provider: "test",
                provider_id: &format!("admin-users-{index}"),
                name: &format!("Admin User {index}"),
                email: &format!("admin-user-{index}@example.com"),
                avatar: None,
            })
            .await?;
        }

        let (first_page, total) = repo.admin_list_users(None, None, None, 0, 2).await?;
        assert_eq!(total, 3);
        assert_eq!(first_page.len(), 2);

        let (second_page, total) = repo.admin_list_users(None, None, None, 2, 2).await?;
        assert_eq!(total, 3);
        assert_eq!(second_page.len(), 1);

        let (filtered, filtered_total) = repo
            .admin_list_users(Some("admin-user-1"), None, None, 0, 10)
            .await?;
        assert_eq!(filtered_total, 1);
        assert_eq!(filtered[0].email, "admin-user-1@example.com");

        Ok(())
    }

    #[tokio::test]
    async fn admin_update_user_status_and_role() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "admin-update-1",
                name: "Update Me",
                email: "admin-update@example.com",
                avatar: None,
            })
            .await?;
        assert_eq!(user.status, "active");
        assert_eq!(user.role, "user");

        let updated = repo
            .admin_update_user(&user.id, Some("disabled"), Some("admin"))
            .await?
            .expect("user should exist");
        assert_eq!(updated.status, "disabled");
        assert_eq!(updated.role, "admin");

        let role_only = repo
            .admin_update_user(&user.id, None, Some("user"))
            .await?
            .expect("user should exist");
        assert_eq!(role_only.status, "disabled");
        assert_eq!(role_only.role, "user");

        let missing = repo
            .admin_update_user("nonexistent", Some("active"), None)
            .await?;
        assert!(missing.is_none());

        Ok(())
    }

    #[tokio::test]
    async fn admin_system_deck_and_card_helpers_round_trip() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let now = Utc::now();
        let deck = Deck {
            id: "deck_admin_helper".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("helper-key".to_string()),
            name: "Helper Deck".to_string(),
            description: "For helper tests".to_string(),
            color: None,
            version: 1,
            sort_order: 0,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        };
        let upserted = repo.admin_upsert_system_deck(&deck).await?;
        assert_eq!(upserted.id, deck.id);

        let by_source_key = repo
            .admin_find_system_deck_by_source_key("helper-key")
            .await?
            .expect("deck should be found by source_key");
        assert_eq!(by_source_key.id, deck.id);

        let by_name = repo
            .admin_find_system_deck_by_name("Helper Deck")
            .await?
            .expect("deck should be found by name");
        assert_eq!(by_name.id, deck.id);

        let mut renamed = deck.clone();
        renamed.name = "Helper Deck Renamed".to_string();
        let upserted_again = repo.admin_upsert_system_deck(&renamed).await?;
        assert_eq!(upserted_again.name, "Helper Deck Renamed");
        assert!(
            repo.admin_find_system_deck_by_name("Helper Deck")
                .await?
                .is_none()
        );

        repo.insert_system_card(&Card {
            id: "card_admin_helper".to_string(),
            deck_id: deck.id.clone(),
            front: "hello".to_string(),
            back: "你好".to_string(),
            pronunciation: None,
            tags: vec![],
            examples: vec![],
            created_at: now,
            updated_at: now,
        })
        .await?;

        let found_card = repo
            .admin_find_card_by_front(&deck.id, "hello")
            .await?
            .expect("card should be found by front");
        assert_eq!(found_card.id, "card_admin_helper");

        let (cards, total) = repo.admin_list_cards(&deck.id, None, 0, 10).await?;
        assert_eq!(total, 1);
        assert_eq!(cards.len(), 1);

        let (filtered_cards, filtered_total) = repo
            .admin_list_cards(&deck.id, Some("nomatch"), 0, 10)
            .await?;
        assert_eq!(filtered_total, 0);
        assert!(filtered_cards.is_empty());

        let deleted = repo.admin_delete_cards_in_deck(&deck.id).await?;
        assert_eq!(deleted, 1);
        assert!(
            repo.admin_find_card_by_front(&deck.id, "hello")
                .await?
                .is_none()
        );

        Ok(())
    }

    #[tokio::test]
    async fn admin_user_deck_summaries_and_recent_sync_count() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "admin-summary-1",
                name: "Summary User",
                email: "admin-summary@example.com",
                avatar: None,
            })
            .await?;

        let empty = repo.admin_user_deck_summaries(&user.id).await?;
        assert!(empty.is_empty());

        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "Summary Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        repo.create_card(
            &deck.id,
            &CreateCardRequest {
                front: "word".to_string(),
                back: "词".to_string(),
                pronunciation: None,
                tags: None,
                examples: None,
            },
            vec![],
        )
        .await?;

        let summaries = repo.admin_user_deck_summaries(&user.id).await?;
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].0.id, deck.id);
        assert_eq!(summaries[0].1, 1);

        let recent_sync_count = repo.admin_recent_sync_count(&user.id).await?;
        assert_eq!(recent_sync_count, 0);

        Ok(())
    }

    #[tokio::test]
    async fn study_queue_returns_due_cards_before_new_with_counts() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "study-queue-1",
                name: "Queue User",
                email: "queue@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "Queue Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let new_card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "alpha".to_string(),
                    back: "a".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                vec![],
            )
            .await?;
        let due_card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "beta".to_string(),
                    back: "b".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                vec![],
            )
            .await?;
        repo.upsert_card_progress(
            &user.id,
            &due_card.id,
            &UpsertCardProgressRequest {
                srs_status: "review".to_string(),
                interval: 1.0,
                repetitions: 1,
                ease_factor: 2.5,
                due_date: Utc::now() - Duration::hours(1),
                last_reviewed_at: Some(Utc::now()),
            },
        )
        .await?;

        let queue = repo.study_queue(&user.id, 50).await?;

        assert_eq!(queue.total_cards, 2);
        assert_eq!(queue.due_count, 1);
        assert_eq!(queue.new_count, 1);
        assert_eq!(queue.cards.len(), 2);
        assert_eq!(queue.cards[0].card.id, due_card.id);
        assert_eq!(queue.cards[1].card.id, new_card.id);
        Ok(())
    }

    #[tokio::test]
    async fn study_queue_prioritizes_users_own_decks_before_system_cards()
    -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "study-queue-2",
                name: "Queue User 2",
                email: "queue2@example.com",
                avatar: None,
            })
            .await?;
        let old = Utc::now() - Duration::hours(1);
        repo.insert_system_deck(&Deck {
            id: "deck_sys_q".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("sys-q".to_string()),
            name: "System Queue Deck".to_string(),
            description: String::new(),
            color: None,
            version: 1,
            sort_order: 0,
            is_active: true,
            card_count: 1,
            created_at: old,
            updated_at: old,
        })
        .await?;
        repo.insert_system_card(&Card {
            id: "card_sys_q".to_string(),
            deck_id: "deck_sys_q".to_string(),
            front: "system card".to_string(),
            back: "s".to_string(),
            pronunciation: None,
            tags: vec![],
            examples: vec![],
            created_at: old,
            updated_at: old,
        })
        .await?;

        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "My Queue Deck".to_string(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let my_card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "my card".to_string(),
                    back: "m".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                vec![],
            )
            .await?;

        let queue = repo.study_queue(&user.id, 50).await?;

        assert_eq!(queue.cards[0].card.id, my_card.id);
        assert_eq!(queue.cards[0].card.deck_id, deck.id);
        Ok(())
    }

    /// SQLite import apply uses `pool.begin()`/`commit()`; replace_deck delete+insert rolls back together.
    #[tokio::test]
    async fn admin_apply_vocabulary_import_replace_deck_rolls_back_on_failure()
    -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let now = Utc::now();
        repo.insert_system_deck(&Deck {
            id: "deck_tx_test".to_string(),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some("tx-test".to_string()),
            name: "Tx Test".to_string(),
            description: "transaction rollback test".to_string(),
            color: None,
            version: 1,
            sort_order: 0,
            is_active: true,
            card_count: 0,
            created_at: now,
            updated_at: now,
        })
        .await?;
        repo.create_card(
            "deck_tx_test",
            &CreateCardRequest {
                front: "hello".to_string(),
                back: "old".to_string(),
                pronunciation: None,
                tags: None,
                examples: None,
            },
            vec![],
        )
        .await?;
        repo.create_card(
            "deck_tx_test",
            &CreateCardRequest {
                front: "world".to_string(),
                back: "世界".to_string(),
                pronunciation: None,
                tags: None,
                examples: None,
            },
            vec![],
        )
        .await?;

        let decks = vec![AdminVocabularyImportDeck {
            name: "Tx Test".to_string(),
            description: "transaction rollback test".to_string(),
            color: None,
            source_key: Some("tx-test".to_string()),
        }];
        let cards = vec![
            AdminVocabularyImportCard {
                deck_name: "Tx Test".to_string(),
                front: "hello".to_string(),
                back: "updated".to_string(),
                pronunciation: None,
                tags: vec![],
                examples: vec![],
            },
            AdminVocabularyImportCard {
                deck_name: "Tx Test".to_string(),
                front: TEST_FORCE_IMPORT_FAIL_FRONT.to_string(),
                back: "fail".to_string(),
                pronunciation: None,
                tags: vec![],
                examples: vec![],
            },
        ];

        let result = repo
            .admin_apply_vocabulary_import(ImportMode::ReplaceDeck, &decks, &cards)
            .await;
        assert!(result.is_err());

        let remaining = repo.list_cards("deck_tx_test").await?;
        assert_eq!(remaining.len(), 2);
        assert!(remaining.iter().any(|card| card.front == "hello"));
        assert!(remaining.iter().any(|card| card.front == "world"));

        Ok(())
    }

    #[tokio::test]
    async fn type_session_and_entries_are_idempotent() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-dup-1",
                name: "Type Dup",
                email: "type-dup@example.com",
                avatar: None,
            })
            .await?;
        let session = TypeSession {
            id: "ts_dup".into(),
            deck_id: None,
            deck_name: Some("全部词汇".into()),
            mode: "word".into(),
            total_cards: 2,
            completed: 1,
            skipped: 1,
            egregious_count: 1,
            avg_accuracy: 0.7,
            avg_wpm: 20.0,
            duration_ms: 60_000,
            created_at: Utc::now(),
        };
        let entry = TypeEntry {
            id: "te_dup".into(),
            card_id: "card_x".into(),
            deck_id: "deck_x".into(),
            mode: "word".into(),
            correct_chars: 7,
            wrong_chars: 3,
            accuracy: 0.7,
            wpm: 21.0,
            duration_ms: 4_000,
            egregious: true,
            created_at: Utc::now(),
        };

        assert!(repo.type_session_insert(&user.id, &session).await?);
        assert!(!repo.type_session_insert(&user.id, &session).await?);
        assert_eq!(
            repo.type_entries_insert(&user.id, std::slice::from_ref(&entry))
                .await?,
            1
        );
        assert_eq!(repo.type_entries_insert(&user.id, &[entry]).await?, 0);
        Ok(())
    }

    #[tokio::test]
    async fn type_stats_aggregate_trend_and_mastery() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-stats-1",
                name: "Type Stats",
                email: "type-stats@example.com",
                avatar: None,
            })
            .await?;
        let day1 = (Utc::now() - Duration::days(1))
            .with_hour(10)
            .unwrap()
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap();
        let day2 = Utc::now();
        let sessions = vec![
            TypeSession {
                id: "ts_a".into(),
                deck_id: Some("deck_a".into()),
                deck_name: Some("A".into()),
                mode: "word".into(),
                total_cards: 2,
                completed: 2,
                skipped: 0,
                egregious_count: 0,
                avg_accuracy: 0.9,
                avg_wpm: 30.0,
                duration_ms: 60_000,
                created_at: day1,
            },
            TypeSession {
                id: "ts_b".into(),
                deck_id: None,
                deck_name: Some("全部词汇".into()),
                mode: "sentence".into(),
                total_cards: 3,
                completed: 2,
                skipped: 1,
                egregious_count: 2,
                avg_accuracy: 0.5,
                avg_wpm: 15.0,
                duration_ms: 90_000,
                created_at: day2,
            },
            TypeSession {
                id: "ts_c".into(),
                deck_id: None,
                deck_name: None,
                mode: "word".into(),
                total_cards: 1,
                completed: 1,
                skipped: 0,
                egregious_count: 0,
                avg_accuracy: 0.8,
                avg_wpm: 25.0,
                duration_ms: 30_000,
                created_at: day2,
            },
        ];
        for s in &sessions {
            repo.type_session_insert(&user.id, s).await?;
        }
        let entries = vec![
            TypeEntry {
                id: "te_a1".into(),
                card_id: "card_a".into(),
                deck_id: "deck_a".into(),
                mode: "word".into(),
                correct_chars: 9,
                wrong_chars: 1,
                accuracy: 0.9,
                wpm: 30.0,
                duration_ms: 4_000,
                egregious: false,
                created_at: day1,
            },
            TypeEntry {
                id: "te_b1".into(),
                card_id: "card_b".into(),
                deck_id: "deck_a".into(),
                mode: "word".into(),
                correct_chars: 5,
                wrong_chars: 5,
                accuracy: 0.5,
                wpm: 15.0,
                duration_ms: 5_000,
                egregious: true,
                created_at: day2,
            },
            TypeEntry {
                id: "te_b2".into(),
                card_id: "card_b".into(),
                deck_id: "deck_a".into(),
                mode: "word".into(),
                correct_chars: 0,
                wrong_chars: 0,
                accuracy: 0.0,
                wpm: 0.0,
                duration_ms: 1_000,
                egregious: true,
                created_at: day2,
            },
        ];
        repo.type_entries_insert(&user.id, &entries).await?;

        let recent = repo.type_recent_sessions(&user.id, 20).await?;
        assert_eq!(recent.len(), 3);
        assert_eq!(recent[0].id, "ts_c"); // newest first
        assert_eq!(recent[2].id, "ts_a");

        let trend = repo.type_daily_trend(&user.id, 30).await?;
        assert_eq!(trend.len(), 2);
        assert_eq!(trend[0].date, day1.date_naive().to_string());
        assert_eq!(trend[0].sessions, 1);
        assert_eq!(trend[1].date, day2.date_naive().to_string());
        assert_eq!(trend[1].sessions, 2);

        let mastery = repo.type_mastery_rows(&user.id).await?;
        assert_eq!(mastery.len(), 2); // only practiced cards
        let card_a = mastery.iter().find(|m| m.card_id == "card_a").unwrap();
        let card_b = mastery.iter().find(|m| m.card_id == "card_b").unwrap();
        assert!((card_a.accuracy - 0.9).abs() < 1e-9);
        assert_eq!(card_a.egregious_count, 0);
        assert!((card_b.accuracy - 0.5).abs() < 1e-9);
        assert_eq!(card_b.egregious_count, 2);
        Ok(())
    }

    #[tokio::test]
    async fn type_mistakes_book_round_trip() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-mistakes-1",
                name: "Mistakes",
                email: "mistakes@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "错题测试".into(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "hello".to_string(),
                    back: "你好".to_string(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;

        assert_eq!(repo.type_mistake_count(&user.id).await?, 0);
        let add = |entry: &str| TypeMistakeAdd {
            card_id: card.id.clone(),
            deck_id: deck.id.clone(),
            entry_id: Some(entry.to_string()),
        };
        // 第一次打错 → 进错题本
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[add("te_1")], &[])
                .await?,
            (1, 0, 0)
        );
        // 同一批重发（响应丢失后重试）→ 幂等，不重复计数
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[add("te_1")], &[])
                .await?,
            (0, 0, 1)
        );
        assert_eq!(repo.type_mistake_count(&user.id).await?, 1);
        // 后来一次不同的打错 → 计数 +1
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[add("te_2")], &[])
                .await?,
            (1, 0, 0)
        );
        // 没有 entry_id 时不去重（每次 +1），保持旧行为
        let anonymous = TypeMistakeAdd {
            card_id: card.id.clone(),
            deck_id: deck.id.clone(),
            entry_id: None,
        };
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[anonymous], &[])
                .await?,
            (1, 0, 0)
        );

        let entries = vec![TypeEntry {
            id: "te_2".into(),
            card_id: card.id.clone(),
            deck_id: deck.id.clone(),
            mode: "word".into(),
            correct_chars: 3,
            wrong_chars: 2,
            accuracy: 0.6,
            wpm: 20.0,
            duration_ms: 3_000,
            egregious: true,
            created_at: Utc::now(),
        }];
        repo.type_entries_insert(&user.id, &entries).await?;

        let items = repo.type_mistake_list(&user.id).await?;
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.card_id, card.id);
        assert_eq!(item.wrong_count, 3);
        assert_eq!(item.card.front, "hello");
        assert_eq!(item.card.back, "你好");
        assert_eq!(item.correct_chars, 3);
        assert_eq!(item.wrong_chars, 2);
        assert_eq!(item.egregious_count, 1);
        let mistake = item.clone().into_mistake();
        assert!((mistake.accuracy - 0.6).abs() < 1e-9);
        assert!(mistake.progress.is_none());

        let deck_accuracy = repo.type_deck_accuracy(&user.id).await?;
        assert_eq!(deck_accuracy.len(), 1);
        assert_eq!(deck_accuracy[0].deck_id, deck.id);
        assert!((deck_accuracy[0].accuracy - 0.6).abs() < 1e-9);
        assert_eq!(deck_accuracy[0].entries, 1);

        // mastery 也带字符数（前端据此判断"是否真的练过"）
        let mastery = repo.type_mastery_rows(&user.id).await?;
        assert_eq!(mastery.len(), 1);
        assert_eq!(mastery[0].correct_chars, 3);
        assert_eq!(mastery[0].wrong_chars, 2);
        assert_eq!(mastery[0].front.as_deref(), Some("hello"));

        // 批量移除 + 幂等（删不存在的行只是 0 行）
        let missing = "card_missing".to_string();
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[], &[card.id.clone(), missing.clone()])
                .await?,
            (0, 1, 0)
        );
        assert_eq!(
            repo.type_mistakes_apply(&user.id, &[], std::slice::from_ref(&card.id))
                .await?,
            (0, 0, 0)
        );
        assert!(repo.type_mistake_list(&user.id).await?.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn type_data_is_isolated_per_user() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let first = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-iso-1",
                name: "Iso One",
                email: "iso-one@example.com",
                avatar: None,
            })
            .await?;
        let second = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-iso-2",
                name: "Iso Two",
                email: "iso-two@example.com",
                avatar: None,
            })
            .await?;
        repo.type_session_insert(
            &first.id,
            &TypeSession {
                id: "ts_iso".into(),
                deck_id: None,
                deck_name: None,
                mode: "word".into(),
                total_cards: 1,
                completed: 1,
                skipped: 0,
                egregious_count: 0,
                avg_accuracy: 1.0,
                avg_wpm: 20.0,
                duration_ms: 10_000,
                created_at: Utc::now(),
            },
        )
        .await?;
        assert!(repo.type_recent_sessions(&second.id, 20).await?.is_empty());
        assert!(repo.type_mastery_rows(&second.id).await?.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn study_daily_trend_aggregates_reviews_by_day() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "trend-1",
                name: "Trend User",
                email: "trend@example.com",
                avatar: None,
            })
            .await?;
        let deck = repo
            .create_user_deck(
                &user.id,
                &CreateDeckRequest {
                    name: "Trend Deck".into(),
                    description: None,
                    color: None,
                },
            )
            .await?;
        let card = repo
            .create_card(
                &deck.id,
                &CreateCardRequest {
                    front: "hello".into(),
                    back: "你好".into(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
                Vec::new(),
            )
            .await?;
        let day1 = (Utc::now() - Duration::days(1))
            .with_hour(10)
            .unwrap()
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap();
        let day2 = Utc::now();
        for (reviewed_at, rating) in [
            (day1, "good".to_string()),
            (day1, "again".to_string()),
            (day2, "easy".to_string()),
            (day2, "good".to_string()),
            (day2, "hard".to_string()),
        ] {
            repo.create_review_log(
                &user.id,
                &CreateReviewLogRequest {
                    card_id: card.id.clone(),
                    deck_id: deck.id.clone(),
                    rating,
                    time_ms: Some(1000),
                    reviewed_at: Some(reviewed_at),
                },
            )
            .await?;
        }

        let trend = repo.study_daily_trend(&user.id, 30).await?;
        assert_eq!(trend.len(), 2);
        assert_eq!(trend[0].date, day1.date_naive().to_string());
        assert_eq!(trend[0].reviews, 2);
        assert!((trend[0].accuracy - 0.5).abs() < 1e-9);
        assert_eq!(trend[1].date, day2.date_naive().to_string());
        assert_eq!(trend[1].reviews, 3);
        assert!((trend[1].accuracy - 2.0 / 3.0).abs() < 1e-9);
        Ok(())
    }

    #[tokio::test]
    async fn type_resume_upsert_get_delete_round_trip() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-resume-1",
                name: "Resume User",
                email: "resume@example.com",
                avatar: None,
            })
            .await?;
        let resume = TypeResume {
            deck_id: "deck_r".into(),
            deck_name: Some("Rust语言核心".into()),
            mode: "word".into(),
            card_id: "card_r".into(),
            target: "hello".into(),
            char_index: 3,
            correct_chars: 2,
            wrong_chars: 1,
            typed_states: vec![
                TypedCharState {
                    state: "correct".into(),
                    input_char: Some("h".into()),
                },
                TypedCharState {
                    state: "wrong".into(),
                    input_char: Some("x".into()),
                },
                TypedCharState {
                    state: "correct".into(),
                    input_char: Some("l".into()),
                },
            ],
            updated_at: Utc::now(),
        };

        repo.type_resume_upsert(&user.id, &resume).await?;
        let loaded = repo.type_resume_get(&user.id, "deck_r").await?.unwrap();
        assert_eq!(loaded.card_id, "card_r");
        assert_eq!(loaded.char_index, 3);
        assert_eq!(loaded.typed_states.len(), 3);
        assert_eq!(loaded.typed_states[1].state, "wrong");
        assert_eq!(loaded.typed_states[1].input_char.as_deref(), Some("x"));

        // upsert replaces the previous checkpoint for the same deck
        let mut updated = resume;
        updated.char_index = 5;
        repo.type_resume_upsert(&user.id, &updated).await?;
        assert_eq!(
            repo.type_resume_get(&user.id, "deck_r")
                .await?
                .unwrap()
                .char_index,
            5
        );

        assert!(repo.type_resume_delete(&user.id, "deck_r").await?);
        assert!(repo.type_resume_get(&user.id, "deck_r").await?.is_none());
        assert!(!repo.type_resume_delete(&user.id, "deck_r").await?);
        Ok(())
    }

    #[tokio::test]
    async fn type_resume_upsert_keeps_newer_checkpoint() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let user = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-resume-newest-1",
                name: "Newest Resume",
                email: "newest-resume@example.com",
                avatar: None,
            })
            .await?;
        let older: DateTime<Utc> = Utc::now() - Duration::hours(1);
        let newer: DateTime<Utc> = Utc::now() + Duration::hours(1);
        let make = |card: &str, at: DateTime<Utc>| TypeResume {
            deck_id: "deck_newest".into(),
            deck_name: None,
            mode: "word".into(),
            card_id: card.into(),
            target: "hello".into(),
            char_index: 1,
            correct_chars: 1,
            wrong_chars: 0,
            typed_states: vec![TypedCharState {
                state: "correct".into(),
                input_char: Some("h".into()),
            }],
            updated_at: at,
        };

        // newest first
        repo.type_resume_upsert(&user.id, &make("card_new", newer))
            .await?;
        // an older checkpoint must NOT overwrite the newer one
        repo.type_resume_upsert(&user.id, &make("card_stale", older))
            .await?;
        let loaded = repo
            .type_resume_get(&user.id, "deck_newest")
            .await?
            .unwrap();
        assert_eq!(loaded.card_id, "card_new");

        // a newer checkpoint DOES overwrite
        let even_newer: DateTime<Utc> = Utc::now() + Duration::hours(2);
        repo.type_resume_upsert(&user.id, &make("card_fresh", even_newer))
            .await?;
        let loaded = repo
            .type_resume_get(&user.id, "deck_newest")
            .await?
            .unwrap();
        assert_eq!(loaded.card_id, "card_fresh");
        Ok(())
    }

    #[tokio::test]
    async fn type_resume_is_isolated_per_user_and_deck() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;
        let first = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-resume-iso-1",
                name: "Resume One",
                email: "resume-one@example.com",
                avatar: None,
            })
            .await?;
        let second = repo
            .find_or_create(UserIdentity {
                provider: "test",
                provider_id: "type-resume-iso-2",
                name: "Resume Two",
                email: "resume-two@example.com",
                avatar: None,
            })
            .await?;
        let resume = |deck_id: &str| TypeResume {
            deck_id: deck_id.into(),
            deck_name: None,
            mode: "word".into(),
            card_id: "card_x".into(),
            target: "hello".into(),
            char_index: 1,
            correct_chars: 1,
            wrong_chars: 0,
            typed_states: vec![TypedCharState {
                state: "correct".into(),
                input_char: Some("h".into()),
            }],
            updated_at: Utc::now(),
        };
        repo.type_resume_upsert(&first.id, &resume("deck_a"))
            .await?;
        repo.type_resume_upsert(&first.id, &resume("deck_b"))
            .await?;
        repo.type_resume_upsert(&second.id, &resume("deck_a"))
            .await?;

        assert!(repo.type_resume_get(&first.id, "deck_a").await?.is_some());
        assert!(repo.type_resume_get(&first.id, "deck_b").await?.is_some());
        assert!(repo.type_resume_get(&first.id, "deck_c").await?.is_none());
        assert!(repo.type_resume_get(&second.id, "deck_a").await?.is_some());
        assert!(repo.type_resume_get(&second.id, "deck_b").await?.is_none());
        Ok(())
    }

    #[tokio::test]
    async fn coach_usage_try_consume_caps_concurrent_increments() -> Result<(), RepositoryError> {
        let repo = Arc::new(SqliteRepositories::connect("sqlite::memory:").await?);
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..10 {
            let repo = Arc::clone(&repo);
            tasks.spawn(async move {
                repo.coach_usage_try_consume("usr_concurrent", "2026-09-27", 3)
                    .await
            });
        }

        let mut accepted = 0;
        while let Some(result) = tasks.join_next().await {
            if result
                .map_err(|e| RepositoryError::Persistence(e.to_string()))??
                .is_some()
            {
                accepted += 1;
            }
        }

        assert_eq!(accepted, 3);
        assert_eq!(
            repo.coach_usage_get("usr_concurrent", "2026-09-27").await?,
            3
        );
        assert!(
            repo.coach_usage_try_consume("usr_concurrent", "2026-09-27", 3)
                .await?
                .is_none()
        );
        Ok(())
    }

    #[tokio::test]
    async fn coach_usage_increment_is_atomic_and_scoped_by_day() -> Result<(), RepositoryError> {
        let repo = SqliteRepositories::connect("sqlite::memory:").await?;

        assert_eq!(repo.coach_usage_get("usr_1", "2026-09-27").await?, 0);
        assert_eq!(repo.coach_usage_increment("usr_1", "2026-09-27").await?, 1);
        assert_eq!(repo.coach_usage_increment("usr_1", "2026-09-27").await?, 2);
        assert_eq!(repo.coach_usage_get("usr_1", "2026-09-27").await?, 2);

        // 另一个用户与另一天互不影响
        assert_eq!(repo.coach_usage_get("usr_2", "2026-09-27").await?, 0);
        assert_eq!(repo.coach_usage_get("usr_1", "2026-09-28").await?, 0);
        Ok(())
    }
}
