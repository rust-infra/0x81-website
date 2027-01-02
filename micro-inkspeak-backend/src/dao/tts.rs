//! 管理端「语音合成（TTS）」设置：支持阿里云百炼（DashScope）Qwen3-TTS 与 Edge TTS。
//!
//! 结构对齐 `dao/stt.rs`：DB 是权威来源，env 只补空字段；对外响应里的密钥永远掩码。

use serde::{Deserialize, Serialize};

#[cfg(test)]
use crate::dao::mask_api_key;

pub const TTS_PROVIDER_ALIYUN: &str = "aliyun";
pub const TTS_PROVIDER_EDGE: &str = "edge";
pub const TTS_ALIYUN_DEFAULT_BASE_URL: &str = "https://dashscope.aliyuncs.com/api/v1";
pub const TTS_ALIYUN_DEFAULT_MODEL: &str = "qwen3-tts-flash";
pub const TTS_ALIYUN_DEFAULT_VOICE: &str = "Cherry";
pub const TTS_EDGE_DEFAULT_VOICE: &str = "en-US-AriaNeural";

/// 旧版设置没有 `enabled` 字段；升级后沿用「已配置即可用」的行为，
/// 避免既有部署因为字段缺失被静默关停。
fn legacy_enabled_default() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsSettingsStored {
    /// 语音合成提供方；支持 `aliyun` 与 `edge`。
    #[serde(default)]
    pub provider: String,
    /// 管理端总开关；配置完整但未启用时同样不生效。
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
    /// 提供方为空时按阿里云处理（兼容历史配置）。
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

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 管理端关闭总开关时，显式选择 Edge 的请求仍然放行：Edge 不依赖任何
    /// 管理端 Key / 配置，由用户在 App 内主动选择。
    pub fn is_enabled_for(&self, requested_provider: Option<&str>) -> bool {
        self.is_enabled()
            || matches!(
                requested_provider,
                Some(provider) if provider.eq_ignore_ascii_case(TTS_PROVIDER_EDGE)
            )
    }

    /// 真正可对外提供服务：既配置完整，又已启用。
    pub fn is_available(&self) -> bool {
        self.is_enabled() && self.is_configured()
    }
}

#[derive(Debug, Clone, Serialize)]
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

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTtsSettingsRequest {
    pub provider: Option<String>,
    pub enabled: Option<bool>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub voice: Option<String>,
    #[serde(default)]
    pub clear_api_key: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_aliyun_and_unconfigured() {
        let stored = TtsSettingsStored::default();
        assert_eq!(stored.effective_provider(), TTS_PROVIDER_ALIYUN);
        assert_eq!(stored.effective_base_url(), TTS_ALIYUN_DEFAULT_BASE_URL);
        assert_eq!(stored.effective_model(), TTS_ALIYUN_DEFAULT_MODEL);
        assert_eq!(stored.effective_voice(), TTS_ALIYUN_DEFAULT_VOICE);
        assert!(!stored.is_configured());
        assert!(!stored.is_enabled());
        assert!(!stored.is_available());
    }

    #[test]
    fn available_requires_both_configuration_and_enabled() {
        let mut stored = TtsSettingsStored {
            api_key: "test-key-for-tts".to_string(),
            ..Default::default()
        };
        assert!(stored.is_configured());
        assert!(!stored.is_available());
        stored.enabled = true;
        assert!(stored.is_available());
        stored.provider = "google".to_string();
        assert!(!stored.is_configured());
        assert!(!stored.is_available());
    }

    #[test]
    fn edge_is_configured_without_key_and_has_its_own_default_voice() {
        let mut stored = TtsSettingsStored {
            provider: TTS_PROVIDER_EDGE.to_string(),
            ..Default::default()
        };
        assert!(stored.is_configured());
        assert!(!stored.is_available());
        stored.enabled = true;
        assert!(stored.is_available());
        assert_eq!(stored.effective_voice(), TTS_EDGE_DEFAULT_VOICE);
    }

    #[test]
    fn legacy_settings_without_enabled_stay_enabled() {
        let stored: TtsSettingsStored =
            serde_json::from_str(r#"{"provider":"aliyun","api_key":"sk-test","voice":"Cherry"}"#)
                .unwrap();
        assert!(stored.is_enabled());
        assert!(stored.is_configured());
        assert!(stored.is_available());
    }

    #[test]
    fn explicit_disable_is_respected_except_explicit_edge() {
        let stored: TtsSettingsStored =
            serde_json::from_str(r#"{"provider":"edge","enabled":false}"#).unwrap();
        assert!(!stored.is_enabled());
        assert!(!stored.is_available());
        assert!(!stored.is_enabled_for(None));
        assert!(!stored.is_enabled_for(Some("aliyun")));
        assert!(stored.is_enabled_for(Some("EDGE")));
    }

    #[test]
    fn masks_key() {
        assert_eq!(
            mask_api_key("abcdefghijklmnop").as_deref(),
            Some("abc***mnop")
        );
    }
}
