//! Environment configuration for `micro-rehearse-backend`.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "micro-rehearse-backend";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_HTTP_ADDR: &str = "0.0.0.0:4324";
const DEFAULT_TRANSPORT: &str = "grpc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub service_name: String,
    pub service_version: String,
    pub http_addr: String,
    pub database_url: Option<String>,
    pub transport: String,
    pub llm_base_url: Option<String>,
    pub llm_api_key: Option<String>,
    pub llm_model: Option<String>,
    pub digital_human_url: Option<String>,
    pub auth_service_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    Missing(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(formatter, "{name} is required"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = |name: &str| non_empty(lookup(name));
        Ok(Self {
            service_name: value("REHEARSE_SERVICE_NAME")
                .unwrap_or_else(|| DEFAULT_SERVICE_NAME.to_owned()),
            service_version: value("REHEARSE_SERVICE_VERSION")
                .unwrap_or_else(|| DEFAULT_SERVICE_VERSION.to_owned()),
            http_addr: value("REHEARSE_HTTP_ADDR").unwrap_or_else(|| DEFAULT_HTTP_ADDR.to_owned()),
            database_url: value("REHEARSE_DATABASE_URL").or_else(|| value("DATABASE_URL")),
            transport: value("MICRO_TRANSPORT").unwrap_or_else(|| DEFAULT_TRANSPORT.to_owned()),
            llm_base_url: value("REHEARSE_LLM_BASE_URL"),
            llm_api_key: value("REHEARSE_LLM_API_KEY"),
            llm_model: value("REHEARSE_LLM_MODEL"),
            digital_human_url: value("DIGITAL_HUMAN_URL"),
            auth_service_url: value("AUTH_SERVICE_URL"),
        })
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_defaults_and_overrides() {
        let config = Config::from_lookup(|name| match name {
            "REHEARSE_DATABASE_URL" => Some("postgres://localhost/rehearse".to_owned()),
            "REHEARSE_HTTP_ADDR" => Some("127.0.0.1:4330".to_owned()),
            "REHEARSE_LLM_MODEL" => Some("gpt-4o-mini".to_owned()),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "micro-rehearse-backend");
        assert_eq!(config.http_addr, "127.0.0.1:4330");
        assert_eq!(
            config.database_url.as_deref(),
            Some("postgres://localhost/rehearse")
        );
        assert_eq!(config.llm_model.as_deref(), Some("gpt-4o-mini"));
        assert_eq!(config.transport, "grpc");
    }
}
