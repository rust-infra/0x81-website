//! HTTP-to-gRPC protocol gateway built on `rust-micro`.
//!
//! External clients call `ANY /api/v1` with the target service in the
//! `Micro-Service` header and the target method in the `Micro-Method` header.
//! The external protocol is JSON only (`Content-Type: application/json`):
//! the request JSON is forwarded unchanged through the configured
//! [`rust_micro::transport::Transport`] (the gRPC transport by default) and the
//! backend's JSON response is returned unchanged. Internal services own the
//! JSON encoding and decoding.

#![forbid(unsafe_code)]

pub mod config;

pub use config::{Config, ConfigError};

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::CONTENT_TYPE},
    response::Response,
    routing::{any, get},
};
use rust_micro::{Context, Error, client::Client, codec::CONTENT_TYPE_JSON};

/// Default request body limit applied to `/api/v1` (16 MiB).
pub const DEFAULT_MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

const GATEWAY_ID: &str = "micro-gateway";

/// HTTP gateway that forwards `/api/v1` requests to rust-micro services.
#[derive(Clone)]
pub struct Gateway {
    client: Client,
    max_body_bytes: usize,
}

impl Gateway {
    /// Creates a gateway forwarding through `client`.
    #[must_use]
    pub fn new(client: Client) -> Self {
        Self {
            client,
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
        }
    }

    /// Overrides the maximum accepted request body size in bytes.
    #[must_use]
    pub fn with_max_body_bytes(mut self, max_body_bytes: usize) -> Self {
        self.max_body_bytes = max_body_bytes;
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
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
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
    if !is_json_content_type(&headers) {
        return error_response(&Error::new(
            GATEWAY_ID,
            415,
            "Content-Type must be application/json",
            "Unsupported Media Type",
        ));
    }

    let context = context_from_headers(&headers);
    match gateway
        .client
        .call_raw(&context, service, endpoint, body, CONTENT_TYPE_JSON)
        .await
    {
        Ok(body) => json_response(StatusCode::OK, body),
        Err(error) => error_response(&error),
    }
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

fn context_from_headers(headers: &HeaderMap) -> Context {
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
        if let Ok(value) = value.to_str() {
            context.set_value(name.as_str(), value);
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

        let context = context_from_headers(&headers);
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

        let context = context_from_headers(&headers);
        assert!(!context.id().is_empty());
        assert_eq!(context.value("X-Trace-Id"), Some("trace-1"));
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
