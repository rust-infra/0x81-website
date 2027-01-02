//! Persistence for the admin service.
//!
//! Production uses two Postgres connection pools (`moyan` and `rehearse`) on the
//! same Postgres instance. The in-memory store is only used by tests.

use std::{
    collections::{BTreeMap, HashMap},
    fmt,
    sync::Arc,
};

use chrono::{DateTime, Duration, Utc};
use serde::de::DeserializeOwned;
use sqlx::{
    PgPool, Postgres, Transaction,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domain::{
    AdminVocabularyImportCard, AdminVocabularyImportDeck, AppError, Card, CardExample, CollectJob,
    ConfigEntry, CreateCardRequest, Deck, ImportMode, ImportResult, SYSTEM_OWNER_ID,
    UpdateCardRequest, User,
};

#[derive(Debug, Clone)]
pub struct StoreError(pub String);

impl StoreError {
    fn db(error: impl fmt::Display) -> Self {
        Self(error.to_string())
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for StoreError {}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self {
        Self::db(error)
    }
}

#[async_trait::async_trait]
pub trait AdminStore: Send + Sync {
    async fn ping(&self) -> Result<(), StoreError>;
    async fn list_system_decks(
        &self,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Deck>, i64), StoreError>;
    async fn get_deck(&self, deck_id: &str) -> Result<Option<Deck>, StoreError>;
    async fn upsert_system_deck(&self, deck: &Deck) -> Result<Deck, StoreError>;
    async fn delete_cards_in_deck(&self, deck_id: &str) -> Result<u64, StoreError>;
    async fn delete_system_deck(&self, deck_id: &str) -> Result<bool, StoreError>;
    async fn list_cards(
        &self,
        deck_id: &str,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Card>, i64), StoreError>;
    async fn get_card(&self, card_id: &str) -> Result<Option<Card>, StoreError>;
    async fn create_card(
        &self,
        deck_id: &str,
        req: &CreateCardRequest,
        examples: Vec<CardExample>,
    ) -> Result<Card, StoreError>;
    async fn update_card(
        &self,
        card_id: &str,
        req: &UpdateCardRequest,
        examples: Option<Vec<CardExample>>,
    ) -> Result<Option<Card>, StoreError>;
    async fn delete_card(&self, card_id: &str) -> Result<bool, StoreError>;
    async fn find_card_by_front(
        &self,
        deck_id: &str,
        front: &str,
    ) -> Result<Option<Card>, StoreError>;
    async fn apply_vocabulary_import(
        &self,
        mode: ImportMode,
        decks: &[AdminVocabularyImportDeck],
        cards: &[AdminVocabularyImportCard],
    ) -> Result<ImportResult, StoreError>;

    async fn list_users(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        role: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<User>, i64), StoreError>;
    async fn get_user(&self, user_id: &str) -> Result<Option<User>, StoreError>;
    async fn update_user(
        &self,
        user_id: &str,
        status: Option<&str>,
        role: Option<&str>,
    ) -> Result<Option<User>, StoreError>;
    async fn user_deck_summaries(&self, user_id: &str) -> Result<Vec<(Deck, i64)>, StoreError>;
    async fn recent_sync_count(&self, user_id: &str) -> Result<i64, StoreError>;

    async fn admin_setting_get(&self, key: &str) -> Result<Option<String>, StoreError>;
    async fn admin_setting_put(&self, key: &str, value: &str) -> Result<(), StoreError>;
    async fn rehearse_settings_get(&self) -> Result<HashMap<String, String>, StoreError>;
    async fn rehearse_settings_put(&self, entries: &[(&str, String)]) -> Result<(), StoreError>;

    async fn config_list(&self) -> Result<Vec<ConfigEntry>, StoreError>;
    async fn config_get(&self, key: &str) -> Result<Option<ConfigEntry>, StoreError>;
    async fn config_put(&self, entry: &ConfigEntry) -> Result<(), StoreError>;
    async fn config_delete(&self, key: &str) -> Result<bool, StoreError>;

    async fn collect_job_insert(&self, job: &CollectJob) -> Result<(), StoreError>;
    async fn collect_job_update(&self, job: &CollectJob) -> Result<(), StoreError>;
    async fn collect_job_get(&self, id: &str) -> Result<Option<CollectJob>, StoreError>;
    async fn collect_job_delete(&self, id: &str) -> Result<bool, StoreError>;
    async fn collect_job_list(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<CollectJob>, i64), StoreError>;
}

pub type SharedStore = Arc<dyn AdminStore>;

pub fn store_error(error: StoreError) -> AppError {
    AppError::repository(error)
}

#[derive(Clone)]
pub struct PostgresStore {
    moyan: PgPool,
    rehearse: PgPool,
}

#[derive(sqlx::FromRow)]
struct DeckRow {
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

impl From<DeckRow> for Deck {
    fn from(row: DeckRow) -> Self {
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
struct CardRow {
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

impl TryFrom<CardRow> for Card {
    type Error = StoreError;

    fn try_from(row: CardRow) -> Result<Self, Self::Error> {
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
struct UserRow {
    id: String,
    email: String,
    name: String,
    provider: String,
    created_at: DateTime<Utc>,
    last_login_at: Option<DateTime<Utc>>,
    last_sync_at: Option<DateTime<Utc>>,
    status: String,
    role: String,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: row.id,
            email: row.email,
            name: row.name,
            provider: row.provider,
            status: row.status,
            role: row.role,
            created_at: row.created_at,
            last_login_at: row.last_login_at,
            last_sync_at: row.last_sync_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct ConfigRow {
    key: String,
    value: String,
    updated_at: DateTime<Utc>,
}

impl TryFrom<ConfigRow> for ConfigEntry {
    type Error = StoreError;

    fn try_from(row: ConfigRow) -> Result<Self, Self::Error> {
        let value = serde_json::from_str(&row.value)
            .map_err(|error| StoreError(format!("decode config '{}': {error}", row.key)))?;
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
            .and_then(|raw| serde_json::from_str(raw).ok())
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

const DECK_SELECT: &str = "
SELECT d.id, d.owner_user_id, d.source_key, d.name, d.description, d.color,
       d.version, d.sort_order, d.is_active,
       (SELECT COUNT(*) FROM cards c WHERE c.deck_id = d.id) AS card_count,
       d.created_at, d.updated_at
FROM decks d";

const JOB_COLUMNS: &str = "
id, url, proxy, status, step, error, video_id, title, language, source_url,
caption_text, draft_cards_json, truncated, cancel_requested, created_at, updated_at,
started_at, finished_at, llm_started_at, llm_chunk_done, llm_chunk_total";

impl PostgresStore {
    pub async fn connect(moyan_url: &str, rehearse_url: &str) -> Result<Self, StoreError> {
        Ok(Self {
            moyan: connect_pool(moyan_url).await?,
            rehearse: connect_pool(rehearse_url).await?,
        })
    }
}

async fn connect_pool(url: &str) -> Result<PgPool, StoreError> {
    let options = url
        .parse::<PgConnectOptions>()
        .map_err(StoreError::db)?
        .statement_cache_capacity(0);
    PgPoolOptions::new()
        .max_connections(10)
        .connect_with(options)
        .await
        .map_err(StoreError::db)
}

#[async_trait::async_trait]
impl AdminStore for PostgresStore {
    async fn ping(&self) -> Result<(), StoreError> {
        sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(&self.moyan)
            .await?;
        sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(&self.rehearse)
            .await?;
        Ok(())
    }

    async fn list_system_decks(
        &self,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Deck>, i64), StoreError> {
        let pattern = q.map(|value| format!("%{value}%"));
        let rows = sqlx::query_as::<_, DeckRow>(&format!(
            "{DECK_SELECT}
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
        .fetch_all(&self.moyan)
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
        .fetch_one(&self.moyan)
        .await?;
        Ok((rows.into_iter().map(Into::into).collect(), total))
    }

    async fn get_deck(&self, deck_id: &str) -> Result<Option<Deck>, StoreError> {
        Ok(
            sqlx::query_as::<_, DeckRow>(&format!("{DECK_SELECT} WHERE d.id = $1"))
                .bind(deck_id)
                .fetch_optional(&self.moyan)
                .await?
                .map(Into::into),
        )
    }

    async fn upsert_system_deck(&self, deck: &Deck) -> Result<Deck, StoreError> {
        sqlx::query(
            "INSERT INTO decks (
                id, owner_user_id, source_key, name, description, color,
                version, sort_order, is_active, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (id) DO UPDATE SET
                source_key = EXCLUDED.source_key, name = EXCLUDED.name,
                description = EXCLUDED.description, color = EXCLUDED.color,
                version = EXCLUDED.version, sort_order = EXCLUDED.sort_order,
                is_active = EXCLUDED.is_active, updated_at = EXCLUDED.updated_at",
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
        .execute(&self.moyan)
        .await?;
        self.get_deck(&deck.id)
            .await?
            .ok_or_else(|| StoreError("upserted deck missing".into()))
    }

    async fn delete_cards_in_deck(&self, deck_id: &str) -> Result<u64, StoreError> {
        let result = sqlx::query("DELETE FROM cards WHERE deck_id = $1")
            .bind(deck_id)
            .execute(&self.moyan)
            .await?;
        Ok(result.rows_affected())
    }

    async fn delete_system_deck(&self, deck_id: &str) -> Result<bool, StoreError> {
        let result = sqlx::query("DELETE FROM decks WHERE id = $1 AND owner_user_id = $2")
            .bind(deck_id)
            .bind(SYSTEM_OWNER_ID)
            .execute(&self.moyan)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn list_cards(
        &self,
        deck_id: &str,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Card>, i64), StoreError> {
        let pattern = q.map(|value| format!("%{value}%"));
        let rows = sqlx::query_as::<_, CardRow>(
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
        .fetch_all(&self.moyan)
        .await?;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM cards c
             WHERE c.deck_id = $1
               AND ($2::text IS NULL OR c.front ILIKE $3 OR c.back ILIKE $3 OR c.tags ILIKE $3)",
        )
        .bind(deck_id)
        .bind(&pattern)
        .bind(&pattern)
        .fetch_one(&self.moyan)
        .await?;
        let cards = rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<Card>, StoreError>>()?;
        Ok((cards, total))
    }

    async fn get_card(&self, card_id: &str) -> Result<Option<Card>, StoreError> {
        let row = sqlx::query_as::<_, CardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE id = $1",
        )
        .bind(card_id)
        .fetch_optional(&self.moyan)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn create_card(
        &self,
        deck_id: &str,
        req: &CreateCardRequest,
        examples: Vec<CardExample>,
    ) -> Result<Card, StoreError> {
        insert_card(self, deck_id, req, &examples).await
    }

    async fn update_card(
        &self,
        card_id: &str,
        req: &UpdateCardRequest,
        examples: Option<Vec<CardExample>>,
    ) -> Result<Option<Card>, StoreError> {
        update_card(self, card_id, req, examples).await
    }

    async fn delete_card(&self, card_id: &str) -> Result<bool, StoreError> {
        let result = sqlx::query("DELETE FROM cards WHERE id = $1")
            .bind(card_id)
            .execute(&self.moyan)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn find_card_by_front(
        &self,
        deck_id: &str,
        front: &str,
    ) -> Result<Option<Card>, StoreError> {
        let row = sqlx::query_as::<_, CardRow>(
            "SELECT id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             FROM cards WHERE deck_id = $1 AND front = $2",
        )
        .bind(deck_id)
        .bind(front)
        .fetch_optional(&self.moyan)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn apply_vocabulary_import(
        &self,
        mode: ImportMode,
        decks: &[AdminVocabularyImportDeck],
        cards: &[AdminVocabularyImportCard],
    ) -> Result<ImportResult, StoreError> {
        let mut tx = self.moyan.begin().await?;
        let result = apply_import_in_tx(&mut tx, mode, decks, cards).await?;
        tx.commit().await?;
        Ok(result)
    }

    async fn list_users(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        role: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<User>, i64), StoreError> {
        let pattern = q.map(|value| format!("%{value}%"));
        let rows = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, name, provider, created_at, last_login_at, last_sync_at, status, role
             FROM users
             WHERE ($1::text IS NULL OR email ILIKE $2 OR name ILIKE $2 OR id ILIKE $2)
               AND ($3::text IS NULL OR status = $3)
               AND ($4::text IS NULL OR role = $4)
             ORDER BY created_at DESC, id LIMIT $5 OFFSET $6",
        )
        .bind(&pattern)
        .bind(&pattern)
        .bind(status)
        .bind(role)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.moyan)
        .await?;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users
             WHERE ($1::text IS NULL OR email ILIKE $2 OR name ILIKE $2 OR id ILIKE $2)
               AND ($3::text IS NULL OR status = $3)
               AND ($4::text IS NULL OR role = $4)",
        )
        .bind(&pattern)
        .bind(&pattern)
        .bind(status)
        .bind(role)
        .fetch_one(&self.moyan)
        .await?;
        Ok((rows.into_iter().map(Into::into).collect(), total))
    }

    async fn get_user(&self, user_id: &str) -> Result<Option<User>, StoreError> {
        Ok(sqlx::query_as::<_, UserRow>(
            "SELECT id, email, name, provider, created_at, last_login_at, last_sync_at, status, role
             FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.moyan)
        .await?
        .map(Into::into))
    }

    async fn update_user(
        &self,
        user_id: &str,
        status: Option<&str>,
        role: Option<&str>,
    ) -> Result<Option<User>, StoreError> {
        let Some(existing) = self.get_user(user_id).await? else {
            return Ok(None);
        };
        sqlx::query("UPDATE users SET status = $1, role = $2, updated_at = $3 WHERE id = $4")
            .bind(status.unwrap_or(&existing.status))
            .bind(role.unwrap_or(&existing.role))
            .bind(Utc::now())
            .bind(user_id)
            .execute(&self.moyan)
            .await?;
        self.get_user(user_id).await
    }

    async fn user_deck_summaries(&self, user_id: &str) -> Result<Vec<(Deck, i64)>, StoreError> {
        let rows = sqlx::query_as::<_, DeckRow>(&format!(
            "{DECK_SELECT} WHERE d.owner_user_id = $1 ORDER BY d.created_at, d.id"
        ))
        .bind(user_id)
        .fetch_all(&self.moyan)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let deck: Deck = row.into();
                let count = deck.card_count;
                (deck, count)
            })
            .collect())
    }

    async fn recent_sync_count(&self, user_id: &str) -> Result<i64, StoreError> {
        let since = Utc::now() - Duration::days(30);
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM sync_history WHERE user_id = $1 AND created_at >= $2",
        )
        .bind(user_id)
        .bind(since)
        .fetch_one(&self.moyan)
        .await?)
    }

    async fn admin_setting_get(&self, key: &str) -> Result<Option<String>, StoreError> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT value FROM admin_settings WHERE key = $1")
                .bind(key)
                .fetch_optional(&self.moyan)
                .await?;
        Ok(row.map(|(value,)| value))
    }

    async fn admin_setting_put(&self, key: &str, value: &str) -> Result<(), StoreError> {
        sqlx::query(
            "INSERT INTO admin_settings (key, value, updated_at) VALUES ($1, $2, $3)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
        )
        .bind(key)
        .bind(value)
        .bind(Utc::now().to_rfc3339())
        .execute(&self.moyan)
        .await?;
        Ok(())
    }

    async fn rehearse_settings_get(&self) -> Result<HashMap<String, String>, StoreError> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT key, value FROM rehearse_settings WHERE key IN ('llm', 'rehearse')",
        )
        .fetch_all(&self.rehearse)
        .await?;
        Ok(rows.into_iter().collect())
    }

    async fn rehearse_settings_put(&self, entries: &[(&str, String)]) -> Result<(), StoreError> {
        let mut tx = self.rehearse.begin().await?;
        for (key, value) in entries {
            sqlx::query(
                "INSERT INTO rehearse_settings (key, value, updated_at) VALUES ($1, $2, now())
                 ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = now()",
            )
            .bind(*key)
            .bind(value)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    async fn config_list(&self) -> Result<Vec<ConfigEntry>, StoreError> {
        let rows = sqlx::query_as::<_, ConfigRow>(
            "SELECT key, value, updated_at FROM app_configs ORDER BY key ASC",
        )
        .fetch_all(&self.moyan)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn config_get(&self, key: &str) -> Result<Option<ConfigEntry>, StoreError> {
        let row = sqlx::query_as::<_, ConfigRow>(
            "SELECT key, value, updated_at FROM app_configs WHERE key = $1",
        )
        .bind(key)
        .fetch_optional(&self.moyan)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn config_put(&self, entry: &ConfigEntry) -> Result<(), StoreError> {
        let value = serde_json::to_string(&entry.value).map_err(StoreError::db)?;
        sqlx::query(
            "INSERT INTO app_configs (key, value, updated_at) VALUES ($1, $2, $3)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
        )
        .bind(&entry.key)
        .bind(value)
        .bind(entry.updated_at)
        .execute(&self.moyan)
        .await?;
        Ok(())
    }

    async fn config_delete(&self, key: &str) -> Result<bool, StoreError> {
        let result = sqlx::query("DELETE FROM app_configs WHERE key = $1")
            .bind(key)
            .execute(&self.moyan)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn collect_job_insert(&self, job: &CollectJob) -> Result<(), StoreError> {
        sqlx::query(&format!(
            "INSERT INTO collect_jobs ({JOB_COLUMNS})
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                     $17, $18, $19, $20, $21)"
        ))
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
        .bind(serde_json::to_string(&job.draft_cards).map_err(StoreError::db)?)
        .bind(job.truncated)
        .bind(job.cancel_requested)
        .bind(&job.created_at)
        .bind(&job.updated_at)
        .bind(&job.started_at)
        .bind(&job.finished_at)
        .bind(&job.llm_started_at)
        .bind(i64::from(job.llm_chunk_done))
        .bind(i64::from(job.llm_chunk_total))
        .execute(&self.moyan)
        .await?;
        Ok(())
    }

    async fn collect_job_update(&self, job: &CollectJob) -> Result<(), StoreError> {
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
        .bind(serde_json::to_string(&job.draft_cards).map_err(StoreError::db)?)
        .bind(job.truncated)
        .bind(job.cancel_requested)
        .bind(&job.updated_at)
        .bind(&job.started_at)
        .bind(&job.finished_at)
        .bind(&job.llm_started_at)
        .bind(i64::from(job.llm_chunk_done))
        .bind(i64::from(job.llm_chunk_total))
        .bind(&job.id)
        .execute(&self.moyan)
        .await?;
        Ok(())
    }

    async fn collect_job_get(&self, id: &str) -> Result<Option<CollectJob>, StoreError> {
        let row = sqlx::query_as::<_, CollectJobRow>(&format!(
            "SELECT {JOB_COLUMNS} FROM collect_jobs WHERE id = $1"
        ))
        .bind(id)
        .fetch_optional(&self.moyan)
        .await?;
        Ok(row.map(Into::into))
    }

    async fn collect_job_delete(&self, id: &str) -> Result<bool, StoreError> {
        let result = sqlx::query("DELETE FROM collect_jobs WHERE id = $1")
            .bind(id)
            .execute(&self.moyan)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn collect_job_list(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<CollectJob>, i64), StoreError> {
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
        .fetch_one(&self.moyan)
        .await?;
        let rows = sqlx::query_as::<_, CollectJobRow>(&format!(
            "SELECT {JOB_COLUMNS} FROM collect_jobs
             WHERE ($1::text IS NULL OR status = $1)
               AND ($2::text IS NULL OR url ILIKE $3 OR COALESCE(title, '') ILIKE $3
                    OR COALESCE(video_id, '') ILIKE $3 OR id ILIKE $3)
             ORDER BY created_at DESC LIMIT $4 OFFSET $5"
        ))
        .bind(status)
        .bind(&like)
        .bind(&like)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.moyan)
        .await?;
        Ok((rows.into_iter().map(Into::into).collect(), total))
    }
}

async fn insert_card(
    store: &PostgresStore,
    deck_id: &str,
    req: &CreateCardRequest,
    examples: &[CardExample],
) -> Result<Card, StoreError> {
    let now = Utc::now();
    let id = format!("card_{}", Uuid::new_v4().simple());
    let empty_tags: Vec<String> = Vec::new();
    let tags =
        serde_json::to_string(req.tags.as_ref().unwrap_or(&empty_tags)).map_err(StoreError::db)?;
    let examples = serde_json::to_string(examples).map_err(StoreError::db)?;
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
    .bind(examples)
    .bind(now)
    .bind(now)
    .execute(&store.moyan)
    .await?;
    store
        .get_card(&id)
        .await?
        .ok_or_else(|| StoreError("created card missing".into()))
}

async fn update_card(
    store: &PostgresStore,
    card_id: &str,
    req: &UpdateCardRequest,
    examples: Option<Vec<CardExample>>,
) -> Result<Option<Card>, StoreError> {
    let Some(existing) = store.get_card(card_id).await? else {
        return Ok(None);
    };
    let now = Utc::now();
    let front = req.front.as_deref().unwrap_or(&existing.front);
    let back = req.back.as_deref().unwrap_or(&existing.back);
    let pronunciation = match &req.pronunciation {
        Some(value) => Some(value.as_str()),
        None => existing.pronunciation.as_deref(),
    };
    let tags = serde_json::to_string(req.tags.as_ref().unwrap_or(&existing.tags))
        .map_err(StoreError::db)?;
    let examples = serde_json::to_string(examples.as_ref().unwrap_or(&existing.examples))
        .map_err(StoreError::db)?;
    let result = sqlx::query(
        "UPDATE cards SET front = $1, back = $2, pronunciation = $3, tags = $4,
                examples = $5, updated_at = $6
         WHERE id = $7",
    )
    .bind(front)
    .bind(back)
    .bind(pronunciation)
    .bind(tags)
    .bind(examples)
    .bind(now)
    .bind(card_id)
    .execute(&store.moyan)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    store.get_card(card_id).await
}

async fn apply_import_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    mode: ImportMode,
    decks: &[AdminVocabularyImportDeck],
    cards: &[AdminVocabularyImportCard],
) -> Result<ImportResult, StoreError> {
    let mut result = ImportResult {
        created_decks: 0,
        updated_decks: 0,
        created_cards: 0,
        updated_cards: 0,
    };
    let mut deck_id_by_name = BTreeMap::new();
    for row in decks {
        let (deck_id, created) = upsert_import_deck(tx, row).await?;
        deck_id_by_name.insert(row.name.clone(), deck_id);
        if created {
            result.created_decks += 1;
        } else {
            result.updated_decks += 1;
        }
    }
    if mode == ImportMode::ReplaceDeck {
        for deck_id in deck_id_by_name.values() {
            sqlx::query("DELETE FROM cards WHERE deck_id = $1")
                .bind(deck_id)
                .execute(&mut **tx)
                .await?;
        }
    }
    for card in cards {
        let deck_id = deck_id_by_name
            .get(&card.deck_name)
            .ok_or_else(|| StoreError("validated deck_name missing during import".into()))?;
        if mode == ImportMode::Merge {
            let existing = sqlx::query_as::<_, CardRow>(
                "SELECT id, deck_id, front, back, pronunciation, tags, examples,
                        created_at, updated_at
                 FROM cards WHERE deck_id = $1 AND front = $2",
            )
            .bind(deck_id)
            .bind(&card.front)
            .fetch_optional(&mut **tx)
            .await?;
            if let Some(existing) = existing {
                let examples = serde_json::to_string(&card.examples).map_err(StoreError::db)?;
                let tags = serde_json::to_string(&card.tags).map_err(StoreError::db)?;
                sqlx::query(
                    "UPDATE cards SET back = $1, pronunciation = $2, tags = $3,
                            examples = $4, updated_at = $5 WHERE id = $6",
                )
                .bind(&card.back)
                .bind(&card.pronunciation)
                .bind(tags)
                .bind(examples)
                .bind(Utc::now())
                .bind(&existing.id)
                .execute(&mut **tx)
                .await?;
                result.updated_cards += 1;
                continue;
            }
        }
        let id = format!("card_{}", Uuid::new_v4().simple());
        let now = Utc::now();
        sqlx::query(
            "INSERT INTO cards (
                id, deck_id, front, back, pronunciation, tags, examples, created_at, updated_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(&id)
        .bind(deck_id)
        .bind(&card.front)
        .bind(&card.back)
        .bind(&card.pronunciation)
        .bind(serde_json::to_string(&card.tags).map_err(StoreError::db)?)
        .bind(serde_json::to_string(&card.examples).map_err(StoreError::db)?)
        .bind(now)
        .bind(now)
        .execute(&mut **tx)
        .await?;
        result.created_cards += 1;
    }
    Ok(result)
}

async fn upsert_import_deck(
    tx: &mut Transaction<'_, Postgres>,
    row: &AdminVocabularyImportDeck,
) -> Result<(String, bool), StoreError> {
    let existing = if let Some(source_key) = row.source_key.as_deref() {
        sqlx::query_as::<_, DeckRow>(&format!(
            "{DECK_SELECT} WHERE d.owner_user_id = $1 AND d.source_key = $2"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(source_key)
        .fetch_optional(&mut **tx)
        .await?
    } else {
        sqlx::query_as::<_, DeckRow>(&format!(
            "{DECK_SELECT} WHERE d.owner_user_id = $1 AND d.name = $2"
        ))
        .bind(SYSTEM_OWNER_ID)
        .bind(&row.name)
        .fetch_optional(&mut **tx)
        .await?
    };
    let now = Utc::now();
    let (mut deck, created) = if let Some(existing) = existing {
        (existing.into(), false)
    } else {
        (
            Deck {
                id: format!("deck_{}", Uuid::new_v4().simple()),
                owner_user_id: SYSTEM_OWNER_ID.to_string(),
                source_key: row
                    .source_key
                    .clone()
                    .or_else(|| Some(import_slugify(&row.name))),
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
    if !created {
        deck.name = row.name.clone();
        deck.description = row.description.clone();
        deck.color = row.color.clone();
        if let Some(source_key) = &row.source_key {
            deck.source_key = Some(source_key.clone());
        } else if deck.source_key.is_none() {
            deck.source_key = Some(import_slugify(&row.name));
        }
        deck.version += 1;
        deck.updated_at = now;
    }
    sqlx::query(
        "INSERT INTO decks (
            id, owner_user_id, source_key, name, description, color,
            version, sort_order, is_active, created_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (id) DO UPDATE SET
            source_key = EXCLUDED.source_key, name = EXCLUDED.name,
            description = EXCLUDED.description, color = EXCLUDED.color,
            version = EXCLUDED.version, sort_order = EXCLUDED.sort_order,
            is_active = EXCLUDED.is_active, updated_at = EXCLUDED.updated_at",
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
    Ok((deck.id, created))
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

fn parse_json_vec<T: DeserializeOwned>(raw: &str) -> Result<Vec<T>, StoreError> {
    serde_json::from_str(raw).map_err(|error| StoreError(error.to_string()))
}

/// In-memory store used by unit and integration tests.
#[derive(Clone, Default)]
pub struct MemoryStore {
    state: Arc<Mutex<MemoryState>>,
}

#[derive(Default)]
struct MemoryState {
    decks: BTreeMap<String, Deck>,
    cards: BTreeMap<String, Card>,
    users: BTreeMap<String, User>,
    admin_settings: HashMap<String, String>,
    rehearse_settings: HashMap<String, String>,
    configs: BTreeMap<String, ConfigEntry>,
    jobs: BTreeMap<String, CollectJob>,
}

impl MemoryStore {
    pub async fn with_seed() -> Self {
        let store = Self::default();
        {
            let mut state = store.state.lock().await;
            state.admin_settings.insert(
                "llm".into(),
                serde_json::to_string(&crate::domain::LlmSettingsStored {
                    base_url: "https://api.example.test/v1".into(),
                    api_key: "sk-test-secret-key".into(),
                    model: "test-model".into(),
                    temperature: 0.3,
                })
                .unwrap(),
            );
            state.admin_settings.insert(
                "stt".into(),
                serde_json::to_string(&crate::domain::SttSettingsStored::default()).unwrap(),
            );
            state.rehearse_settings.insert(
                "rehearse".into(),
                serde_json::to_string(&crate::domain::RehearseSettingsStored::default()).unwrap(),
            );
            state.rehearse_settings.insert(
                "llm".into(),
                serde_json::to_string(&crate::domain::LlmSettingsStored::default()).unwrap(),
            );
        }
        store
    }

    pub async fn seed_user(&self, user: crate::domain::User) {
        self.state.lock().await.users.insert(user.id.clone(), user);
    }

    pub async fn seed_job(&self, job: crate::domain::CollectJob) {
        self.state.lock().await.jobs.insert(job.id.clone(), job);
    }
}

#[async_trait::async_trait]
impl AdminStore for MemoryStore {
    async fn ping(&self) -> Result<(), StoreError> {
        Ok(())
    }
    async fn list_system_decks(
        &self,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Deck>, i64), StoreError> {
        let state = self.state.lock().await;
        let needle = q.map(str::to_lowercase);
        let all: Vec<Deck> = state
            .decks
            .values()
            .filter(|deck| deck.owner_user_id == SYSTEM_OWNER_ID)
            .filter(|deck| {
                needle.as_deref().is_none_or(|needle| {
                    deck.name.to_lowercase().contains(needle)
                        || deck.description.to_lowercase().contains(needle)
                        || deck
                            .source_key
                            .as_deref()
                            .unwrap_or_default()
                            .to_lowercase()
                            .contains(needle)
                })
            })
            .cloned()
            .collect();
        let total = all.len() as i64;
        let page = all
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .collect();
        Ok((page, total))
    }
    async fn get_deck(&self, deck_id: &str) -> Result<Option<Deck>, StoreError> {
        Ok(self.state.lock().await.decks.get(deck_id).cloned())
    }
    async fn upsert_system_deck(&self, deck: &Deck) -> Result<Deck, StoreError> {
        self.state
            .lock()
            .await
            .decks
            .insert(deck.id.clone(), deck.clone());
        Ok(deck.clone())
    }
    async fn delete_cards_in_deck(&self, deck_id: &str) -> Result<u64, StoreError> {
        let mut state = self.state.lock().await;
        let before = state.cards.len();
        state.cards.retain(|_, card| card.deck_id != deck_id);
        Ok((before - state.cards.len()) as u64)
    }
    async fn delete_system_deck(&self, deck_id: &str) -> Result<bool, StoreError> {
        Ok(self.state.lock().await.decks.remove(deck_id).is_some())
    }
    async fn list_cards(
        &self,
        deck_id: &str,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Card>, i64), StoreError> {
        let state = self.state.lock().await;
        let needle = q.map(str::to_lowercase);
        let all: Vec<Card> = state
            .cards
            .values()
            .filter(|card| card.deck_id == deck_id)
            .filter(|card| {
                needle.as_deref().is_none_or(|needle| {
                    card.front.to_lowercase().contains(needle)
                        || card.back.to_lowercase().contains(needle)
                        || card
                            .tags
                            .iter()
                            .any(|tag| tag.to_lowercase().contains(needle))
                })
            })
            .cloned()
            .collect();
        let total = all.len() as i64;
        Ok((
            all.into_iter()
                .skip(offset as usize)
                .take(limit as usize)
                .collect(),
            total,
        ))
    }
    async fn get_card(&self, card_id: &str) -> Result<Option<Card>, StoreError> {
        Ok(self.state.lock().await.cards.get(card_id).cloned())
    }
    async fn create_card(
        &self,
        deck_id: &str,
        req: &CreateCardRequest,
        examples: Vec<CardExample>,
    ) -> Result<Card, StoreError> {
        let now = Utc::now();
        let card = Card {
            id: format!("card_{}", Uuid::new_v4().simple()),
            deck_id: deck_id.to_string(),
            front: req.front.clone(),
            back: req.back.clone(),
            pronunciation: req.pronunciation.clone(),
            tags: req.tags.clone().unwrap_or_default(),
            examples,
            created_at: now,
            updated_at: now,
        };
        self.state
            .lock()
            .await
            .cards
            .insert(card.id.clone(), card.clone());
        Ok(card)
    }
    async fn update_card(
        &self,
        card_id: &str,
        req: &UpdateCardRequest,
        examples: Option<Vec<CardExample>>,
    ) -> Result<Option<Card>, StoreError> {
        let mut state = self.state.lock().await;
        let Some(card) = state.cards.get_mut(card_id) else {
            return Ok(None);
        };
        if let Some(front) = &req.front {
            card.front = front.clone();
        }
        if let Some(back) = &req.back {
            card.back = back.clone();
        }
        if let Some(pronunciation) = &req.pronunciation {
            card.pronunciation = Some(pronunciation.clone());
        }
        if let Some(tags) = &req.tags {
            card.tags = tags.clone();
        }
        if let Some(examples) = examples {
            card.examples = examples;
        }
        card.updated_at = Utc::now();
        Ok(Some(card.clone()))
    }
    async fn delete_card(&self, card_id: &str) -> Result<bool, StoreError> {
        Ok(self.state.lock().await.cards.remove(card_id).is_some())
    }
    async fn find_card_by_front(
        &self,
        deck_id: &str,
        front: &str,
    ) -> Result<Option<Card>, StoreError> {
        Ok(self
            .state
            .lock()
            .await
            .cards
            .values()
            .find(|card| card.deck_id == deck_id && card.front == front)
            .cloned())
    }
    async fn apply_vocabulary_import(
        &self,
        _mode: ImportMode,
        _decks: &[AdminVocabularyImportDeck],
        _cards: &[AdminVocabularyImportCard],
    ) -> Result<ImportResult, StoreError> {
        Err(StoreError(
            "import is not implemented in memory store".into(),
        ))
    }
    async fn list_users(
        &self,
        _q: Option<&str>,
        _status: Option<&str>,
        _role: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<User>, i64), StoreError> {
        let state = self.state.lock().await;
        let all: Vec<User> = state.users.values().cloned().collect();
        Ok((
            all.into_iter()
                .skip(offset as usize)
                .take(limit as usize)
                .collect(),
            state.users.len() as i64,
        ))
    }
    async fn get_user(&self, user_id: &str) -> Result<Option<User>, StoreError> {
        Ok(self.state.lock().await.users.get(user_id).cloned())
    }
    async fn update_user(
        &self,
        user_id: &str,
        status: Option<&str>,
        role: Option<&str>,
    ) -> Result<Option<User>, StoreError> {
        let mut state = self.state.lock().await;
        let Some(user) = state.users.get_mut(user_id) else {
            return Ok(None);
        };
        if let Some(status) = status {
            user.status = status.to_string();
        }
        if let Some(role) = role {
            user.role = role.to_string();
        }
        Ok(Some(user.clone()))
    }
    async fn user_deck_summaries(&self, user_id: &str) -> Result<Vec<(Deck, i64)>, StoreError> {
        let state = self.state.lock().await;
        Ok(state
            .decks
            .values()
            .filter(|deck| deck.owner_user_id == user_id)
            .map(|deck| (deck.clone(), deck.card_count))
            .collect())
    }
    async fn recent_sync_count(&self, _user_id: &str) -> Result<i64, StoreError> {
        Ok(0)
    }
    async fn admin_setting_get(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.state.lock().await.admin_settings.get(key).cloned())
    }
    async fn admin_setting_put(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.state
            .lock()
            .await
            .admin_settings
            .insert(key.to_string(), value.to_string());
        Ok(())
    }
    async fn rehearse_settings_get(&self) -> Result<HashMap<String, String>, StoreError> {
        Ok(self.state.lock().await.rehearse_settings.clone())
    }
    async fn rehearse_settings_put(&self, entries: &[(&str, String)]) -> Result<(), StoreError> {
        let mut state = self.state.lock().await;
        for (key, value) in entries {
            state
                .rehearse_settings
                .insert((*key).to_string(), value.clone());
        }
        Ok(())
    }
    async fn config_list(&self) -> Result<Vec<ConfigEntry>, StoreError> {
        Ok(self.state.lock().await.configs.values().cloned().collect())
    }
    async fn config_get(&self, key: &str) -> Result<Option<ConfigEntry>, StoreError> {
        Ok(self.state.lock().await.configs.get(key).cloned())
    }
    async fn config_put(&self, entry: &ConfigEntry) -> Result<(), StoreError> {
        self.state
            .lock()
            .await
            .configs
            .insert(entry.key.clone(), entry.clone());
        Ok(())
    }
    async fn config_delete(&self, key: &str) -> Result<bool, StoreError> {
        Ok(self.state.lock().await.configs.remove(key).is_some())
    }
    async fn collect_job_insert(&self, job: &CollectJob) -> Result<(), StoreError> {
        self.state
            .lock()
            .await
            .jobs
            .insert(job.id.clone(), job.clone());
        Ok(())
    }
    async fn collect_job_update(&self, job: &CollectJob) -> Result<(), StoreError> {
        self.state
            .lock()
            .await
            .jobs
            .insert(job.id.clone(), job.clone());
        Ok(())
    }
    async fn collect_job_get(&self, id: &str) -> Result<Option<CollectJob>, StoreError> {
        Ok(self.state.lock().await.jobs.get(id).cloned())
    }
    async fn collect_job_delete(&self, id: &str) -> Result<bool, StoreError> {
        Ok(self.state.lock().await.jobs.remove(id).is_some())
    }
    async fn collect_job_list(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<CollectJob>, i64), StoreError> {
        let state = self.state.lock().await;
        let needle = q.map(str::to_lowercase);
        let all: Vec<CollectJob> = state
            .jobs
            .values()
            .filter(|job| status.is_none_or(|status| job.status == status))
            .filter(|job| {
                needle.as_deref().is_none_or(|needle| {
                    job.url.to_lowercase().contains(needle)
                        || job.id.to_lowercase().contains(needle)
                        || job
                            .title
                            .as_deref()
                            .unwrap_or_default()
                            .to_lowercase()
                            .contains(needle)
                })
            })
            .cloned()
            .collect();
        let total = all.len() as i64;
        Ok((
            all.into_iter()
                .skip(offset as usize)
                .take(limit as usize)
                .collect(),
            total,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_key_validation_is_shared() {
        assert_eq!(
            crate::domain::validate_config_key("feature.rollout"),
            Ok("feature.rollout".to_string())
        );
        assert!(crate::domain::validate_config_key("has space").is_err());
    }

    #[tokio::test]
    async fn memory_store_round_trips_settings() {
        let store = MemoryStore::with_seed().await;
        assert!(store.admin_setting_get("llm").await.unwrap().is_some());
        assert!(
            store
                .rehearse_settings_get()
                .await
                .unwrap()
                .contains_key("rehearse")
        );
    }
}
