//! 语音识别（STT）服务：服务端代理阿里云百炼（DashScope）OpenAI 兼容接口。
//!
//! 客户端只上传录音字节；密钥保存在管理端设置（`admin_settings.stt`），
//! App 各端不需要各自申请/配置 key。当前只支持 `aliyun`，按扩展预留 provider 字段。
//!
//! 端点：`POST {base_url}/chat/completions`，`model = qwen3-asr-flash`，
//! `input_audio.data` 使用 Base64 Data URI。

use std::sync::Arc;

use base64::Engine as _;
use serde::Deserialize;
use serde_json::json;

use crate::middleware::error::AppError;
use crate::models::{
    mask_api_key, SttSettingsPublic, SttSettingsStored, TranscribeResponse,
    UpdateSttSettingsRequest, STT_PROVIDER_ALIYUN,
};
use crate::repositories::Repository;

pub const STT_SETTING_KEY: &str = "stt";
/// 单次录音上传上限（约 60 秒 m4a/opus 足够，留足余量）。
pub const MAX_STT_BYTES: usize = 8 * 1024 * 1024;
const ALIYUN_ASR_LANGUAGE_EN: &str = "en";

#[derive(Clone)]
pub struct SttService {
    repository: Arc<dyn Repository>,
}

impl SttService {
    pub fn new(repository: Arc<dyn Repository>) -> Self {
        Self { repository }
    }

    async fn load_stored(&self) -> Result<SttSettingsStored, AppError> {
        if let Some(raw) = self
            .repository
            .admin_get_setting(STT_SETTING_KEY)
            .await?
        {
            if let Ok(mut stored) = serde_json::from_str::<SttSettingsStored>(&raw) {
                fill_from_env_if_empty(&mut stored);
                return Ok(stored);
            }
        }
        let mut stored = SttSettingsStored::default();
        fill_from_env_if_empty(&mut stored);
        Ok(stored)
    }

    pub async fn get_settings(&self) -> Result<SttSettingsPublic, AppError> {
        let stored = self.load_stored().await?;
        Ok(to_public(&stored))
    }

    pub async fn update_settings(
        &self,
        req: UpdateSttSettingsRequest,
    ) -> Result<SttSettingsPublic, AppError> {
        let mut stored = self.load_stored().await?;
        if let Some(enabled) = req.enabled {
            stored.enabled = enabled;
        }
        if let Some(provider) = req.provider {
            let provider = provider.trim().to_lowercase();
            if !provider.is_empty() {
                if provider != STT_PROVIDER_ALIYUN {
                    return Err(AppError::BadRequest(format!(
                        "unsupported stt provider: {provider} (expected {STT_PROVIDER_ALIYUN})"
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
        if req.clear_api_key {
            stored.api_key.clear();
        } else if let Some(api_key) = req.api_key {
            let api_key = api_key.trim();
            if !api_key.is_empty() {
                stored.api_key = api_key.to_string();
            }
        }
        let value = serde_json::to_string(&stored)
            .map_err(|e| AppError::Internal(format!("serialize stt settings: {e}")))?;
        self.repository
            .admin_put_setting(STT_SETTING_KEY, &value)
            .await?;
        Ok(to_public(&stored))
    }

    /// 服务端是否已配置且启用 STT（供 `/api/coach/quota` 暴露给客户端）。
    pub async fn is_available(&self) -> bool {
        match self.load_stored().await {
            Ok(stored) => stored.is_available(),
            Err(_) => false,
        }
    }

    /// 转写一段录音。`language` 为 BCP-47 风格语言码（如 `en-US`），
    /// 只映射到已知的 ASR 语言取值；未知/空则不指定。
    pub async fn transcribe(
        &self,
        bytes: &[u8],
        mime_type: &str,
        language: Option<&str>,
    ) -> Result<TranscribeResponse, AppError> {
        if bytes.is_empty() {
            return Err(AppError::BadRequest("audio is required".into()));
        }
        if bytes.len() > MAX_STT_BYTES {
            return Err(AppError::BadRequest(format!(
                "audio is too large (max {} bytes)",
                MAX_STT_BYTES
            )));
        }
        let stored = self.load_stored().await?;
        if !stored.is_configured() {
            return Err(AppError::ServiceUnavailable(
                "Speech recognition is not configured".into(),
            ));
        }
        if !stored.is_enabled() {
            return Err(AppError::ServiceUnavailable(
                "Speech recognition is disabled".into(),
            ));
        }
        if stored.effective_provider() != STT_PROVIDER_ALIYUN {
            return Err(AppError::ServiceUnavailable(
                "Speech recognition provider is not supported".into(),
            ));
        }

        let model = stored.effective_model().to_string();
        let base = stored.effective_base_url().trim_end_matches('/').to_string();
        let url = format!("{base}/chat/completions");
        let data_uri = data_uri(bytes, mime_type);
        let asr_language = aliyun_asr_language(language);

        let mut asr_options = serde_json::Map::new();
        if let Some(lang) = asr_language {
            asr_options.insert("language".into(), json!(lang));
        }

        let body = json!({
            "model": model,
            "messages": [{
                "role": "user",
                "content": [{
                    "type": "input_audio",
                    "input_audio": { "data": data_uri }
                }]
            }],
            "asr_options": asr_options,
            "stream": false,
        });

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(90))
            .build()
            .map_err(|e| AppError::Internal(format!("stt http client: {e}")))?;
        let res = client
            .post(&url)
            .bearer_auth(stored.api_key.trim())
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::ServiceUnavailable(format!("Speech recognition failed: {e}")))?;
        let status = res.status();
        let raw = res
            .text()
            .await
            .map_err(|e| AppError::ServiceUnavailable(format!("Speech recognition read failed: {e}")))?;
        if !status.is_success() {
            let detail: String = raw.chars().take(300).collect();
            return Err(AppError::ServiceUnavailable(format!(
                "Speech recognition error ({status}): {detail}"
            )));
        }
        let parsed: AliyunAsrResponse = serde_json::from_str(&raw)
            .map_err(|e| AppError::ServiceUnavailable(format!("Speech recognition response invalid: {e}")))?;
        let text = parsed
            .choices
            .into_iter()
            .filter_map(|choice| choice.message.content)
            .collect::<Vec<_>>()
            .join("")
            .trim()
            .to_string();
        if text.is_empty() {
            return Err(AppError::Unprocessable {
                reason: "stt_empty_transcript",
                message: "Speech recognition returned no text".into(),
            });
        }
        Ok(TranscribeResponse {
            text,
            provider: stored.effective_provider().to_string(),
            model,
        })
    }
}

#[derive(Debug, Deserialize)]
struct AliyunAsrResponse {
    #[serde(default)]
    choices: Vec<AliyunAsrChoice>,
}

#[derive(Debug, Deserialize)]
struct AliyunAsrChoice {
    message: AliyunAsrMessage,
}

#[derive(Debug, Deserialize)]
struct AliyunAsrMessage {
    #[serde(default)]
    content: Option<String>,
}

fn data_uri(bytes: &[u8], mime_type: &str) -> String {
    let mime = mime_type.trim();
    let mime = if mime.is_empty() {
        "audio/mp4"
    } else {
        mime
    };
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{encoded}")
}

/// 映射到 qwen3-asr-flash 的 `asr_options.language` 取值。
///
/// 阿里云只接受单语种代码；对英文变体统一 `en`，中文统一 `zh`，其余留空让模型自动判断。
pub fn aliyun_asr_language(language: Option<&str>) -> Option<&'static str> {
    let code = language?.trim().to_ascii_lowercase();
    if code.is_empty() {
        return None;
    }
    if code.starts_with("en") {
        return Some(ALIYUN_ASR_LANGUAGE_EN);
    }
    if code.starts_with("zh") {
        return Some("zh");
    }
    None
}

fn fill_from_env_if_empty(stored: &mut SttSettingsStored) {
    if stored.provider.trim().is_empty() {
        stored.provider = std::env::var("MOYAN_STT_PROVIDER")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| STT_PROVIDER_ALIYUN.to_string());
    }
    if stored.api_key.trim().is_empty() {
        for key in ["MOYAN_STT_API_KEY", "DASHSCOPE_API_KEY"] {
            if let Ok(v) = std::env::var(key) {
                if !v.trim().is_empty() {
                    stored.api_key = v.trim().to_string();
                    break;
                }
            }
        }
    }
    if stored.base_url.trim().is_empty() {
        if let Ok(v) = std::env::var("MOYAN_STT_BASE_URL") {
            if !v.trim().is_empty() {
                stored.base_url = v.trim().to_string();
            }
        }
    }
    if stored.model.trim().is_empty() {
        if let Ok(v) = std::env::var("MOYAN_STT_MODEL") {
            if !v.trim().is_empty() {
                stored.model = v.trim().to_string();
            }
        }
    }
}

fn to_public(stored: &SttSettingsStored) -> SttSettingsPublic {
    SttSettingsPublic {
        provider: stored.effective_provider().to_string(),
        enabled: stored.is_enabled(),
        model: stored.effective_model().to_string(),
        base_url: stored.effective_base_url().to_string(),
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
        assert_eq!(aliyun_asr_language(Some("en-US")), Some("en"));
        assert_eq!(aliyun_asr_language(Some("en_GB")), Some("en"));
        assert_eq!(aliyun_asr_language(Some("zh-CN")), Some("zh"));
        assert_eq!(aliyun_asr_language(Some("ja-JP")), None);
        assert_eq!(aliyun_asr_language(None), None);
        assert_eq!(aliyun_asr_language(Some("")), None);
    }

    #[test]
    fn builds_data_uri() {
        assert_eq!(data_uri(b"hi", ""), "data:audio/mp4;base64,aGk=");
        assert_eq!(data_uri(b"hi", "audio/m4a"), "data:audio/m4a;base64,aGk=");
    }
}
