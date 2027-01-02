//! Domain models shared by the repositories and admin service layer.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const SYSTEM_OWNER_ID: &str = "system";
pub const MAX_DAILY_TURN_LIMIT: u32 = 100_000;
pub const CONFIG_KEY_MAX_LEN: usize = 128;
pub const CONFIG_VALUE_MAX_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CardExample {
    pub id: String,
    pub sentence_en: String,
    pub translation_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardExampleInput {
    pub id: Option<String>,
    pub sentence_en: String,
    pub translation_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    pub id: String,
    pub owner_user_id: String,
    pub source_key: Option<String>,
    pub name: String,
    pub description: String,
    pub color: Option<String>,
    pub version: i32,
    pub sort_order: i32,
    pub is_active: bool,
    pub card_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub deck_id: String,
    pub front: String,
    pub back: String,
    pub pronunciation: Option<String>,
    pub tags: Vec<String>,
    pub examples: Vec<CardExample>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminCreateDeckRequest {
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub source_key: Option<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct AdminUpdateDeckRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub color: Option<String>,
    pub source_key: Option<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct CreateCardRequest {
    pub front: String,
    pub back: String,
    pub pronunciation: Option<String>,
    pub tags: Option<Vec<String>>,
    pub examples: Option<Vec<CardExampleInput>>,
}

#[derive(Debug, Clone)]
pub struct UpdateCardRequest {
    pub front: Option<String>,
    pub back: Option<String>,
    pub pronunciation: Option<String>,
    pub tags: Option<Vec<String>>,
    pub examples: Option<Vec<CardExampleInput>>,
}

#[derive(Debug, Clone)]
pub struct PageQuery {
    pub q: Option<String>,
    pub page: u32,
    pub page_size: u32,
    pub status: Option<String>,
    pub role: Option<String>,
}

impl PageQuery {
    pub fn from_request(
        q: Option<String>,
        page: u32,
        page_size: u32,
        status: Option<String>,
        role: Option<String>,
    ) -> Self {
        Self {
            q,
            page: page.max(1),
            page_size: if page_size == 0 {
                20
            } else {
                page_size.min(100)
            },
            status,
            role,
        }
    }

    pub fn offset(&self) -> i64 {
        i64::from(self.page - 1) * i64::from(self.page_size)
    }
}

#[derive(Debug, Clone)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
    pub provider: String,
    pub status: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub last_sync_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct AdminDeckSummary {
    pub id: String,
    pub name: String,
    pub card_count: i64,
    pub is_system: bool,
}

#[derive(Debug, Clone)]
pub struct AdminSyncSummary {
    pub last_sync_at: Option<DateTime<Utc>>,
    pub recent_sync_count: i64,
}

#[derive(Debug, Clone)]
pub struct AdminUserDetail {
    pub user: User,
    pub deck_summaries: Vec<AdminDeckSummary>,
    pub sync_summary: AdminSyncSummary,
}

#[derive(Debug, Clone)]
pub struct PatchAdminUserRequest {
    pub status: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportErrorItem {
    pub sheet: String,
    pub row: u32,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportResult {
    pub created_decks: u32,
    pub updated_decks: u32,
    pub created_cards: u32,
    pub updated_cards: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    Merge,
    ReplaceDeck,
}

impl ImportMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "" | "merge" => Some(Self::Merge),
            "replace_deck" => Some(Self::ReplaceDeck),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AdminVocabularyImportDeck {
    pub name: String,
    pub description: String,
    pub color: Option<String>,
    pub source_key: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AdminVocabularyImportCard {
    pub deck_name: String,
    pub front: String,
    pub back: String,
    pub pronunciation: Option<String>,
    pub tags: Vec<String>,
    pub examples: Vec<CardExample>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmSettingsStored {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
}

fn default_temperature() -> f32 {
    0.3
}

impl Default for LlmSettingsStored {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            api_key: String::new(),
            model: String::new(),
            temperature: default_temperature(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LlmSettingsPublic {
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub api_key_set: bool,
    pub api_key_masked: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpdateLlmSettingsRequest {
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub clear_api_key: bool,
}

pub const STT_PROVIDER_ALIYUN: &str = "aliyun";
pub const STT_ALIYUN_DEFAULT_BASE_URL: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1";
pub const STT_ALIYUN_DEFAULT_MODEL: &str = "qwen3-asr-flash";

fn legacy_enabled_default() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SttSettingsStored {
    #[serde(default)]
    pub provider: String,
    #[serde(default = "legacy_enabled_default")]
    pub enabled: bool,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
}

impl Default for SttSettingsStored {
    fn default() -> Self {
        Self {
            provider: STT_PROVIDER_ALIYUN.to_string(),
            enabled: false,
            api_key: String::new(),
            base_url: String::new(),
            model: String::new(),
        }
    }
}

impl SttSettingsStored {
    pub fn effective_provider(&self) -> &str {
        let provider = self.provider.trim();
        if provider.is_empty() {
            STT_PROVIDER_ALIYUN
        } else {
            provider
        }
    }

    pub fn effective_base_url(&self) -> &str {
        let base = self.base_url.trim();
        if base.is_empty() {
            STT_ALIYUN_DEFAULT_BASE_URL
        } else {
            base
        }
    }

    pub fn effective_model(&self) -> &str {
        let model = self.model.trim();
        if model.is_empty() {
            STT_ALIYUN_DEFAULT_MODEL
        } else {
            model
        }
    }

    pub fn is_configured(&self) -> bool {
        self.effective_provider() == STT_PROVIDER_ALIYUN && !self.api_key.trim().is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct SttSettingsPublic {
    pub provider: String,
    pub enabled: bool,
    pub model: String,
    pub base_url: String,
    pub api_key_set: bool,
    pub api_key_masked: Option<String>,
    pub configured: bool,
}

#[derive(Debug, Clone)]
pub struct UpdateSttSettingsRequest {
    pub provider: Option<String>,
    pub enabled: Option<bool>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub clear_api_key: bool,
}

pub const TTS_PROVIDER_ALIYUN: &str = "aliyun";
pub const TTS_PROVIDER_EDGE: &str = "edge";
pub const TTS_ALIYUN_DEFAULT_BASE_URL: &str = "https://dashscope.aliyuncs.com/api/v1";
pub const TTS_ALIYUN_DEFAULT_MODEL: &str = "qwen3-tts-flash";
pub const TTS_ALIYUN_DEFAULT_VOICE: &str = "Cherry";
pub const TTS_EDGE_DEFAULT_VOICE: &str = "en-US-AriaNeural";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsSettingsStored {
    #[serde(default)]
    pub provider: String,
    #[serde(default = "legacy_enabled_default")]
    pub enabled: bool,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub voice: String,
}

impl Default for TtsSettingsStored {
    fn default() -> Self {
        Self {
            provider: TTS_PROVIDER_ALIYUN.to_string(),
            enabled: false,
            api_key: String::new(),
            base_url: String::new(),
            model: String::new(),
            voice: String::new(),
        }
    }
}

impl TtsSettingsStored {
    pub fn effective_provider(&self) -> &str {
        let provider = self.provider.trim();
        if provider.is_empty() {
            TTS_PROVIDER_ALIYUN
        } else {
            provider
        }
    }

    pub fn effective_base_url(&self) -> &str {
        let base = self.base_url.trim();
        if base.is_empty() {
            TTS_ALIYUN_DEFAULT_BASE_URL
        } else {
            base
        }
    }

    pub fn effective_model(&self) -> &str {
        let model = self.model.trim();
        if model.is_empty() {
            TTS_ALIYUN_DEFAULT_MODEL
        } else {
            model
        }
    }

    pub fn effective_voice(&self) -> &str {
        let voice = self.voice.trim();
        if !voice.is_empty() {
            return voice;
        }
        match self.effective_provider() {
            TTS_PROVIDER_EDGE => TTS_EDGE_DEFAULT_VOICE,
            _ => TTS_ALIYUN_DEFAULT_VOICE,
        }
    }

    pub fn is_configured(&self) -> bool {
        match self.effective_provider() {
            TTS_PROVIDER_EDGE => true,
            TTS_PROVIDER_ALIYUN => !self.api_key.trim().is_empty(),
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TtsSettingsPublic {
    pub provider: String,
    pub enabled: bool,
    pub model: String,
    pub base_url: String,
    pub voice: String,
    pub api_key_set: bool,
    pub api_key_masked: Option<String>,
    pub configured: bool,
}

#[derive(Debug, Clone)]
pub struct UpdateTtsSettingsRequest {
    pub provider: Option<String>,
    pub enabled: Option<bool>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub voice: Option<String>,
    pub clear_api_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastConfig {
    pub app_enabled: bool,
    pub web_enabled: bool,
    pub youtube_api_key: String,
}

#[derive(Debug, Clone)]
pub struct PodcastConfigUpdate {
    pub app_enabled: Option<bool>,
    pub web_enabled: Option<bool>,
    pub youtube_api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoachSettings {
    pub daily_turn_limit: u32,
    pub enabled: bool,
}

impl Default for CoachSettings {
    fn default() -> Self {
        Self {
            daily_turn_limit: 100,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RehearseSettingsStored {
    pub daily_turn_limit: u32,
    pub enabled: bool,
}

impl Default for RehearseSettingsStored {
    fn default() -> Self {
        Self {
            daily_turn_limit: 100,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RehearseSettingsPublic {
    pub daily_turn_limit: u32,
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub api_key_set: bool,
    pub api_key_masked: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpdateRehearseSettingsRequest {
    pub daily_turn_limit: Option<u32>,
    pub enabled: Option<bool>,
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub clear_api_key: bool,
}

#[derive(Debug, Clone)]
pub struct ConfigEntry {
    pub key: String,
    pub value: serde_json::Value,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftCard {
    pub front: String,
    pub back: String,
    #[serde(default)]
    pub pronunciation: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub examples: Vec<CardExampleInput>,
}

impl DraftCard {
    pub fn into_create_request(self) -> CreateCardRequest {
        CreateCardRequest {
            front: self.front,
            back: self.back,
            pronunciation: self.pronunciation,
            tags: if self.tags.is_empty() {
                None
            } else {
                Some(self.tags)
            },
            examples: if self.examples.is_empty() {
                None
            } else {
                Some(self.examples)
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeCaptionsResponse {
    pub video_id: String,
    pub title: String,
    pub duration_sec: Option<i64>,
    pub channel: Option<String>,
    pub thumbnail: Option<String>,
    pub language: String,
    pub caption_text: String,
    pub source_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct YoutubeExtractResponse {
    pub draft_cards: Vec<DraftCard>,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub enum CollectImportTarget {
    Create {
        name: String,
        description: Option<String>,
        source_key: Option<String>,
    },
    Merge {
        deck_id: String,
    },
}

#[derive(Debug, Clone)]
pub struct YoutubeImportRequest {
    pub target: CollectImportTarget,
    pub cards: Vec<DraftCard>,
}

#[derive(Debug, Clone, Serialize)]
pub struct YoutubeImportResponse {
    pub deck_id: String,
    pub created_cards: usize,
    pub skipped_cards: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CollectJobStatus {
    Queued,
    FetchingCaptions,
    Extracting,
    Ready,
    Failed,
    Paused,
}

impl CollectJobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::FetchingCaptions => "fetching_captions",
            Self::Extracting => "extracting",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::Paused => "paused",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "fetching_captions" => Some(Self::FetchingCaptions),
            "extracting" => Some(Self::Extracting),
            "ready" => Some(Self::Ready),
            "failed" => Some(Self::Failed),
            "paused" => Some(Self::Paused),
            _ => None,
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(
            self,
            Self::Queued | Self::FetchingCaptions | Self::Extracting
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectJob {
    pub id: String,
    pub url: String,
    pub proxy: Option<String>,
    pub status: String,
    pub step: String,
    pub error: Option<String>,
    pub video_id: Option<String>,
    pub title: Option<String>,
    pub language: Option<String>,
    pub source_url: Option<String>,
    pub caption_text: Option<String>,
    pub draft_cards: Vec<DraftCard>,
    pub truncated: bool,
    pub cancel_requested: bool,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    #[serde(default)]
    pub llm_started_at: Option<String>,
    #[serde(default)]
    pub llm_chunk_done: u32,
    #[serde(default)]
    pub llm_chunk_total: u32,
}

#[derive(Debug, Clone)]
pub struct CollectJobListItem {
    pub id: String,
    pub url: String,
    pub proxy: Option<String>,
    pub status: String,
    pub step: String,
    pub error: Option<String>,
    pub video_id: Option<String>,
    pub title: Option<String>,
    pub language: Option<String>,
    pub source_url: Option<String>,
    pub draft_card_count: usize,
    pub truncated: bool,
    pub cancel_requested: bool,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub llm_started_at: Option<String>,
    pub llm_chunk_done: u32,
    pub llm_chunk_total: u32,
}

impl From<&CollectJob> for CollectJobListItem {
    fn from(job: &CollectJob) -> Self {
        Self {
            id: job.id.clone(),
            url: job.url.clone(),
            proxy: job.proxy.clone(),
            status: job.status.clone(),
            step: job.step.clone(),
            error: job.error.clone(),
            video_id: job.video_id.clone(),
            title: job.title.clone(),
            language: job.language.clone(),
            source_url: job.source_url.clone(),
            draft_card_count: job.draft_cards.len(),
            truncated: job.truncated,
            cancel_requested: job.cancel_requested,
            created_at: job.created_at.clone(),
            updated_at: job.updated_at.clone(),
            started_at: job.started_at.clone(),
            finished_at: job.finished_at.clone(),
            llm_started_at: job.llm_started_at.clone(),
            llm_chunk_done: job.llm_chunk_done,
            llm_chunk_total: job.llm_chunk_total,
        }
    }
}

pub fn mask_api_key(key: &str) -> Option<String> {
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    if key.len() <= 8 {
        return Some("***".to_string());
    }
    let prefix: String = key.chars().take(3).collect();
    let suffix: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    Some(format!("{prefix}***{suffix}"))
}

pub fn validate_config_key(key: &str) -> Result<String, &'static str> {
    if key.is_empty() {
        return Err("empty");
    }
    if key.len() > CONFIG_KEY_MAX_LEN {
        return Err("too_long");
    }
    if !key
        .bytes()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'.' | b'_' | b'-' | b':'))
    {
        return Err("invalid");
    }
    Ok(key.to_string())
}
