//! Internal HTTP listener: health plus legacy `/api/rehearse/*` compatibility.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Query, Request, State},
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
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Deserialize;

use crate::{
    app::App,
    domain::{
        AppError,
        digital_human::{ClipCreateRequest, ProxyResponse},
        i18n::{Locale, Message, MessageKey, with_locale},
        material::MAX_UPLOAD_BYTES,
        model::{
            MaterialProfileRequest, PodcastTranslationsRequest, ScenarioDraftRequest,
            SummaryRequest, TranslateRequest, TurnRequest,
        },
        success,
    },
};

#[derive(Clone)]
struct HttpState {
    app: Arc<App>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthClaims {
    user_id: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    status: String,
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/rehearse/whoami", get(whoami))
        .route("/api/rehearse/scenarios", get(scenarios))
        .route("/api/rehearse/quota", get(quota))
        .route("/api/rehearse/turn", post(turn))
        .route("/api/rehearse/summary", post(summary))
        .route("/api/rehearse/interpret/translate", post(translate))
        .route("/api/rehearse/scenario/draft", post(draft_scenario))
        .route("/api/rehearse/material/profile", post(material_profile))
        .route(
            "/api/rehearse/material/text",
            post(material_text).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
        .route(
            "/api/rehearse/settings",
            get(get_settings).put(update_settings),
        )
        .route(
            "/api/rehearse/podcast/translations",
            post(podcast_translations),
        )
        .route(
            "/api/rehearse/podcast/translations/generate",
            post(podcast_generate),
        )
        .route("/api/rehearse/podcast/clips", post(clip_create))
        .route("/api/rehearse/podcast/clips/{key}", get(clip_status))
        .route("/api/rehearse/podcast/clips/{key}/video", get(clip_video))
        .route("/api/rehearse/podcast/poster", get(poster))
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
    let database = if state.app.store.ping().await.is_ok() {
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
            "dialect": "postgres",
            "database_defaulted": false,
        })),
    )
        .into_response()
}

async fn claims(app: &App, headers: &HeaderMap) -> Result<AuthClaims, AppError> {
    let values: Vec<_> = headers.get_all(AUTHORIZATION).iter().collect();
    let token = match values.as_slice() {
        [value] => value.to_str().ok().and_then(bearer_token),
        _ => None,
    }
    .ok_or_else(|| AppError::unauthorized(MessageKey::MissingAuthorization))?;
    let auth_url = app
        .config
        .auth_service_url
        .as_deref()
        .ok_or_else(|| AppError::unavailable(MessageKey::AuthServiceUrlMissing))?;
    let response = reqwest::Client::new()
        .post(format!(
            "{}/internal/auth/verify",
            auth_url.trim_end_matches('/')
        ))
        .json(&serde_json::json!({ "token": token }))
        .send()
        .await
        .map_err(|_| AppError::unavailable(MessageKey::AuthServiceUnavailable))?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(AppError::unauthorized(MessageKey::InvalidToken));
    }
    if !response.status().is_success() {
        return Err(AppError::unavailable(MessageKey::AuthServiceUnavailable));
    }
    let claims: AuthClaims = response
        .json()
        .await
        .map_err(|_| AppError::unavailable(MessageKey::AuthInvalidJson))?;
    if claims.status != "active" {
        return Err(AppError::unauthorized(MessageKey::AccountInactive));
    }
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

async fn whoami(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    Ok(success(serde_json::json!({
        "sub": claims.user_id,
        "email": claims.email,
        "name": claims.name,
        "status": claims.status,
    })))
}

#[derive(Debug, Deserialize)]
struct ScenariosQuery {
    language: Option<String>,
}

async fn scenarios(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Query(query): Query<ScenariosQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _claims = claims(&state.app, &headers).await?;
    let language = query
        .language
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("zh-CN");
    if !crate::domain::model::ALL_LANGUAGES.contains(&language) {
        return Err(AppError::bad_request(Message::one_of(
            "language",
            crate::domain::model::ALL_LANGUAGES,
        )));
    }
    Ok(success(state.app.catalog.list(language)))
}

async fn quota(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let (snapshot, llm_configured) = state.app.coach.quota_view(&claims.user_id).await?;
    Ok(success(serde_json::json!({
        "limit": snapshot.limit,
        "used": snapshot.used,
        "remaining": snapshot.remaining,
        "resets_at": snapshot.resets_at,
        "enabled": snapshot.enabled,
        "llm_configured": llm_configured,
    })))
}

async fn turn(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<TurnRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let response = state.app.coach.turn(&claims.user_id, request).await?;
    Ok(success(response))
}

async fn summary(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<SummaryRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _claims = claims(&state.app, &headers).await?;
    let response = state.app.coach.summary(request).await?;
    Ok(success(response))
}

async fn translate(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<TranslateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let response = state.app.coach.translate(&claims.user_id, request).await?;
    Ok(success(response))
}

async fn draft_scenario(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<ScenarioDraftRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let response = state
        .app
        .coach
        .draft_scenario(&claims.user_id, request)
        .await?;
    Ok(success(response))
}

async fn material_profile(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<MaterialProfileRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let response = state.app.material.profile(&claims.user_id, request).await?;
    Ok(success(response))
}

async fn get_settings(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let raw = state
        .app
        .store
        .user_settings_get(&claims.user_id)
        .await
        .map_err(AppError::internal)?;
    let value: serde_json::Value = raw
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| AppError::internal(error.to_string()))?
        .unwrap_or_else(|| serde_json::json!({}));
    Ok(success(value))
}

async fn update_settings(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(value): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let raw =
        serde_json::to_string(&value).map_err(|error| AppError::internal(error.to_string()))?;
    let validated = crate::domain::user_settings::validate_and_stamp(&raw)?;
    state
        .app
        .store
        .user_settings_put(&claims.user_id, &validated)
        .await
        .map_err(AppError::internal)?;
    let value: serde_json::Value =
        serde_json::from_str(&validated).map_err(|error| AppError::internal(error.to_string()))?;
    Ok(success(value))
}

async fn podcast_translations(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<PodcastTranslationsRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _claims = claims(&state.app, &headers).await?;
    let response = state.app.podcast.stored(&request).await?;
    Ok(success(response))
}

async fn podcast_generate(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<PodcastTranslationsRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let response = state
        .app
        .podcast
        .generate(&claims.user_id, &request)
        .await?;
    Ok(success(response))
}

async fn material_text(
    State(state): State<HttpState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims(&state.app, &headers).await?;
    let mut images = Vec::new();
    let mut docs: Option<(String, Vec<u8>)> = None;
    while let Some(field) = multipart.next_field().await.map_err(|error| {
        AppError::bad_request(Message::new(MessageKey::InvalidMultipart).arg("error", error))
    })? {
        let name = field.name().unwrap_or_default().to_owned();
        if name == "images" {
            let media_type = field
                .content_type()
                .filter(|value| !value.is_empty())
                .unwrap_or("image/jpeg")
                .to_owned();
            let data = field.bytes().await.map_err(|error| {
                AppError::bad_request(Message::new(MessageKey::ReadUpload).arg("error", error))
            })?;
            if data.len() > MAX_UPLOAD_BYTES {
                return Err(AppError::bad_request(MessageKey::UploadedFileTooLarge));
            }
            images.push(crate::llm::ImagePart {
                media_type,
                data_base64: STANDARD.encode(&data),
            });
        } else if name == "docs" && docs.is_none() {
            let file_name = field.file_name().unwrap_or_default().to_owned();
            let data = field.bytes().await.map_err(|error| {
                AppError::bad_request(Message::new(MessageKey::ReadUpload).arg("error", error))
            })?;
            if data.len() > MAX_UPLOAD_BYTES {
                return Err(AppError::bad_request(MessageKey::UploadedFileTooLarge));
            }
            docs = Some((file_name, data.to_vec()));
        } else {
            let _ = field.bytes().await;
        }
    }
    if !images.is_empty() {
        let response = state
            .app
            .material
            .ocr_text_response(&claims.user_id, &images)
            .await?;
        return Ok(success(response));
    }
    if let Some((file_name, data)) = docs {
        let response =
            crate::domain::material::MaterialService::document_text_response(&file_name, &data)?;
        return Ok(success(response));
    }
    Err(AppError::bad_request(MessageKey::DocsOrImagesRequired))
}

async fn clip_create(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(request): Json<ClipCreateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _claims = claims(&state.app, &headers).await?;
    let clip = state.app.digital_human.create_clip(request).await?;
    Ok(success(clip))
}

async fn clip_status(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _claims = claims(&state.app, &headers).await?;
    let clip = state.app.digital_human.get_clip(&key).await?;
    Ok(success(clip))
}

async fn clip_video(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Response, AppError> {
    let _claims = claims(&state.app, &headers).await?;
    let range = headers.get("range").and_then(|value| value.to_str().ok());
    let proxy = state.app.digital_human.video(&key, range).await?;
    Ok(proxy_response(proxy))
}

async fn poster(State(state): State<HttpState>, headers: HeaderMap) -> Result<Response, AppError> {
    let _claims = claims(&state.app, &headers).await?;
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
