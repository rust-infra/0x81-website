//! `/api/coach/*` 用户侧接口。

use axum::Json;
use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::middleware::error::{AppError, AppState};
use crate::services::coach_scenarios;

#[derive(Debug, Deserialize)]
pub struct ScenarioQuery {
    pub locale: Option<String>,
}

pub async fn list_scenarios(
    Query(query): Query<ScenarioQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let locale = query.locale.unwrap_or_else(|| "zh-CN".to_string());
    let items = coach_scenarios::list_presets(&locale);
    Ok(Json(serde_json::json!({ "success": true, "data": items })))
}

pub async fn quota(
    State(state): State<AppState>,
    axum::Extension(claims): axum::Extension<crate::middleware::auth::Claims>,
) -> Result<Json<serde_json::Value>, AppError> {
    let (limit, used, resets_at) = state.services.coach_quota.snapshot(&claims.sub).await?;
    let settings = state.services.coach_quota.settings().await?;
    let llm = state.services.admin_collect.get_llm_settings().await?;
    let remaining = if limit == 0 {
        None
    } else {
        Some(limit.saturating_sub(used))
    };
    // 字段名沿用 stt_configured / tts_configured 兼容现有客户端，含义是
    // 「已配置且已启用」——任一条件不满足都应为 false。
    let stt_configured = state.services.stt.is_available().await;
    let tts_configured = state.services.tts.is_available().await;
    Ok(Json(serde_json::json!({
        "success": true,
        "data": {
            "limit": limit,
            "used": used,
            "remaining": remaining,
            "resets_at": resets_at,
            "enabled": settings.enabled,
            "llm_configured": llm.api_key_set && !llm.base_url.trim().is_empty() && !llm.model.trim().is_empty(),
            "stt_configured": stt_configured,
            "tts_configured": tts_configured,
        }
    })))
}

pub async fn turn(
    State(state): State<AppState>,
    axum::Extension(claims): axum::Extension<crate::middleware::auth::Claims>,
    axum::Json(req): axum::Json<crate::models::CoachTurnRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = state.services.coach.turn(&claims.sub, req).await?;
    Ok(Json(serde_json::json!({ "success": true, "data": result })))
}

pub async fn summary(
    State(state): State<AppState>,
    axum::Json(req): axum::Json<crate::models::CoachSummaryRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = state.services.coach.summary(req).await?;
    Ok(Json(serde_json::json!({ "success": true, "data": result })))
}

pub async fn scenario_draft(
    State(state): State<AppState>,
    axum::Extension(claims): axum::Extension<crate::middleware::auth::Claims>,
    axum::Json(req): axum::Json<crate::models::CoachScenarioDraftRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let scenario = state
        .services
        .coach
        .draft_scenario(&claims.sub, req)
        .await?;
    Ok(Json(
        serde_json::json!({ "success": true, "data": scenario }),
    ))
}

pub async fn interview_text(
    State(state): State<AppState>,
    axum::Extension(claims): axum::Extension<crate::middleware::auth::Claims>,
    mut multipart: axum::extract::Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    let mut docs: Vec<(String, Vec<u8>)> = Vec::new();
    let mut images: Vec<crate::services::llm_client::ImagePart> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("invalid multipart: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        let file_name = field.file_name().unwrap_or_default().to_string();
        let content_type = field.content_type().unwrap_or_default().to_string();
        let bytes = field
            .bytes()
            .await
            .map_err(|e| AppError::BadRequest(format!("read upload: {e}")))?
            .to_vec();

        match name.as_str() {
            "docs" => docs.push((file_name, bytes)),
            "images" => {
                use base64::Engine as _;
                let media_type = if content_type.is_empty() {
                    "image/jpeg".to_string()
                } else {
                    content_type
                };
                images.push(crate::services::llm_client::ImagePart {
                    media_type,
                    data_base64: base64::engine::general_purpose::STANDARD.encode(&bytes),
                });
            }
            _ => {}
        }
    }

    if !images.is_empty() {
        let text = state
            .services
            .interview_ocr
            .ocr(&claims.sub, images)
            .await?;
        return Ok(Json(serde_json::json!({
            "success": true,
            "data": {
                "text": text,
                "char_count": text.chars().count(),
                "likely_scanned": false,
                "source": "image",
            }
        })));
    }

    let (file_name, bytes) = docs
        .into_iter()
        .next()
        .ok_or_else(|| AppError::BadRequest("docs or images is required".into()))?;
    let parsed = crate::services::interview_docs::parse_document(&file_name, &bytes)?;
    Ok(Json(serde_json::json!({
        "success": true,
        "data": {
            "text": parsed.text,
            "char_count": parsed.char_count,
            "likely_scanned": parsed.likely_scanned,
            "source": "document",
        }
    })))
}

pub async fn interview_profile(
    State(state): State<AppState>,
    axum::Extension(claims): axum::Extension<crate::middleware::auth::Claims>,
    axum::Json(req): axum::Json<crate::models::InterviewProfileRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let profile = state.services.interview_profile.profile(&claims.sub, req).await?;
    Ok(Json(
        serde_json::json!({ "success": true, "data": profile }),
    ))
}

/// 语音转写：客户端上传录音（multipart `audio` 文件 + `language` 语言码），
/// 服务端用管理端配置的阿里云百炼 key 调用 ASR，回填文本。
pub async fn transcribe(
    State(state): State<AppState>,
    axum::Extension(_claims): axum::Extension<crate::middleware::auth::Claims>,
    mut multipart: axum::extract::Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    let mut audio: Option<(Vec<u8>, String)> = None;
    let mut language: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("invalid multipart: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        let content_type = field.content_type().unwrap_or_default().to_string();
        match name.as_str() {
            "audio" => {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("read audio: {e}")))?
                    .to_vec();
                audio = Some((bytes, content_type));
            }
            "language" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("read language: {e}")))?;
                if !text.trim().is_empty() {
                    language = Some(text.trim().to_string());
                }
            }
            _ => {}
        }
    }

    let (bytes, content_type) =
        audio.ok_or_else(|| AppError::BadRequest("audio is required".into()))?;
    let result = state
        .services
        .stt
        .transcribe(&bytes, &content_type, language.as_deref())
        .await?;
    Ok(Json(serde_json::json!({
        "success": true,
        "data": result,
    })))
}

#[derive(Debug, Deserialize)]
pub struct TtsRequest {
    pub text: String,
    pub language: Option<String>,
    pub voice: Option<String>,
    /// 可选覆盖管理端默认 provider（目前支持 `aliyun` / `edge`）。
    pub provider: Option<String>,
    /// 语速偏移百分比（如 -10 表示 0.9×）；目前仅 Edge 使用。
    pub rate: Option<i32>,
}

/// 语音合成：客户端发文本，服务端按管理端配置（或请求里的 provider）调 TTS，
/// 直接返回音频字节（阿里云输出 WAV，Edge 输出 MP3）。
pub async fn synthesize(
    State(state): State<AppState>,
    axum::Extension(_claims): axum::Extension<crate::middleware::auth::Claims>,
    axum::Json(req): axum::Json<TtsRequest>,
) -> Result<Response, AppError> {
    let audio = state
        .services
        .tts
        .synthesize(
            &req.text,
            req.language.as_deref(),
            req.voice.as_deref(),
            req.provider.as_deref(),
            req.rate,
        )
        .await?;
    Ok((
        [
            (header::CONTENT_TYPE, audio.content_type),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        audio.bytes,
    )
        .into_response())
}
