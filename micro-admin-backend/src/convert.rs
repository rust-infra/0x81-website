//! Conversions from domain models to generated proto response messages.

use crate::{
    domain::{
        AdminUserDetail, Card, CardExample, CollectJob, CollectJobListItem, ConfigEntry, Deck,
        DraftCard, ImportErrorItem, ImportResult, LlmSettingsPublic, PodcastConfig,
        RehearseSettingsPublic, SttSettingsPublic, TtsSettingsPublic, User,
        YoutubeCaptionsResponse,
    },
    generated::admin::v1 as pb,
};

impl From<Deck> for pb::Deck {
    fn from(value: Deck) -> Self {
        Self {
            id: value.id,
            owner_user_id: value.owner_user_id,
            source_key: value.source_key,
            name: value.name,
            description: value.description,
            color: value.color,
            version: value.version,
            sort_order: value.sort_order,
            is_active: value.is_active,
            card_count: value.card_count.max(0) as u64,
            created_at: value.created_at.to_rfc3339(),
            updated_at: value.updated_at.to_rfc3339(),
        }
    }
}

impl From<CardExample> for pb::CardExample {
    fn from(value: CardExample) -> Self {
        Self {
            id: value.id,
            sentence_en: value.sentence_en,
            translation_zh: value.translation_zh,
        }
    }
}

impl From<crate::domain::CardExampleInput> for pb::CardExampleInput {
    fn from(value: crate::domain::CardExampleInput) -> Self {
        Self {
            id: value.id,
            sentence_en: value.sentence_en,
            translation_zh: value.translation_zh,
        }
    }
}

impl From<Card> for pb::Card {
    fn from(value: Card) -> Self {
        Self {
            id: value.id,
            deck_id: value.deck_id,
            front: value.front,
            back: value.back,
            pronunciation: value.pronunciation,
            tags: value.tags,
            examples: value.examples.into_iter().map(Into::into).collect(),
            created_at: value.created_at.to_rfc3339(),
            updated_at: value.updated_at.to_rfc3339(),
        }
    }
}

impl From<ImportErrorItem> for pb::ImportErrorItem {
    fn from(value: ImportErrorItem) -> Self {
        Self {
            sheet: value.sheet,
            row: value.row,
            field: value.field,
            message: value.message,
        }
    }
}

impl From<ImportResult> for pb::ImportResult {
    fn from(value: ImportResult) -> Self {
        Self {
            created_decks: value.created_decks,
            updated_decks: value.updated_decks,
            created_cards: value.created_cards,
            updated_cards: value.updated_cards,
        }
    }
}

impl From<User> for pb::AdminUser {
    fn from(value: User) -> Self {
        Self {
            id: value.id,
            email: value.email,
            name: value.name,
            provider: value.provider,
            status: value.status,
            role: value.role,
            created_at: value.created_at.to_rfc3339(),
            last_login_at: value.last_login_at.map(|value| value.to_rfc3339()),
            last_sync_at: value.last_sync_at.map(|value| value.to_rfc3339()),
        }
    }
}

impl From<AdminUserDetail> for pb::GetUserResponse {
    fn from(value: AdminUserDetail) -> Self {
        Self {
            user: Some(value.user.into()),
            deck_summaries: value
                .deck_summaries
                .into_iter()
                .map(|summary| pb::AdminDeckSummary {
                    id: summary.id,
                    name: summary.name,
                    card_count: summary.card_count.max(0) as u64,
                    is_system: summary.is_system,
                })
                .collect(),
            sync_summary: Some(pb::AdminSyncSummary {
                last_sync_at: value
                    .sync_summary
                    .last_sync_at
                    .map(|value| value.to_rfc3339()),
                recent_sync_count: value.sync_summary.recent_sync_count.max(0) as u64,
            }),
            result: None,
        }
    }
}

impl From<LlmSettingsPublic> for pb::LlmSettings {
    fn from(value: LlmSettingsPublic) -> Self {
        Self {
            base_url: value.base_url,
            model: value.model,
            temperature: value.temperature,
            api_key_set: value.api_key_set,
            api_key_masked: value.api_key_masked,
        }
    }
}

impl From<SttSettingsPublic> for pb::SttSettings {
    fn from(value: SttSettingsPublic) -> Self {
        Self {
            provider: value.provider,
            enabled: value.enabled,
            model: value.model,
            base_url: value.base_url,
            api_key_set: value.api_key_set,
            api_key_masked: value.api_key_masked,
            configured: value.configured,
        }
    }
}

impl From<TtsSettingsPublic> for pb::TtsSettings {
    fn from(value: TtsSettingsPublic) -> Self {
        Self {
            provider: value.provider,
            enabled: value.enabled,
            model: value.model,
            base_url: value.base_url,
            voice: value.voice,
            api_key_set: value.api_key_set,
            api_key_masked: value.api_key_masked,
            configured: value.configured,
        }
    }
}

impl From<PodcastConfig> for pb::PodcastConfig {
    fn from(value: PodcastConfig) -> Self {
        Self {
            app_enabled: value.app_enabled,
            web_enabled: value.web_enabled,
            youtube_api_key: value.youtube_api_key,
        }
    }
}

impl From<RehearseSettingsPublic> for pb::RehearseSettings {
    fn from(value: RehearseSettingsPublic) -> Self {
        Self {
            daily_turn_limit: value.daily_turn_limit,
            enabled: value.enabled,
            base_url: value.base_url,
            model: value.model,
            temperature: value.temperature,
            api_key_set: value.api_key_set,
            api_key_masked: value.api_key_masked,
        }
    }
}

impl From<ConfigEntry> for pb::ConfigEntry {
    fn from(value: ConfigEntry) -> Self {
        Self {
            key: value.key,
            value_json: serde_json::to_string(&value.value).unwrap_or_else(|_| "null".to_string()),
            updated_at: value.updated_at.to_rfc3339(),
        }
    }
}

impl From<DraftCard> for pb::DraftCard {
    fn from(value: DraftCard) -> Self {
        Self {
            front: value.front,
            back: value.back,
            pronunciation: value.pronunciation,
            tags: value.tags,
            examples: value.examples.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<CollectJobListItem> for pb::CollectJobListItem {
    fn from(value: CollectJobListItem) -> Self {
        Self {
            id: value.id,
            url: value.url,
            proxy: value.proxy,
            status: value.status,
            step: value.step,
            error: value.error,
            video_id: value.video_id,
            title: value.title,
            language: value.language,
            source_url: value.source_url,
            draft_card_count: value.draft_card_count as u64,
            truncated: value.truncated,
            cancel_requested: value.cancel_requested,
            created_at: value.created_at,
            updated_at: value.updated_at,
            started_at: value.started_at,
            finished_at: value.finished_at,
            llm_started_at: value.llm_started_at,
            llm_chunk_done: value.llm_chunk_done,
            llm_chunk_total: value.llm_chunk_total,
        }
    }
}

impl From<CollectJob> for pb::CollectJob {
    fn from(value: CollectJob) -> Self {
        let item = CollectJobListItem::from(&value);
        Self {
            item: Some(item.into()),
            caption_text: value.caption_text,
            draft_cards: value.draft_cards.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<YoutubeCaptionsResponse> for pb::FetchCaptionsResponse {
    fn from(value: YoutubeCaptionsResponse) -> Self {
        Self {
            video_id: value.video_id,
            title: value.title,
            duration_sec: value.duration_sec,
            channel: value.channel,
            thumbnail: value.thumbnail,
            language: value.language,
            caption_text: value.caption_text,
            source_url: value.source_url,
            result: None,
        }
    }
}
