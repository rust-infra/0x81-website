//! OpenAI-compatible chat completions client ported from `internal/llm`.

use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::i18n::{Message, MessageKey};

pub const DEFAULT_TEMPERATURE: f32 = 0.3;
pub const MIN_TEMPERATURE: f32 = 0.0;
pub const MAX_TEMPERATURE: f32 = 2.0;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_DETAIL_CHARS: usize = 300;
pub const MAX_IMAGES: usize = 5;
pub const MAX_IMAGE_BYTES: usize = 1024 * 1024;
pub const MAX_TOTAL_IMAGE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ImagePart {
    pub media_type: String,
    pub data_base64: String,
}

pub fn validate_images(images: &[ImagePart]) -> Result<(), Message> {
    if images.is_empty() {
        return Err(Message::new(MessageKey::ImageRequired));
    }
    if images.len() > MAX_IMAGES {
        return Err(Message::new(MessageKey::ImageTooMany).arg("max", MAX_IMAGES));
    }
    let mut total = 0usize;
    for image in images {
        if !image.media_type.starts_with("image/") {
            return Err(Message::new(MessageKey::ImageMediaType));
        }
        let decoded = STANDARD
            .decode(&image.data_base64)
            .map_err(|_| Message::new(MessageKey::ImageInvalidBase64))?;
        if decoded.len() > MAX_IMAGE_BYTES {
            return Err(Message::new(MessageKey::ImageTooLarge));
        }
        total += decoded.len();
    }
    if total > MAX_TOTAL_IMAGE_BYTES {
        return Err(Message::new(MessageKey::ImagesTotalTooLarge));
    }
    Ok(())
}

pub fn vision_unsupported_hint(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    let mentions_image =
        lower.contains("image") || lower.contains("vision") || lower.contains("multimodal");
    let mentions_rejection = lower.contains("not support")
        || lower.contains("unsupported")
        || lower.contains("invalid")
        || lower.contains("does not");
    mentions_image && mentions_rejection
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub temperature: f32,
}

impl Settings {
    pub fn configured(&self) -> bool {
        !self.base_url.trim().is_empty()
            && !self.api_key.trim().is_empty()
            && !self.model.trim().is_empty()
    }
}

#[derive(Debug, Clone)]
pub enum LlmError {
    NotConfigured,
    Upstream { status: u16, detail: String },
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConfigured => formatter.write_str("AI service is not configured"),
            Self::Upstream { status, detail } => {
                write!(formatter, "llm upstream error (status={status}): {detail}")
            }
        }
    }
}

impl std::error::Error for LlmError {}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(REQUEST_TIMEOUT)
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    pub async fn chat_json(
        &self,
        settings: &Settings,
        system: &str,
        user: &str,
        max_tokens: u32,
    ) -> Result<String, LlmError> {
        self.chat_completion(
            settings,
            system,
            serde_json::Value::String(user.to_owned()),
            max_tokens,
        )
        .await
    }

    pub async fn chat_json_with_images(
        &self,
        settings: &Settings,
        system: &str,
        user: &str,
        images: &[ImagePart],
        max_tokens: u32,
    ) -> Result<String, LlmError> {
        let mut parts = Vec::with_capacity(images.len() + 1);
        parts.push(serde_json::json!({ "type": "text", "text": user }));
        for image in images {
            parts.push(serde_json::json!({
                "type": "image_url",
                "image_url": {
                    "url": format!("data:{};base64,{}", image.media_type, image.data_base64),
                    "detail": "high"
                }
            }));
        }
        self.chat_completion(
            settings,
            system,
            serde_json::Value::Array(parts),
            max_tokens,
        )
        .await
    }

    pub async fn chat_completion(
        &self,
        settings: &Settings,
        system: &str,
        user_content: serde_json::Value,
        max_tokens: u32,
    ) -> Result<String, LlmError> {
        if !settings.configured() {
            return Err(LlmError::NotConfigured);
        }
        let request = ChatRequest {
            model: settings.model.clone(),
            messages: vec![
                ChatMessage {
                    role: "system".to_owned(),
                    content: serde_json::Value::String(system.to_owned()),
                },
                ChatMessage {
                    role: "user".to_owned(),
                    content: user_content,
                },
            ],
            temperature: settings.temperature,
            max_tokens: Some(max_tokens),
            response_format: Some(ResponseFormat {
                kind: "json_object".to_owned(),
            }),
            reasoning_effort: reasoning_effort(&settings.model),
        };
        let url = format!(
            "{}/chat/completions",
            settings.base_url.trim().trim_end_matches('/')
        );
        let mut builder = self
            .http
            .post(url)
            .header("Content-Type", "application/json")
            .header(
                "Authorization",
                format!("Bearer {}", settings.api_key.trim()),
            )
            .json(&request);
        for (name, value) in opencode_headers(&settings.base_url) {
            builder = builder.header(name, value);
        }
        let response = builder.send().await.map_err(|error| LlmError::Upstream {
            status: 0,
            detail: format!("request failed: {error}"),
        })?;
        let status = response.status().as_u16();
        let raw = response.text().await.map_err(|_| LlmError::Upstream {
            status,
            detail: "read body failed".to_owned(),
        })?;
        if !(200..300).contains(&status) {
            tracing::warn!(
                status,
                detail = %truncate(&raw, MAX_DETAIL_CHARS),
                "llm upstream rejected request"
            );
            return Err(LlmError::Upstream {
                status,
                detail: truncate(&raw, MAX_DETAIL_CHARS),
            });
        }
        let parsed: ChatResponse = serde_json::from_str(&raw).map_err(|_| LlmError::Upstream {
            status,
            detail: format!(
                "response parse failed: {}",
                truncate(&raw, MAX_DETAIL_CHARS)
            ),
        })?;
        let Some(choice) = parsed.choices.into_iter().next() else {
            return Err(LlmError::Upstream {
                status,
                detail: "response had no choices".to_owned(),
            });
        };
        Ok(choice.message.content.trim().to_owned())
    }
}

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: serde_json::Value,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat>,
    #[serde(skip_serializing_if = "String::is_empty")]
    reasoning_effort: String,
}

#[derive(Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessageResponse,
}

#[derive(Deserialize)]
struct ChatMessageResponse {
    content: String,
}

fn reasoning_effort(model: &str) -> String {
    if model.to_ascii_lowercase().contains("deepseek") {
        "none".to_owned()
    } else {
        String::new()
    }
}

fn opencode_headers(base_url: &str) -> Vec<(&'static str, String)> {
    if !base_url.to_ascii_lowercase().contains("opencode.ai") {
        return Vec::new();
    }
    vec![
        ("x-opencode-session", Uuid::new_v4().simple().to_string()),
        ("x-opencode-request", Uuid::new_v4().simple().to_string()),
        ("x-opencode-client", "rehearse-backend".to_owned()),
    ]
}

fn truncate(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}
