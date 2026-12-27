//! 语音合成（TTS）服务：服务端代理阿里云百炼（DashScope）Qwen3-TTS。
//!
//! 客户端只发送文本；密钥保存在管理端设置（`admin_settings.tts`），
//! App 各端不需要各自配置 key。当前只支持 `aliyun`，按扩展预留 provider 字段。
//!
//! 端点：`POST {base_url}/services/aigc/multimodal-generation/generation`，
//! `model = qwen3-tts-flash`，响应里的 `output.audio.url` 指向一段临时 WAV，
//! 服务端下载后把音频字节回给客户端（避免客户端直连 OSS 与 URL 过期问题）。

use std::sync::Arc;

use base64::Engine as _;
use serde::Deserialize;
use serde_json::json;

use crate::middleware::error::AppError;
use crate::models::{
    mask_api_key, TtsSettingsPublic, TtsSettingsStored, UpdateTtsSettingsRequest,
    TTS_PROVIDER_ALIYUN,
};
use crate::repositories::Repository;

pub const TTS_SETTING_KEY: &str = "tts";
/// 单次合成文本上限（字幕/陪练回复通常远小于这个长度）。
pub const MAX_TTS_CHARS: usize = 4_000;
/// 回给客户端的音频上限（约 200 秒 24kHz 单声道 WAV）。
pub const MAX_TTS_AUDIO_BYTES: usize = 12 * 1024 * 1024;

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
        if let Some(raw) = self.repository.admin_get_setting(TTS_SETTING_KEY).await? {
            if let Ok(mut stored) = serde_json::from_str::<TtsSettingsStored>(&raw) {
                fill_from_env_if_empty(&mut stored);
                return Ok(stored);
            }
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
        if let Some(provider) = req.provider {
            let provider = provider.trim().to_lowercase();
            if !provider.is_empty() {
                if provider != TTS_PROVIDER_ALIYUN {
                    return Err(AppError::BadRequest(format!(
                        "unsupported tts provider: {provider} (expected {TTS_PROVIDER_ALIYUN})"
                    )));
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

    /// 服务端是否已配置可用的 TTS（供 `/api/coach/quota` 暴露给客户端）。
    pub async fn is_configured(&self) -> bool {
        match self.load_stored().await {
            Ok(stored) => stored.is_configured(),
            Err(_) => false,
        }
    }

    /// 合成一段文本为音频字节。`language` 为 BCP-47 风格语言码（如 `en-US`），
    /// `voice` 缺省使用管理端配置的默认音色。
    pub async fn synthesize(
        &self,
        text: &str,
        language: Option<&str>,
        voice: Option<&str>,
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
        if !stored.is_configured() {
            return Err(AppError::ServiceUnavailable(
                "Speech synthesis is not configured".into(),
            ));
        }
        if stored.effective_provider() != TTS_PROVIDER_ALIYUN {
            return Err(AppError::ServiceUnavailable(
                "Speech synthesis provider is not supported".into(),
            ));
        }

        let model = stored.effective_model().to_string();
        let base = stored.effective_base_url().trim_end_matches('/').to_string();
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
            .timeout(std::time::Duration::from_secs(90))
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
        let parsed: DashscopeResponse = serde_json::from_str(&raw)
            .map_err(|e| AppError::ServiceUnavailable(format!("Speech synthesis response invalid: {e}")))?;
        let audio = parsed
            .output
            .and_then(|output| output.audio)
            .ok_or_else(|| AppError::ServiceUnavailable("Speech synthesis returned no audio".into()))?;

        if let Some(data) = audio.data.filter(|d| !d.trim().is_empty()) {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data.trim())
                .map_err(|e| AppError::ServiceUnavailable(format!("Speech synthesis audio decode failed: {e}")))?;
            return finish_audio(bytes, "audio/wav");
        }
        let audio_url = audio
            .url
            .filter(|u| !u.trim().is_empty())
            .ok_or_else(|| AppError::ServiceUnavailable("Speech synthesis returned no audio url".into()))?;
        let download = client
            .get(&audio_url)
            .send()
            .await
            .map_err(|e| AppError::ServiceUnavailable(format!("Speech synthesis download failed: {e}")))?;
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
            .map_err(|e| AppError::ServiceUnavailable(format!("Speech synthesis download read failed: {e}")))?
            .to_vec();
        finish_audio(bytes, &content_type)
    }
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
            if let Ok(v) = std::env::var(key) {
                if !v.trim().is_empty() {
                    stored.api_key = v.trim().to_string();
                    break;
                }
            }
        }
    }
    if stored.base_url.trim().is_empty() {
        if let Ok(v) = std::env::var("MOYAN_TTS_BASE_URL") {
            if !v.trim().is_empty() {
                stored.base_url = v.trim().to_string();
            }
        }
    }
    if stored.model.trim().is_empty() {
        if let Ok(v) = std::env::var("MOYAN_TTS_MODEL") {
            if !v.trim().is_empty() {
                stored.model = v.trim().to_string();
            }
        }
    }
    if stored.voice.trim().is_empty() {
        if let Ok(v) = std::env::var("MOYAN_TTS_VOICE") {
            if !v.trim().is_empty() {
                stored.voice = v.trim().to_string();
            }
        }
    }
}

fn to_public(stored: &TtsSettingsStored) -> TtsSettingsPublic {
    TtsSettingsPublic {
        provider: stored.effective_provider().to_string(),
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
}
