//! OpenAI-compatible LLM vocabulary extraction for the YouTube collect flow.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::Config,
    domain::{AppError, CardExampleInput, DraftCard, LlmSettingsStored, Message, MessageKey},
};

const CHUNK_CHARS: usize = 4_000;
const CHUNK_OVERLAP: usize = 200;

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    #[serde(default)]
    content: Option<MessageContent>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum MessageContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

#[derive(Debug, Deserialize)]
struct ContentPart {
    #[serde(default)]
    text: Option<String>,
}

impl ChatMessage {
    fn text(&self) -> Option<String> {
        match self.content.as_ref()? {
            MessageContent::Text(value) if !value.trim().is_empty() => Some(value.clone()),
            MessageContent::Parts(parts) => {
                let joined = parts
                    .iter()
                    .filter_map(|part| part.text.as_deref())
                    .collect::<Vec<_>>()
                    .join("");
                (!joined.trim().is_empty()).then_some(joined)
            }
            MessageContent::Text(_) => None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct LlmCard {
    front: String,
    back: String,
    #[serde(default)]
    pronunciation: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    examples: Vec<LlmExample>,
}

#[derive(Debug, Serialize, Deserialize)]
struct LlmExample {
    sentence_en: String,
    translation_zh: String,
}

#[derive(Debug, Deserialize)]
struct LlmPayload {
    cards: Vec<LlmCard>,
}

pub struct ExtractOutcome {
    pub draft_cards: Vec<DraftCard>,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub struct LlmService {
    config: Config,
}

impl LlmService {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub async fn extract_cards<F, Fut>(
        &self,
        settings: &LlmSettingsStored,
        video_id: &str,
        title: &str,
        caption_text: &str,
        proxy: Option<&str>,
        start_chunk: usize,
        initial_cards: &[DraftCard],
        mut on_progress: F,
    ) -> Result<ExtractOutcome, AppError>
    where
        F: FnMut(&[DraftCard], usize, usize) -> Fut,
        Fut: std::future::Future<Output = Result<(), AppError>>,
    {
        if settings.base_url.trim().is_empty()
            || settings.model.trim().is_empty()
            || settings.api_key.trim().is_empty()
        {
            return Err(AppError::bad_request(Message::new(
                MessageKey::LlmNotConfigured,
            )));
        }
        let chunks = caption_chunks(caption_text);
        if stub_enabled() {
            let cards = stub_cards(video_id);
            on_progress(&cards, 1, 1).await?;
            return Ok(ExtractOutcome {
                draft_cards: cards,
                truncated: false,
            });
        }

        let mut merged = initial_cards.to_vec();
        let mut seen: HashSet<String> = initial_cards
            .iter()
            .map(|card| normalize_front(&card.front))
            .filter(|value| !value.is_empty())
            .collect();
        let total_chunks = chunks.len();
        let mut chunk_errors = Vec::new();
        let effective_proxy = proxy.or(self.config.llm_proxy.as_deref());

        for (index, chunk) in chunks.iter().enumerate() {
            if index < start_chunk {
                continue;
            }
            match self
                .extract_one_chunk(
                    settings,
                    video_id,
                    title,
                    chunk,
                    index + 1,
                    total_chunks,
                    effective_proxy,
                )
                .await
            {
                Ok(batch) => {
                    for card in batch {
                        let key = normalize_front(&card.front);
                        if key.is_empty() || !seen.insert(key) {
                            continue;
                        }
                        merged.push(card);
                    }
                }
                Err(error) => {
                    let message = format!("chunk {}/{}: {}", index + 1, total_chunks, error);
                    tracing::warn!(error = %message, "collect LLM chunk failed; continuing");
                    chunk_errors.push(message);
                }
            }
            on_progress(&merged, index + 1, total_chunks).await?;
            if index + 1 < total_chunks {
                tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            }
        }
        if merged.is_empty() {
            let detail = if chunk_errors.is_empty() {
                "LLM produced no usable vocabulary cards".to_owned()
            } else {
                format!(
                    "LLM produced no usable vocabulary cards ({})",
                    chunk_errors
                        .join("; ")
                        .chars()
                        .take(500)
                        .collect::<String>()
                )
            };
            return Err(AppError::bad_request(
                Message::new(MessageKey::LlmEmptyCards).arg("detail", detail),
            ));
        }
        Ok(ExtractOutcome {
            draft_cards: merged,
            truncated: !chunk_errors.is_empty(),
        })
    }

    async fn extract_one_chunk(
        &self,
        settings: &LlmSettingsStored,
        video_id: &str,
        title: &str,
        caption: &str,
        chunk_index: usize,
        chunk_total: usize,
        proxy: Option<&str>,
    ) -> Result<Vec<DraftCard>, AppError> {
        let system = r#"You extract English vocabulary cards for Chinese learners from a YouTube transcript segment.
Return ONLY a valid JSON object:
{"cards":[{"front":"...","back":"...","pronunciation":"/ˈæp.əl/","tags":["..."],"examples":[{"sentence_en":"...","translation_zh":"..."}]}]}

Hard requirements:
- Extract EVERY word or short phrase worth learning in THIS segment. Do not artificially limit quantity; cover the segment thoroughly.
- Never invent words absent from the transcript.
- front: English word or short phrase (prefer mid/advanced content words, multi-word phrases, collocations).
- back: concise Chinese meaning.
- pronunciation: REQUIRED for every card. Use IPA in slashes, e.g. /ˈæp.əl/. Never leave null/empty.
- examples: at most 1 short example per card (one sentence_en + translation_zh), preferably adapted from the transcript.
- skip ultra-common function words (the, a, is, to, of, and, that, this, it, you, I).
- Keep JSON compact. no markdown fences."#;
        let user = format!(
            "Video id: {video_id}\nTitle: {title}\nSegment: {chunk_index}/{chunk_total}\nTranscript segment:\n{caption}"
        );
        let content = self.chat_completion(settings, system, &user, proxy).await?;
        parse_llm_cards(&content, video_id)
    }

    async fn chat_completion(
        &self,
        settings: &LlmSettingsStored,
        system: &str,
        user: &str,
        proxy: Option<&str>,
    ) -> Result<String, AppError> {
        let base = settings.base_url.trim_end_matches('/');
        let url = format!("{base}/chat/completions");
        let body = json!({
            "model": settings.model,
            "temperature": settings.temperature,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
        });
        let mut builder = reqwest::Client::builder().timeout(std::time::Duration::from_secs(300));
        if let Some(proxy) = proxy
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| crate::services::youtube::normalize_proxy(None))
        {
            let proxy = reqwest::Proxy::all(&proxy).map_err(|error| {
                AppError::bad_request(
                    Message::new(MessageKey::LlmRequestFailed)
                        .arg("detail", format!("invalid proxy: {error}")),
                )
            })?;
            builder = builder.proxy(proxy);
        }
        let client = builder
            .build()
            .map_err(|error| AppError::internal(format!("LLM HTTP client: {error}")))?;
        let session_id = Uuid::new_v4().simple().to_string();
        let request_id = Uuid::new_v4().simple().to_string();
        let mut request = client
            .post(&url)
            .bearer_auth(settings.api_key.trim())
            .json(&body);
        if settings
            .base_url
            .to_ascii_lowercase()
            .contains("opencode.ai")
        {
            request = request
                .header("x-opencode-session", &session_id)
                .header("x-opencode-request", &request_id)
                .header("x-opencode-client", "moyan-backend");
        }
        let response = request.send().await.map_err(|error| {
            AppError::unavailable(
                Message::new(MessageKey::LlmRequestFailed).arg("detail", error.to_string()),
            )
        })?;
        let status = response.status();
        let raw = response.text().await.map_err(|error| {
            AppError::unavailable(
                Message::new(MessageKey::LlmRequestFailed).arg("detail", error.to_string()),
            )
        })?;
        if !status.is_success() {
            return Err(AppError::unavailable(
                Message::new(MessageKey::LlmRequestFailed).arg(
                    "detail",
                    format!(
                        "HTTP {status}: {}",
                        raw.chars().take(300).collect::<String>()
                    ),
                ),
            ));
        }
        let parsed: ChatCompletionResponse = serde_json::from_str(&raw).map_err(|error| {
            AppError::unavailable(
                Message::new(MessageKey::LlmInvalidResponse).arg("detail", error.to_string()),
            )
        })?;
        let content = parsed
            .choices
            .first()
            .and_then(|choice| choice.message.text())
            .unwrap_or_default();
        if content.trim().is_empty() {
            return Err(AppError::unavailable(
                Message::new(MessageKey::LlmInvalidResponse).arg("detail", "empty content"),
            ));
        }
        Ok(content)
    }
}

fn caption_chunks(caption_text: &str) -> Vec<String> {
    let chars: Vec<char> = caption_text.chars().collect();
    if chars.is_empty() {
        return vec![String::new()];
    }
    if chars.len() <= CHUNK_CHARS {
        return vec![chars.into_iter().collect()];
    }
    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let end = (start + CHUNK_CHARS).min(chars.len());
        chunks.push(chars[start..end].iter().collect());
        if end >= chars.len() {
            break;
        }
        let next = end.saturating_sub(CHUNK_OVERLAP);
        start = if next <= start { end } else { next };
    }
    chunks
}

fn normalize_front(front: &str) -> String {
    front.trim().to_ascii_lowercase()
}

pub fn parse_llm_cards(content: &str, video_id: &str) -> Result<Vec<DraftCard>, AppError> {
    let cleaned = content
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let cards = if let Ok(payload) = serde_json::from_str::<LlmPayload>(cleaned) {
        payload.cards
    } else if let Ok(list) = serde_json::from_str::<Vec<LlmCard>>(cleaned) {
        list
    } else {
        return Err(AppError::unavailable(
            Message::new(MessageKey::LlmInvalidResponse)
                .arg("detail", "cards JSON could not be parsed"),
        ));
    };
    let mut output = Vec::new();
    for card in cards {
        let front = card.front.trim().to_string();
        let back = card.back.trim().to_string();
        if front.is_empty() || back.is_empty() {
            continue;
        }
        let mut tags = card.tags;
        for required in ["youtube", video_id] {
            if !tags.iter().any(|tag| tag == required) {
                tags.push(required.to_string());
            }
        }
        let examples = card
            .examples
            .into_iter()
            .filter_map(|example| {
                let sentence_en = example.sentence_en.trim().to_string();
                let translation_zh = example.translation_zh.trim().to_string();
                if sentence_en.is_empty() || translation_zh.is_empty() {
                    None
                } else {
                    Some(CardExampleInput {
                        id: None,
                        sentence_en,
                        translation_zh,
                    })
                }
            })
            .collect();
        output.push(DraftCard {
            front,
            back,
            pronunciation: card
                .pronunciation
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            tags,
            examples,
        });
    }
    if output.is_empty() {
        return Err(AppError::unavailable(Message::new(
            MessageKey::LlmEmptyCards,
        )));
    }
    Ok(output)
}

fn stub_enabled() -> bool {
    ["ADMIN_COLLECT_STUB", "MOYAN_COLLECT_STUB"]
        .iter()
        .any(|key| {
            matches!(
                std::env::var(key).as_deref(),
                Ok("1") | Ok("true") | Ok("TRUE")
            )
        })
}

fn stub_cards(video_id: &str) -> Vec<DraftCard> {
    [
        ("persistence", "坚持；毅力", "/pəˈsɪs.təns/"),
        ("resilience", "韧性；恢复力", "/rɪˈzɪl.i.əns/"),
        ("curiosity", "好奇心", "/ˌkjʊə.riˈɒs.ə.ti/"),
        ("consistency", "一致性；连贯", "/kənˈsɪs.tən.si/"),
    ]
    .into_iter()
    .map(|(front, back, pronunciation)| DraftCard {
        front: front.to_string(),
        back: back.to_string(),
        pronunciation: Some(pronunciation.to_string()),
        tags: vec!["youtube".to_string(), video_id.to_string()],
        examples: Vec::new(),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cards_and_adds_video_tags() {
        let cards = parse_llm_cards(
            r#"{"cards":[{"front":"resilience","back":"韧性","pronunciation":"/rɪˈzɪl.i.əns/","tags":[],"examples":[]}]}"#,
            "abc123",
        )
        .unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].tags, vec!["youtube", "abc123"]);
    }
}
