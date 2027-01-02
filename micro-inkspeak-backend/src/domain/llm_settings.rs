use std::sync::Arc;

use crate::{
    dao::{LlmSettingsPublic, LlmSettingsStored, Repository, mask_api_key},
    domain::AppError,
};

const LLM_SETTING_KEY: &str = "llm";

#[derive(Clone)]
pub struct LlmSettingsService {
    repository: Arc<dyn Repository>,
}

impl LlmSettingsService {
    pub fn new(repository: Arc<dyn Repository>) -> Self {
        Self { repository }
    }

    pub async fn get_llm_settings(&self) -> Result<LlmSettingsPublic, AppError> {
        let stored = self.llm_settings().await?;
        Ok(to_public(stored))
    }

    pub async fn llm_settings(&self) -> Result<LlmSettingsStored, AppError> {
        if let Some(raw) = self.repository.admin_get_setting(LLM_SETTING_KEY).await?
            && let Ok(stored) = serde_json::from_str::<LlmSettingsStored>(&raw)
        {
            return Ok(fill_from_env_if_empty(stored));
        }
        Ok(fill_from_env_if_empty(LlmSettingsStored::default()))
    }
}

fn fill_from_env_if_empty(mut stored: LlmSettingsStored) -> LlmSettingsStored {
    if stored.base_url.trim().is_empty() {
        if let Ok(value) = std::env::var("MOYAN_LLM_BASE_URL") {
            stored.base_url = value;
        } else if let Ok(value) = std::env::var("OPENAI_BASE_URL") {
            stored.base_url = value;
        } else {
            stored.base_url = "https://api.openai.com/v1".to_string();
        }
    }
    if stored.api_key.trim().is_empty() {
        if let Ok(value) = std::env::var("MOYAN_LLM_API_KEY") {
            stored.api_key = value;
        } else if let Ok(value) = std::env::var("OPENAI_API_KEY") {
            stored.api_key = value;
        }
    }
    if stored.model.trim().is_empty() {
        if let Ok(value) = std::env::var("MOYAN_LLM_MODEL") {
            stored.model = value;
        } else if let Ok(value) = std::env::var("OPENAI_MODEL") {
            stored.model = value;
        } else {
            stored.model = "gpt-4o-mini".to_string();
        }
    }
    stored
}

fn to_public(stored: LlmSettingsStored) -> LlmSettingsPublic {
    LlmSettingsPublic {
        base_url: stored.base_url,
        model: stored.model,
        temperature: stored.temperature,
        api_key_set: !stored.api_key.trim().is_empty(),
        api_key_masked: mask_api_key(&stored.api_key),
    }
}
