//! Environment configuration for `micro-auth-backend`.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "micro-auth-backend";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_HTTP_ADDR: &str = "0.0.0.0:4326";
const DEFAULT_INTERNAL_HTTP_ADDR: &str = "0.0.0.0:4331";
const DEFAULT_TRANSPORT: &str = "grpc";
const DEFAULT_GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DEFAULT_GOOGLE_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v3/userinfo";
const DEFAULT_GOOGLE_REDIRECT_URL: &str = "http://localhost:4326/api/auth/google/callback";
const DEFAULT_KIMI_BASE_URL: &str = "https://auth.kimi.com";

/// Runtime configuration read from `AUTH_*` and `MICRO_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Registered micro service name (`AUTH_SERVICE_NAME`).
    pub service_name: String,
    /// Registered micro service version (`AUTH_SERVICE_VERSION`).
    pub service_version: String,
    /// Internal HTTP listen address (`AUTH_HTTP_ADDR`).
    pub http_addr: String,
    /// Internal-only HTTP listen address (`AUTH_INTERNAL_HTTP_ADDR`) for
    /// `/internal/auth/verify` and `/health`.
    pub internal_http_addr: String,
    /// Postgres connection to the `moyan` database (`AUTH_DATABASE_URL`).
    pub database_url: Option<String>,
    /// HS256 signing secret (`AUTH_JWT_SECRET`).
    pub jwt_secret: String,
    /// rust-micro transport (`MICRO_TRANSPORT`, defaults to `grpc`).
    pub transport: String,
    /// Google OAuth client id (`GOOGLE_CLIENT_ID`).
    pub google_client_id: String,
    /// Google OAuth client secret (`GOOGLE_CLIENT_SECRET`).
    pub google_client_secret: String,
    /// Google OAuth redirect URL (`GOOGLE_REDIRECT_URL`).
    pub google_redirect_url: String,
    /// Google mobile OAuth client id (`GOOGLE_MOBILE_CLIENT_ID`).
    pub google_mobile_client_id: String,
    /// Google mobile OAuth client secret (`GOOGLE_MOBILE_CLIENT_SECRET`).
    pub google_mobile_client_secret: String,
    /// Google mobile OAuth redirect URL (`GOOGLE_MOBILE_REDIRECT_URL`).
    pub google_mobile_redirect_url: String,
    /// Google token endpoint (`AUTH_GOOGLE_TOKEN_URL`).
    pub google_token_url: String,
    /// Google userinfo endpoint (`AUTH_GOOGLE_USERINFO_URL`).
    pub google_userinfo_url: String,
    /// Kimi OAuth base URL (`AUTH_KIMI_BASE_URL`, falling back to
    /// `MOYAN_KIMI_BASE_URL`).
    pub kimi_base_url: String,
    /// Telegram bot token (`TELEGRAM_BOT_TOKEN`).
    pub telegram_bot_token: String,
    /// Optional `micro-inkspeak-backend` internal base URL for user initialization
    /// (`AUTH_MOYAN_INTERNAL_URL`).
    pub moyan_internal_url: Option<String>,
    /// Optional shared token for the `micro-inkspeak-backend` internal endpoint
    /// (`AUTH_MOYAN_INTERNAL_TOKEN`).
    pub moyan_internal_token: Option<String>,
}

/// Configuration parsing failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// A required variable was empty or missing.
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
    /// Reads configuration from process environment variables.
    ///
    /// # Errors
    /// Fails when `AUTH_JWT_SECRET` is missing or empty.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = |name: &str| non_empty(lookup(name));
        let jwt_secret = value("AUTH_JWT_SECRET").ok_or(ConfigError::Missing("AUTH_JWT_SECRET"))?;

        Ok(Self {
            service_name: value("AUTH_SERVICE_NAME")
                .unwrap_or_else(|| DEFAULT_SERVICE_NAME.to_owned()),
            service_version: value("AUTH_SERVICE_VERSION")
                .unwrap_or_else(|| DEFAULT_SERVICE_VERSION.to_owned()),
            http_addr: value("AUTH_HTTP_ADDR").unwrap_or_else(|| DEFAULT_HTTP_ADDR.to_owned()),
            internal_http_addr: value("AUTH_INTERNAL_HTTP_ADDR")
                .unwrap_or_else(|| DEFAULT_INTERNAL_HTTP_ADDR.to_owned()),
            database_url: value("AUTH_DATABASE_URL"),
            jwt_secret,
            transport: value("MICRO_TRANSPORT").unwrap_or_else(|| DEFAULT_TRANSPORT.to_owned()),
            google_client_id: value("GOOGLE_CLIENT_ID").unwrap_or_default(),
            google_client_secret: value("GOOGLE_CLIENT_SECRET").unwrap_or_default(),
            google_redirect_url: value("GOOGLE_REDIRECT_URL")
                .unwrap_or_else(|| DEFAULT_GOOGLE_REDIRECT_URL.to_owned()),
            google_mobile_client_id: value("GOOGLE_MOBILE_CLIENT_ID").unwrap_or_default(),
            google_mobile_client_secret: value("GOOGLE_MOBILE_CLIENT_SECRET").unwrap_or_default(),
            google_mobile_redirect_url: value("GOOGLE_MOBILE_REDIRECT_URL").unwrap_or_default(),
            google_token_url: value("AUTH_GOOGLE_TOKEN_URL")
                .unwrap_or_else(|| DEFAULT_GOOGLE_TOKEN_URL.to_owned()),
            google_userinfo_url: value("AUTH_GOOGLE_USERINFO_URL")
                .unwrap_or_else(|| DEFAULT_GOOGLE_USERINFO_URL.to_owned()),
            kimi_base_url: value("AUTH_KIMI_BASE_URL")
                .or_else(|| value("MOYAN_KIMI_BASE_URL"))
                .unwrap_or_else(|| DEFAULT_KIMI_BASE_URL.to_owned()),
            telegram_bot_token: value("TELEGRAM_BOT_TOKEN").unwrap_or_default(),
            moyan_internal_url: value("AUTH_MOYAN_INTERNAL_URL"),
            moyan_internal_token: value("AUTH_MOYAN_INTERNAL_TOKEN"),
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
    fn requires_jwt_secret() {
        let result = Config::from_lookup(|_| None);
        assert_eq!(result, Err(ConfigError::Missing("AUTH_JWT_SECRET")));
    }

    #[test]
    fn reads_defaults_and_overrides() {
        let config = Config::from_lookup(|name| match name {
            "AUTH_JWT_SECRET" => Some("secret".to_owned()),
            "AUTH_DATABASE_URL" => Some("postgres://localhost/moyan".to_owned()),
            "AUTH_HTTP_ADDR" => Some("127.0.0.1:4327".to_owned()),
            "AUTH_INTERNAL_HTTP_ADDR" => Some("127.0.0.1:4332".to_owned()),
            "MOYAN_KIMI_BASE_URL" => Some("http://127.0.0.1:9999".to_owned()),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "micro-auth-backend");
        assert_eq!(config.http_addr, "127.0.0.1:4327");
        assert_eq!(config.internal_http_addr, "127.0.0.1:4332");
        assert_eq!(
            config.database_url.as_deref(),
            Some("postgres://localhost/moyan")
        );
        assert_eq!(config.jwt_secret, "secret");
        assert_eq!(config.kimi_base_url, "http://127.0.0.1:9999");
        assert_eq!(config.google_redirect_url, DEFAULT_GOOGLE_REDIRECT_URL);
    }
}
