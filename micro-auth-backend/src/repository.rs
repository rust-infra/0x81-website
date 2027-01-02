//! Postgres-backed user repository plus an in-memory implementation for tests.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domain::{RepositoryError, User, UserIdentity, UserStats};

#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn find_or_create(&self, identity: UserIdentity<'_>) -> Result<User, RepositoryError>;
    async fn find_by_id(&self, user_id: &str) -> Result<Option<User>, RepositoryError>;
    async fn find_by_provider(
        &self,
        provider: &str,
        provider_id: &str,
    ) -> Result<Option<User>, RepositoryError>;
    async fn touch_last_login(&self, user_id: &str) -> Result<(), RepositoryError>;
    async fn stats(&self, user_id: &str) -> Result<UserStats, RepositoryError>;
}

#[derive(Clone)]
pub struct PostgresAuthRepository {
    pool: PgPool,
}

impl PostgresAuthRepository {
    pub async fn connect(database_url: &str) -> Result<Self, RepositoryError> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await?;
        Ok(Self { pool })
    }
}

#[derive(Debug, FromRow)]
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

#[async_trait]
impl AuthRepository for PostgresAuthRepository {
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

        let row = sqlx::query_as::<_, UserRow>(
            "SELECT * FROM users WHERE provider = $1 AND provider_id = $2",
        )
        .bind(identity.provider)
        .bind(identity.provider_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into())
    }

    async fn find_by_id(&self, user_id: &str) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Into::into))
    }

    async fn find_by_provider(
        &self,
        provider: &str,
        provider_id: &str,
    ) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT * FROM users WHERE provider = $1 AND provider_id = $2",
        )
        .bind(provider)
        .bind(provider_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(Into::into))
    }

    async fn touch_last_login(&self, user_id: &str) -> Result<(), RepositoryError> {
        sqlx::query("UPDATE users SET last_login_at = $1 WHERE id = $2")
            .bind(Utc::now())
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn stats(&self, user_id: &str) -> Result<UserStats, RepositoryError> {
        let cards_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM user_cards WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(&self.pool)
                .await?;
        let decks_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM user_decks WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(&self.pool)
                .await?;
        let reviews_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM (
                SELECT id FROM review_logs WHERE user_id = $1
                UNION
                SELECT id FROM review_logs_v2 WHERE owner_user_id = $2
             ) logs",
        )
        .bind(user_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(UserStats {
            cards_count,
            decks_count,
            reviews_count,
        })
    }
}

#[derive(Default)]
pub struct MemoryAuthRepository {
    users: Mutex<HashMap<String, User>>,
}

impl MemoryAuthRepository {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::new())
    }
}

#[async_trait]
impl AuthRepository for MemoryAuthRepository {
    async fn find_or_create(&self, identity: UserIdentity<'_>) -> Result<User, RepositoryError> {
        let mut users = self.users.lock().await;
        let now = Utc::now();
        if let Some(existing) = users.values_mut().find(|user| {
            user.provider == identity.provider && user.provider_id == identity.provider_id
        }) {
            existing.email = identity.email.to_owned();
            existing.name = identity.name.to_owned();
            existing.avatar = identity.avatar.map(ToOwned::to_owned);
            existing.updated_at = now;
            return Ok(existing.clone());
        }
        let user = User {
            id: format!("usr_{}", Uuid::new_v4().simple()),
            email: identity.email.to_owned(),
            name: identity.name.to_owned(),
            avatar: identity.avatar.map(ToOwned::to_owned),
            provider: identity.provider.to_owned(),
            provider_id: identity.provider_id.to_owned(),
            created_at: now,
            updated_at: now,
            last_sync_at: None,
            status: "active".to_owned(),
            role: "user".to_owned(),
            last_login_at: None,
            system_decks_initialized_at: None,
        };
        users.insert(user.id.clone(), user.clone());
        Ok(user)
    }

    async fn find_by_id(&self, user_id: &str) -> Result<Option<User>, RepositoryError> {
        Ok(self.users.lock().await.get(user_id).cloned())
    }

    async fn find_by_provider(
        &self,
        provider: &str,
        provider_id: &str,
    ) -> Result<Option<User>, RepositoryError> {
        Ok(self
            .users
            .lock()
            .await
            .values()
            .find(|user| user.provider == provider && user.provider_id == provider_id)
            .cloned())
    }

    async fn touch_last_login(&self, user_id: &str) -> Result<(), RepositoryError> {
        if let Some(user) = self.users.lock().await.get_mut(user_id) {
            user.last_login_at = Some(Utc::now());
        }
        Ok(())
    }

    async fn stats(&self, _user_id: &str) -> Result<UserStats, RepositoryError> {
        Ok(UserStats {
            cards_count: 0,
            decks_count: 0,
            reviews_count: 0,
        })
    }
}
