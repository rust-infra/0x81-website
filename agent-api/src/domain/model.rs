//! Builds the Tact model port from service configuration.

use std::fmt;
use std::sync::Arc;

use tact_agent_api::ModelPort;
use tact_llm::ProviderBuilder;

use crate::config::Config;

/// Model construction failure.
#[derive(Debug)]
pub enum ModelConfigError {
    /// `AGENT_PROVIDER` is not one of the supported selectors.
    UnknownProvider(String),
    /// A custom provider needs `AGENT_BASE_URL`.
    MissingBaseUrl(String),
    /// A hosted provider needs `AGENT_API_KEY` (or its default env var).
    MissingApiKey(String),
    /// The credential was rejected by `tact_llm`.
    Credential(tact_llm::CredentialError),
    /// The provider could not be built.
    Build(tact_llm::BuildError),
}

impl fmt::Display for ModelConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownProvider(provider) => write!(
                formatter,
                "unknown AGENT_PROVIDER {provider:?}; expected one of \
                 openai-chat, openai-responses, anthropic, deepseek-chat, \
                 deepseek-responses, kimi-chat, kimi-responses, custom-chat, \
                 custom-responses"
            ),
            Self::MissingBaseUrl(provider) => {
                write!(
                    formatter,
                    "AGENT_BASE_URL is required for provider {provider:?}"
                )
            }
            Self::MissingApiKey(provider) => {
                write!(
                    formatter,
                    "AGENT_API_KEY is required for provider {provider:?}"
                )
            }
            Self::Credential(err) => write!(formatter, "invalid credential: {err}"),
            Self::Build(err) => write!(formatter, "failed to build model provider: {err}"),
        }
    }
}

impl std::error::Error for ModelConfigError {}

/// Builds a provider-neutral `ModelPort` from [`Config`].
///
/// # Errors
/// Fails on unknown provider names, missing credentials/endpoints, or provider
/// construction errors.
pub fn build_model(config: &Config) -> Result<Arc<dyn ModelPort>, ModelConfigError> {
    let base_url = config
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty());

    let builder = match config.provider.as_str() {
        "openai-chat" => tact_llm::openai_chat(&config.model),
        "openai-responses" => tact_llm::openai_responses(&config.model),
        "anthropic" => tact_llm::anthropic(&config.model),
        "deepseek-chat" => tact_llm::deepseek_chat(&config.model),
        "deepseek-responses" => tact_llm::deepseek_responses(&config.model),
        "kimi-chat" => tact_llm::kimi_chat(&config.model),
        "kimi-responses" => tact_llm::kimi_responses(&config.model),
        "custom-chat" => tact_llm::custom_chat("custom", &config.model, require_base_url(config)?),
        "custom-responses" => {
            tact_llm::custom_responses("custom", &config.model, require_base_url(config)?)
        }
        other => return Err(ModelConfigError::UnknownProvider(other.to_owned())),
    };

    let builder = authenticate(builder, config)?;
    let builder = match base_url {
        Some(url) => builder.base_url(url),
        None => builder,
    };
    let provider = builder.build().map_err(ModelConfigError::Build)?;
    Ok(provider.into_model())
}

fn require_base_url(config: &Config) -> Result<String, ModelConfigError> {
    config
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(ToOwned::to_owned)
        .ok_or_else(|| ModelConfigError::MissingBaseUrl(config.provider.clone()))
}

fn authenticate(
    builder: ProviderBuilder,
    config: &Config,
) -> Result<ProviderBuilder, ModelConfigError> {
    match config
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
    {
        Some(key) => builder.api_key(key).map_err(ModelConfigError::Credential),
        // Custom endpoints (e.g. a local gateway) may not need a key.
        None if config.provider.starts_with("custom-") => Ok(builder.anonymous()),
        None => Err(ModelConfigError::MissingApiKey(config.provider.clone())),
    }
}
