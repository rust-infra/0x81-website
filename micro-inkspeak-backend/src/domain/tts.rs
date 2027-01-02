//! 语音合成（TTS）服务：支持阿里云百炼（DashScope）Qwen3-TTS 与 Edge Read Aloud。
//!
//! 客户端只发送文本；密钥保存在管理端设置（`admin_settings.tts`），
//! App 各端不需要各自配置 key。`aliyun` 走 HTTP，`edge` 走 WebSocket。
//!
//! 端点：`POST {base_url}/services/aigc/multimodal-generation/generation`，
//! `model = qwen3-tts-flash`，响应里的 `output.audio.url` 指向一段临时 WAV，
//! 服务端下载后把音频字节回给客户端（避免客户端直连 OSS 与 URL 过期问题）。
//! Edge 输出 `audio-24khz-48kbitrate-mono-mp3`，直接回 MP3 字节。

use std::sync::Arc;
use std::sync::Once;
use std::time::Duration;

use base64::Engine as _;
use serde::Deserialize;
use serde_json::json;

use super::edge_drm;
use crate::dao::Repository;
use crate::dao::{
    TTS_EDGE_DEFAULT_VOICE, TTS_PROVIDER_ALIYUN, TTS_PROVIDER_EDGE, TtsSettingsPublic,
    TtsSettingsStored, UpdateTtsSettingsRequest, mask_api_key,
};
use crate::domain::app_error::AppError;

pub const TTS_SETTING_KEY: &str = "tts";
/// 单次合成文本上限（字幕/陪练回复通常远小于这个长度）。
pub const MAX_TTS_CHARS: usize = 4_000;
/// 回给客户端的音频上限（约 200 秒 24kHz 单声道 WAV）。
pub const MAX_TTS_AUDIO_BYTES: usize = 12 * 1024 * 1024;
/// Edge Read Aloud 输出格式（24kHz / 48kbps 单声道 MP3）。
const EDGE_AUDIO_FORMAT: &str = "audio-24khz-48kbitrate-mono-mp3";
/// Edge 单次 SSML 请求的文本上限（转义后的 UTF-8 字节数，与 edge-tts 一致）。
const EDGE_MAX_TEXT_BYTES: usize = 4096;
const EDGE_TIMEOUT: Duration = Duration::from_secs(30);
const EDGE_GEC_VERSION: &str = "2-155.0.4283.45";
const EDGE_ORIGIN: &str = "chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold";
const EDGE_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36 Edg/155.0.0.0";
static RUSTLS_PROVIDER: Once = Once::new();

#[derive(Clone)]
pub struct TtsService {
    repository: Arc<dyn Repository>,
}

/// 一次合成的音频结果。
pub struct TtsAudio {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

impl TtsService {
    pub fn new(repository: Arc<dyn Repository>) -> Self {
        Self { repository }
    }

    async fn load_stored(&self) -> Result<TtsSettingsStored, AppError> {
        if let Some(raw) = self.repository.admin_get_setting(TTS_SETTING_KEY).await?
            && let Ok(mut stored) = serde_json::from_str::<TtsSettingsStored>(&raw)
        {
            fill_from_env_if_empty(&mut stored);
            return Ok(stored);
        }
        let mut stored = TtsSettingsStored::default();
        fill_from_env_if_empty(&mut stored);
        Ok(stored)
    }

    pub async fn get_settings(&self) -> Result<TtsSettingsPublic, AppError> {
        let stored = self.load_stored().await?;
        Ok(to_public(&stored))
    }

    pub async fn update_settings(
        &self,
        req: UpdateTtsSettingsRequest,
    ) -> Result<TtsSettingsPublic, AppError> {
        let mut stored = self.load_stored().await?;
        if let Some(enabled) = req.enabled {
            stored.enabled = enabled;
        }
        if let Some(provider) = req.provider {
            let provider = provider.trim().to_lowercase();
            if !provider.is_empty() {
                if provider != TTS_PROVIDER_ALIYUN && provider != TTS_PROVIDER_EDGE {
                    return Err(AppError::BadRequest(format!(
                        "unsupported tts provider: {provider} (expected {TTS_PROVIDER_ALIYUN} or {TTS_PROVIDER_EDGE})"
                    )));
                }
                if provider != stored.effective_provider() {
                    let current_voice = stored.voice.trim();
                    let keep_voice = match provider.as_str() {
                        TTS_PROVIDER_EDGE => current_voice.ends_with("Neural"),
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
            .map_err(|e| AppError::Internal(format!("serialize tts settings: {e}")))?;
        self.repository
            .admin_put_setting(TTS_SETTING_KEY, &value)
            .await?;
        Ok(to_public(&stored))
    }

    /// 服务端是否已配置且启用 TTS（供 `/api/coach/quota` 暴露给客户端）。
    pub async fn is_available(&self) -> bool {
        match self.load_stored().await {
            Ok(stored) => stored.is_available(),
            Err(_) => false,
        }
    }

    /// 合成一段文本为音频字节。`language` 为 BCP-47 风格语言码（如 `en-US`），
    /// `voice` 缺省使用管理端配置的默认音色；`provider` 缺省使用管理端配置。
    pub async fn synthesize(
        &self,
        text: &str,
        language: Option<&str>,
        voice: Option<&str>,
        provider: Option<&str>,
        rate: Option<i32>,
    ) -> Result<TtsAudio, AppError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(AppError::BadRequest("text is required".into()));
        }
        if text.chars().count() > MAX_TTS_CHARS {
            return Err(AppError::BadRequest(format!(
                "text is too long (max {MAX_TTS_CHARS} characters)"
            )));
        }
        let stored = self.load_stored().await?;
        let requested_provider = provider
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_ascii_lowercase);
        if !stored.is_enabled_for(requested_provider.as_deref()) {
            return Err(AppError::ServiceUnavailable(
                "Speech synthesis is disabled".into(),
            ));
        }
        let provider = requested_provider
            .as_deref()
            .unwrap_or_else(|| stored.effective_provider());
        match provider {
            TTS_PROVIDER_EDGE => {
                let voice = voice
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| stored.effective_voice());
                let voice = if voice.ends_with("Neural") {
                    voice
                } else {
                    TTS_EDGE_DEFAULT_VOICE
                };
                tokio::time::timeout(
                    Duration::from_secs(60),
                    synthesize_edge(text, voice, rate.unwrap_or(0).clamp(-50, 50)),
                )
                .await
                .map_err(|_| AppError::ServiceUnavailable("Speech synthesis timed out".into()))?
            }
            TTS_PROVIDER_ALIYUN => {
                if stored.api_key.trim().is_empty() {
                    return Err(AppError::ServiceUnavailable(
                        "Speech synthesis is not configured".into(),
                    ));
                }
                synthesize_aliyun(&stored, text, language, voice).await
            }
            other => Err(AppError::ServiceUnavailable(format!(
                "Speech synthesis provider is not supported: {other}"
            ))),
        }
    }
}

async fn synthesize_aliyun(
    stored: &TtsSettingsStored,
    text: &str,
    language: Option<&str>,
    voice: Option<&str>,
) -> Result<TtsAudio, AppError> {
    let model = stored.effective_model().to_string();
    let base = stored
        .effective_base_url()
        .trim_end_matches('/')
        .to_string();
    let url = format!("{base}/services/aigc/multimodal-generation/generation");
    let voice = voice
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| stored.effective_voice());
    let mut input = serde_json::Map::new();
    input.insert("text".into(), json!(text));
    input.insert("voice".into(), json!(voice));
    if let Some(language_type) = aliyun_tts_language(language) {
        input.insert("language_type".into(), json!(language_type));
    }
    let body = json!({
        "model": model,
        "input": input,
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| AppError::Internal(format!("tts http client: {e}")))?;
    let res = client
        .post(&url)
        .bearer_auth(stored.api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::ServiceUnavailable(format!("Speech synthesis failed: {e}")))?;
    let status = res.status();
    let raw = res
        .text()
        .await
        .map_err(|e| AppError::ServiceUnavailable(format!("Speech synthesis read failed: {e}")))?;
    if !status.is_success() {
        let detail: String = raw.chars().take(300).collect();
        return Err(AppError::ServiceUnavailable(format!(
            "Speech synthesis error ({status}): {detail}"
        )));
    }
    let parsed: DashscopeResponse = serde_json::from_str(&raw).map_err(|e| {
        AppError::ServiceUnavailable(format!("Speech synthesis response invalid: {e}"))
    })?;
    let audio = parsed
        .output
        .and_then(|output| output.audio)
        .ok_or_else(|| AppError::ServiceUnavailable("Speech synthesis returned no audio".into()))?;

    if let Some(data) = audio.data.filter(|d| !d.trim().is_empty()) {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data.trim())
            .map_err(|e| {
                AppError::ServiceUnavailable(format!("Speech synthesis audio decode failed: {e}"))
            })?;
        return finish_audio(bytes, "audio/wav");
    }
    let audio_url = audio.url.filter(|u| !u.trim().is_empty()).ok_or_else(|| {
        AppError::ServiceUnavailable("Speech synthesis returned no audio url".into())
    })?;
    let download = client.get(&audio_url).send().await.map_err(|e| {
        AppError::ServiceUnavailable(format!("Speech synthesis download failed: {e}"))
    })?;
    let status = download.status();
    if !status.is_success() {
        return Err(AppError::ServiceUnavailable(format!(
            "Speech synthesis download error ({status})"
        )));
    }
    let content_type = download
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
        .unwrap_or_else(|| "audio/wav".to_string());
    let bytes = download
        .bytes()
        .await
        .map_err(|e| {
            AppError::ServiceUnavailable(format!("Speech synthesis download read failed: {e}"))
        })?
        .to_vec();
    finish_audio(bytes, &content_type)
}

/// 通过 Edge Read Aloud WebSocket 直接合成（不依赖 Python sidecar）。
async fn synthesize_edge(text: &str, voice: &str, rate: i32) -> Result<TtsAudio, AppError> {
    RUSTLS_PROVIDER.call_once(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    let voice_name = edge_voice_name(voice);
    let chunks = edge_text_chunks(text);
    if chunks.is_empty() {
        return Err(AppError::BadRequest("text is empty".into()));
    }
    let mut audio_bytes = Vec::new();
    for chunk in chunks {
        let mut last_error = String::new();
        let mut chunk_audio = None;
        for attempt in 0..2 {
            match synthesize_edge_chunk(&chunk, &voice_name, rate).await {
                Ok(bytes) => {
                    chunk_audio = Some(bytes);
                    break;
                }
                Err(err) => {
                    last_error = err;
                    if attempt == 0 {
                        tracing::warn!(error = %last_error, "edge tts failed, retrying");
                    }
                }
            }
        }
        let bytes = chunk_audio.ok_or_else(|| {
            AppError::ServiceUnavailable(format!("Speech synthesis failed: {last_error}"))
        })?;
        audio_bytes.extend_from_slice(&bytes);
        if audio_bytes.len() > MAX_TTS_AUDIO_BYTES {
            return Err(AppError::ServiceUnavailable(format!(
                "Speech synthesis audio is too large (max {MAX_TTS_AUDIO_BYTES} bytes)"
            )));
        }
    }
    finish_audio(audio_bytes, "audio/mpeg")
}

async fn synthesize_edge_chunk(
    escaped_text: &str,
    voice_name: &str,
    rate: i32,
) -> Result<Vec<u8>, String> {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::tungstenite::http::header;

    let url = format!(
        "wss://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1?TrustedClientToken={}&ConnectionId={}&Sec-MS-GEC={}&Sec-MS-GEC-Version={EDGE_GEC_VERSION}",
        edge_drm::TRUSTED_CLIENT_TOKEN,
        uuid::Uuid::new_v4().simple(),
        edge_drm::generate_sec_ms_gec(),
    );
    let mut request = url
        .into_client_request()
        .map_err(|err| format!("invalid edge url: {err}"))?;
    {
        let headers = request.headers_mut();
        headers.insert(
            header::PRAGMA,
            "no-cache".parse().map_err(|err| format!("{err}"))?,
        );
        headers.insert(
            header::CACHE_CONTROL,
            "no-cache".parse().map_err(|err| format!("{err}"))?,
        );
        headers.insert(
            header::USER_AGENT,
            EDGE_USER_AGENT.parse().map_err(|err| format!("{err}"))?,
        );
        headers.insert(
            header::ORIGIN,
            EDGE_ORIGIN.parse().map_err(|err| format!("{err}"))?,
        );
        let muid = uuid::Uuid::new_v4().simple().to_string().to_uppercase();
        headers.insert(
            header::COOKIE,
            format!("muid={muid};")
                .parse()
                .map_err(|err| format!("{err}"))?,
        );
    }

    let (mut websocket, _) =
        tokio::time::timeout(EDGE_TIMEOUT, tokio_tungstenite::connect_async(request))
            .await
            .map_err(|_| "connect timed out".to_string())?
            .map_err(|err| format!("connect failed: {err}"))?;

    let timestamp = chrono::Utc::now()
        .format("%a %b %d %Y %H:%M:%S GMT+0000 (Coordinated Universal Time)")
        .to_string();
    let config_message = format!(
        "X-Timestamp:{timestamp}\r\nContent-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n{{\"context\":{{\"synthesis\":{{\"audio\":{{\"metadataoptions\":{{\"sentenceBoundaryEnabled\":\"false\",\"wordBoundaryEnabled\":\"false\"}},\"outputFormat\":\"{EDGE_AUDIO_FORMAT}\"}}}}}}}}\r\n"
    );
    websocket
        .send(Message::Text(config_message.into()))
        .await
        .map_err(|err| format!("send config failed: {err}"))?;

    let ssml = format!(
        "<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='en-US'><voice name='{voice_name}'><prosody pitch='+0Hz' rate='{rate:+}%' volume='+0%'>{escaped_text}</prosody></voice></speak>"
    );
    let ssml_message = format!(
        "X-RequestId:{}\r\nContent-Type:application/ssml+xml\r\nX-Timestamp:{timestamp}Z\r\nPath:ssml\r\n\r\n{ssml}",
        uuid::Uuid::new_v4().simple()
    );
    websocket
        .send(Message::Text(ssml_message.into()))
        .await
        .map_err(|err| format!("send ssml failed: {err}"))?;

    let mut audio = Vec::new();
    let mut turn_ended = false;
    loop {
        let message = tokio::time::timeout(EDGE_TIMEOUT, websocket.next())
            .await
            .map_err(|_| "synthesis timed out".to_string())?
            .ok_or_else(|| "connection closed before turn.end".to_string())?
            .map_err(|err| format!("receive failed: {err}"))?;
        match message {
            Message::Text(text) => {
                if text.as_str().contains("Path:turn.end") {
                    turn_ended = true;
                    break;
                }
            }
            Message::Binary(bytes) => {
                if bytes.len() < 2 {
                    return Err("binary message missing header length".into());
                }
                let header_len = u16::from_be_bytes([bytes[0], bytes[1]]) as usize;
                if header_len + 2 > bytes.len() {
                    return Err("binary message header length out of range".into());
                }
                let headers = String::from_utf8_lossy(&bytes[2..2 + header_len]);
                if headers.contains("Path:audio") && bytes.len() > 2 + header_len {
                    audio.extend_from_slice(&bytes[2 + header_len..]);
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    if !turn_ended {
        return Err("connection closed before turn.end".into());
    }
    if audio.is_empty() {
        return Err("edge tts returned empty audio".into());
    }
    Ok(audio)
}

/// `en-US-AriaNeural` → `Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)`。
/// 已经是完整名称时原样返回；无法解析时也原样传给服务端。
fn edge_voice_name(voice: &str) -> String {
    let voice = voice.trim();
    if voice.starts_with("Microsoft Server Speech Text to Speech Voice (") {
        let safe = voice
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '(' | ')' | ',' | '-'));
        if safe {
            return voice.to_string();
        }
        return TTS_EDGE_DEFAULT_VOICE.to_string();
    }
    if !voice.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return TTS_EDGE_DEFAULT_VOICE.to_string();
    }
    let parts: Vec<&str> = voice.split('-').collect();
    if parts.len() >= 3 {
        let region_idx = parts
            .iter()
            .position(|part| part.len() >= 2 && part.chars().all(|c| c.is_ascii_uppercase()));
        if let Some(region_idx) = region_idx
            && region_idx > 0
            && region_idx + 1 < parts.len()
        {
            let language = parts[..region_idx].join("-");
            let region = parts[region_idx..parts.len() - 1].join("-");
            let name = parts[parts.len() - 1];
            if name.ends_with("Neural") {
                return format!(
                    "Microsoft Server Speech Text to Speech Voice ({language}-{region}, {name})"
                );
            }
        }
    }
    TTS_EDGE_DEFAULT_VOICE.to_string()
}

/// 清理 XML 不接受的控制字符，并按转义后的字节数切块（每块 ≤ 4096 字节）。
/// 返回的块已经完成 XML 转义，可直接交给 SSML 模板。
fn edge_text_chunks(text: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut current_len = 0usize;
    for ch in text.chars() {
        let ch = match ch {
            '\u{0}'..='\u{8}' | '\u{0b}' | '\u{0c}' | '\u{0e}'..='\u{1f}' => ' ',
            _ => ch,
        };
        let escaped_len = match ch {
            '&' => 5,
            '<' | '>' => 4,
            _ => ch.len_utf8(),
        };
        if current_len + escaped_len > EDGE_MAX_TEXT_BYTES && !current.is_empty() {
            chunks.push(std::mem::take(&mut current));
            current_len = 0;
        }
        match ch {
            '&' => current.push_str("&amp;"),
            '<' => current.push_str("&lt;"),
            '>' => current.push_str("&gt;"),
            _ => current.push(ch),
        }
        current_len += escaped_len;
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn finish_audio(bytes: Vec<u8>, content_type: &str) -> Result<TtsAudio, AppError> {
    if bytes.is_empty() {
        return Err(AppError::ServiceUnavailable(
            "Speech synthesis returned empty audio".into(),
        ));
    }
    if bytes.len() > MAX_TTS_AUDIO_BYTES {
        return Err(AppError::ServiceUnavailable(format!(
            "Speech synthesis audio is too large (max {MAX_TTS_AUDIO_BYTES} bytes)"
        )));
    }
    let content_type = content_type.trim();
    Ok(TtsAudio {
        bytes,
        content_type: if content_type.is_empty() {
            "audio/wav".to_string()
        } else {
            content_type.to_string()
        },
    })
}

#[derive(Debug, Deserialize)]
struct DashscopeResponse {
    #[serde(default)]
    #[allow(dead_code)]
    code: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    message: Option<String>,
    #[serde(default)]
    output: Option<DashscopeOutput>,
}

#[derive(Debug, Deserialize)]
struct DashscopeOutput {
    #[serde(default)]
    audio: Option<DashscopeAudio>,
}

#[derive(Debug, Deserialize)]
struct DashscopeAudio {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    data: Option<String>,
}

/// 映射到 Qwen3-TTS 的 `input.language_type` 取值；未知/空则不指定，
/// 由模型自动识别。
pub fn aliyun_tts_language(language: Option<&str>) -> Option<&'static str> {
    let code = language?.trim().to_ascii_lowercase();
    if code.is_empty() {
        return None;
    }
    if code.starts_with("en") {
        return Some("English");
    }
    if code.starts_with("zh") {
        return Some("Chinese");
    }
    if code.starts_with("ja") {
        return Some("Japanese");
    }
    if code.starts_with("ko") {
        return Some("Korean");
    }
    if code.starts_with("fr") {
        return Some("French");
    }
    if code.starts_with("de") {
        return Some("German");
    }
    if code.starts_with("es") {
        return Some("Spanish");
    }
    if code.starts_with("it") {
        return Some("Italian");
    }
    if code.starts_with("pt") {
        return Some("Portuguese");
    }
    if code.starts_with("ru") {
        return Some("Russian");
    }
    None
}

fn fill_from_env_if_empty(stored: &mut TtsSettingsStored) {
    if stored.provider.trim().is_empty() {
        stored.provider = std::env::var("MOYAN_TTS_PROVIDER")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| TTS_PROVIDER_ALIYUN.to_string());
    }
    if stored.api_key.trim().is_empty() {
        for key in ["MOYAN_TTS_API_KEY", "DASHSCOPE_API_KEY"] {
            if let Ok(v) = std::env::var(key)
                && !v.trim().is_empty()
            {
                stored.api_key = v.trim().to_string();
                break;
            }
        }
    }
    if stored.base_url.trim().is_empty()
        && let Ok(v) = std::env::var("MOYAN_TTS_BASE_URL")
        && !v.trim().is_empty()
    {
        stored.base_url = v.trim().to_string();
    }
    if stored.model.trim().is_empty()
        && let Ok(v) = std::env::var("MOYAN_TTS_MODEL")
        && !v.trim().is_empty()
    {
        stored.model = v.trim().to_string();
    }
    if stored.voice.trim().is_empty()
        && let Ok(v) = std::env::var("MOYAN_TTS_VOICE")
        && !v.trim().is_empty()
    {
        stored.voice = v.trim().to_string();
    }
}

fn to_public(stored: &TtsSettingsStored) -> TtsSettingsPublic {
    TtsSettingsPublic {
        provider: stored.effective_provider().to_string(),
        enabled: stored.is_enabled(),
        model: stored.effective_model().to_string(),
        base_url: stored.effective_base_url().to_string(),
        voice: stored.effective_voice().to_string(),
        api_key_set: !stored.api_key.trim().is_empty(),
        api_key_masked: mask_api_key(&stored.api_key),
        configured: stored.is_configured(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_language_variants() {
        assert_eq!(aliyun_tts_language(Some("en-US")), Some("English"));
        assert_eq!(aliyun_tts_language(Some("en_GB")), Some("English"));
        assert_eq!(aliyun_tts_language(Some("zh-CN")), Some("Chinese"));
        assert_eq!(aliyun_tts_language(Some("ja-JP")), Some("Japanese"));
        assert_eq!(aliyun_tts_language(None), None);
        assert_eq!(aliyun_tts_language(Some("xx-YY")), None);
    }

    #[test]
    fn builds_edge_voice_names() {
        assert_eq!(
            edge_voice_name("en-US-AriaNeural"),
            "Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)"
        );
        assert_eq!(
            edge_voice_name("zh-CN-liaoning-XiaobeiNeural"),
            "Microsoft Server Speech Text to Speech Voice (zh-CN-liaoning, XiaobeiNeural)"
        );
        assert_eq!(
            edge_voice_name("iu-Latn-CA-TaqqiqNeural"),
            "Microsoft Server Speech Text to Speech Voice (iu-Latn-CA, TaqqiqNeural)"
        );
        let full = "Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)";
        assert_eq!(edge_voice_name(full), full);
        assert_eq!(
            edge_voice_name("en-US-AriaNeural'><script>Neural"),
            TTS_EDGE_DEFAULT_VOICE
        );
    }

    #[test]
    fn escapes_and_chunks_edge_text() {
        let chunks = edge_text_chunks("Tom & Jerry <3\u{000b}");
        assert_eq!(chunks, vec!["Tom &amp; Jerry &lt;3 "]);
        let long = "中".repeat(EDGE_MAX_TEXT_BYTES);
        let chunks = edge_text_chunks(&long);
        assert!(chunks.len() > 1);
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.len() <= EDGE_MAX_TEXT_BYTES)
        );
        assert_eq!(chunks.concat(), long);
    }

    /// 真实调用 Edge WebSocket，需要网络；默认忽略，手动运行：
    /// `cargo test edge_synthesize_live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "requires network access to speech.platform.bing.com"]
    async fn edge_synthesize_live() {
        let audio = synthesize_edge(
            "Hello, this is a Rust Edge TTS test.",
            "en-US-AriaNeural",
            0,
        )
        .await
        .expect("edge synthesis failed");
        assert_eq!(audio.content_type, "audio/mpeg");
        assert!(
            audio.bytes.len() > 1000,
            "audio too small: {}",
            audio.bytes.len()
        );
        println!("edge audio bytes: {}", audio.bytes.len());

        let zh = synthesize_edge("你好，这是 Edge TTS 测试。", "zh-CN-XiaoxiaoNeural", -10)
            .await
            .expect("edge chinese synthesis failed");
        assert_eq!(zh.content_type, "audio/mpeg");
        assert!(
            zh.bytes.len() > 1000,
            "zh audio too small: {}",
            zh.bytes.len()
        );
        println!("edge zh audio bytes: {}", zh.bytes.len());
    }
}
