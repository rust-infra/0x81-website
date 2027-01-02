//! 通用 JSON 配置中心：key 唯一，value 始终保存为合法 JSON。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const CONFIG_KEY_MAX_LEN: usize = 128;
pub const CONFIG_VALUE_MAX_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConfigEntry {
    pub key: String,
    pub value: Value,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertConfigRequest {
    #[serde(default = "default_config_value")]
    pub value: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConfigListResponse {
    pub items: Vec<ConfigEntry>,
    pub total: usize,
}

fn default_config_value() -> Value {
    json!({})
}

pub fn validate_config_key(key: &str) -> Result<String, String> {
    if key.is_empty() {
        return Err("Config key is required".into());
    }
    if key.len() > CONFIG_KEY_MAX_LEN {
        return Err(format!(
            "Config key must be at most {CONFIG_KEY_MAX_LEN} characters"
        ));
    }
    if !key
        .bytes()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'.' | b'_' | b'-' | b':'))
    {
        return Err("Config key may only contain letters, numbers, '.', '_', '-' and ':'".into());
    }
    Ok(key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_config_keys() {
        assert_eq!(
            validate_config_key("feature.rollout").unwrap(),
            "feature.rollout"
        );
        assert_eq!(validate_config_key("app:home_v2").unwrap(), "app:home_v2");
        assert!(validate_config_key("").is_err());
        assert!(validate_config_key("has space").is_err());
        assert!(validate_config_key(&"a".repeat(CONFIG_KEY_MAX_LEN + 1)).is_err());
    }

    #[test]
    fn omitted_value_defaults_to_empty_object() {
        let req: UpsertConfigRequest = serde_json::from_str("{}").unwrap();
        assert_eq!(req.value, json!({}));
    }
}
