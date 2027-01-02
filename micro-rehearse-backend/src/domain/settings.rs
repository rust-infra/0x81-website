//! LLM settings stored in `rehearse_settings.llm` with env fallback.

use std::sync::Arc;

use serde::Deserialize;

use crate::{
    config::Config,
    llm::{DEFAULT_TEMPERATURE, MAX_TEMPERATURE, MIN_TEMPERATURE, Settings},
    repository::Store,
};

use super::AppError;

const LLM_SETTING_KEY: &str = "llm";
const DEFAULT_LLM_BASE_URL: &str = "https://api.openai.com/v1";
const DEFAULT_LLM_MODEL: &str = "gpt-4o-mini";

#[derive(Debug, Clone)]
struct LlmStored {
    base_url: String,
    api_key: String,
    model: String,
    temperature: f32,
}

impl Default for LlmStored {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            api_key: String::new(),
            model: String::new(),
            temperature: DEFAULT_TEMPERATURE,
        }
    }
}

#[derive(Debug, Deserialize)]
struct LlmStoredWire {
    base_url: Option<String>,
    api_key: Option<String>,
    model: Option<String>,
    temperature: Option<f32>,
}

pub struct LlmSettingsService {
    store: Arc<dyn Store>,
    fallback_base_url: Option<String>,
    fallback_api_key: Option<String>,
    fallback_model: Option<String>,
}

impl LlmSettingsService {
    pub fn new(store: Arc<dyn Store>, config: &Config) -> Self {
        Self {
            store,
            fallback_base_url: config.llm_base_url.clone(),
            fallback_api_key: config.llm_api_key.clone(),
            fallback_model: config.llm_model.clone(),
        }
    }

    pub async fn resolve(&self) -> Result<Settings, AppError> {
        let stored = self.load().await?;
        Ok(Settings {
            base_url: stored.base_url,
            api_key: stored.api_key,
            model: stored.model,
            temperature: stored.temperature,
        })
    }

    async fn load(&self) -> Result<LlmStored, AppError> {
        let raw = self
            .store
            .setting_get(LLM_SETTING_KEY)
            .await
            .map_err(AppError::internal)?;
        let stored = raw
            .and_then(|raw| decode_stored(&raw).ok())
            .unwrap_or_default();
        Ok(fill_from_env(stored, self))
    }
}

fn decode_stored(raw: &str) -> Result<LlmStored, serde_json::Error> {
    let parsed: LlmStoredWire = serde_json::from_str(raw)?;
    Ok(LlmStored {
        base_url: parsed.base_url.unwrap_or_default(),
        api_key: parsed.api_key.unwrap_or_default(),
        model: parsed.model.unwrap_or_default(),
        temperature: parsed
            .temperature
            .map(clamp_temperature)
            .unwrap_or(DEFAULT_TEMPERATURE),
    })
}

fn fill_from_env(mut stored: LlmStored, service: &LlmSettingsService) -> LlmStored {
    if stored.base_url.trim().is_empty() {
        stored.base_url = service
            .fallback_base_url
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_LLM_BASE_URL.to_owned());
    }
    if stored.api_key.trim().is_empty() {
        stored.api_key = service.fallback_api_key.clone().unwrap_or_default();
    }
    if stored.model.trim().is_empty() {
        stored.model = service
            .fallback_model
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_LLM_MODEL.to_owned());
    }
    stored
}

fn clamp_temperature(value: f32) -> f32 {
    value.clamp(MIN_TEMPERATURE, MAX_TEMPERATURE)
}
