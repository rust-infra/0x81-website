//! Podcast caption translation cache and generation.

use std::sync::Arc;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{
    llm::Client,
    repository::{PodcastTranslationRow, Store},
};

use super::{
    AppError,
    guards::{check_len, count_chars, strip_code_fences},
    i18n::{Message, MessageKey},
    limiter::RateLimiter,
    model::{
        PodcastTranslation, PodcastTranslationsRequest, PodcastTranslationsResponse, PodcastTurn,
    },
    settings::LlmSettingsService,
};

const MAX_PODCAST_TURNS: usize = 200;
const MAX_PODCAST_TURN_CHARS: usize = 1_200;
const MAX_PODCAST_EPISODE_CHARS: usize = 20_000;
const MAX_PODCAST_TOKENS: u32 = 8_000;
const PODCAST_EPISODE_PER_MINUTE: u32 = 6;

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

pub struct PodcastService {
    settings: Arc<LlmSettingsService>,
    client: Client,
    store: Arc<dyn Store>,
    limiter: RateLimiter,
}

impl PodcastService {
    pub fn new(settings: Arc<LlmSettingsService>, client: Client, store: Arc<dyn Store>) -> Self {
        Self {
            settings,
            client,
            store,
            limiter: RateLimiter::default(),
        }
    }

    pub async fn stored(
        &self,
        request: &PodcastTranslationsRequest,
    ) -> Result<PodcastTranslationsResponse, AppError> {
        let (episode_id, source_hash) = validate_key(request)?;
        let rows = self
            .store
            .podcast_translations_get(&episode_id, &source_hash)
            .await
            .map_err(AppError::internal)?;
        Ok(PodcastTranslationsResponse {
            episode_id,
            source_hash,
            translations: to_model(rows),
            cached: true,
        })
    }

    pub async fn generate(
        &self,
        user_id: &str,
        request: &PodcastTranslationsRequest,
    ) -> Result<PodcastTranslationsResponse, AppError> {
        let (episode_id, source_hash) = validate_key(request)?;
        let turns = validate_turns(request)?;
        let stored = self
            .store
            .podcast_translations_get(&episode_id, &source_hash)
            .await
            .map_err(AppError::internal)?;
        if complete(&stored, turns.len()) {
            return Ok(PodcastTranslationsResponse {
                episode_id,
                source_hash,
                translations: to_model(stored),
                cached: true,
            });
        }
        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        if !self.limiter.allow(user_id, PODCAST_EPISODE_PER_MINUTE) {
            return Err(AppError::too_many_requests(
                MessageKey::PodcastRateLimited,
                "podcast_translate_rate_limited",
                Vec::<(String, String)>::new(),
            ));
        }
        let translated = self
            .translate_episode(&settings, &request.title, &turns)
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
            .map_err(AppError::internal)?;
        Ok(PodcastTranslationsResponse {
            episode_id,
            source_hash,
            translations: to_model(rows),
            cached: false,
        })
    }

    async fn translate_episode(
        &self,
        settings: &crate::llm::Settings,
        title: &str,
        turns: &[PodcastTurn],
    ) -> Result<Vec<String>, AppError> {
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
        let raw = self
            .client
            .chat_json(
                settings,
                PODCAST_CAPTION_SYSTEM_PROMPT,
                &user_message,
                MAX_PODCAST_TOKENS,
            )
            .await
            .map_err(|_| AppError::unavailable(MessageKey::TranslateUnavailable))?;
        parse_episode_translations(&raw, turns.len())
            .map_err(|_| AppError::unavailable(MessageKey::TranslateUnavailable))
    }
}

fn validate_key(request: &PodcastTranslationsRequest) -> Result<(String, String), AppError> {
    let episode_id = request.episode_id.trim().to_owned();
    if episode_id.is_empty() {
        return Err(AppError::bad_request(Message::required("episode_id")));
    }
    check_len("episode_id", &episode_id, 128).map_err(AppError::bad_request)?;
    let source_hash = request.source_hash.trim().to_owned();
    if source_hash.is_empty() {
        return Err(AppError::bad_request(Message::required("source_hash")));
    }
    if source_hash.len() != 64
        || !source_hash
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
    {
        return Err(AppError::bad_request(MessageKey::SourceHashInvalid));
    }
    Ok((episode_id, source_hash))
}

fn validate_turns(request: &PodcastTranslationsRequest) -> Result<Vec<PodcastTurn>, AppError> {
    if request.turns.is_empty() {
        return Err(AppError::bad_request(Message::must_not_be_empty("turns")));
    }
    if request.turns.len() > MAX_PODCAST_TURNS {
        return Err(AppError::bad_request(Message::max_items(
            "turns",
            MAX_PODCAST_TURNS,
        )));
    }
    let mut out = Vec::with_capacity(request.turns.len());
    let mut total = 0usize;
    for (index, turn) in request.turns.iter().enumerate() {
        let text = turn.text.trim();
        if text.is_empty() {
            return Err(AppError::bad_request(Message::required(format!(
                "turns[{index}].text"
            ))));
        }
        check_len(
            &format!("turns[{index}].text"),
            text,
            MAX_PODCAST_TURN_CHARS,
        )
        .map_err(AppError::bad_request)?;
        total += count_chars(text);
        if total > MAX_PODCAST_EPISODE_CHARS {
            return Err(AppError::bad_request(Message::too_long(
                "episode",
                MAX_PODCAST_EPISODE_CHARS,
            )));
        }
        out.push(PodcastTurn {
            speaker: turn.speaker.trim().to_owned(),
            text: text.to_owned(),
        });
    }
    Ok(out)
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

pub fn source_hash(lines: &[String]) -> String {
    let mut digest = Sha256::new();
    for line in lines {
        digest.update(line.trim().as_bytes());
        digest.update([0u8]);
    }
    hex::encode(digest.finalize())
}
