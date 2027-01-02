//! Internal HTTP compatibility endpoints for multipart and binary media.

use std::sync::{Arc, LazyLock};

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Request, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{
            ACCEPT_RANGES, AUTHORIZATION, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_RANGE,
            CONTENT_TYPE,
        },
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;

use crate::{
    app::App,
    domain::{ApiError, Locale, digital_human::ProxyResponse, success, with_locale},
};

const MAX_TRANSCRIBE_BYTES: usize = 10 * 1024 * 1024;
const AUTH_VERIFY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(8);

static AUTH_HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(AUTH_VERIFY_TIMEOUT)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
});

#[derive(Clone)]
struct HttpState {
    app: Arc<App>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthClaims {
    user_id: String,
    #[serde(default)]
    status: String,
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route(
            "/api/coach/transcribe",
            post(transcribe).layer(DefaultBodyLimit::max(MAX_TRANSCRIBE_BYTES)),
        )
        .route("/api/coach/tts", post(synthesize))
        .route("/api/podcast/audio/{video_id}", get(podcast_audio))
        .route("/api/inkspeak/podcast/clips/{key}/video", get(clip_video))
        .route("/api/inkspeak/podcast/poster", get(poster))
        .route("/internal/users/ensure", post(ensure_user))
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .layer(middleware::from_fn(localize_request))
        .with_state(HttpState { app })
}

async fn localize_request(request: Request, next: Next) -> Response {
    let locale = Locale::from_headers(request.headers());
    with_locale(locale, next.run(request)).await
}

pub async fn serve(addr: &str, app: Arc<App>) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(app)).await
}

async fn health(State(state): State<HttpState>) -> Response {
    let database_ok = state.app.services.health.database_is_healthy().await
        && state.app.podcast_store.ping().await.is_ok();
    let status = if database_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "status": if database_ok { "ok" } else { "degraded" },
            "database": if database_ok { "ok" } else { "unreachable" },
            "dialect": "postgres",
            "database_defaulted": false,
        })),
    )
        .into_response()
}

async fn claims(app: &App, headers: &HeaderMap) -> Result<AuthClaims, ApiError> {
    let values: Vec<_> = headers.get_all(AUTHORIZATION).iter().collect();
    let token = match values.as_slice() {
        [value] => value.to_str().ok().and_then(bearer_token),
        _ => None,
    }
    .ok_or_else(|| ApiError::unauthorized("Missing bearer token", "缺少 Bearer Token"))?;
    let auth_url = app.config.auth_service_url.as_deref().ok_or_else(|| {
        ApiError::unavailable(
            "AUTH_SERVICE_URL is not configured",
            "未配置 AUTH_SERVICE_URL",
        )
    })?;
    let response = AUTH_HTTP
        .post(format!(
            "{}/internal/auth/verify",
            auth_url.trim_end_matches('/')
        ))
        .json(&serde_json::json!({ "token": token }))
        .send()
        .await
        .map_err(|_| {
            ApiError::unavailable(
                "Authentication service is unavailable",
                "认证服务暂时不可用",
            )
        })?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(ApiError::unauthorized("Invalid token", "登录凭证无效"));
    }
    if !response.status().is_success() {
        return Err(ApiError::unavailable(
            "Authentication service is unavailable",
            "认证服务暂时不可用",
        ));
    }
    let claims: AuthClaims = response.json().await.map_err(|_| {
        ApiError::unavailable(
            "Authentication service returned invalid data",
            "认证服务返回了无效数据",
        )
    })?;
    if claims.status != "active" {
        return Err(ApiError::unauthorized("Account is inactive", "账号已停用"));
    }
    let _ = claims.user_id;
    Ok(claims)
}

fn bearer_token(value: &str) -> Option<&str> {
    let (scheme, token) = value.trim().split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

#[derive(Debug, Deserialize)]
struct EnsureUserRequest {
    user_id: String,
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in left.iter().zip(right) {
        diff |= left ^ right;
    }
    diff == 0
}

async fn ensure_user(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<EnsureUserRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let expected = state
        .app
        .config
        .internal_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or_else(|| {
            ApiError::unavailable(
                "MOYAN_INTERNAL_TOKEN is not configured",
                "未配置 MOYAN_INTERNAL_TOKEN",
            )
        })?;
    let values: Vec<_> = headers.get_all(AUTHORIZATION).iter().collect();
    let provided = match values.as_slice() {
        [value] => value.to_str().ok().and_then(bearer_token),
        _ => None,
    };
    if !provided.is_some_and(|token| constant_time_eq(token.as_bytes(), expected.as_bytes())) {
        return Err(ApiError::unauthorized(
            "Invalid internal token",
            "内部令牌无效",
        ));
    }
    let user_id = request.user_id.trim();
    if user_id.is_empty() {
        return Err(ApiError::bad_request(
            "user_id is required",
            "user_id 不能为空",
        ));
    }
    state
        .app
        .services
        .system_decks
        .ensure_available(user_id)
        .await?;
    Ok(success(serde_json::json!({ "user_id": user_id })))
}

async fn transcribe(
    State(state): State<HttpState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, ApiError> {
    let _ = claims(&state.app, &headers).await?;
    let mut audio: Option<(Vec<u8>, String)> = None;
    let mut language: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(|error| {
        ApiError::bad_request(format!("invalid multipart: {error}"), "multipart 格式无效")
    })? {
        let name = field.name().unwrap_or_default().to_string();
        let content_type = field.content_type().unwrap_or_default().to_string();
        match name.as_str() {
            "audio" => {
                let bytes = field.bytes().await.map_err(|error| {
                    ApiError::bad_request(format!("read audio: {error}"), "读取音频失败")
                })?;
                audio = Some((bytes.to_vec(), content_type));
            }
            "language" => {
                let text = field.text().await.map_err(|error| {
                    ApiError::bad_request(format!("read language: {error}"), "读取语言参数失败")
                })?;
                if !text.trim().is_empty() {
                    language = Some(text.trim().to_owned());
                }
            }
            _ => {}
        }
    }

    let (bytes, content_type) =
        audio.ok_or_else(|| ApiError::bad_request("audio is required", "缺少 audio 文件"))?;
    let result = state
        .app
        .services
        .stt
        .transcribe(&bytes, &content_type, language.as_deref())
        .await?;
    Ok(success(result))
}

#[derive(Debug, Deserialize)]
struct TtsRequest {
    pub text: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub rate: Option<i32>,
}

async fn synthesize(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<TtsRequest>,
) -> Result<Response, ApiError> {
    let _ = claims(&state.app, &headers).await?;
    let audio = state
        .app
        .services
        .tts
        .synthesize(
            &request.text,
            request.language.as_deref(),
            request.voice.as_deref(),
            request.provider.as_deref(),
            request.rate,
        )
        .await?;
    Ok((
        [
            (CONTENT_TYPE, audio.content_type),
            (CACHE_CONTROL, "no-store".to_owned()),
        ],
        audio.bytes,
    )
        .into_response())
}

async fn podcast_audio(
    State(state): State<HttpState>,
    Path(video_id): Path<String>,
) -> Result<Response, ApiError> {
    let path = state.app.services.podcast.audio_path(&video_id).await?;
    let content_type = audio_content_type(&path);
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|error| ApiError::internal(format!("read audio: {error}")))?;
    Ok(([(CONTENT_TYPE, content_type)], bytes).into_response())
}

async fn clip_video(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Response, ApiError> {
    let _ = claims(&state.app, &headers).await?;
    let range = headers.get("range").and_then(|value| value.to_str().ok());
    let proxy = state.app.digital_human.video(&key, range).await?;
    Ok(proxy_response(proxy))
}

async fn poster(State(state): State<HttpState>, headers: HeaderMap) -> Result<Response, ApiError> {
    let _ = claims(&state.app, &headers).await?;
    let proxy = state.app.digital_human.poster().await?;
    Ok(proxy_response(proxy))
}

fn proxy_response(proxy: ProxyResponse) -> Response {
    let mut response = Response::new(Body::from_stream(proxy.body.bytes_stream()));
    *response.status_mut() = StatusCode::from_u16(proxy.status).unwrap_or(StatusCode::BAD_GATEWAY);
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(proxy.content_type));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(proxy.cache_control));
    if let Some(accept_ranges) = proxy.accept_ranges {
        headers.insert(ACCEPT_RANGES, HeaderValue::from_static(accept_ranges));
    }
    if let Some(content_length) = proxy.content_length
        && let Ok(value) = HeaderValue::from_str(&content_length)
    {
        headers.insert(CONTENT_LENGTH, value);
    }
    if let Some(content_range) = proxy.content_range
        && let Ok(value) = HeaderValue::from_str(&content_range)
    {
        headers.insert(CONTENT_RANGE, value);
    }
    response
}

fn audio_content_type(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "m4a" => "audio/mp4",
        "webm" => "audio/webm",
        "opus" | "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        _ => "audio/mpeg",
    }
}
