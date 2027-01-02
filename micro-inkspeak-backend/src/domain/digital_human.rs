//! Digital-human clip proxy.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::ApiError;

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

    pub async fn create_clip(&self, request: ClipCreateRequest) -> Result<ClipStatus, ApiError> {
        let base = self.base_url()?;
        let text = request.text.trim();
        if text.is_empty() {
            return Err(ApiError::bad_request("text is required", "text 不能为空"));
        }
        if text.chars().count() > MAX_PODCAST_TEXT {
            return Err(ApiError::bad_request(
                format!("text must be at most {MAX_PODCAST_TEXT} characters"),
                format!("text 最多 {MAX_PODCAST_TEXT} 个字符"),
            ));
        }
        let voice = request.voice.unwrap_or_default();
        if voice.chars().count() > MAX_PODCAST_VOICE {
            return Err(ApiError::bad_request(
                format!("voice must be at most {MAX_PODCAST_VOICE} characters"),
                format!("voice 最多 {MAX_PODCAST_VOICE} 个字符"),
            ));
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
        let response = self
            .http
            .post(format!("{base}/v1/clips"))
            .json(&serde_json::Value::Object(payload))
            .send()
            .await
            .map_err(|_| {
                ApiError::unavailable(
                    "Digital human service is unavailable",
                    "数字人服务暂时不可用",
                )
            })?;
        if response.status().as_u16() >= 400 {
            return Err(map_upstream_status(response.status().as_u16()));
        }
        let mut clip: ClipStatus = response.json().await.map_err(|_| {
            ApiError::unavailable(
                "Digital human service returned invalid JSON",
                "数字人服务返回了无效数据",
            )
        })?;
        normalize_clip(&mut clip);
        Ok(clip)
    }

    pub async fn get_clip(&self, key: &str) -> Result<ClipStatus, ApiError> {
        let base = self.base_url()?;
        validate_clip_key(key)?;
        let response = self
            .http
            .get(format!("{base}/v1/clips/{key}"))
            .send()
            .await
            .map_err(|_| {
                ApiError::unavailable(
                    "Digital human service is unavailable",
                    "数字人服务暂时不可用",
                )
            })?;
        if response.status().as_u16() >= 400 {
            return Err(map_upstream_status(response.status().as_u16()));
        }
        let mut clip: ClipStatus = response.json().await.map_err(|_| {
            ApiError::unavailable(
                "Digital human service returned invalid JSON",
                "数字人服务返回了无效数据",
            )
        })?;
        normalize_clip(&mut clip);
        Ok(clip)
    }

    pub async fn video(&self, key: &str, range: Option<&str>) -> Result<ProxyResponse, ApiError> {
        let base = self.base_url()?;
        validate_clip_key(key)?;
        let mut request = self.http.get(format!("{base}/v1/clips/{key}/video"));
        if let Some(range) = range {
            request = request.header("Range", range);
        }
        let response = request.send().await.map_err(|_| {
            ApiError::unavailable(
                "Digital human service is unavailable",
                "数字人服务暂时不可用",
            )
        })?;
        let status = response.status().as_u16();
        if status == 404 {
            return Err(ApiError::not_found("Clip is not ready", "片段尚未准备好"));
        }
        if status != 200 && status != 206 {
            return Err(ApiError::unavailable(
                "Digital human service is unavailable",
                "数字人服务暂时不可用",
            ));
        }
        Ok(ProxyResponse {
            status,
            content_type: "video/mp4",
            accept_ranges: Some("bytes"),
            cache_control: "private, max-age=86400",
            content_length: header_string(response.headers(), "content-length"),
            content_range: header_string(response.headers(), "content-range"),
            body: response,
        })
    }

    pub async fn poster(&self) -> Result<ProxyResponse, ApiError> {
        let base = self.base_url()?;
        let response = self
            .http
            .get(format!("{base}/v1/poster"))
            .send()
            .await
            .map_err(|_| {
                ApiError::unavailable(
                    "Digital human service is unavailable",
                    "数字人服务暂时不可用",
                )
            })?;
        let status = response.status().as_u16();
        if status == 404 {
            return Err(ApiError::not_found("Poster not found", "未找到海报"));
        }
        if status != 200 {
            return Err(ApiError::unavailable(
                "Digital human service is unavailable",
                "数字人服务暂时不可用",
            ));
        }
        Ok(ProxyResponse {
            status: 200,
            content_type: "image/jpeg",
            accept_ranges: None,
            cache_control: "private, max-age=86400",
            content_length: header_string(response.headers(), "content-length"),
            content_range: None,
            body: response,
        })
    }

    fn base_url(&self) -> Result<&str, ApiError> {
        self.base_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.trim_end_matches('/'))
            .ok_or_else(|| {
                ApiError::unavailable("DIGITAL_HUMAN_URL is not configured", "数字人服务尚未配置")
            })
    }
}

fn validate_clip_key(key: &str) -> Result<(), ApiError> {
    if key.len() == 24
        && key
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
    {
        Ok(())
    } else {
        Err(ApiError::not_found("Clip not found", "未找到该片段"))
    }
}

fn normalize_clip(clip: &mut ClipStatus) {
    if clip.status == "ready" {
        clip.url = format!("/api/inkspeak/podcast/clips/{}/video", clip.key);
        if !clip.version.is_empty() {
            clip.url.push_str("?v=");
            clip.url.push_str(&urlencoding(&clip.version));
        }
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
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn header_string(headers: &reqwest::header::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned)
}

fn map_upstream_status(status: u16) -> ApiError {
    match status {
        400 => ApiError::bad_request("Invalid clip request", "片段请求参数错误"),
        404 => ApiError::not_found("Clip not found", "未找到该片段"),
        429 => ApiError::too_many_requests(
            "Digital human service is busy",
            "数字人服务繁忙，请稍后重试",
            "digital_human_rate_limited",
        ),
        _ => ApiError::unavailable(
            "Digital human service is unavailable",
            "数字人服务暂时不可用",
        ),
    }
}
