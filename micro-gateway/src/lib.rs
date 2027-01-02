//! HTTP-to-gRPC protocol gateway built on `rust-micro`.
//!
//! External clients call `ANY /api/v1` with the target service in the
//! `Micro-Service` header and the target method in the `Micro-Method` header.
//! The external protocol is JSON only (`Content-Type: application/json`):
//! the request JSON is forwarded unchanged through the configured
//! [`rust_micro::transport::Transport`] (the gRPC transport by default) and the
//! backend's JSON response is returned unchanged. Internal services own the
//! JSON encoding and decoding. Services are denied by default and must be
//! explicitly listed in the admin-token, user-JWT, or public allowlist.

#![forbid(unsafe_code)]

pub mod config;
pub mod rate_limit;

pub use config::{Config, ConfigError};
pub use rate_limit::{
    RateLimitError, RateLimitExceeded, RateLimitOutcome, RateLimitRule, RateLimiter,
};

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
    routing::{any, get},
};
use rust_micro::{Context, Error, client::Client, codec::CONTENT_TYPE_JSON};
use serde::Deserialize;
use subtle::ConstantTimeEq;

/// Default request body limit applied to `/api/v1` (16 MiB).
pub const DEFAULT_MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

const GATEWAY_ID: &str = "micro-gateway";
const DEFAULT_AUTH_HEADER: &str = "X-Admin-Token";
const DEFAULT_USER_AUTH_SERVICE: &str = "micro-auth-backend";
const USER_AUTH_ENDPOINT: &str = "AuthService.VerifyToken";

#[derive(Clone, Copy)]
enum AuthLocale {
    En,
    ZhCn,
}

/// HTTP gateway that forwards `/api/v1` requests to rust-micro services.
#[derive(Clone)]
pub struct Gateway {
    client: Client,
    max_body_bytes: usize,
    auth_services: Vec<String>,
    auth_header: String,
    auth_token: String,
    public_services: Vec<String>,
    user_auth_services: Vec<String>,
    user_auth_service: String,
    rate_limiter: RateLimiter,
}

impl Gateway {
    /// Creates a gateway forwarding through `client`.
    #[must_use]
    pub fn new(client: Client) -> Self {
        Self {
            client,
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
            auth_services: Vec::new(),
            auth_header: DEFAULT_AUTH_HEADER.to_owned(),
            auth_token: String::new(),
            public_services: Vec::new(),
            user_auth_services: Vec::new(),
            user_auth_service: DEFAULT_USER_AUTH_SERVICE.to_owned(),
            rate_limiter: RateLimiter::default(),
        }
    }

    /// Overrides the maximum accepted request body size in bytes.
    #[must_use]
    pub fn with_max_body_bytes(mut self, max_body_bytes: usize) -> Self {
        self.max_body_bytes = max_body_bytes;
        self
    }

    /// Enables header-token auth for `services`.
    ///
    /// A service listed here is rejected with 503 when `token` is empty, and
    /// with 401 when the configured header is missing, repeated, or does not
    /// match. Services not listed in any allowlist are rejected with 403.
    #[must_use]
    pub fn with_auth(
        mut self,
        services: impl IntoIterator<Item = impl Into<String>>,
        header: impl Into<String>,
        token: impl Into<String>,
    ) -> Self {
        self.auth_services = services
            .into_iter()
            .map(Into::into)
            .map(|service| service.trim().to_ascii_lowercase())
            .filter(|service| !service.is_empty())
            .collect();
        let header = header.into();
        self.auth_header = if header.trim().is_empty() {
            DEFAULT_AUTH_HEADER.to_owned()
        } else {
            header.trim().to_owned()
        };
        self.auth_token = token.into();
        self
    }

    /// Allows `services` without gateway authentication.
    ///
    /// A service that also appears in an auth allowlist still requires that
    /// authentication. Services absent from all allowlists are rejected.
    #[must_use]
    pub fn with_public_services(
        mut self,
        services: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.public_services = normalize_services(services);
        self
    }

    /// Enables user JWT auth for `services` through `auth_service`.
    ///
    /// Listed services must carry `Authorization: Bearer <token>`. The
    /// gateway calls `<auth_service>` `AuthService.VerifyToken`, rejects
    /// invalid tokens with 401, and maps auth-service failures to 503.
    #[must_use]
    pub fn with_user_auth(
        mut self,
        services: impl IntoIterator<Item = impl Into<String>>,
        auth_service: impl Into<String>,
    ) -> Self {
        self.user_auth_services = normalize_services(services);
        let auth_service = auth_service.into();
        self.user_auth_service = if auth_service.trim().is_empty() {
            DEFAULT_USER_AUTH_SERVICE.to_owned()
        } else {
            auth_service.trim().to_owned()
        };
        self
    }

    /// Configures the gateway-level rate limiter.
    #[must_use]
    pub fn with_rate_limiter(mut self, rate_limiter: RateLimiter) -> Self {
        self.rate_limiter = rate_limiter;
        self
    }

    /// Builds the gateway router: `ANY /api/v1` plus `GET /health`.
    pub fn router(&self) -> Router {
        Router::new()
            .route("/api/v1", any(forward))
            .route("/health", get(health))
            .layer(DefaultBodyLimit::max(self.max_body_bytes))
            .with_state(self.clone())
    }

    /// Builds the internal router used by Caddy `forward_auth` rate-limit
    /// checks. It must only be bound to the internal listener.
    pub fn internal_router(&self) -> Router {
        Router::new()
            .route("/internal/rate-limit/{service}", get(rate_limit_direct))
            .with_state(self.clone())
    }
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn rate_limit_direct(
    State(gateway): State<Gateway>,
    Path(service): Path<String>,
    headers: HeaderMap,
) -> Response {
    let service = service.trim().to_ascii_lowercase();
    if service.is_empty() || service.len() > 64 {
        return error_response(&Error::bad_request(
            GATEWAY_ID,
            "invalid direct rate limit service",
        ));
    }
    let Some(method) = headers
        .get("x-forwarded-method")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 16)
    else {
        return error_response(&Error::bad_request(
            GATEWAY_ID,
            "missing X-Forwarded-Method header",
        ));
    };
    let Some(uri) = headers
        .get("x-forwarded-uri")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return error_response(&Error::bad_request(
            GATEWAY_ID,
            "missing X-Forwarded-Uri header",
        ));
    };
    let path = uri.split('?').next().unwrap_or(uri);
    let method_key = format!("http.{}.{}", method.to_ascii_lowercase(), path);
    let user_id = gateway.direct_rate_limit_identity(&headers).await;
    match gateway
        .rate_limiter
        .check(&service, &method_key, user_id.as_deref())
        .await
    {
        RateLimitOutcome::Allowed => StatusCode::NO_CONTENT.into_response(),
        RateLimitOutcome::Exceeded(limit) => rate_limit_error(limit, auth_locale(&headers)),
        RateLimitOutcome::Unavailable => {
            tracing::warn!(
                service,
                method = %method_key,
                "gateway direct rate limit backend unavailable"
            );
            rate_limit_unavailable_error(auth_locale(&headers))
        }
    }
}

async fn forward(State(gateway): State<Gateway>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(service) = route_header(&headers, "Micro-Service") else {
        return error_response(&Error::bad_request(
            GATEWAY_ID,
            "missing Micro-Service header",
        ));
    };
    let endpoint =
        route_header(&headers, "Micro-Method").or_else(|| route_header(&headers, "Micro-Endpoint"));
    let Some(endpoint) = endpoint else {
        return error_response(&Error::bad_request(
            GATEWAY_ID,
            "missing Micro-Method header",
        ));
    };
    let identity = match gateway.authorize(&headers, service).await {
        Ok(identity) => identity,
        Err(response) => return response,
    };
    if !is_json_content_type(&headers) {
        return error_response(&Error::new(
            GATEWAY_ID,
            415,
            "Content-Type must be application/json",
            "Unsupported Media Type",
        ));
    }
    let context = context_from_headers(&headers, identity.as_ref());
    match gateway
        .rate_limiter
        .check(
            service,
            endpoint,
            identity.as_ref().map(|user| user.user_id.as_str()),
        )
        .await
    {
        RateLimitOutcome::Allowed => {}
        RateLimitOutcome::Exceeded(limit) => {
            return rate_limit_error(limit, auth_locale(&headers));
        }
        RateLimitOutcome::Unavailable => {
            tracing::warn!(
                service,
                method = endpoint,
                "gateway rate limit backend unavailable"
            );
            return rate_limit_unavailable_error(auth_locale(&headers));
        }
    }
    match gateway
        .client
        .call_raw(&context, service, endpoint, body, CONTENT_TYPE_JSON)
        .await
    {
        Ok(body) => json_response(StatusCode::OK, body),
        Err(error) => error_response(&error),
    }
}

impl Gateway {
    fn requires_user_auth(&self, service: &str) -> bool {
        self.user_auth_services
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(service.trim()))
    }

    fn is_public_service(&self, service: &str) -> bool {
        self.public_services
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(service.trim()))
    }

    async fn authorize(
        &self,
        headers: &HeaderMap,
        service: &str,
    ) -> Result<Option<VerifiedUser>, Response> {
        let locale = auth_locale(headers);
        let requires_admin_auth = self
            .auth_services
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(service.trim()));
        let requires_user_auth = self.requires_user_auth(service);
        if !requires_admin_auth && !requires_user_auth && !self.is_public_service(service) {
            tracing::warn!(
                service,
                "gateway denied service without an allowlist policy"
            );
            return Err(auth_error(AuthFailure::ServiceNotAllowed, locale));
        }

        if requires_admin_auth {
            if self.auth_token.is_empty() {
                tracing::warn!(service, "gateway auth token is not configured");
                return Err(auth_error(AuthFailure::NotConfigured, locale));
            }
            let values: Vec<&HeaderValue> =
                headers.get_all(self.auth_header.as_str()).iter().collect();
            let provided = match values.as_slice() {
                [value] => value.to_str().ok().filter(|token| !token.is_empty()),
                _ => None,
            };
            let matches = provided
                .is_some_and(|token| token.as_bytes().ct_eq(self.auth_token.as_bytes()).into());
            if !matches {
                tracing::warn!(service, "gateway auth rejected");
                return Err(auth_error(AuthFailure::InvalidToken, locale));
            }
        }

        if !requires_user_auth {
            return Ok(None);
        }

        let Some(token) = bearer_token(headers) else {
            tracing::warn!(service, "gateway user auth rejected: missing bearer token");
            return Err(auth_error(AuthFailure::InvalidUserToken, locale));
        };
        let verified = match self.verify_user_token(token).await {
            Ok(user) => user,
            Err(UserTokenError::Invalid) => {
                tracing::warn!(service, "gateway user auth rejected");
                return Err(auth_error(AuthFailure::InvalidUserToken, locale));
            }
            Err(UserTokenError::Unavailable) => {
                tracing::warn!(service, "gateway user auth service failed");
                return Err(auth_error(AuthFailure::AuthServiceUnavailable, locale));
            }
        };
        Ok(Some(verified))
    }

    async fn verify_user_token(&self, token: &str) -> Result<VerifiedUser, UserTokenError> {
        let request_body = serde_json::to_vec(&serde_json::json!({ "token": token }))
            .map(Bytes::from)
            .map_err(|_| UserTokenError::Unavailable)?;
        let context = Context::new(rust_micro::util::unique_id(""));
        let raw = match self
            .client
            .call_raw(
                &context,
                &self.user_auth_service,
                USER_AUTH_ENDPOINT,
                request_body,
                CONTENT_TYPE_JSON,
            )
            .await
        {
            Ok(raw) => raw,
            Err(error) if error.code == 401 => return Err(UserTokenError::Invalid),
            Err(error) => {
                tracing::warn!(
                    auth_service = %self.user_auth_service,
                    error = %error,
                    "gateway user auth service failed"
                );
                return Err(UserTokenError::Unavailable);
            }
        };
        let claims: VerifyTokenResponse = serde_json::from_slice(&raw).map_err(|error| {
            tracing::warn!(
                auth_service = %self.user_auth_service,
                error = %error,
                "gateway user auth service returned invalid JSON"
            );
            UserTokenError::Unavailable
        })?;
        let user_id = claims.user_id.trim();
        if user_id.is_empty() {
            tracing::warn!(
                auth_service = %self.user_auth_service,
                "gateway user auth service returned empty user id"
            );
            return Err(UserTokenError::Unavailable);
        }
        if !claims.status.eq_ignore_ascii_case("active") {
            return Err(UserTokenError::Invalid);
        }
        Ok(VerifiedUser {
            user_id: user_id.to_owned(),
            status: claims.status,
            email: claims.email,
            name: claims.name,
        })
    }

    async fn direct_rate_limit_identity(&self, headers: &HeaderMap) -> Option<String> {
        if let Some(token) = bearer_token(headers) {
            match self.verify_user_token(token).await {
                Ok(user) => return Some(user.user_id),
                Err(UserTokenError::Invalid) => {
                    tracing::debug!("direct rate limit ignoring invalid bearer token");
                }
                Err(UserTokenError::Unavailable) => {
                    tracing::warn!(
                        auth_service = %self.user_auth_service,
                        "direct rate limit auth lookup unavailable"
                    );
                }
            }
        }
        if !self.auth_token.is_empty() {
            let values: Vec<&HeaderValue> =
                headers.get_all(self.auth_header.as_str()).iter().collect();
            if let [value] = values.as_slice()
                && value
                    .to_str()
                    .ok()
                    .is_some_and(|token| token.as_bytes().ct_eq(self.auth_token.as_bytes()).into())
            {
                return Some("admin".to_owned());
            }
        }
        client_ip_from_headers(headers).map(|ip| format!("ip:{ip}"))
    }
}

enum UserTokenError {
    Invalid,
    Unavailable,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerifyTokenResponse {
    user_id: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    status: String,
}

struct VerifiedUser {
    user_id: String,
    status: String,
    email: String,
    name: String,
}

enum AuthFailure {
    InvalidToken,
    NotConfigured,
    InvalidUserToken,
    AuthServiceUnavailable,
    ServiceNotAllowed,
}

fn auth_error(failure: AuthFailure, locale: AuthLocale) -> Response {
    let (code, status) = match failure {
        AuthFailure::InvalidToken | AuthFailure::InvalidUserToken => (401, "Unauthorized"),
        AuthFailure::NotConfigured | AuthFailure::AuthServiceUnavailable => {
            (503, "Service Unavailable")
        }
        AuthFailure::ServiceNotAllowed => (403, "Forbidden"),
    };
    error_response(&Error::new(
        GATEWAY_ID,
        code,
        auth_message(failure, locale),
        status,
    ))
}

fn auth_locale(headers: &HeaderMap) -> AuthLocale {
    let Some(raw) = headers
        .get("accept-language")
        .and_then(|value| value.to_str().ok())
    else {
        return AuthLocale::En;
    };
    for part in raw.split(',') {
        let tag = part.split(';').next().unwrap_or("").trim();
        if tag.eq_ignore_ascii_case("zh") || tag.to_ascii_lowercase().starts_with("zh-") {
            return AuthLocale::ZhCn;
        }
        if tag.eq_ignore_ascii_case("en") || tag.to_ascii_lowercase().starts_with("en-") {
            return AuthLocale::En;
        }
    }
    AuthLocale::En
}

fn auth_message(failure: AuthFailure, locale: AuthLocale) -> &'static str {
    match (failure, locale) {
        (AuthFailure::InvalidToken, AuthLocale::En) => "invalid admin token",
        (AuthFailure::InvalidToken, AuthLocale::ZhCn) => "管理员令牌无效",
        (AuthFailure::NotConfigured, AuthLocale::En) => "gateway auth token is not configured",
        (AuthFailure::NotConfigured, AuthLocale::ZhCn) => "网关未配置管理令牌",
        (AuthFailure::InvalidUserToken, AuthLocale::En) => "invalid user token",
        (AuthFailure::InvalidUserToken, AuthLocale::ZhCn) => "用户令牌无效",
        (AuthFailure::AuthServiceUnavailable, AuthLocale::En) => "auth service unavailable",
        (AuthFailure::AuthServiceUnavailable, AuthLocale::ZhCn) => "认证服务不可用",
        (AuthFailure::ServiceNotAllowed, AuthLocale::En) => "service is not allowed",
        (AuthFailure::ServiceNotAllowed, AuthLocale::ZhCn) => "网关未放行该服务",
    }
}

fn rate_limit_error(limit: RateLimitExceeded, locale: AuthLocale) -> Response {
    let message = match locale {
        AuthLocale::En => "rate limit exceeded",
        AuthLocale::ZhCn => "请求过于频繁，请稍后再试",
    };
    let mut response = error_response(&Error::new(GATEWAY_ID, 429, message, "Too Many Requests"));
    if let Ok(value) = HeaderValue::from_str(&limit.retry_after_secs.to_string()) {
        response.headers_mut().insert("retry-after", value);
    }
    response
}

fn rate_limit_unavailable_error(locale: AuthLocale) -> Response {
    let message = match locale {
        AuthLocale::En => "rate limit service unavailable",
        AuthLocale::ZhCn => "限流服务暂不可用",
    };
    error_response(&Error::new(GATEWAY_ID, 503, message, "Service Unavailable"))
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let values: Vec<&HeaderValue> = headers.get_all("authorization").iter().collect();
    let [value] = values.as_slice() else {
        return None;
    };
    let raw = value.to_str().ok()?.trim();
    let (scheme, token) = raw.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

fn client_ip_from_headers(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.split(',').next().unwrap_or(value).trim())
        .filter(|value| !value.is_empty() && value.len() <= 64)
}

fn normalize_services(services: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> {
    services
        .into_iter()
        .map(Into::into)
        .map(|service| service.trim().to_ascii_lowercase())
        .filter(|service| !service.is_empty())
        .collect()
}

fn route_header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get(name)
        .or_else(|| headers.get(format!("X-{name}")))
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn is_json_content_type(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case(CONTENT_TYPE_JSON))
}

fn context_from_headers(headers: &HeaderMap, identity: Option<&VerifiedUser>) -> Context {
    let id = headers
        .get("Micro-Id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
        .map_or_else(|| rust_micro::util::unique_id(""), ToOwned::to_owned);
    let mut context = Context::new(id);
    for (name, value) in headers {
        if is_hop_by_hop(name.as_str()) {
            continue;
        }
        if name.as_str().to_ascii_lowercase().starts_with("x-user-") {
            continue;
        }
        if identity.is_some() && name.as_str().eq_ignore_ascii_case("authorization") {
            continue;
        }
        if let Ok(value) = value.to_str() {
            context.set_value(name.as_str(), value);
        }
    }
    if let Some(identity) = identity {
        context.set_value("X-User-Id", identity.user_id.as_str());
        context.set_value("X-User-Status", identity.status.as_str());
        if !identity.email.is_empty() {
            context.set_value("X-User-Email", identity.email.as_str());
        }
        if !identity.name.is_empty() {
            context.set_value("X-User-Name", identity.name.as_str());
        }
    }
    context
}

fn is_hop_by_hop(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "host"
            | "content-length"
            | "connection"
            | "keep-alive"
            | "proxy-connection"
            | "te"
            | "trailer"
            | "transfer-encoding"
            | "upgrade"
    )
}

fn response(status: StatusCode, body: Bytes) -> Response {
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = status;
    response
}

fn json_response(status: StatusCode, body: Bytes) -> Response {
    let mut response = response(status, body);
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(CONTENT_TYPE_JSON));
    response
}

fn error_response(error: &Error) -> Response {
    let status = u16::try_from(error.code)
        .ok()
        .and_then(|code| StatusCode::from_u16(code).ok())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    json_response(status, Bytes::from(error.to_json()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_copies_request_metadata_and_ids() {
        let mut headers = HeaderMap::new();
        headers.insert("Micro-Id", HeaderValue::from_static("req-1"));
        headers.insert("X-Trace-Id", HeaderValue::from_static("trace-1"));
        headers.insert("Host", HeaderValue::from_static("gateway.test"));
        headers.insert("Content-Length", HeaderValue::from_static("5"));

        let context = context_from_headers(&headers, None);
        assert_eq!(context.id(), "req-1");
        assert_eq!(context.value("Micro-Id"), Some("req-1"));
        assert_eq!(context.value("X-Trace-Id"), Some("trace-1"));
        assert_eq!(context.value("Host"), None);
        assert_eq!(context.value("Content-Length"), None);
    }

    #[test]
    fn context_generates_an_id_when_missing() {
        let mut headers = HeaderMap::new();
        headers.insert("X-Trace-Id", HeaderValue::from_static("trace-1"));

        let context = context_from_headers(&headers, None);
        assert!(!context.id().is_empty());
        assert_eq!(context.value("X-Trace-Id"), Some("trace-1"));
    }

    #[test]
    fn context_strips_client_identity_headers_and_injects_verified_identity() {
        let mut headers = HeaderMap::new();
        headers.insert("X-User-Id", HeaderValue::from_static("attacker"));
        headers.insert("X-User-Status", HeaderValue::from_static("active"));
        headers.insert("Authorization", HeaderValue::from_static("Bearer token"));
        let identity = VerifiedUser {
            user_id: "user-1".to_owned(),
            status: "active".to_owned(),
            email: "user@example.com".to_owned(),
            name: "User One".to_owned(),
        };

        let context = context_from_headers(&headers, Some(&identity));
        assert_eq!(context.value("X-User-Id"), Some("user-1"));
        assert_eq!(context.value("X-User-Status"), Some("active"));
        assert_eq!(context.value("X-User-Email"), Some("user@example.com"));
        assert_eq!(context.value("X-User-Name"), Some("User One"));
        assert_eq!(context.value("Authorization"), None);
    }

    #[test]
    fn route_headers_trim_and_support_legacy_aliases() {
        let mut headers = HeaderMap::new();
        headers.insert("X-Micro-Service", HeaderValue::from_static(" echo "));
        headers.insert("Micro-Method", HeaderValue::from_static(" Echo.Call "));
        assert_eq!(route_header(&headers, "Micro-Service"), Some("echo"));
        assert_eq!(route_header(&headers, "Micro-Method"), Some("Echo.Call"));
        assert_eq!(route_header(&headers, "Micro-Endpoint"), None);
    }

    #[test]
    fn json_content_type_accepts_parameters_only_for_json() {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        assert!(is_json_content_type(&headers));
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        );
        assert!(is_json_content_type(&headers));
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/protobuf"),
        );
        assert!(!is_json_content_type(&headers));
        headers.remove(CONTENT_TYPE);
        assert!(!is_json_content_type(&headers));
    }
}
