//! Environment configuration for the agent API service.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "agent-api";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_PROVIDER: &str = "openai-chat";
const DEFAULT_MODEL: &str = "gpt-4o-mini";
const DEFAULT_SYSTEM_PROMPT: &str = "You are a helpful assistant.";
const DEFAULT_MAX_TURNS: u32 = 32;
const DEFAULT_TRANSPORT: &str = "grpc";

/// Runtime configuration read from the process environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Registered micro service name (`AGENT_SERVICE_NAME`).
    pub service_name: String,
    /// Registered micro service version (`AGENT_SERVICE_VERSION`).
    pub service_version: String,
    /// Model provider selector (`AGENT_PROVIDER`).
    pub provider: String,
    /// Model id passed to the provider (`AGENT_MODEL`).
    pub model: String,
    /// Provider credential (`AGENT_API_KEY`, then the provider's default env).
    pub api_key: Option<String>,
    /// Optional provider endpoint override (`AGENT_BASE_URL`).
    pub base_url: Option<String>,
    /// System prompt shared by every session (`AGENT_SYSTEM_PROMPT`).
    pub system_prompt: String,
    /// Default per-session turn budget (`AGENT_MAX_TURNS`).
    pub max_turns: u32,
    /// Default rust-micro transport (`MICRO_TRANSPORT`, defaults to `grpc`).
    pub transport: String,
}

/// Configuration parsing failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// A numeric variable was not a valid `u32`.
    InvalidNumber {
        /// Variable name.
        name: &'static str,
        /// Raw value that failed to parse.
        value: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNumber { name, value } => {
                write!(
                    formatter,
                    "{name} must be an unsigned integer, got {value:?}"
                )
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Reads configuration from `AGENT_*` and `MICRO_*` environment variables.
    ///
    /// # Errors
    /// Fails when a numeric variable cannot be parsed.
    pub fn from_env() -> Result<Self, ConfigError> {
        let provider = env_or("AGENT_PROVIDER", DEFAULT_PROVIDER).to_ascii_lowercase();
        let api_key = non_empty(std::env::var("AGENT_API_KEY").ok())
            .or_else(|| provider_default_api_key(&provider));

        Ok(Self {
            service_name: env_or("AGENT_SERVICE_NAME", DEFAULT_SERVICE_NAME),
            service_version: env_or("AGENT_SERVICE_VERSION", DEFAULT_SERVICE_VERSION),
            provider,
            model: env_or("AGENT_MODEL", DEFAULT_MODEL),
            api_key,
            base_url: non_empty(std::env::var("AGENT_BASE_URL").ok()),
            system_prompt: env_or("AGENT_SYSTEM_PROMPT", DEFAULT_SYSTEM_PROMPT),
            max_turns: parse_u32("AGENT_MAX_TURNS", DEFAULT_MAX_TURNS)?,
            transport: env_or("MICRO_TRANSPORT", DEFAULT_TRANSPORT),
        })
    }
}

fn env_or(name: &str, default: &str) -> String {
    non_empty(std::env::var(name).ok()).unwrap_or_else(|| default.to_owned())
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn provider_default_api_key(provider: &str) -> Option<String> {
    let variable = if provider == "anthropic" {
        "ANTHROPIC_API_KEY"
    } else if provider.starts_with("custom-") {
        return None;
    } else {
        "OPENAI_API_KEY"
    };
    non_empty(std::env::var(variable).ok())
}

fn parse_u32(name: &'static str, default: u32) -> Result<u32, ConfigError> {
    match non_empty(std::env::var(name).ok()) {
        None => Ok(default),
        Some(value) => value
            .parse::<u32>()
            .map_err(|_| ConfigError::InvalidNumber { name, value }),
    }
}
