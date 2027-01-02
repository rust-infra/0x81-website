//! 管理端「语音识别（STT）」设置：当前只接阿里云百炼（DashScope）OpenAI 兼容接口。
//!
//! 结构对齐 `dao/admin_collect.rs` 的 LLM 设置：DB 是权威来源，env 只补空字段；
//! 对外响应里的密钥永远掩码。

use serde::{Deserialize, Serialize};

#[cfg(test)]
use crate::dao::mask_api_key;

pub const STT_PROVIDER_ALIYUN: &str = "aliyun";
pub const STT_ALIYUN_DEFAULT_BASE_URL: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1";
pub const STT_ALIYUN_DEFAULT_MODEL: &str = "qwen3-asr-flash";

/// 旧版设置没有 `enabled` 字段；升级后沿用「已配置即可用」的行为，
/// 避免既有部署因为字段缺失被静默关停。
fn legacy_enabled_default() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SttSettingsStored {
    /// 语音识别提供方；目前只支持 `aliyun`。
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
}

impl Default for SttSettingsStored {
    fn default() -> Self {
        Self {
            provider: STT_PROVIDER_ALIYUN.to_string(),
            enabled: false,
            api_key: String::new(),
            base_url: String::new(),
            model: String::new(),
        }
    }
}

impl SttSettingsStored {
    /// 提供方为空时按阿里云处理（只有一个可选项）。
    pub fn effective_provider(&self) -> &str {
        let provider = self.provider.trim();
        if provider.is_empty() {
            STT_PROVIDER_ALIYUN
        } else {
            provider
        }
    }

    pub fn effective_base_url(&self) -> &str {
        let base = self.base_url.trim();
        if base.is_empty() {
            STT_ALIYUN_DEFAULT_BASE_URL
        } else {
            base
        }
    }

    pub fn effective_model(&self) -> &str {
        let model = self.model.trim();
        if model.is_empty() {
            STT_ALIYUN_DEFAULT_MODEL
        } else {
            model
        }
    }

    pub fn is_configured(&self) -> bool {
        self.effective_provider() == STT_PROVIDER_ALIYUN && !self.api_key.trim().is_empty()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 真正可对外提供服务：既配置完整，又已启用。
    pub fn is_available(&self) -> bool {
        self.is_enabled() && self.is_configured()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SttSettingsPublic {
    pub provider: String,
    pub enabled: bool,
    pub model: String,
    pub base_url: String,
    pub api_key_set: bool,
    pub api_key_masked: Option<String>,
    pub configured: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSttSettingsRequest {
    pub provider: Option<String>,
    pub enabled: Option<bool>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    #[serde(default)]
    pub clear_api_key: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TranscribeResponse {
    pub text: String,
    pub provider: String,
    pub model: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_aliyun_and_unconfigured() {
        let stored = SttSettingsStored::default();
        assert_eq!(stored.effective_provider(), STT_PROVIDER_ALIYUN);
        assert_eq!(stored.effective_base_url(), STT_ALIYUN_DEFAULT_BASE_URL);
        assert_eq!(stored.effective_model(), STT_ALIYUN_DEFAULT_MODEL);
        assert!(!stored.is_configured());
        assert!(!stored.is_enabled());
        assert!(!stored.is_available());
    }

    #[test]
    fn available_requires_both_configuration_and_enabled() {
        let mut stored = SttSettingsStored {
            api_key: "sk-test".to_string(),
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
    fn legacy_settings_without_enabled_stay_enabled() {
        let stored: SttSettingsStored =
            serde_json::from_str(r#"{"provider":"aliyun","api_key":"sk-test"}"#).unwrap();
        assert!(stored.is_enabled());
        assert!(stored.is_configured());
        assert!(stored.is_available());
    }

    #[test]
    fn explicit_disable_is_respected() {
        let stored: SttSettingsStored =
            serde_json::from_str(r#"{"provider":"aliyun","enabled":false,"api_key":"sk-test"}"#)
                .unwrap();
        assert!(!stored.is_enabled());
        assert!(stored.is_configured());
        assert!(!stored.is_available());
    }

    #[test]
    fn masks_key() {
        assert_eq!(
            mask_api_key("sk-abcdefghijklmnop").as_deref(),
            Some("sk-***mnop")
        );
    }
}
