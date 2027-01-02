//! Postgres store and in-memory test store for Rehearse data.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PodcastTranslationRow {
    pub turn_index: i32,
    pub source_hash: String,
    pub speaker: String,
    pub source_text: String,
    pub translation: String,
}

#[async_trait]
pub trait Store: Send + Sync {
    async fn ping(&self) -> Result<(), String>;
    async fn usage_get(&self, user_id: &str, day: NaiveDate) -> Result<u32, String>;
    async fn usage_try_consume(
        &self,
        user_id: &str,
        day: NaiveDate,
        limit: u32,
    ) -> Result<(u32, bool), String>;
    async fn usage_increment(&self, user_id: &str, day: NaiveDate) -> Result<u32, String>;
    async fn setting_get(&self, key: &str) -> Result<Option<String>, String>;
    async fn setting_put(&self, key: &str, value: &str) -> Result<(), String>;
    async fn user_settings_get(&self, user_sub: &str) -> Result<Option<String>, String>;
    async fn user_settings_put(&self, user_sub: &str, settings: &str) -> Result<(), String>;
    async fn podcast_translations_get(
        &self,
        episode_id: &str,
        source_hash: &str,
    ) -> Result<Vec<PodcastTranslationRow>, String>;
    async fn podcast_translations_put_replace(
        &self,
        episode_id: &str,
        rows: &[PodcastTranslationRow],
    ) -> Result<(), String>;
}

#[derive(Clone)]
pub struct PostgresStore {
    pool: PgPool,
}

impl PostgresStore {
    pub async fn connect(database_url: &str) -> Result<Self, String> {
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .connect(database_url)
            .await
            .map_err(|error| format!("connect postgres: {error}"))?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|error| format!("run migrations: {error}"))?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl Store for PostgresStore {
    async fn ping(&self) -> Result<(), String> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    async fn usage_get(&self, user_id: &str, day: NaiveDate) -> Result<u32, String> {
        let used: Option<i64> = sqlx::query_scalar(
            "SELECT turns_used::bigint FROM rehearse_usage WHERE user_id = $1 AND day = $2",
        )
        .bind(user_id)
        .bind(day)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| format!("usage get: {error}"))?;
        Ok(used.unwrap_or(0).max(0) as u32)
    }

    async fn usage_try_consume(
        &self,
        user_id: &str,
        day: NaiveDate,
        limit: u32,
    ) -> Result<(u32, bool), String> {
        if limit == 0 {
            let used = self.usage_increment(user_id, day).await?;
            return Ok((used, true));
        }
        let used: Option<i64> = sqlx::query_scalar(
            "INSERT INTO rehearse_usage (user_id, day, turns_used, updated_at)
             VALUES ($1, $2, 1, now())
             ON CONFLICT (user_id, day)
             DO UPDATE SET turns_used = rehearse_usage.turns_used + 1, updated_at = now()
             WHERE rehearse_usage.turns_used < $3
             RETURNING turns_used::bigint",
        )
        .bind(user_id)
        .bind(day)
        .bind(i64::from(limit))
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| format!("usage try consume: {error}"))?;
        Ok(match used {
            Some(value) => (value.max(0) as u32, true),
            None => (0, false),
        })
    }

    async fn usage_increment(&self, user_id: &str, day: NaiveDate) -> Result<u32, String> {
        let used: i64 = sqlx::query_scalar(
            "INSERT INTO rehearse_usage (user_id, day, turns_used, updated_at)
             VALUES ($1, $2, 1, now())
             ON CONFLICT (user_id, day)
             DO UPDATE SET turns_used = rehearse_usage.turns_used + 1, updated_at = now()
             RETURNING turns_used::bigint",
        )
        .bind(user_id)
        .bind(day)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| format!("usage increment: {error}"))?;
        Ok(used.max(0) as u32)
    }

    async fn setting_get(&self, key: &str) -> Result<Option<String>, String> {
        sqlx::query_scalar("SELECT value FROM rehearse_settings WHERE key = $1")
            .bind(key)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| format!("setting get: {error}"))
    }

    async fn setting_put(&self, key: &str, value: &str) -> Result<(), String> {
        sqlx::query(
            "INSERT INTO rehearse_settings (key, value, updated_at)
             VALUES ($1, $2, now())
             ON CONFLICT (key)
             DO UPDATE SET value = excluded.value, updated_at = now()",
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await
        .map_err(|error| format!("setting put: {error}"))?;
        Ok(())
    }

    async fn user_settings_get(&self, user_sub: &str) -> Result<Option<String>, String> {
        sqlx::query_scalar("SELECT settings::text FROM rehearse_user_settings WHERE user_sub = $1")
            .bind(user_sub)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| format!("user settings get: {error}"))
    }

    async fn user_settings_put(&self, user_sub: &str, settings: &str) -> Result<(), String> {
        sqlx::query(
            "INSERT INTO rehearse_user_settings (user_sub, settings, updated_at)
             VALUES ($1, $2::jsonb, now())
             ON CONFLICT (user_sub)
             DO UPDATE SET settings = excluded.settings, updated_at = now()",
        )
        .bind(user_sub)
        .bind(settings)
        .execute(&self.pool)
        .await
        .map_err(|error| format!("user settings put: {error}"))?;
        Ok(())
    }

    async fn podcast_translations_get(
        &self,
        episode_id: &str,
        source_hash: &str,
    ) -> Result<Vec<PodcastTranslationRow>, String> {
        let rows = sqlx::query_as::<_, (i32, String, String, String, String)>(
            "SELECT turn_index, source_hash, speaker, source_text, translation
             FROM rehearse_podcast_translations
             WHERE episode_id = $1 AND source_hash = $2
             ORDER BY turn_index ASC",
        )
        .bind(episode_id)
        .bind(source_hash)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| format!("podcast translations get: {error}"))?;
        Ok(rows
            .into_iter()
            .map(
                |(turn_index, source_hash, speaker, source_text, translation)| {
                    PodcastTranslationRow {
                        turn_index,
                        source_hash,
                        speaker,
                        source_text,
                        translation,
                    }
                },
            )
            .collect())
    }

    async fn podcast_translations_put_replace(
        &self,
        episode_id: &str,
        rows: &[PodcastTranslationRow],
    ) -> Result<(), String> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| format!("podcast translations begin: {error}"))?;
        sqlx::query("DELETE FROM rehearse_podcast_translations WHERE episode_id = $1")
            .bind(episode_id)
            .execute(&mut *tx)
            .await
            .map_err(|error| format!("podcast translations delete: {error}"))?;
        for row in rows {
            sqlx::query(
                "INSERT INTO rehearse_podcast_translations
                 (episode_id, turn_index, source_hash, speaker, source_text, translation, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, now())",
            )
            .bind(episode_id)
            .bind(row.turn_index)
            .bind(&row.source_hash)
            .bind(&row.speaker)
            .bind(&row.source_text)
            .bind(&row.translation)
            .execute(&mut *tx)
            .await
            .map_err(|error| format!("podcast translations insert: {error}"))?;
        }
        tx.commit()
            .await
            .map_err(|error| format!("podcast translations commit: {error}"))
    }
}

#[derive(Default)]
struct MemoryState {
    usage: HashMap<(String, NaiveDate), u32>,
    settings: HashMap<String, String>,
    user_settings: HashMap<String, String>,
    podcast: HashMap<(String, String), Vec<PodcastTranslationRow>>,
}

#[derive(Default)]
pub struct MemoryStore {
    state: Mutex<MemoryState>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shared() -> Arc<Self> {
        Arc::new(Self::new())
    }
}

#[async_trait]
impl Store for MemoryStore {
    async fn ping(&self) -> Result<(), String> {
        Ok(())
    }

    async fn usage_get(&self, user_id: &str, day: NaiveDate) -> Result<u32, String> {
        Ok(*self
            .state
            .lock()
            .await
            .usage
            .get(&(user_id.to_owned(), day))
            .unwrap_or(&0))
    }

    async fn usage_try_consume(
        &self,
        user_id: &str,
        day: NaiveDate,
        limit: u32,
    ) -> Result<(u32, bool), String> {
        let mut state = self.state.lock().await;
        let key = (user_id.to_owned(), day);
        let current = state.usage.get(&key).copied().unwrap_or(0);
        if limit > 0 && current >= limit {
            return Ok((0, false));
        }
        let next = current + 1;
        state.usage.insert(key, next);
        Ok((next, true))
    }

    async fn usage_increment(&self, user_id: &str, day: NaiveDate) -> Result<u32, String> {
        let mut state = self.state.lock().await;
        let key = (user_id.to_owned(), day);
        let next = state.usage.get(&key).copied().unwrap_or(0) + 1;
        state.usage.insert(key, next);
        Ok(next)
    }

    async fn setting_get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.state.lock().await.settings.get(key).cloned())
    }

    async fn setting_put(&self, key: &str, value: &str) -> Result<(), String> {
        self.state
            .lock()
            .await
            .settings
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    async fn user_settings_get(&self, user_sub: &str) -> Result<Option<String>, String> {
        Ok(self.state.lock().await.user_settings.get(user_sub).cloned())
    }

    async fn user_settings_put(&self, user_sub: &str, settings: &str) -> Result<(), String> {
        self.state
            .lock()
            .await
            .user_settings
            .insert(user_sub.to_owned(), settings.to_owned());
        Ok(())
    }

    async fn podcast_translations_get(
        &self,
        episode_id: &str,
        source_hash: &str,
    ) -> Result<Vec<PodcastTranslationRow>, String> {
        Ok(self
            .state
            .lock()
            .await
            .podcast
            .get(&(episode_id.to_owned(), source_hash.to_owned()))
            .cloned()
            .unwrap_or_default())
    }

    async fn podcast_translations_put_replace(
        &self,
        episode_id: &str,
        rows: &[PodcastTranslationRow],
    ) -> Result<(), String> {
        let mut state = self.state.lock().await;
        state.podcast.retain(|(id, _), _| id != episode_id);
        if let Some(hash) = rows.first().map(|row| row.source_hash.clone()) {
            state
                .podcast
                .insert((episode_id.to_owned(), hash), rows.to_vec());
        }
        Ok(())
    }
}
