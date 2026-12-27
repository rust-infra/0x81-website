//! 通用 JSON 配置服务。
//!
//! 配置独立存放在 `app_configs`，不与含密钥的 `admin_settings` 混用。

use std::sync::Arc;

use chrono::Utc;
use serde_json::Value;

use crate::middleware::error::AppError;
use crate::models::{
    CONFIG_VALUE_MAX_BYTES, ConfigEntry, ConfigListResponse, UpsertConfigRequest,
    validate_config_key,
};
use crate::repositories::Repository;

#[derive(Clone)]
pub struct ConfigService {
    repository: Arc<dyn Repository>,
}

impl ConfigService {
    pub fn new(repository: Arc<dyn Repository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<ConfigListResponse, AppError> {
        let items = self.repository.config_list().await?;
        let total = items.len();
        Ok(ConfigListResponse { items, total })
    }

    pub async fn get(&self, key: &str) -> Result<ConfigEntry, AppError> {
        let key = validate_config_key(key).map_err(AppError::BadRequest)?;
        self.repository
            .config_get(&key)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Config '{key}' not found")))
    }

    pub async fn upsert(
        &self,
        key: &str,
        req: UpsertConfigRequest,
    ) -> Result<ConfigEntry, AppError> {
        self.set(key, req.value).await
    }

    pub async fn set(&self, key: &str, value: Value) -> Result<ConfigEntry, AppError> {
        let key = validate_config_key(key).map_err(AppError::BadRequest)?;
        let encoded = serde_json::to_vec(&value)
            .map_err(|err| AppError::Internal(format!("serialize config value: {err}")))?;
        if encoded.len() > CONFIG_VALUE_MAX_BYTES {
            return Err(AppError::BadRequest(format!(
                "Config value is too large (max {CONFIG_VALUE_MAX_BYTES} bytes)"
            )));
        }

        let entry = ConfigEntry {
            key,
            value,
            updated_at: Utc::now(),
        };
        self.repository.config_put(&entry).await?;
        Ok(entry)
    }

    pub async fn delete(&self, key: &str) -> Result<(), AppError> {
        let key = validate_config_key(key).map_err(AppError::BadRequest)?;
        if self.repository.config_delete(&key).await? {
            Ok(())
        } else {
            Err(AppError::NotFound(format!("Config '{key}' not found")))
        }
    }
}
