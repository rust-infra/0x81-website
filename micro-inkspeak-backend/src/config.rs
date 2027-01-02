//! Environment configuration for `micro-inkspeak-backend`.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "micro-inkspeak-backend";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_HTTP_ADDR: &str = "0.0.0.0:4330";
const DEFAULT_TRANSPORT: &str = "grpc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub service_name: String,
    pub service_version: String,
    pub http_addr: String,
    pub database_url: Option<String>,
    pub auth_service_url: Option<String>,
    pub internal_token: Option<String>,
    pub digital_human_url: Option<String>,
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

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = |name: &str| non_empty(lookup(name));
        Ok(Self {
            service_name: value("INKSPEAK_SERVICE_NAME")
                .unwrap_or_else(|| DEFAULT_SERVICE_NAME.to_owned()),
            service_version: value("INKSPEAK_SERVICE_VERSION")
                .unwrap_or_else(|| DEFAULT_SERVICE_VERSION.to_owned()),
            http_addr: value("INKSPEAK_HTTP_ADDR").unwrap_or_else(|| DEFAULT_HTTP_ADDR.to_owned()),
            database_url: value("INKSPEAK_DATABASE_URL")
                .or_else(|| value("MOYAN_DATABASE_URL"))
                .or_else(|| value("DATABASE_URL")),
            auth_service_url: value("AUTH_SERVICE_URL"),
            internal_token: value("MOYAN_INTERNAL_TOKEN")
                .or_else(|| value("INKSPEAK_INTERNAL_TOKEN")),
            digital_human_url: value("DIGITAL_HUMAN_URL"),
            transport: value("MICRO_TRANSPORT").unwrap_or_else(|| DEFAULT_TRANSPORT.to_owned()),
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
            "INKSPEAK_DATABASE_URL" => Some("postgres://localhost/moyan".to_owned()),
            "INKSPEAK_HTTP_ADDR" => Some("127.0.0.1:4331".to_owned()),
            "MOYAN_INTERNAL_TOKEN" => Some("internal-secret".to_owned()),
            "DIGITAL_HUMAN_URL" => Some("http://digital-human:8080".to_owned()),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "micro-inkspeak-backend");
        assert_eq!(config.http_addr, "127.0.0.1:4331");
        assert_eq!(
            config.database_url.as_deref(),
            Some("postgres://localhost/moyan")
        );
        assert_eq!(
            config.digital_human_url.as_deref(),
            Some("http://digital-human:8080")
        );
        assert_eq!(config.internal_token.as_deref(), Some("internal-secret"));
        assert_eq!(config.transport, "grpc");
    }
}
