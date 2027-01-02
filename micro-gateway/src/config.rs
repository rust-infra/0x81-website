//! Environment configuration for the gateway listener and registration.

use std::fmt;

const DEFAULT_SERVICE_NAME: &str = "micro-gateway";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_LISTEN_ADDR: &str = "0.0.0.0:8080";
const DEFAULT_TRANSPORT: &str = "grpc";
const DEFAULT_MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_AUTH_SERVICES: &str = "micro-admin-backend";
const DEFAULT_AUTH_HEADER: &str = "X-Admin-Token";
const DEFAULT_USER_AUTH_SERVICE: &str = "micro-auth-backend";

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
    /// Service names that require the auth header (`GATEWAY_AUTH_SERVICES`).
    pub auth_services: Vec<String>,
    /// Header carrying the shared auth token (`GATEWAY_AUTH_HEADER`).
    pub auth_header: String,
    /// Shared auth token (`GATEWAY_AUTH_TOKEN`); empty fails closed for
    /// protected services.
    pub auth_token: String,
    /// Service names that require a user JWT (`GATEWAY_USER_AUTH_SERVICES`).
    pub user_auth_services: Vec<String>,
    /// rust-micro service that verifies user JWTs
    /// (`GATEWAY_USER_AUTH_SERVICE`).
    pub user_auth_service: String,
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
            auth_services: parse_auth_services(
                lookup("GATEWAY_AUTH_SERVICES")
                    .map(|raw| raw.trim().to_owned())
                    .unwrap_or_else(|| DEFAULT_AUTH_SERVICES.to_owned()),
            ),
            auth_header: value("GATEWAY_AUTH_HEADER")
                .unwrap_or_else(|| DEFAULT_AUTH_HEADER.to_owned()),
            auth_token: value("GATEWAY_AUTH_TOKEN").unwrap_or_default(),
            user_auth_services: parse_service_list(
                lookup("GATEWAY_USER_AUTH_SERVICES").unwrap_or_default(),
            ),
            user_auth_service: value("GATEWAY_USER_AUTH_SERVICE")
                .unwrap_or_else(|| DEFAULT_USER_AUTH_SERVICE.to_owned()),
        })
    }

    /// Reports whether `service` requires the gateway auth header.
    #[must_use]
    pub fn requires_auth(&self, service: &str) -> bool {
        self.auth_services
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(service.trim()))
    }

    /// Reports whether `service` requires user JWT verification.
    #[must_use]
    pub fn requires_user_auth(&self, service: &str) -> bool {
        self.user_auth_services
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(service.trim()))
    }
}

fn parse_auth_services(raw: String) -> Vec<String> {
    parse_service_list(raw)
}

fn parse_service_list(raw: String) -> Vec<String> {
    let mut services = Vec::new();
    for part in raw.split(',') {
        let name = part.trim().to_ascii_lowercase();
        if !name.is_empty() && !services.contains(&name) {
            services.push(name);
        }
    }
    services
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
        assert_eq!(config.auth_services, vec!["micro-admin-backend"]);
        assert_eq!(config.auth_header, "X-Admin-Token");
        assert_eq!(config.auth_token, "");
        assert!(config.user_auth_services.is_empty());
        assert_eq!(config.user_auth_service, "micro-auth-backend");
        assert!(config.requires_auth("micro-admin-backend"));
        assert!(config.requires_auth("Micro-Admin-Backend"));
        assert!(!config.requires_auth("agent-api"));
        assert!(!config.requires_user_auth("micro-rehearse-backend"));
    }

    #[test]
    fn environment_values_override_defaults() {
        let config = Config::from_lookup(|name| match name {
            "GATEWAY_SERVICE_NAME" => Some("edge-gateway".to_owned()),
            "GATEWAY_SERVICE_VERSION" => Some("2.0.0".to_owned()),
            "GATEWAY_LISTEN_ADDR" => Some("127.0.0.1:9080".to_owned()),
            "GATEWAY_MAX_BODY_BYTES" => Some("1024".to_owned()),
            "MICRO_TRANSPORT" => Some("http".to_owned()),
            "GATEWAY_AUTH_SERVICES" => Some(" micro-admin-backend , other , , ".to_owned()),
            "GATEWAY_AUTH_HEADER" => Some("X-Token".to_owned()),
            "GATEWAY_AUTH_TOKEN" => Some("secret".to_owned()),
            "GATEWAY_USER_AUTH_SERVICES" => Some(" micro-rehearse-backend , other , , ".to_owned()),
            "GATEWAY_USER_AUTH_SERVICE" => Some("auth".to_owned()),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "edge-gateway");
        assert_eq!(config.service_version, "2.0.0");
        assert_eq!(config.listen_addr, "127.0.0.1:9080");
        assert_eq!(config.max_body_bytes, 1024);
        assert_eq!(config.transport, "http");
        assert_eq!(config.auth_services, vec!["micro-admin-backend", "other"]);
        assert_eq!(config.auth_header, "X-Token");
        assert_eq!(config.auth_token, "secret");
        assert_eq!(
            config.user_auth_services,
            vec!["micro-rehearse-backend", "other"]
        );
        assert_eq!(config.user_auth_service, "auth");
        assert!(config.requires_auth("other"));
        assert!(config.requires_user_auth("micro-rehearse-backend"));
        assert!(!config.requires_auth("agent-api"));
    }

    #[test]
    fn empty_auth_services_disables_gateway_auth() {
        let config =
            Config::from_lookup(|name| (name == "GATEWAY_AUTH_SERVICES").then(|| "  ".to_owned()))
                .expect("config");
        assert!(config.auth_services.is_empty());
        assert!(!config.requires_auth("micro-admin-backend"));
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
