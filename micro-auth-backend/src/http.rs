//! Public HTTP listener for `/api/auth/*` and `/health`, plus a separate
//! internal listener for `/internal/auth/verify`.

use std::{net::SocketAddr, sync::Arc};

use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;

use crate::{
    domain::{AppError, Claims, UserResponse, VerifyError, success},
    service::AuthDomain,
};

#[derive(Clone)]
struct AppState {
    domain: Arc<AuthDomain>,
}

pub fn public_router(domain: Arc<AuthDomain>) -> Router {
    let state = AppState { domain };
    Router::new()
        .route("/health", get(health))
        .route("/api/auth/google/callback", get(google_callback))
        .route("/api/auth/google/mobile", post(google_mobile))
        .route("/api/auth/kimi/device", post(kimi_device))
        .route("/api/auth/kimi/token", post(kimi_token))
        .route("/api/auth/kimi", post(kimi_deprecated))
        .route("/api/auth/telegram", post(telegram))
        .route("/api/auth/me", get(me))
        .route("/api/auth/stats", get(stats))
        .with_state(state)
}

pub fn internal_router(domain: Arc<AuthDomain>) -> Router {
    let state = AppState { domain };
    Router::new()
        .route("/health", get(health))
        .route("/internal/auth/verify", post(internal_verify))
        .with_state(state)
}

pub async fn serve(addr: &str, domain: Arc<AuthDomain>) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, public_router(domain)).await
}

pub async fn serve_internal(addr: &str, domain: Arc<AuthDomain>) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, internal_router(domain)).await
}

pub fn listen_addr(addr: &str) -> Result<SocketAddr, std::io::Error> {
    addr.parse::<SocketAddr>()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

#[derive(Debug, Deserialize)]
struct GoogleCallbackQuery {
    code: String,
}

async fn google_callback(
    State(state): State<AppState>,
    Query(params): Query<GoogleCallbackQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let response = state.domain.login_google_callback(&params.code).await?;
    Ok(success(response))
}

#[derive(Debug, Deserialize)]
struct GoogleMobileRequest {
    code: String,
}

async fn google_mobile(
    State(state): State<AppState>,
    Json(request): Json<GoogleMobileRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let response = state.domain.login_google_mobile(&request.code).await?;
    Ok(success(response))
}

#[derive(Debug, Deserialize)]
struct KimiDeviceRequest {
    device_id: Option<String>,
}

async fn kimi_device(
    State(state): State<AppState>,
    Json(request): Json<KimiDeviceRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let response = state.domain.kimi_device(request.device_id).await?;
    Ok(success(response))
}

#[derive(Debug, Deserialize)]
struct KimiTokenPollRequest {
    device_code: String,
    device_id: Option<String>,
}

async fn kimi_token(
    State(state): State<AppState>,
    Json(request): Json<KimiTokenPollRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let data = state
        .domain
        .kimi_token_poll(&request.device_code, request.device_id)
        .await?;
    Ok(success(data))
}

async fn kimi_deprecated() -> Response {
    (
        StatusCode::GONE,
        Json(serde_json::json!({
            "success": false,
            "error": {
                "code": 410,
                "message": "此接口已废弃：请在服务端 device flow 里完成授权 \
                            （/api/auth/kimi/device → /api/auth/kimi/token），\
                            客户端不再提交 access_token。"
            }
        })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct TelegramLoginRequest {
    init_data: String,
}

async fn telegram(
    State(state): State<AppState>,
    Json(request): Json<TelegramLoginRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let response = state.domain.login_telegram(&request.init_data).await?;
    Ok(success(response))
}

async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims_from_headers(&state.domain, &headers)?;
    let user = state
        .domain
        .current_user(&claims.sub)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;
    Ok(success(UserResponse::from(user)))
}

async fn stats(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = claims_from_headers(&state.domain, &headers)?;
    Ok(success(state.domain.stats(&claims.sub).await?))
}

#[derive(Debug, Deserialize)]
struct VerifyRequest {
    token: String,
}

async fn internal_verify(
    State(state): State<AppState>,
    Json(request): Json<VerifyRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let claims = state
        .domain
        .verify_token(&request.token)
        .map_err(verify_error)?;
    Ok(Json(serde_json::json!({
        "userId": claims.sub,
        "email": claims.email,
        "name": claims.name,
        "status": claims.status,
        "expiresAt": claims.exp,
        "issuedAt": claims.iat,
    })))
}

fn claims_from_headers(domain: &AuthDomain, headers: &HeaderMap) -> Result<Claims, AppError> {
    let values: Vec<_> = headers.get_all(AUTHORIZATION).iter().collect();
    let token = match values.as_slice() {
        [value] => value.to_str().ok().and_then(bearer_token),
        _ => None,
    }
    .ok_or_else(|| AppError::Unauthorized("Missing authorization token".into()))?;
    domain.verify_token(token).map_err(verify_error)
}

fn bearer_token(value: &str) -> Option<&str> {
    let (scheme, token) = value.trim().split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

fn verify_error(error: VerifyError) -> AppError {
    match error {
        VerifyError::Invalid => AppError::Unauthorized("Invalid or expired token".into()),
        VerifyError::Inactive => AppError::Unauthorized("Account is inactive".into()),
    }
}
