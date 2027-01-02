//! Internal HTTP listener for health checks and authenticated audio downloads.

use std::{path::Path, sync::Arc};

use axum::{
    Json, Router,
    body::Body,
    extract::{Path as AxumPath, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use subtle::ConstantTimeEq;

use crate::{
    domain::{AppError, Locale, Message, MessageKey},
    services::Services,
};

#[derive(Clone)]
struct HttpState {
    services: Arc<Services>,
}

pub fn router(services: Arc<Services>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route(
            "/api/admin/files/collect-jobs/{id}/audio",
            get(download_job_audio),
        )
        .with_state(HttpState { services })
}

pub async fn serve(addr: &str, services: Arc<Services>) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(services)).await
}

async fn health(State(state): State<HttpState>) -> Response {
    let database = if state.services.ping().await.is_ok() {
        "ok"
    } else {
        "unreachable"
    };
    let status = if database == "ok" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "status": if database == "ok" { "ok" } else { "degraded" },
            "database": database,
            "dialect": "postgres"
        })),
    )
        .into_response()
}

async fn download_job_audio(
    State(state): State<HttpState>,
    dispatch_headers: HeaderMap,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if let Err(response) = authorize(&state.services, &dispatch_headers) {
        return response;
    }
    let locale = Locale::from_headers(&dispatch_headers);
    match state.services.cached_job_audio(&id).await {
        Ok((path, filename)) => {
            let bytes = match tokio::fs::read(&path).await {
                Ok(bytes) => bytes,
                Err(error) => {
                    tracing::error!(error = %error, path = %path.display(), "read cached audio");
                    return micro_error(
                        StatusCode::NOT_FOUND,
                        Message::new(MessageKey::HostedFileNotFound).render(locale),
                        locale,
                    );
                }
            };
            attachment_response(bytes, content_type(&path), &attachment_filename(&filename))
        }
        Err(error) => app_error_response(error, locale),
    }
}

fn authorize(services: &Services, headers: &HeaderMap) -> Result<(), Response> {
    let locale = Locale::from_headers(headers);
    let expected = services.config.admin_token.trim();
    if expected.is_empty() {
        return Err(micro_error(
            StatusCode::SERVICE_UNAVAILABLE,
            Message::new(MessageKey::AdminTokenNotConfigured).render(locale),
            locale,
        ));
    }
    let values: Vec<_> = headers.get_all("x-admin-token").iter().collect();
    let token = match values.as_slice() {
        [value] => value.to_str().ok().filter(|value| !value.trim().is_empty()),
        _ => None,
    };
    let Some(token) = token else {
        return Err(micro_error(
            StatusCode::UNAUTHORIZED,
            Message::new(MessageKey::AdminTokenMissing).render(locale),
            locale,
        ));
    };
    if !constant_time_eq(token.as_bytes(), expected.as_bytes()) {
        return Err(micro_error(
            StatusCode::UNAUTHORIZED,
            Message::new(MessageKey::AdminTokenInvalid).render(locale),
            locale,
        ));
    }
    Ok(())
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    bool::from(left.ct_eq(right))
}

fn micro_error(status: StatusCode, detail: String, _locale: Locale) -> Response {
    let code = i32::from(status.as_u16());
    (
        status,
        Json(serde_json::json!({
            "id": "micro-admin-backend:http",
            "code": code,
            "detail": detail,
            "status": code,
        })),
    )
        .into_response()
}

fn app_error_response(error: AppError, locale: Locale) -> Response {
    let status = StatusCode::from_u16((error.code() / 100) as u16)
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let detail = error.client_message(locale);
    micro_error(status, detail, locale)
}

fn content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("m4a") => "audio/mp4",
        Some("webm") => "audio/webm",
        Some("opus") | Some("ogg") => "audio/ogg",
        _ => "audio/mpeg",
    }
}

fn attachment_filename(filename: &str) -> String {
    let ascii_fallback: String = filename
        .chars()
        .map(|character| {
            if character.is_ascii()
                && !character.is_ascii_control()
                && character != '"'
                && character != '\\'
            {
                character
            } else {
                '_'
            }
        })
        .collect();
    let ascii_fallback = if ascii_fallback.trim_matches('_').is_empty() {
        "download".to_string()
    } else {
        ascii_fallback
    };
    let mut encoded = String::new();
    for byte in filename.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(*byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("attachment; filename=\"{ascii_fallback}\"; filename*=UTF-8''{encoded}")
}

fn attachment_response(bytes: Vec<u8>, content_type: &str, disposition: &str) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_DISPOSITION, disposition)
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attachment_header_uses_ascii_fallback_and_rfc5987() {
        let value = attachment_filename("第一课-audio.mp3");
        assert!(value.contains("filename=\"___-audio.mp3\""));
        assert!(value.contains("filename*=UTF-8''%E7%AC%AC%E4%B8%80%E8%AF%BE-audio.mp3"));
    }
}
