//! Environment configuration for `micro-admin-backend`.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "micro-admin-backend";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_HTTP_ADDR: &str = "0.0.0.0:4325";
const DEFAULT_CACHE_DIR: &str = "/data/podcast";
const DEFAULT_TRANSPORT: &str = "grpc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub service_name: String,
    pub service_version: String,
    pub moyan_database_url: String,
    pub rehearse_database_url: String,
    pub cache_dir: String,
    pub http_addr: String,
    pub admin_token: String,
    pub ytdlp_path: String,
    pub llm_proxy: Option<String>,
    pub transport: String,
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

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = |name: &str| {
            lookup(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        let moyan_database_url = value("ADMIN_MOYAN_DATABASE_URL")
            .ok_or(ConfigError::Missing("ADMIN_MOYAN_DATABASE_URL"))?;
        let rehearse_database_url = value("ADMIN_REHEARSE_DATABASE_URL")
            .ok_or(ConfigError::Missing("ADMIN_REHEARSE_DATABASE_URL"))?;
        let admin_token = value("ADMIN_TOKEN").ok_or(ConfigError::Missing("ADMIN_TOKEN"))?;

        Ok(Self {
            service_name: value("ADMIN_SERVICE_NAME")
                .unwrap_or_else(|| DEFAULT_SERVICE_NAME.to_owned()),
            service_version: value("ADMIN_SERVICE_VERSION")
                .unwrap_or_else(|| DEFAULT_SERVICE_VERSION.to_owned()),
            moyan_database_url,
            rehearse_database_url,
            cache_dir: value("ADMIN_CACHE_DIR").unwrap_or_else(|| DEFAULT_CACHE_DIR.to_owned()),
            http_addr: value("ADMIN_HTTP_ADDR").unwrap_or_else(|| DEFAULT_HTTP_ADDR.to_owned()),
            admin_token,
            ytdlp_path: value("ADMIN_YTDLP_PATH").unwrap_or_else(|| "yt-dlp".to_owned()),
            llm_proxy: value("ADMIN_LLM_PROXY"),
            transport: value("MICRO_TRANSPORT").unwrap_or_else(|| DEFAULT_TRANSPORT.to_owned()),
        })
    }

    pub fn test_config() -> Self {
        Self {
            service_name: DEFAULT_SERVICE_NAME.to_owned(),
            service_version: DEFAULT_SERVICE_VERSION.to_owned(),
            moyan_database_url: "postgres://localhost/moyan".to_owned(),
            rehearse_database_url: "postgres://localhost/rehearse".to_owned(),
            cache_dir: std::env::temp_dir()
                .join(format!(
                    "micro-admin-test-{}",
                    uuid::Uuid::new_v4().simple()
                ))
                .display()
                .to_string(),
            http_addr: "127.0.0.1:4325".to_owned(),
            admin_token: "test-admin-token".to_owned(),
            ytdlp_path: "yt-dlp".to_owned(),
            llm_proxy: None,
            transport: "grpc".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_database_urls_and_admin_token() {
        assert_eq!(
            Config::from_lookup(|_| None),
            Err(ConfigError::Missing("ADMIN_MOYAN_DATABASE_URL"))
        );
    }

    #[test]
    fn reads_defaults_and_overrides() {
        let config = Config::from_lookup(|name| match name {
            "ADMIN_MOYAN_DATABASE_URL" => Some("postgres://localhost/moyan".to_owned()),
            "ADMIN_REHEARSE_DATABASE_URL" => Some("postgres://localhost/rehearse".to_owned()),
            "ADMIN_TOKEN" => Some("admin-secret".to_owned()),
            "ADMIN_HTTP_ADDR" => Some("127.0.0.1:4432".to_owned()),
            "ADMIN_LLM_PROXY" => Some("http://127.0.0.1:7890".to_owned()),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "micro-admin-backend");
        assert_eq!(config.http_addr, "127.0.0.1:4432");
        assert_eq!(config.admin_token, "admin-secret");
        assert_eq!(config.llm_proxy.as_deref(), Some("http://127.0.0.1:7890"));
        assert_eq!(config.cache_dir, DEFAULT_CACHE_DIR);
    }
}
