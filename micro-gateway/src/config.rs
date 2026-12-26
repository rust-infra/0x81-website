//! Environment configuration for the gateway listener and registration.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "micro-gateway";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_LISTEN_ADDR: &str = "0.0.0.0:8080";
const DEFAULT_TRANSPORT: &str = "grpc";
const DEFAULT_MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Runtime configuration read from `GATEWAY_*` and `MICRO_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Name the gateway registers as a `web::Service` (`GATEWAY_SERVICE_NAME`).
    pub service_name: String,
    /// Version registered for the gateway (`GATEWAY_SERVICE_VERSION`).
    pub service_version: String,
    /// HTTP listen address (`GATEWAY_LISTEN_ADDR`).
    pub listen_addr: String,
    /// Maximum accepted request body size in bytes (`GATEWAY_MAX_BODY_BYTES`).
    pub max_body_bytes: usize,
    /// rust-micro transport used when `MICRO_TRANSPORT` is unset (`grpc`).
    pub transport: String,
}

/// Configuration parsing failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// A numeric variable was not a valid positive integer.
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
                    "{name} must be a positive integer, got {value:?}"
                )
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Reads configuration from process environment variables.
    ///
    /// # Errors
    /// Fails when a numeric variable cannot be parsed.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = |name: &str| non_empty(lookup(name));

        Ok(Self {
            service_name: value("GATEWAY_SERVICE_NAME")
                .unwrap_or_else(|| DEFAULT_SERVICE_NAME.to_owned()),
            service_version: value("GATEWAY_SERVICE_VERSION")
                .unwrap_or_else(|| DEFAULT_SERVICE_VERSION.to_owned()),
            listen_addr: value("GATEWAY_LISTEN_ADDR")
                .unwrap_or_else(|| DEFAULT_LISTEN_ADDR.to_owned()),
            max_body_bytes: parse_positive_usize(
                "GATEWAY_MAX_BODY_BYTES",
                DEFAULT_MAX_BODY_BYTES,
                value("GATEWAY_MAX_BODY_BYTES"),
            )?,
            transport: value("MICRO_TRANSPORT").unwrap_or_else(|| DEFAULT_TRANSPORT.to_owned()),
        })
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn parse_positive_usize(
    name: &'static str,
    default: usize,
    value: Option<String>,
) -> Result<usize, ConfigError> {
    match value {
        None => Ok(default),
        Some(value) => value
            .parse::<usize>()
            .ok()
            .filter(|parsed| *parsed > 0)
            .ok_or(ConfigError::InvalidNumber { name, value }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_documented_contract() {
        let config = Config::from_lookup(|_| None).expect("config");
        assert_eq!(config.service_name, "micro-gateway");
        assert_eq!(config.service_version, "1.0.0");
        assert_eq!(config.listen_addr, "0.0.0.0:8080");
        assert_eq!(config.max_body_bytes, DEFAULT_MAX_BODY_BYTES);
        assert_eq!(config.transport, "grpc");
    }

    #[test]
    fn environment_values_override_defaults() {
        let config = Config::from_lookup(|name| match name {
            "GATEWAY_SERVICE_NAME" => Some("edge-gateway".to_owned()),
            "GATEWAY_SERVICE_VERSION" => Some("2.0.0".to_owned()),
            "GATEWAY_LISTEN_ADDR" => Some("127.0.0.1:9080".to_owned()),
            "GATEWAY_MAX_BODY_BYTES" => Some("1024".to_owned()),
            "MICRO_TRANSPORT" => Some("http".to_owned()),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "edge-gateway");
        assert_eq!(config.service_version, "2.0.0");
        assert_eq!(config.listen_addr, "127.0.0.1:9080");
        assert_eq!(config.max_body_bytes, 1024);
        assert_eq!(config.transport, "http");
    }

    #[test]
    fn rejects_invalid_body_limits() {
        for value in ["0", "-1", "abc"] {
            let result = Config::from_lookup(|name| {
                (name == "GATEWAY_MAX_BODY_BYTES").then(|| value.to_owned())
            });
            assert_eq!(
                result,
                Err(ConfigError::InvalidNumber {
                    name: "GATEWAY_MAX_BODY_BYTES",
                    value: value.to_owned(),
                })
            );
        }
    }
}
