//! Course-podcast translation cache and generation.

use std::sync::Arc;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{
    dao::podcast::{PodcastStore, PodcastTranslationRow},
    domain::ApiError,
};

const MAX_PODCAST_TURNS: usize = 200;
const MAX_PODCAST_TURN_CHARS: usize = 1_200;
const MAX_PODCAST_EPISODE_CHARS: usize = 20_000;
const MAX_PODCAST_TOKENS: u32 = 8_000;

const PODCAST_CAPTION_SYSTEM_PROMPT: &str = r#"You translate an English business-English podcast episode into Simplified Chinese subtitles for Chinese learners.

You receive the ENTIRE episode dialogue in order. Translate each line into natural spoken Simplified Chinese.

Rules:
- Return JSON only, no markdown fences, exactly this shape:
  {"translations":[{"turn_index":0,"translation":"..."}]}
- Include every input turn_index exactly once. Never merge, split, skip or reorder lines.
- Translate with the whole conversation in view: keep names, roles and forms of address consistent across lines, and let each line read as a reply to the one before it.
- Keep job titles, product names, technical terms and acronyms that Chinese learners already know in English (for example API, Teams, KPI). Translate ordinary business English into Chinese.
- Preserve every number, time, date and quantity exactly as spoken.
- Do not add explanations, notes, stage directions or punctuation beyond the translation itself."#;

#[derive(Debug, Clone)]
pub struct PodcastTurn {
    pub speaker: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct PodcastTranslationsRequest {
    pub episode_id: String,
    pub source_hash: String,
    pub title: String,
    pub turns: Vec<PodcastTurn>,
}

#[derive(Debug, Clone)]
pub struct PodcastTranslation {
    pub turn_index: i32,
    pub speaker: String,
    pub source_text: String,
    pub translation: String,
}

#[derive(Debug, Clone)]
pub struct PodcastTranslationsResponse {
    pub episode_id: String,
    pub source_hash: String,
    pub translations: Vec<PodcastTranslation>,
    pub cached: bool,
}

#[derive(Clone)]
pub struct CoursePodcastService {
    store: Arc<dyn PodcastStore>,
    moyan: Arc<moyan_backend::services::Services>,
}

impl CoursePodcastService {
    pub fn new(
        store: Arc<dyn PodcastStore>,
        moyan: Arc<moyan_backend::services::Services>,
    ) -> Self {
        Self { store, moyan }
    }

    pub async fn stored(
        &self,
        request: &PodcastTranslationsRequest,
    ) -> Result<PodcastTranslationsResponse, ApiError> {
        let (episode_id, source_hash) = validate_key(request)?;
        let rows = self
            .store
            .podcast_translations_get(&episode_id, &source_hash)
            .await
            .map_err(ApiError::internal)?;
        Ok(PodcastTranslationsResponse {
            episode_id,
            source_hash,
            translations: to_model(rows),
            cached: true,
        })
    }

    pub async fn generate(
        &self,
        request: &PodcastTranslationsRequest,
    ) -> Result<PodcastTranslationsResponse, ApiError> {
        let (episode_id, source_hash) = validate_key(request)?;
        let turns = validate_turns(request)?;
        let stored = self
            .store
            .podcast_translations_get(&episode_id, &source_hash)
            .await
            .map_err(ApiError::internal)?;
        if complete(&stored, turns.len()) {
            return Ok(PodcastTranslationsResponse {
                episode_id,
                source_hash,
                translations: to_model(stored),
                cached: true,
            });
        }
        let settings = self.moyan.admin_collect.llm_settings().await?;
        moyan_backend::services::llm_client::ensure_configured(&settings)?;
        let proxy = std::env::var("MOYAN_LLM_PROXY").ok();
        let translated = self
            .translate_episode(&settings, &request.title, &turns, proxy.as_deref())
            .await?;
        let rows: Vec<PodcastTranslationRow> = turns
            .iter()
            .enumerate()
            .map(|(index, turn)| PodcastTranslationRow {
                turn_index: index as i32,
                source_hash: source_hash.clone(),
                speaker: turn.speaker.clone(),
                source_text: turn.text.clone(),
                translation: translated[index].clone(),
            })
            .collect();
        self.store
            .podcast_translations_put_replace(&episode_id, &rows)
            .await
            .map_err(ApiError::internal)?;
        Ok(PodcastTranslationsResponse {
            episode_id,
            source_hash,
            translations: to_model(rows),
            cached: false,
        })
    }

    async fn translate_episode(
        &self,
        settings: &moyan_backend::models::LlmSettingsStored,
        title: &str,
        turns: &[PodcastTurn],
        proxy: Option<&str>,
    ) -> Result<Vec<String>, ApiError> {
        let payload: Vec<serde_json::Value> = turns
            .iter()
            .enumerate()
            .map(|(index, turn)| {
                serde_json::json!({
                    "turn_index": index,
                    "speaker": turn.speaker,
                    "text": turn.text,
                })
            })
            .collect();
        let user_message = serde_json::json!({
            "episode_title": title,
            "turns": payload,
        })
        .to_string();
        let raw = moyan_backend::services::llm_client::chat_json(
            settings,
            PODCAST_CAPTION_SYSTEM_PROMPT,
            &user_message,
            proxy,
            Some(MAX_PODCAST_TOKENS),
        )
        .await
        .map_err(|_| {
            ApiError::unavailable(
                "Podcast translation is temporarily unavailable",
                "播客字幕翻译暂不可用",
            )
        })?;
        parse_episode_translations(&raw, turns.len()).map_err(|_| {
            ApiError::unavailable(
                "Podcast translation returned an invalid result",
                "播客字幕翻译结果无效",
            )
        })
    }
}

fn validate_key(request: &PodcastTranslationsRequest) -> Result<(String, String), ApiError> {
    let episode_id = request.episode_id.trim().to_owned();
    if episode_id.is_empty() {
        return Err(ApiError::bad_request(
            "episode_id is required",
            "episode_id 不能为空",
        ));
    }
    check_len("episode_id", &episode_id, 128)?;
    let source_hash = request.source_hash.trim().to_owned();
    if source_hash.is_empty() {
        return Err(ApiError::bad_request(
            "source_hash is required",
            "source_hash 不能为空",
        ));
    }
    if source_hash.len() != 64
        || !source_hash
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
    {
        return Err(ApiError::bad_request(
            "source_hash must be a lowercase SHA-256 hex digest",
            "source_hash 必须是 64 位小写 SHA-256 摘要",
        ));
    }
    Ok((episode_id, source_hash))
}

fn validate_turns(request: &PodcastTranslationsRequest) -> Result<Vec<PodcastTurn>, ApiError> {
    if request.turns.is_empty() {
        return Err(ApiError::bad_request(
            "turns must not be empty",
            "turns 不能为空",
        ));
    }
    if request.turns.len() > MAX_PODCAST_TURNS {
        return Err(ApiError::bad_request(
            format!("turns must have at most {MAX_PODCAST_TURNS} items"),
            format!("turns 最多 {MAX_PODCAST_TURNS} 条"),
        ));
    }
    let mut out = Vec::with_capacity(request.turns.len());
    let mut total = 0usize;
    for (index, turn) in request.turns.iter().enumerate() {
        let text = turn.text.trim();
        if text.is_empty() {
            return Err(ApiError::bad_request(
                format!("turns[{index}].text is required"),
                format!("turns[{index}].text 不能为空"),
            ));
        }
        check_len(
            &format!("turns[{index}].text"),
            text,
            MAX_PODCAST_TURN_CHARS,
        )?;
        total += text.chars().count();
        if total > MAX_PODCAST_EPISODE_CHARS {
            return Err(ApiError::bad_request(
                format!("episode must be at most {MAX_PODCAST_EPISODE_CHARS} characters"),
                format!("整集字幕最多 {MAX_PODCAST_EPISODE_CHARS} 个字符"),
            ));
        }
        out.push(PodcastTurn {
            speaker: turn.speaker.trim().to_owned(),
            text: text.to_owned(),
        });
    }
    Ok(out)
}

fn check_len(field: &str, value: &str, max: usize) -> Result<(), ApiError> {
    if value.chars().count() > max {
        return Err(ApiError::bad_request(
            format!("{field} must be at most {max} characters"),
            format!("{field} 最多 {max} 个字符"),
        ));
    }
    Ok(())
}

fn complete(rows: &[PodcastTranslationRow], want: usize) -> bool {
    if rows.len() != want {
        return false;
    }
    let mut seen = vec![false; want];
    for row in rows {
        if row.turn_index < 0 || row.turn_index as usize >= want {
            return false;
        }
        seen[row.turn_index as usize] = true;
    }
    seen.into_iter().all(|value| value)
}

fn to_model(rows: Vec<PodcastTranslationRow>) -> Vec<PodcastTranslation> {
    rows.into_iter()
        .map(|row| PodcastTranslation {
            turn_index: row.turn_index,
            speaker: row.speaker,
            source_text: row.source_text,
            translation: row.translation,
        })
        .collect()
}

#[derive(Deserialize)]
struct EpisodeTranslations {
    translations: Vec<EpisodeTranslation>,
}

#[derive(Deserialize)]
struct EpisodeTranslation {
    turn_index: Option<i32>,
    translation: String,
}

fn parse_episode_translations(raw: &str, want: usize) -> Result<Vec<String>, String> {
    let payload: EpisodeTranslations =
        serde_json::from_str(&strip_code_fences(raw)).map_err(|error| error.to_string())?;
    if payload.translations.len() != want {
        return Err(format!(
            "expected {want} translations, got {}",
            payload.translations.len()
        ));
    }
    let mut out = vec![String::new(); want];
    let mut seen = vec![false; want];
    for item in payload.translations {
        let index = item
            .turn_index
            .ok_or_else(|| "missing turn_index".to_owned())?;
        if index < 0 || index as usize >= want {
            return Err(format!("turn_index out of range: {index}"));
        }
        let index = index as usize;
        if seen[index] {
            return Err(format!("duplicate turn_index: {index}"));
        }
        let text = item.translation.trim();
        if text.is_empty() {
            return Err(format!("empty translation at {index}"));
        }
        seen[index] = true;
        out[index] = text.to_owned();
    }
    Ok(out)
}

fn strip_code_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_open = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed);
    without_open
        .strip_suffix("```")
        .unwrap_or(without_open)
        .trim()
        .to_owned()
}

#[allow(dead_code)]
pub fn source_hash(lines: &[String]) -> String {
    let mut digest = Sha256::new();
    for line in lines {
        digest.update(line.trim().as_bytes());
        digest.update([0u8]);
    }
    hex::encode(digest.finalize())
}
