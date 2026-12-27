use std::collections::HashMap;

use chrono::{DateTime, Utc};
use futures_util::TryStreamExt;
use mongodb::{
    Client, Collection, Database, IndexModel,
    bson::{Document, doc},
    options::{IndexOptions, ReturnDocument},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use async_trait::async_trait;

use crate::models::{
    AdminVocabularyImportCard, AdminVocabularyImportDeck, Card, CardData, CardExample, CardProgress,
    CollectJob, ConfigEntry, CreateCardRequest, CreateDeckRequest, CreateReviewLogRequest, Deck,
    DeckData, ImportMode, ImportResult, ReviewLog, ReviewLogData, StudyCard, StudyQueue, SyncData,
    SyncStatusResponse, TypeDailyTrend, TypeDeckAccuracy, TypeEntry, TypeMasteryRow, TypeMistakeAdd,
    TypeMistakeRow, TypeResume, TypeSession, UpdateCardRequest, UpdateDeckRequest,
    UpsertCardProgressRequest, User,
    UserIdentity, UserSettings, UserStats, DailyTrendPoint, SYSTEM_OWNER_ID,
};
use crate::repositories::{
    CoachRepository, ConfigRepository, HealthRepository, LearningRepository, RepositoryError,
    SettingsRepository, SyncCounts, TypeRepository, UserRepository, VocabularyRepository,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeckDocument {
    user_id: String,
    #[serde(flatten)]
    data: DeckData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CardDocument {
    user_id: String,
    #[serde(flatten)]
    data: CardData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ReviewLogDocument {
    user_id: String,
    #[serde(flatten)]
    data: ReviewLogData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UserSettingsDocument {
    user_id: String,
    #[serde(flatten)]
    settings: UserSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ConfigDocument {
    key: String,
    value: String,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VocabDeckDocument {
    id: String,
    owner_user_id: String,
    source_key: Option<String>,
    name: String,
    description: String,
    color: Option<String>,
    version: i32,
    sort_order: i32,
    is_active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl VocabDeckDocument {
    fn into_deck(self, card_count: i64) -> Deck {
        Deck {
            id: self.id,
            owner_user_id: self.owner_user_id,
            source_key: self.source_key,
            name: self.name,
            description: self.description,
            color: self.color,
            version: self.version,
            sort_order: self.sort_order,
            is_active: self.is_active,
            card_count,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

impl From<&Deck> for VocabDeckDocument {
    fn from(deck: &Deck) -> Self {
        Self {
            id: deck.id.clone(),
            owner_user_id: deck.owner_user_id.clone(),
            source_key: deck.source_key.clone(),
            name: deck.name.clone(),
            description: deck.description.clone(),
            color: deck.color.clone(),
            version: deck.version,
            sort_order: deck.sort_order,
            is_active: deck.is_active,
            created_at: deck.created_at,
            updated_at: deck.updated_at,
        }
    }
}

#[derive(Clone)]
pub struct MongoRepositories {
    database: Database,
}

impl MongoRepositories {
    pub async fn connect(database_url: &str, database_name: &str) -> Result<Self, RepositoryError> {
        if database_url.is_empty() {
            return Err(RepositoryError::Configuration(
                "DATABASE_URL is required for mongodb".to_string(),
            ));
        }
        let client = Client::with_uri_str(database_url).await?;
        let repository = Self {
            database: client.database(database_name),
        };
        repository.ensure_indexes().await?;
        Ok(repository)
    }

    fn users(&self) -> Collection<User> {
        self.database.collection("users")
    }
    fn decks(&self) -> Collection<DeckDocument> {
        self.database.collection("user_decks")
    }
    fn cards(&self) -> Collection<CardDocument> {
        self.database.collection("user_cards")
    }
    fn review_logs(&self) -> Collection<ReviewLogDocument> {
        self.database.collection("review_logs")
    }
    fn user_settings(&self) -> Collection<UserSettingsDocument> {
        self.database.collection("user_settings")
    }
    fn vocab_decks(&self) -> Collection<VocabDeckDocument> {
        self.database.collection("decks")
    }
    fn vocab_cards(&self) -> Collection<Card> {
        self.database.collection("cards")
    }
    fn card_progress(&self) -> Collection<CardProgress> {
        self.database.collection("card_progress")
    }
    fn review_logs_v2(&self) -> Collection<ReviewLog> {
        self.database.collection("review_logs_v2")
    }

    async fn ensure_indexes(&self) -> Result<(), RepositoryError> {
        let unique = IndexOptions::builder().unique(true).build();
        self.users()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "provider": 1, "provider_id": 1 })
                    .options(unique.clone())
                    .build(),
            )
            .await?;
        self.decks()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1, "id": 1 })
                    .options(unique.clone())
                    .build(),
            )
            .await?;
        self.cards()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1, "id": 1 })
                    .options(unique.clone())
                    .build(),
            )
            .await?;
        self.review_logs()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1, "id": 1 })
                    .options(unique.clone())
                    .build(),
            )
            .await?;
        self.user_settings()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1 })
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
            )
            .await?;

        let decks_source_unique = IndexOptions::builder()
            .unique(true)
            .partial_filter_expression(doc! {
                "source_key": { "$exists": true, "$type": "string" }
            })
            .build();
        self.vocab_decks()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "owner_user_id": 1, "source_key": 1 })
                    .options(decks_source_unique)
                    .build(),
            )
            .await?;
        self.vocab_decks()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "owner_user_id": 1 })
                    .build(),
            )
            .await?;
        self.vocab_cards()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "deck_id": 1 })
                    .build(),
            )
            .await?;
        self.card_progress()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "owner_user_id": 1, "card_id": 1 })
                    .options(unique)
                    .build(),
            )
            .await?;
        self.card_progress()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "owner_user_id": 1, "due_date": 1 })
                    .build(),
            )
            .await?;
        self.review_logs_v2()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "owner_user_id": 1, "reviewed_at": 1 })
                    .build(),
            )
            .await?;
        self.review_logs_v2()
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "owner_user_id": 1, "deck_id": 1 })
                    .build(),
            )
            .await?;
        self.database
            .collection::<ConfigDocument>("app_configs")
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "key": 1 })
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
            )
            .await?;
        Ok(())
    }

    async fn count_cards_for_deck(&self, deck_id: &str) -> Result<i64, RepositoryError> {
        to_i64(
            self.vocab_cards()
                .count_documents(doc! { "deck_id": deck_id })
                .await?,
            "card count",
        )
    }

    async fn deck_from_document(
        &self,
        document: VocabDeckDocument,
    ) -> Result<Deck, RepositoryError> {
        let card_count = self.count_cards_for_deck(&document.id).await?;
        Ok(document.into_deck(card_count))
    }

    async fn delete_card_cascade(&self, card_id: &str) -> Result<bool, RepositoryError> {
        let result = self
            .vocab_cards()
            .delete_one(doc! { "id": card_id })
            .await?;
        if result.deleted_count == 0 {
            return Ok(false);
        }
        self.card_progress()
            .delete_many(doc! { "card_id": card_id })
            .await?;
        self.review_logs_v2()
            .delete_many(doc! { "card_id": card_id })
            .await?;
        // Clean up sync shadow collections; the card may have been synced by users.
        self.cards().delete_many(doc! { "id": card_id }).await?;
        self.review_logs()
            .delete_many(doc! { "data.card_id": card_id })
            .await?;
        Ok(true)
    }
}

fn new_prefixed_id(prefix: &str) -> String {
    format!("{prefix}{}", Uuid::new_v4().simple())
}

impl From<mongodb::error::Error> for RepositoryError {
    fn from(error: mongodb::error::Error) -> Self {
        Self::Persistence(error.to_string())
    }
}

#[async_trait]
impl UserRepository for MongoRepositories {
    async fn find_or_create(&self, identity: UserIdentity<'_>) -> Result<User, RepositoryError> {
        let filter = doc! { "provider": identity.provider, "provider_id": identity.provider_id };
        let now = Utc::now();
        self.users()
            .find_one_and_update(
                filter,
                doc! {
                    "$set": {
                        "email": identity.email,
                        "name": identity.name,
                        "avatar": identity.avatar,
                        "updated_at": now,
                    },
                    "$setOnInsert": {
                        "id": format!("usr_{}", Uuid::new_v4().simple()),
                        "provider": identity.provider,
                        "provider_id": identity.provider_id,
                        "created_at": now,
                        "last_sync_at": null,
                        "status": "active",
                        "role": "user",
                        "last_login_at": null,
                        "system_decks_initialized_at": null,
                    }
                },
            )
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| {
                RepositoryError::Configuration("mongodb upsert returned no user".to_string())
            })
    }

    async fn find_by_id(&self, user_id: &str) -> Result<Option<User>, RepositoryError> {
        Ok(self.users().find_one(doc! { "id": user_id }).await?)
    }

    async fn find_by_provider(
        &self,
        provider: &str,
        provider_id: &str,
    ) -> Result<Option<User>, RepositoryError> {
        Ok(self
            .users()
            .find_one(doc! { "provider": provider, "provider_id": provider_id })
            .await?)
    }

    async fn admin_list_users(
        &self,
        q: Option<&str>,
        status: Option<&str>,
        role: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<User>, i64), RepositoryError> {
        let mut filter = Document::new();
        if let Some(q) = q {
            filter.insert(
                "$or",
                vec![
                    doc! { "email": { "$regex": q, "$options": "i" } },
                    doc! { "name": { "$regex": q, "$options": "i" } },
                    doc! { "id": { "$regex": q, "$options": "i" } },
                ],
            );
        }
        if let Some(status) = status {
            filter.insert("status", status);
        }
        if let Some(role) = role {
            filter.insert("role", role);
        }

        let total = to_i64(
            self.users().count_documents(filter.clone()).await?,
            "admin users total",
        )?;
        let users = self
            .users()
            .find(filter)
            .sort(doc! { "created_at": -1, "id": 1 })
            .skip(offset.max(0) as u64)
            .limit(limit)
            .await?
            .try_collect::<Vec<_>>()
            .await?;
        Ok((users, total))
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

        self.users()
            .update_one(
                doc! { "id": user_id },
                doc! {
                    "$set": {
                        "status": status,
                        "role": role,
                        "updated_at": Utc::now(),
                    }
                },
            )
            .await?;
        self.find_by_id(user_id).await
    }

    async fn admin_user_deck_summaries(
        &self,
        user_id: &str,
    ) -> Result<Vec<(Deck, i64)>, RepositoryError> {
        let documents = self
            .vocab_decks()
            .find(doc! { "owner_user_id": user_id })
            .await?
            .try_collect::<Vec<_>>()
            .await?;

        let mut summaries = Vec::with_capacity(documents.len());
        for document in documents {
            let deck = self.deck_from_document(document).await?;
            let card_count = deck.card_count;
            summaries.push((deck, card_count));
        }
        Ok(summaries)
    }

    async fn admin_recent_sync_count(&self, _user_id: &str) -> Result<i64, RepositoryError> {
        Ok(0)
    }
}

#[async_trait]
impl LearningRepository for MongoRepositories {
    async fn upload(
        &self,
        user_id: &str,
        data: &SyncData,
        synced_at: DateTime<Utc>,
    ) -> Result<SyncCounts, RepositoryError> {
        for deck in &data.decks {
            let document = DeckDocument {
                user_id: user_id.to_string(),
                data: deck.clone(),
            };
            self.decks()
                .replace_one(doc! { "user_id": user_id, "id": &deck.id }, document)
                .upsert(true)
                .await?;
        }
        for card in &data.cards {
            let document = CardDocument {
                user_id: user_id.to_string(),
                data: card.clone(),
            };
            self.cards()
                .replace_one(doc! { "user_id": user_id, "id": &card.id }, document)
                .upsert(true)
                .await?;
        }
        for log in &data.review_logs {
            let document = ReviewLogDocument {
                user_id: user_id.to_string(),
                data: log.clone(),
            };
            self.review_logs()
                .replace_one(doc! { "user_id": user_id, "id": &log.id }, document)
                .upsert(true)
                .await?;
        }
        self.users()
            .update_one(
                doc! { "id": user_id },
                doc! { "$set": { "last_sync_at": synced_at, "updated_at": synced_at } },
            )
            .await?;

        Ok(SyncCounts {
            decks: data.decks.len(),
            cards: data.cards.len(),
            logs: data.review_logs.len(),
        })
    }

    async fn download(&self, user_id: &str) -> Result<SyncData, RepositoryError> {
        let decks = self
            .decks()
            .find(doc! { "user_id": user_id })
            .await?
            .try_collect::<Vec<_>>()
            .await?
            .into_iter()
            .map(|document| document.data)
            .collect();
        let cards = self
            .cards()
            .find(doc! { "user_id": user_id })
            .await?
            .try_collect::<Vec<_>>()
            .await?
            .into_iter()
            .map(|document| document.data)
            .collect();
        let mut review_logs: Vec<ReviewLogData> = self
            .review_logs()
            .find(doc! { "user_id": user_id })
            .await?
            .try_collect::<Vec<_>>()
            .await?
            .into_iter()
            .map(|document| document.data)
            .collect();
        let v2_logs = self
            .review_logs_v2()
            .find(doc! { "owner_user_id": user_id })
            .await?
            .try_collect::<Vec<_>>()
            .await?;
        for log in v2_logs {
            let data = ReviewLogData {
                id: log.id.clone(),
                card_id: log.card_id,
                rating: log.rating,
                reviewed_at: log.reviewed_at,
                time_ms: log.time_ms,
            };
            if !review_logs.iter().any(|existing| existing.id == data.id) {
                review_logs.push(data);
            }
        }
        Ok(SyncData {
            decks,
            cards,
            review_logs,
            settings: None,
            sync_timestamp: Some(Utc::now()),
        })
    }

    async fn status(&self, user_id: &str) -> Result<SyncStatusResponse, RepositoryError> {
        let last_sync_at = self
            .find_by_id(user_id)
            .await?
            .and_then(|user| user.last_sync_at);
        let cards_count = to_i64(
            self.cards()
                .count_documents(doc! { "user_id": user_id })
                .await?,
            "cards count",
        )?;
        let decks_count = to_i64(
            self.decks()
                .count_documents(doc! { "user_id": user_id })
                .await?,
            "decks count",
        )?;
        Ok(SyncStatusResponse {
            last_sync_at,
            has_data: cards_count > 0,
            cards_count,
            decks_count,
        })
    }

    async fn stats(&self, user_id: &str) -> Result<UserStats, RepositoryError> {
        Ok(UserStats {
            cards_count: to_i64(
                self.cards()
                    .count_documents(doc! { "user_id": user_id })
                    .await?,
                "cards count",
            )?,
            decks_count: to_i64(
                self.decks()
                    .count_documents(doc! { "user_id": user_id })
                    .await?,
                "decks count",
            )?,
            reviews_count: to_i64(
                self.review_logs()
                    .count_documents(doc! { "user_id": user_id })
                    .await?,
                "reviews count",
            )? + to_i64(
                self.review_logs_v2()
                    .count_documents(doc! { "owner_user_id": user_id })
                    .await?,
                "reviews count",
            )?,
        })
    }

    async fn study_daily_trend(
        &self,
        _user_id: &str,
        _days: i64,
    ) -> Result<Vec<DailyTrendPoint>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "study daily trend requires sqlite backend".into(),
        ))
    }
}

#[async_trait]
impl CoachRepository for MongoRepositories {
    async fn coach_usage_get(&self, user_id: &str, day: &str) -> Result<u32, RepositoryError> {
        #[derive(Debug, Deserialize)]
        struct UsageDoc {
            #[serde(default)]
            turns_used: i64,
        }
        let doc = self
            .database
            .collection::<UsageDoc>("coach_usage")
            .find_one(doc! { "user_id": user_id, "day": day })
            .await?;
        Ok(doc.map(|d| d.turns_used.max(0) as u32).unwrap_or(0))
    }

    async fn coach_usage_try_consume(
        &self,
        user_id: &str,
        day: &str,
        limit: u32,
    ) -> Result<Option<u32>, RepositoryError> {
        if limit == 0 {
            return self
                .coach_usage_increment(user_id, day)
                .await
                .map(Some);
        }

        #[derive(Debug, Serialize, Deserialize)]
        struct UsageDoc {
            user_id: String,
            day: String,
            turns_used: i64,
            updated_at: DateTime<Utc>,
        }

        let collection = self.database.collection::<UsageDoc>("coach_usage");
        for _ in 0..3 {
            let updated = collection
                .update_one(
                    doc! {
                        "user_id": user_id,
                        "day": day,
                        "turns_used": { "$lt": limit as i64 },
                    },
                    doc! {
                        "$inc": { "turns_used": 1_i64 },
                        "$set": { "updated_at": Utc::now() },
                    },
                )
                .await?;
            if updated.matched_count == 1 {
                let used = self.coach_usage_get(user_id, day).await?;
                return Ok(Some(used));
            }

            if self.coach_usage_get(user_id, day).await? >= limit {
                return Ok(None);
            }

            match collection
                .insert_one(UsageDoc {
                    user_id: user_id.to_string(),
                    day: day.to_string(),
                    turns_used: 1,
                    updated_at: Utc::now(),
                })
                .await
            {
                Ok(_) => return Ok(Some(1)),
                Err(err) if err.to_string().contains("E11000") => continue,
                Err(err) => return Err(err.into()),
            }
        }
        Ok(None)
    }

    async fn coach_usage_increment(&self, user_id: &str, day: &str) -> Result<u32, RepositoryError> {
        #[derive(Debug, Serialize, Deserialize)]
        struct UsageDoc {
            user_id: String,
            day: String,
            turns_used: i64,
            updated_at: DateTime<Utc>,
        }
        let updated = self
            .database
            .collection::<UsageDoc>("coach_usage")
            .find_one_and_update(
                doc! { "user_id": user_id, "day": day },
                doc! {
                    "$inc": { "turns_used": 1_i64 },
                    "$set": { "updated_at": Utc::now() },
                    "$setOnInsert": { "user_id": user_id, "day": day },
                },
            )
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await?;
        Ok(updated.map(|d| d.turns_used.max(0) as u32).unwrap_or(0))
    }
}

#[async_trait]
impl SettingsRepository for MongoRepositories {
    async fn get_settings(&self, user_id: &str) -> Result<UserSettings, RepositoryError> {
        Ok(self
            .user_settings()
            .find_one(doc! { "user_id": user_id })
            .await?
            .map(|document| document.settings)
            .unwrap_or_default())
    }

    async fn save_settings(
        &self,
        user_id: &str,
        settings: &UserSettings,
    ) -> Result<UserSettings, RepositoryError> {
        self.user_settings()
            .replace_one(
                doc! { "user_id": user_id },
                UserSettingsDocument {
                    user_id: user_id.to_string(),
                    settings: settings.clone(),
                },
            )
            .upsert(true)
            .await?;

        Ok(settings.clone())
    }
}

#[async_trait]
impl VocabularyRepository for MongoRepositories {
    async fn list_decks_for_user(&self, user_id: &str) -> Result<Vec<Deck>, RepositoryError> {
        let documents = self
            .vocab_decks()
            .find(doc! {
                "$or": [
                    { "owner_user_id": SYSTEM_OWNER_ID, "is_active": true },
                    { "owner_user_id": user_id },
                ]
            })
            .await?
            .try_collect::<Vec<_>>()
            .await?;

        let mut decks = Vec::with_capacity(documents.len());
        for document in documents {
            decks.push(self.deck_from_document(document).await?);
        }
        decks.sort_by(|left, right| {
            let left_system = left.owner_user_id == SYSTEM_OWNER_ID;
            let right_system = right.owner_user_id == SYSTEM_OWNER_ID;
            right_system
                .cmp(&left_system)
                .then(left.sort_order.cmp(&right.sort_order))
                .then(left.name.cmp(&right.name))
        });
        Ok(decks)
    }

    async fn get_deck(&self, deck_id: &str) -> Result<Option<Deck>, RepositoryError> {
        let Some(document) = self
            .vocab_decks()
            .find_one(doc! { "id": deck_id })
            .await?
        else {
            return Ok(None);
        };
        Ok(Some(self.deck_from_document(document).await?))
    }

    async fn create_user_deck(
        &self,
        user_id: &str,
        req: &CreateDeckRequest,
    ) -> Result<Deck, RepositoryError> {
        let now = Utc::now();
        let id = new_prefixed_id("deck_");
        let document = VocabDeckDocument {
            id: id.clone(),
            owner_user_id: user_id.to_string(),
            source_key: None,
            name: req.name.clone(),
            description: req.description.clone().unwrap_or_default(),
            color: req.color.clone(),
            version: 1,
            sort_order: 0,
            is_active: true,
            created_at: now,
            updated_at: now,
        };
        self.vocab_decks().insert_one(document).await?;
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
        let description = req
            .description
            .as_deref()
            .unwrap_or(&existing.description);
        let color = req.color.as_ref().or(existing.color.as_ref());

        let result = self
            .vocab_decks()
            .update_one(
                doc! { "id": deck_id, "owner_user_id": user_id },
                doc! {
                    "$set": {
                        "name": name,
                        "description": description,
                        "color": color,
                        "updated_at": now,
                    }
                },
            )
            .await?;
        if result.matched_count == 0 {
            return Ok(None);
        }
        self.get_deck(deck_id).await
    }

    async fn delete_user_deck(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<bool, RepositoryError> {
        let result = self
            .vocab_decks()
            .delete_one(doc! { "id": deck_id, "owner_user_id": user_id })
            .await?;
        if result.deleted_count == 0 {
            return Ok(false);
        }

        let cards = self.list_cards(deck_id).await?;
        let card_ids: Vec<String> = cards.into_iter().map(|card| card.id).collect();
        if !card_ids.is_empty() {
            self.card_progress()
                .delete_many(doc! { "card_id": { "$in": &card_ids } })
                .await?;
            self.review_logs_v2()
                .delete_many(doc! {
                    "$or": [
                        { "deck_id": deck_id },
                        { "card_id": { "$in": &card_ids } },
                    ]
                })
                .await?;
            self.vocab_cards()
                .delete_many(doc! { "deck_id": deck_id })
                .await?;
        } else {
            self.review_logs_v2()
                .delete_many(doc! { "deck_id": deck_id })
                .await?;
        }
        // Clean up sync shadow collections; the deck and its cards may have been
        // synced by users and have no reference to the vocabulary catalog.
        self.decks().delete_many(doc! { "id": deck_id }).await?;
        self.cards()
            .delete_many(doc! { "data.deck_id": deck_id })
            .await?;
        if !card_ids.is_empty() {
            self.review_logs()
                .delete_many(doc! { "data.card_id": { "$in": &card_ids } })
                .await?;
        }
        Ok(true)
    }

    async fn list_cards(&self, deck_id: &str) -> Result<Vec<Card>, RepositoryError> {
        Ok(self
            .vocab_cards()
            .find(doc! { "deck_id": deck_id })
            .sort(doc! { "created_at": 1, "id": 1 })
            .await?
            .try_collect()
            .await?)
    }

    async fn get_card(&self, card_id: &str) -> Result<Option<Card>, RepositoryError> {
        Ok(self.vocab_cards().find_one(doc! { "id": card_id }).await?)
    }

    async fn create_card(
        &self,
        deck_id: &str,
        req: &CreateCardRequest,
        examples: Vec<CardExample>,
    ) -> Result<Card, RepositoryError> {
        let now = Utc::now();
        let id = new_prefixed_id("card_");
        let card = Card {
            id: id.clone(),
            deck_id: deck_id.to_string(),
            front: req.front.clone(),
            back: req.back.clone(),
            pronunciation: req.pronunciation.clone(),
            tags: req.tags.clone().unwrap_or_default(),
            examples,
            created_at: now,
            updated_at: now,
        };
        self.vocab_cards().insert_one(card).await?;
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
        let tags = req.tags.as_ref().unwrap_or(&existing.tags);
        let examples = examples.as_ref().unwrap_or(&existing.examples);

        let result = self
            .vocab_cards()
            .update_one(
                doc! { "id": card_id },
                doc! {
                    "$set": {
                        "front": front,
                        "back": back,
                        "pronunciation": pronunciation,
                        "tags": tags,
                        "examples": mongodb::bson::to_bson(examples).map_err(|error| {
                            RepositoryError::Persistence(error.to_string())
                        })?,
                        "updated_at": now,
                    }
                },
            )
            .await?;
        if result.matched_count == 0 {
            return Ok(None);
        }
        self.get_card(card_id).await
    }

    async fn delete_card(&self, card_id: &str) -> Result<bool, RepositoryError> {
        self.delete_card_cascade(card_id).await
    }

    async fn list_study_cards(
        &self,
        user_id: &str,
        deck_id: &str,
    ) -> Result<Vec<StudyCard>, RepositoryError> {
        let cards = if deck_id == "all" {
            // "全部"模式：与日常练习词库一致（系统词库 + 用户启用的 deck）
            let deck_ids: Vec<String> = self
                .vocab_decks()
                .find(doc! {
                    "$or": [
                        { "owner_user_id": SYSTEM_OWNER_ID, "is_active": true },
                        { "owner_user_id": user_id },
                    ]
                })
                .projection(doc! { "id": 1 })
                .await?
                .try_collect::<Vec<_>>()
                .await?
                .into_iter()
                .map(|deck| deck.id)
                .collect();
            if deck_ids.is_empty() {
                return Ok(Vec::new());
            }
            self.vocab_cards()
                .find(doc! { "deck_id": { "$in": deck_ids } })
                .sort(doc! { "created_at": 1, "id": 1 })
                .await?
                .try_collect::<Vec<_>>()
                .await?
        } else {
            self.list_cards(deck_id).await?
        };
        if cards.is_empty() {
            return Ok(Vec::new());
        }

        let card_ids: Vec<String> = cards.iter().map(|card| card.id.clone()).collect();
        let progresses = self
            .card_progress()
            .find(doc! {
                "owner_user_id": user_id,
                "card_id": { "$in": card_ids },
            })
            .await?
            .try_collect::<Vec<_>>()
            .await?;
        let progress_by_card: HashMap<String, CardProgress> = progresses
            .into_iter()
            .map(|progress| (progress.card_id.clone(), progress))
            .collect();

        Ok(cards
            .into_iter()
            .map(|card| {
                let progress = progress_by_card.get(&card.id).cloned();
                StudyCard { card, progress }
            })
            .collect())
    }

    async fn study_queue(
        &self,
        user_id: &str,
        limit: i64,
    ) -> Result<StudyQueue, RepositoryError> {
        let now = Utc::now();
        let day_start = now
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .expect("midnight is a valid time")
            .and_utc();

        let mut deck_owner: HashMap<String, bool> = HashMap::new();
        let mut cursor = self
            .vocab_decks()
            .find(doc! {
                "$or": [
                    { "owner_user_id": SYSTEM_OWNER_ID, "is_active": true },
                    { "owner_user_id": user_id },
                ]
            })
            .projection(doc! { "id": 1, "owner_user_id": 1 })
            .await?;
        while let Some(deck) = cursor.try_next().await? {
            deck_owner.insert(deck.id, deck.owner_user_id == user_id);
        }

        let mut all = Vec::new();
        for deck_id in deck_owner.keys() {
            all.extend(self.list_study_cards(user_id, deck_id).await?);
        }

        let is_due = |sc: &StudyCard| {
            sc.progress
                .as_ref()
                .map(|p| p.due_date <= now)
                .unwrap_or(false)
        };
        let due_count = all.iter().filter(|sc| is_due(sc)).count() as i64;
        let new_count = all.iter().filter(|sc| sc.progress.is_none()).count() as i64;
        let total_cards = all.len() as i64;

        all.sort_by(|a, b| {
            let a_due = a
                .progress
                .as_ref()
                .map(|p| p.due_date <= now)
                .unwrap_or(false);
            let b_due = b
                .progress
                .as_ref()
                .map(|p| p.due_date <= now)
                .unwrap_or(false);
            let a_own = deck_owner.get(&a.card.deck_id).copied().unwrap_or(false);
            let b_own = deck_owner.get(&b.card.deck_id).copied().unwrap_or(false);
            b_due
                .cmp(&a_due)
                .then_with(|| b_own.cmp(&a_own))
                .then(a.card.created_at.cmp(&b.card.created_at))
                .then(a.card.id.cmp(&b.card.id))
        });
        all.truncate(limit as usize);

        let today_reviewed = to_i64(
            self.review_logs_v2()
                .count_documents(doc! {
                    "owner_user_id": user_id,
                    "reviewed_at": { "$gte": day_start },
                })
                .await?,
            "today review count",
        )?;

        Ok(StudyQueue {
            cards: all,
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
        self.card_progress()
            .find_one_and_update(
                doc! { "owner_user_id": user_id, "card_id": card_id },
                doc! {
                    "$set": {
                        "srs_status": &req.srs_status,
                        "interval": req.interval,
                        "repetitions": req.repetitions,
                        "ease_factor": req.ease_factor,
                        "due_date": req.due_date,
                        "last_reviewed_at": req.last_reviewed_at,
                        "updated_at": now,
                    },
                    "$setOnInsert": {
                        "id": id,
                        "owner_user_id": user_id,
                        "card_id": card_id,
                        "created_at": now,
                    }
                },
            )
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| {
                RepositoryError::Persistence("upserted card progress missing".to_string())
            })
    }

    async fn create_review_log(
        &self,
        user_id: &str,
        req: &CreateReviewLogRequest,
    ) -> Result<ReviewLog, RepositoryError> {
        let log = ReviewLog {
            id: new_prefixed_id("rev_"),
            owner_user_id: user_id.to_string(),
            card_id: req.card_id.clone(),
            deck_id: req.deck_id.clone(),
            rating: req.rating.clone(),
            time_ms: req.time_ms,
            reviewed_at: req.reviewed_at.unwrap_or_else(Utc::now),
        };
        self.review_logs_v2().insert_one(log.clone()).await?;
        Ok(log)
    }

    async fn count_system_decks(&self) -> Result<i64, RepositoryError> {
        to_i64(
            self.vocab_decks()
                .count_documents(doc! { "owner_user_id": SYSTEM_OWNER_ID })
                .await?,
            "system decks count",
        )
    }

    async fn insert_system_deck(&self, deck: &Deck) -> Result<(), RepositoryError> {
        self.vocab_decks()
            .insert_one(VocabDeckDocument::from(deck))
            .await?;
        Ok(())
    }

    async fn insert_system_card(&self, card: &Card) -> Result<(), RepositoryError> {
        self.vocab_cards().insert_one(card.clone()).await?;
        Ok(())
    }

    async fn mark_system_decks_initialized(
        &self,
        user_id: &str,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        self.users()
            .update_one(
                doc! { "id": user_id },
                doc! { "$set": { "system_decks_initialized_at": at } },
            )
            .await?;
        Ok(())
    }

    async fn get_system_decks_initialized_at(
        &self,
        user_id: &str,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        Ok(self
            .find_by_id(user_id)
            .await?
            .and_then(|user| user.system_decks_initialized_at))
    }

    async fn touch_last_login(
        &self,
        user_id: &str,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        self.users()
            .update_one(
                doc! { "id": user_id },
                doc! { "$set": { "last_login_at": at } },
            )
            .await?;
        Ok(())
    }

    async fn admin_list_system_decks(
        &self,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Deck>, i64), RepositoryError> {
        let filter = admin_deck_filter(q);
        let total = to_i64(
            self.vocab_decks().count_documents(filter.clone()).await?,
            "admin system decks total",
        )?;
        let documents = self
            .vocab_decks()
            .find(filter)
            .sort(doc! { "sort_order": 1, "name": 1 })
            .skip(offset.max(0) as u64)
            .limit(limit)
            .await?
            .try_collect::<Vec<_>>()
            .await?;

        let mut decks = Vec::with_capacity(documents.len());
        for document in documents {
            decks.push(self.deck_from_document(document).await?);
        }
        Ok((decks, total))
    }

    async fn admin_list_cards(
        &self,
        deck_id: &str,
        q: Option<&str>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Card>, i64), RepositoryError> {
        let mut filter = doc! { "deck_id": deck_id };
        if let Some(q) = q {
            filter.insert(
                "$or",
                vec![
                    doc! { "front": { "$regex": q, "$options": "i" } },
                    doc! { "back": { "$regex": q, "$options": "i" } },
                    doc! { "tags": { "$regex": q, "$options": "i" } },
                ],
            );
        }

        let total = to_i64(
            self.vocab_cards().count_documents(filter.clone()).await?,
            "admin cards total",
        )?;
        let cards = self
            .vocab_cards()
            .find(filter)
            .sort(doc! { "created_at": 1, "id": 1 })
            .skip(offset.max(0) as u64)
            .limit(limit)
            .await?
            .try_collect::<Vec<_>>()
            .await?;
        Ok((cards, total))
    }

    async fn admin_find_system_deck_by_source_key(
        &self,
        source_key: &str,
    ) -> Result<Option<Deck>, RepositoryError> {
        let Some(document) = self
            .vocab_decks()
            .find_one(doc! { "owner_user_id": SYSTEM_OWNER_ID, "source_key": source_key })
            .await?
        else {
            return Ok(None);
        };
        Ok(Some(self.deck_from_document(document).await?))
    }

    async fn admin_find_system_deck_by_name(
        &self,
        name: &str,
    ) -> Result<Option<Deck>, RepositoryError> {
        let Some(document) = self
            .vocab_decks()
            .find_one(doc! { "owner_user_id": SYSTEM_OWNER_ID, "name": name })
            .await?
        else {
            return Ok(None);
        };
        Ok(Some(self.deck_from_document(document).await?))
    }

    async fn admin_upsert_system_deck(&self, deck: &Deck) -> Result<Deck, RepositoryError> {
        self.vocab_decks()
            .replace_one(doc! { "id": &deck.id }, VocabDeckDocument::from(deck))
            .upsert(true)
            .await?;
        self.get_deck(&deck.id)
            .await?
            .ok_or_else(|| RepositoryError::Persistence("upserted deck missing".to_string()))
    }

    async fn admin_delete_cards_in_deck(&self, deck_id: &str) -> Result<u64, RepositoryError> {
        let result = self
            .vocab_cards()
            .delete_many(doc! { "deck_id": deck_id })
            .await?;
        Ok(result.deleted_count)
    }

    async fn admin_delete_system_deck(&self, deck_id: &str) -> Result<bool, RepositoryError> {
        let result = self
            .vocab_decks()
            .delete_one(doc! { "id": deck_id, "owner_user_id": SYSTEM_OWNER_ID })
            .await?;
        Ok(result.deleted_count > 0)
    }

    async fn admin_find_card_by_front(
        &self,
        deck_id: &str,
        front: &str,
    ) -> Result<Option<Card>, RepositoryError> {
        Ok(self
            .vocab_cards()
            .find_one(doc! { "deck_id": deck_id, "front": front })
            .await?)
    }

    /// MongoDB import apply is best-effort sequential (no multi-document transaction in phase 1).
    async fn admin_apply_vocabulary_import(
        &self,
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
            let existing = if let Some(source_key) = row.source_key.as_deref() {
                self.admin_find_system_deck_by_source_key(source_key).await?
            } else {
                self.admin_find_system_deck_by_name(&row.name).await?
            };

            let now = chrono::Utc::now();
            let (deck, created) = if let Some(mut deck) = existing {
                deck.name = row.name.clone();
                deck.description = row.description.clone();
                deck.color = row.color.clone();
                if row.source_key.is_some() {
                    deck.source_key = row.source_key.clone();
                } else if deck.source_key.is_none() {
                    deck.source_key = Some(mongo_import_slugify(&row.name));
                }
                deck.version += 1;
                deck.updated_at = now;
                (deck, false)
            } else {
                let source_key = row
                    .source_key
                    .clone()
                    .or_else(|| Some(mongo_import_slugify(&row.name)));
                (
                    Deck {
                        id: format!("deck_{}", uuid::Uuid::new_v4().simple()),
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

            let saved = self.admin_upsert_system_deck(&deck).await?;
            deck_id_by_name.insert(saved.name.clone(), saved.id.clone());
            if created {
                result.created_decks += 1;
            } else {
                result.updated_decks += 1;
            }
        }

        if mode == ImportMode::ReplaceDeck {
            for deck_id in deck_id_by_name.values() {
                self.admin_delete_cards_in_deck(deck_id).await?;
            }
        }

        for card in cards {
            let deck_id = deck_id_by_name.get(&card.deck_name).ok_or_else(|| {
                RepositoryError::Persistence("validated deck_name missing during import".into())
            })?;

            if mode == ImportMode::Merge {
                if let Some(existing) = self.admin_find_card_by_front(deck_id, &card.front).await? {
                    let update = UpdateCardRequest {
                        front: None,
                        back: Some(card.back.clone()),
                        pronunciation: card.pronunciation.clone(),
                        tags: Some(card.tags.clone()),
                        examples: None,
                    };
                    self.update_card(&existing.id, &update, Some(card.examples.clone()))
                        .await?
                        .ok_or_else(|| {
                            RepositoryError::Persistence("updated card missing during import".into())
                        })?;
                    result.updated_cards += 1;
                    continue;
                }
            }

            let create = CreateCardRequest {
                front: card.front.clone(),
                back: card.back.clone(),
                pronunciation: card.pronunciation.clone(),
                tags: Some(card.tags.clone()),
                examples: None,
            };
            self.create_card(deck_id, &create, card.examples.clone())
                .await?;
            result.created_cards += 1;
        }

        Ok(result)
    }

    async fn admin_get_setting(&self, key: &str) -> Result<Option<String>, RepositoryError> {
        #[derive(Debug, Serialize, Deserialize)]
        struct SettingDoc {
            key: String,
            value: String,
            updated_at: DateTime<Utc>,
        }

        let doc = self
            .database
            .collection::<SettingDoc>("admin_settings")
            .find_one(doc! { "key": key })
            .await?;
        Ok(doc.map(|d| d.value))
    }

    async fn admin_put_setting(&self, key: &str, value: &str) -> Result<(), RepositoryError> {
        #[derive(Debug, Serialize, Deserialize)]
        struct SettingDoc {
            key: String,
            value: String,
            updated_at: DateTime<Utc>,
        }

        self.database
            .collection::<SettingDoc>("admin_settings")
            .replace_one(
                doc! { "key": key },
                SettingDoc {
                    key: key.to_string(),
                    value: value.to_string(),
                    updated_at: Utc::now(),
                },
            )
            .upsert(true)
            .await?;
        Ok(())
    }

    async fn collect_job_insert(&self, _job: &CollectJob) -> Result<(), RepositoryError> {
        Err(RepositoryError::Configuration(
            "collect_jobs requires sqlite backend".into(),
        ))
    }

    async fn collect_job_update(&self, _job: &CollectJob) -> Result<(), RepositoryError> {
        Err(RepositoryError::Configuration(
            "collect_jobs requires sqlite backend".into(),
        ))
    }

    async fn collect_job_get(&self, _id: &str) -> Result<Option<CollectJob>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "collect_jobs requires sqlite backend".into(),
        ))
    }

    async fn collect_job_delete(&self, _id: &str) -> Result<bool, RepositoryError> {
        Err(RepositoryError::Configuration(
            "collect_jobs requires sqlite backend".into(),
        ))
    }

    async fn collect_job_list(
        &self,
        _q: Option<&str>,
        _status: Option<&str>,
        _offset: i64,
        _limit: i64,
    ) -> Result<(Vec<CollectJob>, i64), RepositoryError> {
        Err(RepositoryError::Configuration(
            "collect_jobs requires sqlite backend".into(),
        ))
    }
}

#[async_trait]
impl ConfigRepository for MongoRepositories {
    async fn config_list(&self) -> Result<Vec<ConfigEntry>, RepositoryError> {
        let mut cursor = self
            .database
            .collection::<ConfigDocument>("app_configs")
            .find(doc! {})
            .sort(doc! { "key": 1 })
            .await?;
        let mut entries = Vec::new();
        while let Some(document) = cursor.try_next().await? {
            entries.push(config_entry_from_document(document)?);
        }
        Ok(entries)
    }

    async fn config_get(&self, key: &str) -> Result<Option<ConfigEntry>, RepositoryError> {
        let document = self
            .database
            .collection::<ConfigDocument>("app_configs")
            .find_one(doc! { "key": key })
            .await?;
        document.map(config_entry_from_document).transpose()
    }

    async fn config_put(&self, entry: &ConfigEntry) -> Result<(), RepositoryError> {
        let value = serde_json::to_string(&entry.value)
            .map_err(|err| RepositoryError::Persistence(format!("encode config value: {err}")))?;
        self.database
            .collection::<ConfigDocument>("app_configs")
            .replace_one(
                doc! { "key": &entry.key },
                ConfigDocument {
                    key: entry.key.clone(),
                    value,
                    updated_at: entry.updated_at,
                },
            )
            .upsert(true)
            .await?;
        Ok(())
    }

    async fn config_delete(&self, key: &str) -> Result<bool, RepositoryError> {
        let result = self
            .database
            .collection::<ConfigDocument>("app_configs")
            .delete_one(doc! { "key": key })
            .await?;
        Ok(result.deleted_count > 0)
    }
}

fn config_entry_from_document(document: ConfigDocument) -> Result<ConfigEntry, RepositoryError> {
    let value = serde_json::from_str(&document.value).map_err(|err| {
        RepositoryError::Persistence(format!("decode config '{}': {err}", document.key))
    })?;
    Ok(ConfigEntry {
        key: document.key,
        value,
        updated_at: document.updated_at,
    })
}

#[async_trait]
impl TypeRepository for MongoRepositories {
    async fn type_session_insert(
        &self,
        _user_id: &str,
        _session: &TypeSession,
    ) -> Result<bool, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_entries_insert(
        &self,
        _user_id: &str,
        _entries: &[TypeEntry],
    ) -> Result<usize, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_recent_sessions(
        &self,
        _user_id: &str,
        _limit: i64,
    ) -> Result<Vec<TypeSession>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_daily_trend(
        &self,
        _user_id: &str,
        _days: i64,
    ) -> Result<Vec<TypeDailyTrend>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_mastery_rows(
        &self,
        _user_id: &str,
    ) -> Result<Vec<TypeMasteryRow>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_resume_upsert(
        &self,
        _user_id: &str,
        _resume: &TypeResume,
    ) -> Result<(), RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_resume_get(
        &self,
        _user_id: &str,
        _deck_id: &str,
    ) -> Result<Option<TypeResume>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_resume_delete(
        &self,
        _user_id: &str,
        _deck_id: &str,
    ) -> Result<bool, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_mistakes_apply(
        &self,
        _user_id: &str,
        _adds: &[TypeMistakeAdd],
        _removes: &[String],
    ) -> Result<(usize, usize, usize), RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_mistake_list(
        &self,
        _user_id: &str,
    ) -> Result<Vec<TypeMistakeRow>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_mistake_count(&self, _user_id: &str) -> Result<i64, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }

    async fn type_deck_accuracy(
        &self,
        _user_id: &str,
    ) -> Result<Vec<TypeDeckAccuracy>, RepositoryError> {
        Err(RepositoryError::Configuration(
            "type practice requires sqlite backend".into(),
        ))
    }
}

fn mongo_import_slugify(name: &str) -> String {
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

fn admin_deck_filter(q: Option<&str>) -> Document {
    let mut filter = doc! { "owner_user_id": SYSTEM_OWNER_ID };
    if let Some(q) = q {
        filter.insert(
            "$or",
            vec![
                doc! { "name": { "$regex": q, "$options": "i" } },
                doc! { "description": { "$regex": q, "$options": "i" } },
                doc! { "source_key": { "$regex": q, "$options": "i" } },
            ],
        );
    }
    filter
}

fn to_i64(value: u64, field: &'static str) -> Result<i64, RepositoryError> {
    i64::try_from(value).map_err(|_| RepositoryError::NumericConversion(field))
}

#[async_trait]
impl HealthRepository for MongoRepositories {
    async fn is_healthy(&self) -> bool {
        self.database.run_command(doc! { "ping": 1 }).await.is_ok()
    }

    fn backend_name(&self) -> &'static str {
        "mongodb"
    }
}
