//! Course-podcast translation cache store.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PodcastTranslationRow {
    pub turn_index: i32,
    pub source_hash: String,
    pub speaker: String,
    pub source_text: String,
    pub translation: String,
}

#[async_trait]
pub trait PodcastStore: Send + Sync {
    async fn ping(&self) -> Result<(), String>;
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

type MemoryMap = HashMap<(String, String), Vec<PodcastTranslationRow>>;

#[derive(Clone)]
pub struct PostgresPodcastStore {
    pool: PgPool,
}

impl PostgresPodcastStore {
    pub async fn connect(database_url: &str) -> Result<Self, String> {
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .connect(database_url)
            .await
            .map_err(|error| format!("connect postgres: {error}"))?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS inkspeak_podcast_translations (
                episode_id TEXT NOT NULL,
                turn_index INTEGER NOT NULL,
                source_hash TEXT NOT NULL,
                speaker TEXT NOT NULL DEFAULT '',
                source_text TEXT NOT NULL,
                translation TEXT NOT NULL,
                updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
                PRIMARY KEY (episode_id, turn_index)
            )",
        )
        .execute(&pool)
        .await
        .map_err(|error| format!("create podcast translations table: {error}"))?;
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_inkspeak_podcast_translations_hash
             ON inkspeak_podcast_translations (episode_id, source_hash)",
        )
        .execute(&pool)
        .await
        .map_err(|error| format!("create podcast translations index: {error}"))?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl PodcastStore for PostgresPodcastStore {
    async fn ping(&self) -> Result<(), String> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    async fn podcast_translations_get(
        &self,
        episode_id: &str,
        source_hash: &str,
    ) -> Result<Vec<PodcastTranslationRow>, String> {
        let rows = sqlx::query_as::<_, (i32, String, String, String, String)>(
            "SELECT turn_index, source_hash, speaker, source_text, translation
             FROM inkspeak_podcast_translations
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
        sqlx::query("DELETE FROM inkspeak_podcast_translations WHERE episode_id = $1")
            .bind(episode_id)
            .execute(&mut *tx)
            .await
            .map_err(|error| format!("podcast translations delete: {error}"))?;
        for row in rows {
            sqlx::query(
                "INSERT INTO inkspeak_podcast_translations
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

#[derive(Default, Clone)]
pub struct MemoryPodcastStore {
    podcast: Arc<Mutex<MemoryMap>>,
}

#[async_trait]
impl PodcastStore for MemoryPodcastStore {
    async fn ping(&self) -> Result<(), String> {
        Ok(())
    }

    async fn podcast_translations_get(
        &self,
        episode_id: &str,
        source_hash: &str,
    ) -> Result<Vec<PodcastTranslationRow>, String> {
        let guard = self
            .podcast
            .lock()
            .map_err(|_| "podcast memory lock poisoned".to_owned())?;
        Ok(guard
            .get(&(episode_id.to_owned(), source_hash.to_owned()))
            .cloned()
            .unwrap_or_default())
    }

    async fn podcast_translations_put_replace(
        &self,
        episode_id: &str,
        rows: &[PodcastTranslationRow],
    ) -> Result<(), String> {
        let mut guard = self
            .podcast
            .lock()
            .map_err(|_| "podcast memory lock poisoned".to_owned())?;
        guard.retain(|(id, _), _| id != episode_id);
        if let Some(first) = rows.first() {
            guard.insert(
                (episode_id.to_owned(), first.source_hash.clone()),
                rows.to_vec(),
            );
        }
        Ok(())
    }
}
