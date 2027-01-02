//! Digital-human clip proxy ported from `internal/httpapi/podcast.go`.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::{
    AppError,
    i18n::{Message, MessageKey},
};

const MAX_PODCAST_TEXT: usize = 1_200;
const MAX_PODCAST_VOICE: usize = 64;
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ClipCreateRequest {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub enqueue: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClipStatus {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub status: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
    #[serde(
        default,
        rename = "queuePosition",
        skip_serializing_if = "Option::is_none"
    )]
    pub queue_position: Option<i32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
}

pub struct ProxyResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub accept_ranges: Option<&'static str>,
    pub cache_control: &'static str,
    pub content_length: Option<String>,
    pub content_range: Option<String>,
    pub body: reqwest::Response,
}

#[derive(Clone)]
pub struct DigitalHumanService {
    base_url: Option<String>,
    http: reqwest::Client,
}

impl DigitalHumanService {
    pub fn new(base_url: Option<String>) -> Self {
        Self {
            base_url,
            http: reqwest::Client::builder()
                .timeout(UPSTREAM_TIMEOUT)
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    pub fn configured(&self) -> bool {
        self.base_url
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    }

    pub async fn create_clip(&self, request: ClipCreateRequest) -> Result<ClipStatus, AppError> {
        let base = self.base_url()?;
        let text = request.text.trim();
        if text.is_empty() {
            return Err(AppError::bad_request(Message::required("text")));
        }
        if text.chars().count() > MAX_PODCAST_TEXT {
            return Err(AppError::bad_request(MessageKey::ClipTextTooLong));
        }
        let voice = request.voice.unwrap_or_default();
        if voice.chars().count() > MAX_PODCAST_VOICE {
            return Err(AppError::bad_request(MessageKey::ClipVoiceTooLong));
        }
        let mut payload = serde_json::Map::new();
        payload.insert(
            "text".to_owned(),
            serde_json::Value::String(text.to_owned()),
        );
        if !voice.is_empty() {
            payload.insert("voice".to_owned(), serde_json::Value::String(voice));
        }
        if let Some(enqueue) = request.enqueue {
            payload.insert("enqueue".to_owned(), serde_json::Value::Bool(enqueue));
        }
        let payload = serde_json::Value::Object(payload);
        let response = self
            .http
            .post(format!("{base}/v1/clips"))
            .json(&payload)
            .send()
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DigitalHumanUnavailable))?;
        let status = response.status().as_u16();
        if status >= 400 {
            return Err(map_upstream_status(status));
        }
        let mut clip: ClipStatus = response
            .json()
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DigitalHumanUnavailable))?;
        normalize_clip(&mut clip);
        Ok(clip)
    }

    pub async fn get_clip(&self, key: &str) -> Result<ClipStatus, AppError> {
        let base = self.base_url()?;
        validate_clip_key(key)?;
        let response = self
            .http
            .get(format!("{base}/v1/clips/{key}"))
            .send()
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DigitalHumanUnavailable))?;
        let status = response.status().as_u16();
        if status >= 400 {
            return Err(map_upstream_status(status));
        }
        let mut clip: ClipStatus = response
            .json()
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DigitalHumanUnavailable))?;
        normalize_clip(&mut clip);
        Ok(clip)
    }

    pub async fn video(&self, key: &str, range: Option<&str>) -> Result<ProxyResponse, AppError> {
        let base = self.base_url()?;
        validate_clip_key(key)?;
        let mut request = self.http.get(format!("{base}/v1/clips/{key}/video"));
        if let Some(range) = range {
            request = request.header("Range", range);
        }
        let response = request
            .send()
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DigitalHumanUnavailable))?;
        let status = response.status().as_u16();
        if status == 404 {
            return Err(AppError::not_found(MessageKey::ClipNotReady));
        }
        if status != 200 && status != 206 {
            return Err(AppError::unavailable(MessageKey::DigitalHumanUnavailable));
        }
        let content_length = header_string(response.headers(), "content-length");
        let content_range = header_string(response.headers(), "content-range");
        Ok(ProxyResponse {
            status,
            content_type: "video/mp4",
            accept_ranges: Some("bytes"),
            cache_control: "private, max-age=86400",
            content_length,
            content_range,
            body: response,
        })
    }

    pub async fn poster(&self) -> Result<ProxyResponse, AppError> {
        let base = self.base_url()?;
        let response = self
            .http
            .get(format!("{base}/v1/poster"))
            .send()
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DigitalHumanUnavailable))?;
        let status = response.status().as_u16();
        if status == 404 {
            return Err(AppError::not_found(MessageKey::PosterNotFound));
        }
        if status != 200 {
            return Err(AppError::unavailable(MessageKey::DigitalHumanUnavailable));
        }
        let content_length = header_string(response.headers(), "content-length");
        Ok(ProxyResponse {
            status: 200,
            content_type: "image/jpeg",
            accept_ranges: None,
            cache_control: "private, max-age=86400",
            content_length,
            content_range: None,
            body: response,
        })
    }

    fn base_url(&self) -> Result<&str, AppError> {
        self.base_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.trim_end_matches('/'))
            .ok_or_else(|| AppError::unavailable(MessageKey::DigitalHumanNotConfigured))
    }
}

fn validate_clip_key(key: &str) -> Result<(), AppError> {
    if key.len() == 24
        && key
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
    {
        Ok(())
    } else {
        Err(AppError::not_found(MessageKey::ClipNotFound))
    }
}

fn normalize_clip(clip: &mut ClipStatus) {
    if clip.status == "ready" {
        let mut url = format!("/api/rehearse/podcast/clips/{}/video", clip.key);
        if !clip.version.is_empty() {
            url.push_str("?v=");
            url.push_str(&urlencoding(&clip.version));
        }
        clip.url = url;
    } else {
        clip.url.clear();
    }
}

fn urlencoding(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

fn map_upstream_status(status: u16) -> AppError {
    match status {
        400 => AppError::bad_request(MessageKey::InvalidClipRequest),
        404 => AppError::not_found(MessageKey::ClipNotFound),
        _ => AppError::unavailable(MessageKey::DigitalHumanUnavailable),
    }
}

fn header_string(headers: &reqwest::header::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned)
}
