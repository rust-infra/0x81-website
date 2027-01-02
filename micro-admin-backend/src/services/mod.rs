//! Admin business services shared by RPC handlers and the download HTTP server.

pub mod excel;
pub mod llm;
pub mod youtube;

use std::path::PathBuf;

use chrono::Utc;
use uuid::Uuid;

use crate::{
    config::Config,
    domain::{
        AdminCreateDeckRequest, AdminDeckSummary, AdminSyncSummary, AdminUpdateDeckRequest,
        AdminUserDetail, AdminVocabularyImportCard, AdminVocabularyImportDeck, AppError,
        CONFIG_VALUE_MAX_BYTES, Card, CardExample, CardExampleInput, CoachSettings,
        CollectImportTarget, CollectJob, CollectJobStatus, ConfigEntry, CreateCardRequest, Deck,
        ImportMode, ImportResult, LlmSettingsPublic, LlmSettingsStored, Locale,
        MAX_DAILY_TURN_LIMIT, Message, MessageKey, Page, PageQuery, PatchAdminUserRequest,
        PodcastConfig, PodcastConfigUpdate, RehearseSettingsPublic, RehearseSettingsStored,
        SYSTEM_OWNER_ID, SttSettingsPublic, SttSettingsStored, TtsSettingsPublic,
        TtsSettingsStored, UpdateCardRequest, UpdateLlmSettingsRequest,
        UpdateRehearseSettingsRequest, UpdateSttSettingsRequest, UpdateTtsSettingsRequest, User,
        YoutubeCaptionsResponse, YoutubeExtractResponse, YoutubeImportRequest,
        YoutubeImportResponse, mask_api_key, validate_config_key,
    },
    repository::{SharedStore, store_error},
};

use self::{
    excel::{
        build_export_xlsx, build_template_xlsx, examples_from_import_text, parse_import_xlsx,
        validate_import_rows,
    },
    llm::LlmService,
    youtube::{YoutubeService, normalize_proxy},
};

const LLM_SETTING_KEY: &str = "llm";
const COACH_SETTING_KEY: &str = "coach";
const STT_SETTING_KEY: &str = "stt";
const TTS_SETTING_KEY: &str = "tts";
const FEATURE_PODCAST_ENABLED: &str = "feature_podcast_enabled";
const FEATURE_PODCAST_WEB_ENABLED: &str = "feature_podcast_web_enabled";
const YOUTUBE_API_KEY: &str = "youtube_api_key";

#[derive(Clone)]
pub struct Services {
    pub config: Config,
    pub store: SharedStore,
    pub youtube: YoutubeService,
    pub llm: LlmService,
}

impl Services {
    pub fn new(config: Config, store: SharedStore) -> Self {
        Self {
            youtube: YoutubeService::new(config.clone()),
            llm: LlmService::new(config.clone()),
            config,
            store,
        }
    }

    pub async fn ping(&self) -> Result<(), AppError> {
        self.store.ping().await.map_err(store_error)
    }

    pub async fn list_decks(&self, query: PageQuery) -> Result<Page<Deck>, AppError> {
        let q = clean_optional(query.q.as_deref());
        let (items, total) = self
            .store
            .list_system_decks(q, query.offset(), i64::from(query.page_size))
            .await
            .map_err(store_error)?;
        Ok(Page {
            items,
            page: query.page,
            page_size: query.page_size,
            total,
        })
    }

    pub async fn create_deck(&self, req: AdminCreateDeckRequest) -> Result<Deck, AppError> {
        let name = req.name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request(Message::must_not_be_empty("name")));
        }
        let source_key = req
            .source_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| slugify(name));
        let now = Utc::now();
        let deck = Deck {
            id: format!("deck_{}", Uuid::new_v4().simple()),
            owner_user_id: SYSTEM_OWNER_ID.to_string(),
            source_key: Some(source_key),
            name: name.to_string(),
            description: req.description.unwrap_or_default(),
            color: req.color,
            version: 1,
            sort_order: req.sort_order.unwrap_or(0),
            is_active: req.is_active.unwrap_or(true),
            card_count: 0,
            created_at: now,
            updated_at: now,
        };
        self.store
            .upsert_system_deck(&deck)
            .await
            .map_err(store_error)
    }

    pub async fn update_deck(
        &self,
        deck_id: &str,
        req: AdminUpdateDeckRequest,
    ) -> Result<Deck, AppError> {
        let mut deck = self.require_system_deck(deck_id).await?;
        if let Some(name) = req.name {
            let name = name.trim();
            if name.is_empty() {
                return Err(AppError::bad_request(Message::must_not_be_empty("name")));
            }
            deck.name = name.to_string();
        }
        if let Some(description) = req.description {
            deck.description = description;
        }
        if let Some(color) = req.color {
            deck.color = Some(color);
        }
        if let Some(source_key) = req.source_key {
            let source_key = source_key.trim();
            if source_key.is_empty() {
                return Err(AppError::bad_request(Message::must_not_be_empty(
                    "source_key",
                )));
            }
            deck.source_key = Some(source_key.to_string());
        }
        if let Some(is_active) = req.is_active {
            deck.is_active = is_active;
        }
        if let Some(sort_order) = req.sort_order {
            deck.sort_order = sort_order;
        }
        deck.version += 1;
        deck.updated_at = Utc::now();
        self.store
            .upsert_system_deck(&deck)
            .await
            .map_err(store_error)
    }

    pub async fn delete_deck(&self, deck_id: &str) -> Result<(), AppError> {
        self.require_system_deck(deck_id).await?;
        self.store
            .delete_cards_in_deck(deck_id)
            .await
            .map_err(store_error)?;
        let deleted = self
            .store
            .delete_system_deck(deck_id)
            .await
            .map_err(store_error)?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::not_found(Message::new(MessageKey::DeckNotFound)))
        }
    }

    pub async fn list_cards(
        &self,
        deck_id: &str,
        query: PageQuery,
    ) -> Result<Page<Card>, AppError> {
        self.require_system_deck(deck_id).await?;
        let q = clean_optional(query.q.as_deref());
        let (items, total) = self
            .store
            .list_cards(deck_id, q, query.offset(), i64::from(query.page_size))
            .await
            .map_err(store_error)?;
        Ok(Page {
            items,
            page: query.page,
            page_size: query.page_size,
            total,
        })
    }

    pub async fn create_card(
        &self,
        deck_id: &str,
        req: CreateCardRequest,
    ) -> Result<Card, AppError> {
        self.require_system_deck(deck_id).await?;
        let front = req.front.trim();
        let back = req.back.trim();
        if front.is_empty() || back.is_empty() {
            return Err(AppError::bad_request(
                Message::new(MessageKey::FieldMustNotBeEmpty).arg("field", "front and back"),
            ));
        }
        let examples = normalize_examples(req.examples.clone().unwrap_or_default())?;
        let normalized = CreateCardRequest {
            front: front.to_string(),
            back: back.to_string(),
            pronunciation: req.pronunciation,
            tags: req.tags,
            examples: None,
        };
        self.store
            .create_card(deck_id, &normalized, examples)
            .await
            .map_err(store_error)
    }

    pub async fn update_card(
        &self,
        card_id: &str,
        req: UpdateCardRequest,
    ) -> Result<Card, AppError> {
        let card = self
            .store
            .get_card(card_id)
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::CardNotFound)))?;
        self.require_system_deck(&card.deck_id).await?;
        if req
            .front
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(AppError::bad_request(Message::must_not_be_empty("front")));
        }
        if req
            .back
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(AppError::bad_request(Message::must_not_be_empty("back")));
        }
        let examples = match &req.examples {
            Some(inputs) => Some(normalize_examples(inputs.clone())?),
            None => None,
        };
        self.store
            .update_card(card_id, &req, examples)
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::CardNotFound)))
    }

    pub async fn delete_card(&self, card_id: &str) -> Result<(), AppError> {
        let card = self
            .store
            .get_card(card_id)
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::CardNotFound)))?;
        self.require_system_deck(&card.deck_id).await?;
        let deleted = self.store.delete_card(card_id).await.map_err(store_error)?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::not_found(Message::new(MessageKey::CardNotFound)))
        }
    }

    pub fn build_vocabulary_template_xlsx(&self) -> Result<Vec<u8>, AppError> {
        build_template_xlsx()
    }

    pub async fn export_vocabulary_xlsx(&self) -> Result<Vec<u8>, AppError> {
        let (decks, cards) = self.fetch_all_system_vocabulary().await?;
        build_export_xlsx(&decks, &cards)
    }

    pub async fn export_vocabulary_json(&self) -> Result<Vec<u8>, AppError> {
        let (decks, cards) = self.fetch_all_system_vocabulary().await?;
        serde_json::to_vec(&excel::VocabularyExport { decks, cards })
            .map_err(|error| AppError::internal(format!("serialize vocabulary export: {error}")))
    }

    pub async fn import_vocabulary(
        &self,
        data: &[u8],
        mode: ImportMode,
        locale: Locale,
    ) -> Result<ImportResult, AppError> {
        let (decks, cards) = parse_import_xlsx(data)?;
        let errors = validate_import_rows(&decks, &cards);
        if !errors.is_empty() {
            return Err(AppError::import_failed(errors, locale));
        }
        let decks: Vec<AdminVocabularyImportDeck> = decks
            .into_iter()
            .map(|row| AdminVocabularyImportDeck {
                name: row.name,
                description: row.description,
                color: row.color,
                source_key: row.source_key,
            })
            .collect();
        let cards: Vec<AdminVocabularyImportCard> = cards
            .into_iter()
            .map(|row| AdminVocabularyImportCard {
                deck_name: row.deck_name,
                front: row.front,
                back: row.back,
                pronunciation: row.pronunciation,
                tags: row.tags,
                examples: row
                    .example
                    .as_deref()
                    .map(examples_from_import_text)
                    .unwrap_or_default(),
            })
            .collect();
        self.store
            .apply_vocabulary_import(mode, &decks, &cards)
            .await
            .map_err(store_error)
    }

    pub async fn require_system_deck_id(&self, deck_id: &str) -> Result<Deck, AppError> {
        self.require_system_deck(deck_id).await
    }

    async fn require_system_deck(&self, deck_id: &str) -> Result<Deck, AppError> {
        let deck = self
            .store
            .get_deck(deck_id)
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::DeckNotFound)))?;
        if deck.owner_user_id != SYSTEM_OWNER_ID {
            return Err(AppError::not_found(Message::new(MessageKey::DeckNotFound)));
        }
        Ok(deck)
    }

    async fn fetch_all_system_vocabulary(&self) -> Result<(Vec<Deck>, Vec<Card>), AppError> {
        let mut decks = Vec::new();
        let mut offset = 0_i64;
        loop {
            let (page, total) = self
                .store
                .list_system_decks(None, offset, 100)
                .await
                .map_err(store_error)?;
            let fetched = page.len();
            decks.extend(page);
            offset += fetched as i64;
            if offset >= total || fetched == 0 {
                break;
            }
        }
        let mut cards = Vec::new();
        for deck in &decks {
            let mut offset = 0_i64;
            loop {
                let (page, total) = self
                    .store
                    .list_cards(&deck.id, None, offset, 100)
                    .await
                    .map_err(store_error)?;
                let fetched = page.len();
                cards.extend(page);
                offset += fetched as i64;
                if offset >= total || fetched == 0 {
                    break;
                }
            }
        }
        Ok((decks, cards))
    }

    pub async fn list_users(&self, query: PageQuery) -> Result<Page<User>, AppError> {
        let q = clean_optional(query.q.as_deref());
        let status = clean_optional(query.status.as_deref());
        let role = clean_optional(query.role.as_deref());
        let (items, total) = self
            .store
            .list_users(q, status, role, query.offset(), i64::from(query.page_size))
            .await
            .map_err(store_error)?;
        Ok(Page {
            items,
            page: query.page,
            page_size: query.page_size,
            total,
        })
    }

    pub async fn get_user(&self, user_id: &str) -> Result<AdminUserDetail, AppError> {
        let user = self
            .store
            .get_user(user_id)
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::UserNotFound)))?;
        let summaries = self
            .store
            .user_deck_summaries(user_id)
            .await
            .map_err(store_error)?
            .into_iter()
            .map(|(deck, card_count)| AdminDeckSummary {
                id: deck.id,
                name: deck.name,
                card_count,
                is_system: deck.owner_user_id == SYSTEM_OWNER_ID,
            })
            .collect();
        let recent_sync_count = self
            .store
            .recent_sync_count(user_id)
            .await
            .map_err(store_error)?;
        Ok(AdminUserDetail {
            sync_summary: AdminSyncSummary {
                last_sync_at: user.last_sync_at,
                recent_sync_count,
            },
            user,
            deck_summaries: summaries,
        })
    }

    pub async fn patch_user(
        &self,
        user_id: &str,
        req: PatchAdminUserRequest,
    ) -> Result<User, AppError> {
        validate_admin_user_patch(&req)?;
        self.store
            .update_user(user_id, req.status.as_deref(), req.role.as_deref())
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::UserNotFound)))
    }

    pub async fn get_llm_settings(&self) -> Result<LlmSettingsPublic, AppError> {
        let stored = self.load_llm_settings().await?;
        Ok(to_llm_public(stored))
    }

    pub async fn update_llm_settings(
        &self,
        req: UpdateLlmSettingsRequest,
    ) -> Result<LlmSettingsPublic, AppError> {
        let mut stored = self.load_llm_settings().await?;
        if let Some(base_url) = req.base_url {
            stored.base_url = base_url.trim().trim_end_matches('/').to_string();
        }
        if let Some(model) = req.model {
            stored.model = model.trim().to_string();
        }
        if let Some(temperature) = req.temperature {
            stored.temperature = temperature.clamp(0.0, 2.0);
        }
        if req.clear_api_key {
            stored.api_key.clear();
        } else if let Some(api_key) = req.api_key {
            let api_key = api_key.trim();
            if !api_key.is_empty() {
                stored.api_key = api_key.to_string();
            }
        }
        let value = serde_json::to_string(&stored)
            .map_err(|error| AppError::internal(format!("serialize llm settings: {error}")))?;
        self.store
            .admin_setting_put(LLM_SETTING_KEY, &value)
            .await
            .map_err(store_error)?;
        Ok(to_llm_public(stored))
    }

    pub async fn load_llm_settings(&self) -> Result<LlmSettingsStored, AppError> {
        let raw = self
            .store
            .admin_setting_get(LLM_SETTING_KEY)
            .await
            .map_err(store_error)?;
        let mut stored = raw
            .as_deref()
            .and_then(|value| serde_json::from_str::<LlmSettingsStored>(value).ok())
            .unwrap_or_default();
        fill_llm_from_env(&mut stored);
        Ok(stored)
    }

    pub async fn get_coach_settings(&self) -> Result<CoachSettings, AppError> {
        let raw = self
            .store
            .admin_setting_get(COACH_SETTING_KEY)
            .await
            .map_err(store_error)?;
        Ok(raw
            .as_deref()
            .and_then(|value| serde_json::from_str::<CoachSettings>(value).ok())
            .map(clamp_coach)
            .unwrap_or_default())
    }

    pub async fn update_coach_settings(
        &self,
        daily_turn_limit: Option<u32>,
        enabled: Option<bool>,
    ) -> Result<CoachSettings, AppError> {
        let mut settings = self.get_coach_settings().await?;
        if let Some(limit) = daily_turn_limit {
            settings.daily_turn_limit = limit;
        }
        if let Some(enabled) = enabled {
            settings.enabled = enabled;
        }
        let settings = clamp_coach(settings);
        let value = serde_json::to_string(&settings)
            .map_err(|error| AppError::internal(format!("serialize coach settings: {error}")))?;
        self.store
            .admin_setting_put(COACH_SETTING_KEY, &value)
            .await
            .map_err(store_error)?;
        Ok(settings)
    }

    pub async fn get_stt_settings(&self) -> Result<SttSettingsPublic, AppError> {
        let stored = self.load_stt_settings().await?;
        Ok(to_stt_public(&stored))
    }

    pub async fn update_stt_settings(
        &self,
        req: UpdateSttSettingsRequest,
    ) -> Result<SttSettingsPublic, AppError> {
        let mut stored = self.load_stt_settings().await?;
        if let Some(enabled) = req.enabled {
            stored.enabled = enabled;
        }
        if let Some(provider) = req.provider {
            let provider = provider.trim().to_lowercase();
            if !provider.is_empty() {
                if provider != crate::domain::STT_PROVIDER_ALIYUN {
                    return Err(AppError::bad_request(
                        Message::new(MessageKey::UnsupportedSttProvider).arg("provider", provider),
                    ));
                }
                stored.provider = provider;
            }
        }
        if let Some(base_url) = req.base_url {
            stored.base_url = base_url.trim().to_string();
        }
        if let Some(model) = req.model {
            stored.model = model.trim().to_string();
        }
        if req.clear_api_key {
            stored.api_key.clear();
        } else if let Some(api_key) = req.api_key {
            let api_key = api_key.trim();
            if !api_key.is_empty() {
                stored.api_key = api_key.to_string();
            }
        }
        let value = serde_json::to_string(&stored)
            .map_err(|error| AppError::internal(format!("serialize stt settings: {error}")))?;
        self.store
            .admin_setting_put(STT_SETTING_KEY, &value)
            .await
            .map_err(store_error)?;
        Ok(to_stt_public(&stored))
    }

    async fn load_stt_settings(&self) -> Result<SttSettingsStored, AppError> {
        let raw = self
            .store
            .admin_setting_get(STT_SETTING_KEY)
            .await
            .map_err(store_error)?;
        let mut stored = raw
            .as_deref()
            .and_then(|value| serde_json::from_str::<SttSettingsStored>(value).ok())
            .unwrap_or_default();
        fill_stt_from_env(&mut stored);
        Ok(stored)
    }

    pub async fn get_tts_settings(&self) -> Result<TtsSettingsPublic, AppError> {
        let stored = self.load_tts_settings().await?;
        Ok(to_tts_public(&stored))
    }

    pub async fn update_tts_settings(
        &self,
        req: UpdateTtsSettingsRequest,
    ) -> Result<TtsSettingsPublic, AppError> {
        let mut stored = self.load_tts_settings().await?;
        if let Some(enabled) = req.enabled {
            stored.enabled = enabled;
        }
        if let Some(provider) = req.provider {
            let provider = provider.trim().to_lowercase();
            if !provider.is_empty() {
                if provider != crate::domain::TTS_PROVIDER_ALIYUN
                    && provider != crate::domain::TTS_PROVIDER_EDGE
                {
                    return Err(AppError::bad_request(
                        Message::new(MessageKey::UnsupportedTtsProvider).arg("provider", provider),
                    ));
                }
                if provider != stored.effective_provider() {
                    let current_voice = stored.voice.trim();
                    let keep_voice = match provider.as_str() {
                        crate::domain::TTS_PROVIDER_EDGE => current_voice.ends_with("Neural"),
                        _ => !current_voice.ends_with("Neural"),
                    };
                    if !keep_voice {
                        stored.voice.clear();
                    }
                }
                stored.provider = provider;
            }
        }
        if let Some(base_url) = req.base_url {
            stored.base_url = base_url.trim().to_string();
        }
        if let Some(model) = req.model {
            stored.model = model.trim().to_string();
        }
        if let Some(voice) = req.voice {
            stored.voice = voice.trim().to_string();
        }
        if req.clear_api_key {
            stored.api_key.clear();
        } else if let Some(api_key) = req.api_key {
            let api_key = api_key.trim();
            if !api_key.is_empty() {
                stored.api_key = api_key.to_string();
            }
        }
        let value = serde_json::to_string(&stored)
            .map_err(|error| AppError::internal(format!("serialize tts settings: {error}")))?;
        self.store
            .admin_setting_put(TTS_SETTING_KEY, &value)
            .await
            .map_err(store_error)?;
        Ok(to_tts_public(&stored))
    }

    async fn load_tts_settings(&self) -> Result<TtsSettingsStored, AppError> {
        let raw = self
            .store
            .admin_setting_get(TTS_SETTING_KEY)
            .await
            .map_err(store_error)?;
        let mut stored = raw
            .as_deref()
            .and_then(|value| serde_json::from_str::<TtsSettingsStored>(value).ok())
            .unwrap_or_default();
        fill_tts_from_env(&mut stored);
        Ok(stored)
    }

    pub async fn get_podcast_config(&self) -> Result<PodcastConfig, AppError> {
        let app_enabled = self.read_bool_setting(FEATURE_PODCAST_ENABLED).await?;
        let web_enabled = self.read_bool_setting(FEATURE_PODCAST_WEB_ENABLED).await?;
        let youtube_api_key = self
            .store
            .admin_setting_get(YOUTUBE_API_KEY)
            .await
            .map_err(store_error)?
            .unwrap_or_default();
        Ok(PodcastConfig {
            app_enabled,
            web_enabled,
            youtube_api_key,
        })
    }

    pub async fn update_podcast_config(
        &self,
        req: PodcastConfigUpdate,
    ) -> Result<PodcastConfig, AppError> {
        let mut current = self.get_podcast_config().await?;
        if let Some(enabled) = req.app_enabled {
            current.app_enabled = enabled;
        }
        if let Some(enabled) = req.web_enabled {
            current.web_enabled = enabled;
        }
        if let Some(api_key) = req.youtube_api_key.filter(|value| !value.is_empty()) {
            current.youtube_api_key = api_key;
        }
        self.store
            .admin_setting_put(
                FEATURE_PODCAST_ENABLED,
                if current.app_enabled { "1" } else { "0" },
            )
            .await
            .map_err(store_error)?;
        self.store
            .admin_setting_put(
                FEATURE_PODCAST_WEB_ENABLED,
                if current.web_enabled { "1" } else { "0" },
            )
            .await
            .map_err(store_error)?;
        self.store
            .admin_setting_put(YOUTUBE_API_KEY, &current.youtube_api_key)
            .await
            .map_err(store_error)?;
        Ok(current)
    }

    async fn read_bool_setting(&self, key: &str) -> Result<bool, AppError> {
        Ok(self
            .store
            .admin_setting_get(key)
            .await
            .map_err(store_error)?
            .is_some_and(|value| value == "1" || value.eq_ignore_ascii_case("true")))
    }

    pub async fn get_rehearse_settings(&self) -> Result<RehearseSettingsPublic, AppError> {
        let values = self
            .store
            .rehearse_settings_get()
            .await
            .map_err(store_error)?;
        let quota = values
            .get("rehearse")
            .and_then(|raw| serde_json::from_str::<RehearseSettingsStored>(raw).ok())
            .unwrap_or_default();
        let mut llm = values
            .get("llm")
            .and_then(|raw| serde_json::from_str::<LlmSettingsStored>(raw).ok())
            .unwrap_or_default();
        fill_rehearse_llm_from_env(&mut llm);
        Ok(RehearseSettingsPublic {
            daily_turn_limit: quota.daily_turn_limit.min(MAX_DAILY_TURN_LIMIT),
            enabled: quota.enabled,
            base_url: llm.base_url,
            model: llm.model,
            temperature: llm.temperature,
            api_key_set: !llm.api_key.trim().is_empty(),
            api_key_masked: mask_api_key(&llm.api_key),
        })
    }

    pub async fn update_rehearse_settings(
        &self,
        req: UpdateRehearseSettingsRequest,
    ) -> Result<RehearseSettingsPublic, AppError> {
        let values = self
            .store
            .rehearse_settings_get()
            .await
            .map_err(store_error)?;
        let mut quota = values
            .get("rehearse")
            .and_then(|raw| serde_json::from_str::<RehearseSettingsStored>(raw).ok())
            .unwrap_or_default();
        let mut llm = values
            .get("llm")
            .and_then(|raw| serde_json::from_str::<LlmSettingsStored>(raw).ok())
            .unwrap_or_default();
        fill_rehearse_llm_from_env(&mut llm);

        let mut update_quota = false;
        let mut update_llm = false;
        if let Some(limit) = req.daily_turn_limit {
            quota.daily_turn_limit = limit.min(MAX_DAILY_TURN_LIMIT);
            update_quota = true;
        }
        if let Some(enabled) = req.enabled {
            quota.enabled = enabled;
            update_quota = true;
        }
        if let Some(base_url) = req.base_url {
            llm.base_url = base_url.trim().trim_end_matches('/').to_string();
            update_llm = true;
        }
        if let Some(model) = req.model {
            llm.model = model.trim().to_string();
            update_llm = true;
        }
        if let Some(temperature) = req.temperature {
            llm.temperature = temperature.clamp(0.0, 2.0);
            update_llm = true;
        }
        if req.clear_api_key {
            llm.api_key.clear();
            update_llm = true;
        } else if let Some(api_key) = req.api_key {
            let api_key = api_key.trim();
            if !api_key.is_empty() {
                llm.api_key = api_key.to_string();
                update_llm = true;
            }
        }
        let mut entries = Vec::new();
        let quota_json;
        let llm_json;
        if update_quota {
            quota_json = serde_json::to_string(&quota).map_err(|error| {
                AppError::internal(format!("serialize rehearse quota: {error}"))
            })?;
            entries.push(("rehearse", quota_json));
        }
        if update_llm {
            llm_json = serde_json::to_string(&llm)
                .map_err(|error| AppError::internal(format!("serialize rehearse llm: {error}")))?;
            entries.push(("llm", llm_json));
        }
        if !entries.is_empty() {
            let refs: Vec<(&str, String)> = entries.into_iter().collect();
            self.store
                .rehearse_settings_put(&refs)
                .await
                .map_err(store_error)?;
        }
        self.get_rehearse_settings().await
    }

    pub async fn list_configs(&self) -> Result<(Vec<ConfigEntry>, usize), AppError> {
        let items = self.store.config_list().await.map_err(store_error)?;
        let total = items.len();
        Ok((items, total))
    }

    pub async fn get_config(&self, key: &str) -> Result<ConfigEntry, AppError> {
        let key = self.validate_config_key(key)?;
        self.store
            .config_get(&key)
            .await
            .map_err(store_error)?
            .ok_or_else(|| {
                AppError::not_found(Message::new(MessageKey::ConfigNotFound).arg("key", key))
            })
    }

    pub async fn upsert_config(
        &self,
        key: &str,
        encoded_value: &str,
    ) -> Result<ConfigEntry, AppError> {
        let key = self.validate_config_key(key)?;
        let value: serde_json::Value = serde_json::from_str(encoded_value).map_err(|error| {
            AppError::bad_request(
                Message::new(MessageKey::InvalidInput).arg("detail", error.to_string()),
            )
        })?;
        let encoded = serde_json::to_vec(&value)
            .map_err(|error| AppError::internal(format!("serialize config value: {error}")))?;
        if encoded.len() > CONFIG_VALUE_MAX_BYTES {
            return Err(AppError::bad_request(
                Message::new(MessageKey::ConfigValueTooLarge).arg("max", CONFIG_VALUE_MAX_BYTES),
            ));
        }
        let entry = ConfigEntry {
            key,
            value,
            updated_at: Utc::now(),
        };
        self.store.config_put(&entry).await.map_err(store_error)?;
        Ok(entry)
    }

    pub async fn delete_config(&self, key: &str) -> Result<(), AppError> {
        let key = self.validate_config_key(key)?;
        let deleted = self.store.config_delete(&key).await.map_err(store_error)?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::not_found(
                Message::new(MessageKey::ConfigNotFound).arg("key", key),
            ))
        }
    }

    fn validate_config_key(&self, key: &str) -> Result<String, AppError> {
        validate_config_key(key).map_err(|reason| {
            let message = if reason == "too_long" {
                Message::new(MessageKey::FieldTooLong)
                    .arg("field", "key")
                    .arg("max", crate::domain::CONFIG_KEY_MAX_LEN)
            } else {
                Message::new(MessageKey::ConfigKeyInvalid)
            };
            AppError::bad_request(message)
        })
    }

    pub async fn fetch_captions(
        &self,
        url: &str,
        proxy: Option<&str>,
    ) -> Result<YoutubeCaptionsResponse, AppError> {
        self.youtube.fetch_captions(url, proxy).await
    }

    pub async fn extract_cards(
        &self,
        video_id: &str,
        title: &str,
        caption_text: &str,
        proxy: Option<&str>,
    ) -> Result<YoutubeExtractResponse, AppError> {
        let settings = self.load_llm_settings().await?;
        let outcome = self
            .llm
            .extract_cards(
                &settings,
                video_id,
                title,
                caption_text,
                proxy,
                0,
                &[],
                |_cards, _done, _total| async { Ok(()) },
            )
            .await?;
        Ok(YoutubeExtractResponse {
            draft_cards: outcome.draft_cards,
            truncated: outcome.truncated,
        })
    }

    pub async fn import_cards(
        &self,
        req: YoutubeImportRequest,
    ) -> Result<YoutubeImportResponse, AppError> {
        if req.cards.is_empty() {
            return Err(AppError::bad_request(Message::new(
                MessageKey::NoCardsToImport,
            )));
        }
        let deck_id = match req.target {
            CollectImportTarget::Create {
                name,
                description,
                source_key,
            } => {
                let base = source_key
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| "yt_import".to_string());
                let deck = self
                    .create_deck(AdminCreateDeckRequest {
                        name,
                        description: description
                            .or_else(|| Some("Imported from YouTube collect".into())),
                        color: Some("#1677ff".into()),
                        source_key: Some(format!("{base}_{}", Uuid::new_v4().simple())),
                        is_active: Some(true),
                        sort_order: Some(0),
                    })
                    .await?;
                deck.id
            }
            CollectImportTarget::Merge { deck_id } => {
                self.require_system_deck_id(&deck_id).await?;
                deck_id
            }
        };
        let mut created = 0usize;
        let mut skipped = 0usize;
        for card in req.cards {
            let front = card.front.trim().to_string();
            if front.is_empty()
                || self
                    .store
                    .find_card_by_front(&deck_id, &front)
                    .await
                    .map_err(store_error)?
                    .is_some()
            {
                skipped += 1;
                continue;
            }
            self.create_card(&deck_id, card.into_create_request())
                .await?;
            created += 1;
        }
        Ok(YoutubeImportResponse {
            deck_id,
            created_cards: created,
            skipped_cards: skipped,
        })
    }

    pub async fn create_collect_job(
        &self,
        url: &str,
        proxy: Option<&str>,
    ) -> Result<CollectJob, AppError> {
        let url = url.trim().to_string();
        if url.is_empty() {
            return Err(AppError::bad_request(Message::must_not_be_empty("url")));
        }
        let proxy = proxy
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let now = Utc::now().to_rfc3339();
        let job = CollectJob {
            id: format!("cjob_{}", Uuid::new_v4().simple()),
            url,
            proxy,
            status: CollectJobStatus::Queued.as_str().to_string(),
            step: "queued".into(),
            error: None,
            video_id: None,
            title: None,
            language: None,
            source_url: None,
            caption_text: None,
            draft_cards: Vec::new(),
            truncated: false,
            cancel_requested: false,
            created_at: now.clone(),
            updated_at: now,
            started_at: None,
            finished_at: None,
            llm_started_at: None,
            llm_chunk_done: 0,
            llm_chunk_total: 0,
        };
        self.store
            .collect_job_insert(&job)
            .await
            .map_err(store_error)?;
        self.spawn_worker(job.id.clone());
        Ok(job)
    }

    pub async fn recover_interrupted_jobs(&self) -> Result<usize, AppError> {
        let mut recovered = 0usize;
        for status in [
            CollectJobStatus::Queued.as_str(),
            CollectJobStatus::FetchingCaptions.as_str(),
            CollectJobStatus::Extracting.as_str(),
        ] {
            let (jobs, _) = self
                .store
                .collect_job_list(None, Some(status), 0, 1000)
                .await
                .map_err(store_error)?;
            for job in jobs {
                if job.cancel_requested {
                    continue;
                }
                self.spawn_worker(job.id.clone());
                recovered += 1;
            }
        }
        Ok(recovered)
    }

    pub async fn list_collect_jobs(
        &self,
        query: PageQuery,
    ) -> Result<Page<crate::domain::CollectJobListItem>, AppError> {
        if let Some(status) = clean_optional(query.status.as_deref())
            && CollectJobStatus::parse(status).is_none()
        {
            return Err(AppError::bad_request(
                Message::new(MessageKey::InvalidCollectStatus).arg("value", status),
            ));
        }
        let q = clean_optional(query.q.as_deref());
        let status = clean_optional(query.status.as_deref());
        let (jobs, total) = self
            .store
            .collect_job_list(q, status, query.offset(), i64::from(query.page_size))
            .await
            .map_err(store_error)?;
        Ok(Page {
            items: jobs
                .iter()
                .map(crate::domain::CollectJobListItem::from)
                .collect(),
            page: query.page,
            page_size: query.page_size,
            total,
        })
    }

    pub async fn get_collect_job(&self, id: &str) -> Result<CollectJob, AppError> {
        self.store
            .collect_job_get(id)
            .await
            .map_err(store_error)?
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::CollectJobNotFound)))
    }

    pub async fn delete_collect_job(&self, id: &str) -> Result<bool, AppError> {
        if let Some(mut job) = self.store.collect_job_get(id).await.map_err(store_error)?
            && CollectJobStatus::parse(&job.status).is_some_and(|status| status.is_running())
        {
            job.cancel_requested = true;
            job.updated_at = Utc::now().to_rfc3339();
            let _ = self.store.collect_job_update(&job).await;
        }
        let deleted = self
            .store
            .collect_job_delete(id)
            .await
            .map_err(store_error)?;
        if deleted {
            Ok(true)
        } else {
            Err(AppError::not_found(Message::new(
                MessageKey::CollectJobNotFound,
            )))
        }
    }

    pub async fn pause_collect_job(&self, id: &str) -> Result<CollectJob, AppError> {
        let mut job = self.get_collect_job(id).await?;
        let status = CollectJobStatus::parse(&job.status).ok_or_else(|| {
            AppError::bad_request(
                Message::new(MessageKey::InvalidCollectStatus).arg("value", &job.status),
            )
        })?;
        match status {
            CollectJobStatus::Ready | CollectJobStatus::Failed | CollectJobStatus::Paused => {
                return Err(AppError::bad_request(
                    Message::new(MessageKey::CannotPauseJob).arg("status", &job.status),
                ));
            }
            CollectJobStatus::Queued => {
                let now = Utc::now().to_rfc3339();
                job.status = CollectJobStatus::Paused.as_str().to_string();
                job.step = "paused".into();
                job.cancel_requested = true;
                job.updated_at = now.clone();
                job.finished_at = Some(now);
            }
            CollectJobStatus::FetchingCaptions | CollectJobStatus::Extracting => {
                job.cancel_requested = true;
                job.updated_at = Utc::now().to_rfc3339();
            }
        }
        self.store
            .collect_job_update(&job)
            .await
            .map_err(store_error)?;
        Ok(job)
    }

    pub async fn copy_collect_job(&self, id: &str) -> Result<CollectJob, AppError> {
        let source = self.get_collect_job(id).await?;
        self.create_collect_job(&source.url, source.proxy.as_deref())
            .await
    }

    pub async fn job_captions_download(&self, id: &str) -> Result<(String, String), AppError> {
        let job = self.get_collect_job(id).await?;
        let text = job
            .caption_text
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::CaptionsNotAvailable)))?;
        let fallback = job
            .video_id
            .as_deref()
            .filter(|value| !value.is_empty())
            .unwrap_or(&job.id);
        let stem = safe_file_stem(job.title.as_deref(), fallback);
        let filename = match job.video_id.as_deref().filter(|value| !value.is_empty()) {
            Some(video_id) => format!("{stem}-{video_id}.txt"),
            None => format!("{stem}.txt"),
        };
        Ok((text.to_string(), filename))
    }

    pub async fn ensure_job_audio(&self, id: &str) -> Result<(PathBuf, String), AppError> {
        let job = self.get_collect_job(id).await?;
        let video_id = job
            .video_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::bad_request(Message::new(MessageKey::VideoIdRequired)))?
            .to_string();
        let proxy = normalize_proxy(job.proxy.as_deref());
        let path = self
            .youtube
            .ensure_audio_cached(&video_id, proxy.as_deref())
            .await?;
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("m4a")
            .to_string();
        let stem = safe_file_stem(job.title.as_deref(), &video_id);
        Ok((path, format!("{stem}-{video_id}.{extension}")))
    }

    pub async fn cached_job_audio(&self, id: &str) -> Result<(PathBuf, String), AppError> {
        let job = self.get_collect_job(id).await?;
        let video_id = job
            .video_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::bad_request(Message::new(MessageKey::VideoIdRequired)))?;
        let path = self
            .youtube
            .cached_audio_path(video_id)
            .await
            .ok_or_else(|| AppError::not_found(Message::new(MessageKey::HostedFileNotFound)))?;
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("m4a")
            .to_string();
        let stem = safe_file_stem(job.title.as_deref(), video_id);
        Ok((path, format!("{stem}-{video_id}.{extension}")))
    }

    fn spawn_worker(&self, job_id: String) {
        let services = self.clone();
        tokio::spawn(async move {
            if let Err(error) = services.run_job(&job_id).await {
                tracing::error!(job_id = %job_id, error = %error, "collect job failed");
                let _ = services.fail_job(&job_id, error.to_string()).await;
            }
        });
    }

    async fn run_job(&self, job_id: &str) -> Result<(), AppError> {
        let mut job = match self
            .store
            .collect_job_get(job_id)
            .await
            .map_err(store_error)?
        {
            Some(job) => job,
            None => return Ok(()),
        };
        if job.cancel_requested || job.status == CollectJobStatus::Paused.as_str() {
            return self.mark_paused(job).await;
        }
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        job = match self.reload_or_gone(job_id).await? {
            Some(job) => job,
            None => return Ok(()),
        };
        if job.cancel_requested || job.status == CollectJobStatus::Paused.as_str() {
            return self.mark_paused(job).await;
        }
        let resume_from_extract = job.status == CollectJobStatus::Extracting.as_str()
            && job.caption_text.is_some()
            && job.video_id.is_some()
            && job.title.is_some();
        let start_chunk = if resume_from_extract {
            job.llm_chunk_done as usize
        } else {
            0
        };

        if !resume_from_extract {
            let now = Utc::now().to_rfc3339();
            job.status = CollectJobStatus::FetchingCaptions.as_str().to_string();
            job.step = "fetching_captions".into();
            job.error = None;
            job.started_at = Some(now.clone());
            job.updated_at = now;
            self.store
                .collect_job_update(&job)
                .await
                .map_err(store_error)?;
            let captions = self
                .youtube
                .fetch_captions(&job.url, job.proxy.as_deref())
                .await?;
            job = match self.reload_or_gone(job_id).await? {
                Some(job) => job,
                None => return Ok(()),
            };
            if job.cancel_requested {
                return self.mark_paused(job).await;
            }
            job.video_id = Some(captions.video_id);
            job.title = Some(captions.title);
            job.language = Some(captions.language);
            job.source_url = Some(captions.source_url);
            job.caption_text = Some(captions.caption_text);
            let now = Utc::now().to_rfc3339();
            job.status = CollectJobStatus::Extracting.as_str().to_string();
            job.step = "extracting".into();
            job.llm_started_at = Some(now.clone());
            job.llm_chunk_done = 0;
            job.llm_chunk_total = 0;
            job.updated_at = now;
            self.store
                .collect_job_update(&job)
                .await
                .map_err(store_error)?;
        } else {
            job.step = format!("extracting {}/{}", job.llm_chunk_done, job.llm_chunk_total);
            job.updated_at = Utc::now().to_rfc3339();
            self.store
                .collect_job_update(&job)
                .await
                .map_err(store_error)?;
        }

        let settings = self.load_llm_settings().await?;
        let video_id = job.video_id.clone().unwrap_or_default();
        let title = job.title.clone().unwrap_or_default();
        let caption = job.caption_text.clone().unwrap_or_default();
        let initial_cards = if resume_from_extract {
            job.draft_cards.clone()
        } else {
            Vec::new()
        };
        let services = self.clone();
        let progress_job_id = job_id.to_string();
        let outcome = self
            .llm
            .extract_cards(
                &settings,
                &video_id,
                &title,
                &caption,
                None,
                start_chunk,
                &initial_cards,
                |cards, done, total| {
                    let services = services.clone();
                    let job_id = progress_job_id.clone();
                    let cards = cards.to_vec();
                    async move {
                        let Some(mut job) = services
                            .store
                            .collect_job_get(&job_id)
                            .await
                            .map_err(store_error)?
                        else {
                            return Ok(());
                        };
                        if job.cancel_requested {
                            return Err(AppError::bad_request(
                                Message::new(MessageKey::CannotPauseJob).arg("status", "paused"),
                            ));
                        }
                        job.draft_cards = cards;
                        job.llm_chunk_done = done as u32;
                        job.llm_chunk_total = total as u32;
                        job.step = format!("extracting {done}/{total}");
                        job.updated_at = Utc::now().to_rfc3339();
                        services
                            .store
                            .collect_job_update(&job)
                            .await
                            .map_err(store_error)?;
                        Ok(())
                    }
                },
            )
            .await?;

        job = match self.reload_or_gone(job_id).await? {
            Some(job) => job,
            None => return Ok(()),
        };
        if job.cancel_requested {
            return self.mark_paused(job).await;
        }
        let finished = Utc::now().to_rfc3339();
        job.draft_cards = outcome.draft_cards;
        job.truncated = outcome.truncated;
        if job.llm_chunk_total > 0 {
            job.llm_chunk_done = job.llm_chunk_total;
        }
        job.status = CollectJobStatus::Ready.as_str().to_string();
        job.step = "ready".into();
        job.error = None;
        job.cancel_requested = false;
        job.updated_at = finished.clone();
        job.finished_at = Some(finished);
        self.store
            .collect_job_update(&job)
            .await
            .map_err(store_error)?;
        Ok(())
    }

    async fn reload_or_gone(&self, job_id: &str) -> Result<Option<CollectJob>, AppError> {
        self.store
            .collect_job_get(job_id)
            .await
            .map_err(store_error)
    }

    async fn mark_paused(&self, mut job: CollectJob) -> Result<(), AppError> {
        let now = Utc::now().to_rfc3339();
        job.status = CollectJobStatus::Paused.as_str().to_string();
        job.step = "paused".into();
        job.updated_at = now.clone();
        job.finished_at = Some(now);
        self.store
            .collect_job_update(&job)
            .await
            .map_err(store_error)?;
        Ok(())
    }

    async fn fail_job(&self, job_id: &str, error: String) -> Result<(), AppError> {
        let Some(mut job) = self
            .store
            .collect_job_get(job_id)
            .await
            .map_err(store_error)?
        else {
            return Ok(());
        };
        if job.cancel_requested {
            return self.mark_paused(job).await;
        }
        let now = Utc::now().to_rfc3339();
        job.status = CollectJobStatus::Failed.as_str().to_string();
        job.step = "failed".into();
        job.error = Some(error);
        job.updated_at = now.clone();
        job.finished_at = Some(now);
        self.store
            .collect_job_update(&job)
            .await
            .map_err(store_error)?;
        Ok(())
    }
}

fn clean_optional(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut last_hyphen = false;
    for character in name.trim().to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            last_hyphen = false;
        } else if !last_hyphen && !slug.is_empty() {
            slug.push('-');
            last_hyphen = true;
        }
    }
    slug.trim_matches('-').to_string()
}

fn normalize_examples(inputs: Vec<CardExampleInput>) -> Result<Vec<CardExample>, AppError> {
    let mut examples = Vec::with_capacity(inputs.len());
    for input in inputs {
        let sentence_en = input.sentence_en.trim();
        let translation_zh = input.translation_zh.trim();
        if sentence_en.is_empty() || translation_zh.is_empty() {
            return Err(AppError::bad_request(
                Message::new(MessageKey::FieldMustNotBeEmpty)
                    .arg("field", "example.sentence_en and example.translation_zh"),
            ));
        }
        let id = input
            .id
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| format!("ex_{}", Uuid::new_v4().simple()));
        examples.push(CardExample {
            id,
            sentence_en: sentence_en.to_string(),
            translation_zh: translation_zh.to_string(),
        });
    }
    Ok(examples)
}

fn validate_admin_user_patch(req: &PatchAdminUserRequest) -> Result<(), AppError> {
    if let Some(status) = req.status.as_deref()
        && status != "active"
        && status != "disabled"
    {
        return Err(AppError::bad_request(
            Message::new(MessageKey::InvalidStatus).arg("value", status),
        ));
    }
    if let Some(role) = req.role.as_deref()
        && role != "user"
        && role != "admin"
    {
        return Err(AppError::bad_request(
            Message::new(MessageKey::InvalidRole).arg("value", role),
        ));
    }
    Ok(())
}

fn clamp_coach(settings: CoachSettings) -> CoachSettings {
    CoachSettings {
        daily_turn_limit: settings.daily_turn_limit.min(MAX_DAILY_TURN_LIMIT),
        enabled: settings.enabled,
    }
}

fn fill_llm_from_env(stored: &mut LlmSettingsStored) {
    if stored.base_url.trim().is_empty() {
        stored.base_url = first_env(&[
            "ADMIN_LLM_BASE_URL",
            "MOYAN_LLM_BASE_URL",
            "OPENAI_BASE_URL",
        ])
        .unwrap_or_else(|| "https://api.openai.com/v1".to_string());
    }
    if stored.api_key.trim().is_empty() {
        stored.api_key = first_env(&["ADMIN_LLM_API_KEY", "MOYAN_LLM_API_KEY", "OPENAI_API_KEY"])
            .unwrap_or_default();
    }
    if stored.model.trim().is_empty() {
        stored.model = first_env(&["ADMIN_LLM_MODEL", "MOYAN_LLM_MODEL", "OPENAI_MODEL"])
            .unwrap_or_else(|| "gpt-4o-mini".to_string());
    }
}

fn fill_rehearse_llm_from_env(stored: &mut LlmSettingsStored) {
    if stored.base_url.trim().is_empty() {
        stored.base_url = first_env(&["REHEARSE_LLM_BASE_URL", "OPENAI_BASE_URL"])
            .unwrap_or_else(|| "https://api.openai.com/v1".to_string());
    }
    if stored.api_key.trim().is_empty() {
        stored.api_key = first_env(&["REHEARSE_LLM_API_KEY", "OPENAI_API_KEY"]).unwrap_or_default();
    }
    if stored.model.trim().is_empty() {
        stored.model = first_env(&["REHEARSE_LLM_MODEL", "OPENAI_MODEL"])
            .unwrap_or_else(|| "gpt-4o-mini".into());
    }
}

fn fill_stt_from_env(stored: &mut SttSettingsStored) {
    if stored.provider.trim().is_empty() {
        stored.provider = first_env(&["ADMIN_STT_PROVIDER", "MOYAN_STT_PROVIDER"])
            .unwrap_or_else(|| crate::domain::STT_PROVIDER_ALIYUN.to_string());
    }
    if stored.api_key.trim().is_empty() {
        stored.api_key = first_env(&[
            "ADMIN_STT_API_KEY",
            "MOYAN_STT_API_KEY",
            "DASHSCOPE_API_KEY",
        ])
        .unwrap_or_default();
    }
    if stored.base_url.trim().is_empty() {
        stored.base_url =
            first_env(&["ADMIN_STT_BASE_URL", "MOYAN_STT_BASE_URL"]).unwrap_or_default();
    }
    if stored.model.trim().is_empty() {
        stored.model = first_env(&["ADMIN_STT_MODEL", "MOYAN_STT_MODEL"]).unwrap_or_default();
    }
}

fn fill_tts_from_env(stored: &mut TtsSettingsStored) {
    if stored.provider.trim().is_empty() {
        stored.provider = first_env(&["ADMIN_TTS_PROVIDER", "MOYAN_TTS_PROVIDER"])
            .unwrap_or_else(|| crate::domain::TTS_PROVIDER_ALIYUN.to_string());
    }
    if stored.api_key.trim().is_empty() {
        stored.api_key = first_env(&[
            "ADMIN_TTS_API_KEY",
            "MOYAN_TTS_API_KEY",
            "DASHSCOPE_API_KEY",
        ])
        .unwrap_or_default();
    }
    if stored.base_url.trim().is_empty() {
        stored.base_url =
            first_env(&["ADMIN_TTS_BASE_URL", "MOYAN_TTS_BASE_URL"]).unwrap_or_default();
    }
    if stored.model.trim().is_empty() {
        stored.model = first_env(&["ADMIN_TTS_MODEL", "MOYAN_TTS_MODEL"]).unwrap_or_default();
    }
    if stored.voice.trim().is_empty() {
        stored.voice = first_env(&["ADMIN_TTS_VOICE", "MOYAN_TTS_VOICE"]).unwrap_or_default();
    }
}

fn first_env(names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        std::env::var(name)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

fn to_llm_public(stored: LlmSettingsStored) -> LlmSettingsPublic {
    LlmSettingsPublic {
        base_url: stored.base_url,
        model: stored.model,
        temperature: stored.temperature,
        api_key_set: !stored.api_key.trim().is_empty(),
        api_key_masked: mask_api_key(&stored.api_key),
    }
}

fn to_stt_public(stored: &SttSettingsStored) -> SttSettingsPublic {
    SttSettingsPublic {
        provider: stored.effective_provider().to_string(),
        enabled: stored.enabled,
        model: stored.effective_model().to_string(),
        base_url: stored.effective_base_url().to_string(),
        api_key_set: !stored.api_key.trim().is_empty(),
        api_key_masked: mask_api_key(&stored.api_key),
        configured: stored.is_configured(),
    }
}

fn to_tts_public(stored: &TtsSettingsStored) -> TtsSettingsPublic {
    TtsSettingsPublic {
        provider: stored.effective_provider().to_string(),
        enabled: stored.enabled,
        model: stored.effective_model().to_string(),
        base_url: stored.effective_base_url().to_string(),
        voice: stored.effective_voice().to_string(),
        api_key_set: !stored.api_key.trim().is_empty(),
        api_key_masked: mask_api_key(&stored.api_key),
        configured: stored.is_configured(),
    }
}

fn safe_file_stem(title: Option<&str>, fallback: &str) -> String {
    let mut output = String::new();
    let mut pending_separator = false;
    for character in title.unwrap_or("").trim().chars() {
        if character.is_alphanumeric() || matches!(character, '-' | '_' | '.') {
            if pending_separator && !output.is_empty() {
                output.push('_');
            }
            pending_separator = false;
            output.push(character);
        } else if !output.is_empty() {
            pending_separator = true;
        }
    }
    let trimmed = output.trim_matches(|character| matches!(character, '_' | '.' | '-'));
    let truncated: String = trimmed.chars().take(80).collect();
    let trimmed = truncated.trim_matches(|character| matches!(character, '_' | '.' | '-'));
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}
