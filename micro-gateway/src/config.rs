//! Environment configuration for the gateway listener and registration.

use std::fmt;

use crate::rate_limit::RateLimitRule;

const DEFAULT_SERVICE_NAME: &str = "micro-gateway";
const DEFAULT_SERVICE_VERSION: &str = "1.0.0";
const DEFAULT_LISTEN_ADDR: &str = "0.0.0.0:8080";
const DEFAULT_INTERNAL_LISTEN_ADDR: &str = "0.0.0.0:8081";
const DEFAULT_TRANSPORT: &str = "grpc";
const DEFAULT_MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_AUTH_SERVICES: &str = "micro-admin-backend";
const DEFAULT_AUTH_HEADER: &str = "X-Admin-Token";
const DEFAULT_USER_AUTH_SERVICE: &str = "micro-auth-backend";
const DEFAULT_REDIS_URL: &str = "redis://127.0.0.1:6379/0";

/// Runtime configuration read from `GATEWAY_*` and `MICRO_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Name the gateway registers as a `web::Service` (`GATEWAY_SERVICE_NAME`).
    pub service_name: String,
    /// Version registered for the gateway (`GATEWAY_SERVICE_VERSION`).
    pub service_version: String,
    /// HTTP listen address (`GATEWAY_LISTEN_ADDR`).
    pub listen_addr: String,
    /// Internal HTTP listen address (`GATEWAY_INTERNAL_ADDR`) for Caddy
    /// `forward_auth` rate-limit checks.
    pub internal_listen_addr: String,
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
    /// Service names explicitly allowed without auth
    /// (`GATEWAY_PUBLIC_SERVICES`). Auth lists take precedence when a service
    /// appears in more than one list.
    pub public_services: Vec<String>,
    /// Service names that require a user JWT (`GATEWAY_USER_AUTH_SERVICES`).
    pub user_auth_services: Vec<String>,
    /// rust-micro service that verifies user JWTs
    /// (`GATEWAY_USER_AUTH_SERVICE`).
    pub user_auth_service: String,
    /// Redis URL backing gateway rate limits (`GATEWAY_REDIS_URL`).
    pub redis_url: String,
    /// Per `(service, method, userId)` fixed-window rate limit rules
    /// (`GATEWAY_RATE_LIMITS`).
    pub rate_limits: Vec<RateLimitRule>,
    /// Direct HTTP `forward_auth` rate-limit rules
    /// (`GATEWAY_HTTP_RATE_LIMITS`).
    pub http_rate_limits: Vec<RateLimitRule>,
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
    /// A rate-limit rule was malformed.
    InvalidRateLimit {
        /// Variable name that contained the malformed rule.
        variable: &'static str,
        /// Rule text that failed to parse.
        value: String,
        /// Why the rule was rejected.
        reason: &'static str,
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
            Self::InvalidRateLimit {
                variable,
                value,
                reason,
            } => {
                write!(formatter, "invalid {variable} rule {value:?}: {reason}")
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
            internal_listen_addr: value("GATEWAY_INTERNAL_ADDR")
                .unwrap_or_else(|| DEFAULT_INTERNAL_LISTEN_ADDR.to_owned()),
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
            public_services: parse_service_list(
                lookup("GATEWAY_PUBLIC_SERVICES").unwrap_or_default(),
            ),
            user_auth_services: parse_service_list(
                lookup("GATEWAY_USER_AUTH_SERVICES").unwrap_or_default(),
            ),
            user_auth_service: value("GATEWAY_USER_AUTH_SERVICE")
                .unwrap_or_else(|| DEFAULT_USER_AUTH_SERVICE.to_owned()),
            redis_url: value("GATEWAY_REDIS_URL").unwrap_or_else(|| DEFAULT_REDIS_URL.to_owned()),
            rate_limits: parse_rate_limits("GATEWAY_RATE_LIMITS", lookup("GATEWAY_RATE_LIMITS"))?,
            http_rate_limits: parse_rate_limits(
                "GATEWAY_HTTP_RATE_LIMITS",
                lookup("GATEWAY_HTTP_RATE_LIMITS"),
            )?,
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

    /// Reports whether `service` is explicitly public (no gateway auth).
    #[must_use]
    pub fn is_public_service(&self, service: &str) -> bool {
        self.public_services
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(service.trim()))
    }

    /// Reports whether `service` is allowed by any gateway policy.
    ///
    /// The gateway denies any service not listed in `GATEWAY_AUTH_SERVICES`,
    /// `GATEWAY_USER_AUTH_SERVICES`, or `GATEWAY_PUBLIC_SERVICES`. Auth lists
    /// take precedence when a service appears in more than one list.
    #[must_use]
    pub fn allows_service(&self, service: &str) -> bool {
        self.requires_auth(service)
            || self.requires_user_auth(service)
            || self.is_public_service(service)
    }
}

fn parse_rate_limits(
    variable: &'static str,
    raw: Option<String>,
) -> Result<Vec<RateLimitRule>, ConfigError> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let mut rules = Vec::new();
    for entry in raw.split([',', '\n']) {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let parts: Vec<&str> = entry.split(':').map(str::trim).collect();
        if parts.len() < 4 || parts.len() > 5 {
            return Err(ConfigError::InvalidRateLimit {
                variable,
                value: entry.to_owned(),
                reason: "expected service:method:limit:window_secs[:user_id]",
            });
        }
        if parts[0].is_empty() || parts[1].is_empty() {
            return Err(ConfigError::InvalidRateLimit {
                variable,
                value: entry.to_owned(),
                reason: "service and method must not be empty",
            });
        }
        let limit = parts[2].parse::<u32>().ok().filter(|value| *value > 0);
        let Some(limit) = limit else {
            return Err(ConfigError::InvalidRateLimit {
                variable,
                value: entry.to_owned(),
                reason: "limit must be a positive integer",
            });
        };
        let window_secs = parts[3].parse::<u64>().ok().filter(|value| *value > 0);
        let Some(window_secs) = window_secs else {
            return Err(ConfigError::InvalidRateLimit {
                variable,
                value: entry.to_owned(),
                reason: "window_secs must be a positive integer",
            });
        };
        let mut rule = RateLimitRule::new(parts[0], parts[1], limit, window_secs);
        if let Some(user_id) = parts.get(4).filter(|value| !value.is_empty()) {
            rule = rule.for_user(*user_id);
        }
        rules.push(rule);
    }
    Ok(rules)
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
        assert_eq!(config.internal_listen_addr, "0.0.0.0:8081");
        assert_eq!(config.max_body_bytes, DEFAULT_MAX_BODY_BYTES);
        assert_eq!(config.transport, "grpc");
        assert_eq!(config.auth_services, vec!["micro-admin-backend"]);
        assert_eq!(config.auth_header, "X-Admin-Token");
        assert_eq!(config.auth_token, "");
        assert!(config.public_services.is_empty());
        assert!(config.user_auth_services.is_empty());
        assert_eq!(config.user_auth_service, "micro-auth-backend");
        assert_eq!(config.redis_url, "redis://127.0.0.1:6379/0");
        assert!(config.rate_limits.is_empty());
        assert!(config.http_rate_limits.is_empty());
        assert!(config.requires_auth("micro-admin-backend"));
        assert!(config.requires_auth("Micro-Admin-Backend"));
        assert!(!config.requires_auth("agent-api"));
        assert!(!config.requires_user_auth("micro-rehearse-backend"));
        assert!(config.allows_service("micro-admin-backend"));
        assert!(!config.allows_service("agent-api"));
        assert!(!config.allows_service("micro-auth-backend"));
    }

    #[test]
    fn environment_values_override_defaults() {
        let config = Config::from_lookup(|name| match name {
            "GATEWAY_SERVICE_NAME" => Some("edge-gateway".to_owned()),
            "GATEWAY_SERVICE_VERSION" => Some("2.0.0".to_owned()),
            "GATEWAY_LISTEN_ADDR" => Some("127.0.0.1:9080".to_owned()),
            "GATEWAY_INTERNAL_ADDR" => Some("127.0.0.1:9081".to_owned()),
            "GATEWAY_MAX_BODY_BYTES" => Some("1024".to_owned()),
            "MICRO_TRANSPORT" => Some("http".to_owned()),
            "GATEWAY_AUTH_SERVICES" => Some(" micro-admin-backend , other , , ".to_owned()),
            "GATEWAY_AUTH_HEADER" => Some("X-Token".to_owned()),
            "GATEWAY_AUTH_TOKEN" => Some("secret".to_owned()),
            "GATEWAY_PUBLIC_SERVICES" => Some(" public , other , , ".to_owned()),
            "GATEWAY_USER_AUTH_SERVICES" => Some(" micro-rehearse-backend , other , , ".to_owned()),
            "GATEWAY_USER_AUTH_SERVICE" => Some("auth".to_owned()),
            "GATEWAY_REDIS_URL" => Some("redis://redis.internal:6380/2".to_owned()),
            "GATEWAY_RATE_LIMITS" => Some(
                "micro-inkspeak-backend:PodcastService.GenerateCourseTranslations:6:60, *:CoachService.Turn:100:60:user-1"
                    .to_owned(),
            ),
            "GATEWAY_HTTP_RATE_LIMITS" => Some(
                "micro-inkspeak-backend:http.post./api/coach/tts:30:60, *:http.get./api/podcast/audio/*:300:60"
                    .to_owned(),
            ),
            _ => None,
        })
        .expect("config");
        assert_eq!(config.service_name, "edge-gateway");
        assert_eq!(config.service_version, "2.0.0");
        assert_eq!(config.listen_addr, "127.0.0.1:9080");
        assert_eq!(config.internal_listen_addr, "127.0.0.1:9081");
        assert_eq!(config.max_body_bytes, 1024);
        assert_eq!(config.transport, "http");
        assert_eq!(config.auth_services, vec!["micro-admin-backend", "other"]);
        assert_eq!(config.auth_header, "X-Token");
        assert_eq!(config.auth_token, "secret");
        assert_eq!(config.public_services, vec!["public", "other"]);
        assert_eq!(
            config.user_auth_services,
            vec!["micro-rehearse-backend", "other"]
        );
        assert_eq!(config.user_auth_service, "auth");
        assert_eq!(config.redis_url, "redis://redis.internal:6380/2");
        assert_eq!(config.rate_limits.len(), 2);
        assert_eq!(config.rate_limits[0].service, "micro-inkspeak-backend");
        assert_eq!(
            config.rate_limits[0].method,
            "podcastservice.generatecoursetranslations"
        );
        assert_eq!(config.rate_limits[0].limit, 6);
        assert_eq!(config.rate_limits[0].window_secs, 60);
        assert_eq!(config.rate_limits[1].user_id.as_deref(), Some("user-1"));
        assert_eq!(config.http_rate_limits.len(), 2);
        assert_eq!(
            config.http_rate_limits[0].method,
            "http.post./api/coach/tts"
        );
        assert_eq!(config.http_rate_limits[1].service, "*");
        assert_eq!(
            config.http_rate_limits[1].method,
            "http.get./api/podcast/audio/*"
        );
        assert!(config.requires_auth("other"));
        assert!(config.requires_user_auth("micro-rehearse-backend"));
        assert!(!config.requires_auth("agent-api"));
        assert!(config.is_public_service("Public"));
        assert!(config.allows_service("public"));
        assert!(!config.allows_service("micro-auth-backend"));
    }

    #[test]
    fn empty_auth_services_does_not_allow_unlisted_services() {
        let config =
            Config::from_lookup(|name| (name == "GATEWAY_AUTH_SERVICES").then(|| "  ".to_owned()))
                .expect("config");
        assert!(config.auth_services.is_empty());
        assert!(!config.requires_auth("micro-admin-backend"));
        assert!(!config.allows_service("micro-admin-backend"));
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

    #[test]
    fn rejects_invalid_rate_limit_rules() {
        for variable in ["GATEWAY_RATE_LIMITS", "GATEWAY_HTTP_RATE_LIMITS"] {
            for value in [
                "svc:Method:6",
                "svc:Method:0:60",
                "svc:Method:6:0",
                ":Method:6:60",
                "svc::6:60",
            ] {
                let result =
                    Config::from_lookup(|name| (name == variable).then(|| value.to_owned()));
                assert!(
                    matches!(
                        result,
                        Err(ConfigError::InvalidRateLimit {
                            variable: actual,
                            ..
                        }) if actual == variable
                    ),
                    "{variable} {value} should be rejected"
                );
            }
        }
    }
}
