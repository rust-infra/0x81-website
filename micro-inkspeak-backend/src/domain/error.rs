//! API error envelope with `Accept-Language` selection.

use std::{collections::BTreeMap, fmt};

use axum::{
    Json,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use rust_micro::Context;

use crate::generated::common::v1::Result as RpcResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    ZhCn,
}

impl Locale {
    pub fn from_accept_language(raw: Option<&str>) -> Self {
        raw.and_then(match_accept_language).unwrap_or(Self::En)
    }

    pub fn from_headers(headers: &HeaderMap) -> Self {
        headers
            .get_all("accept-language")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .find_map(match_accept_language)
            .unwrap_or(Self::En)
    }

    pub fn from_ctx(ctx: &Context) -> Self {
        Self::from_accept_language(ctx.value("Accept-Language"))
    }
}

fn match_accept_language(raw: &str) -> Option<Locale> {
    for part in raw.split(',') {
        let tag = part
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if tag == "zh" || tag.starts_with("zh-") {
            return Some(Locale::ZhCn);
        }
        if tag == "en" || tag.starts_with("en-") {
            return Some(Locale::En);
        }
    }
    None
}

tokio::task_local! {
    static REQUEST_LOCALE: Locale;
}

pub async fn with_locale<F: std::future::Future>(locale: Locale, future: F) -> F::Output {
    REQUEST_LOCALE.scope(locale, future).await
}

pub fn current_locale() -> Locale {
    REQUEST_LOCALE
        .try_with(|locale| *locale)
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
struct Message {
    en: String,
    zh: String,
}

impl Message {
    fn render(&self, locale: Locale) -> String {
        match locale {
            Locale::En => self.en.clone(),
            Locale::ZhCn => self.zh.clone(),
        }
    }
}

#[derive(Debug)]
pub struct ApiError {
    code: i32,
    message: Message,
    fields: BTreeMap<String, String>,
}

impl ApiError {
    pub fn new(code: i32, en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self {
            code,
            message: Message {
                en: en.into(),
                zh: zh.into(),
            },
            fields: BTreeMap::new(),
        }
    }

    pub fn bad_request(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(40000, en, zh)
    }

    pub fn unauthorized(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(40100, en, zh)
    }

    pub fn not_found(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(40400, en, zh)
    }

    pub fn unprocessable(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(42200, en, zh)
    }

    pub fn too_many_requests(en: impl Into<String>, zh: impl Into<String>, reason: &str) -> Self {
        Self::new(42900, en, zh).with_field("reason", reason)
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        tracing::error!(detail = %detail.into(), "inkspeak internal error");
        Self::new(50000, "Internal server error", "服务器内部错误")
    }

    pub fn unavailable(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(50300, en, zh)
    }

    pub fn with_field(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }

    pub fn status(&self) -> u16 {
        (self.code / 100) as u16
    }

    pub fn client_message(&self, locale: Locale) -> String {
        if self.code >= 50000 && self.code != 50300 {
            Message {
                en: "Internal server error".into(),
                zh: "服务器内部错误".into(),
            }
            .render(locale)
        } else {
            self.message.render(locale)
        }
    }

    pub fn to_rpc_result(&self, locale: Locale) -> RpcResult {
        RpcResult {
            err_code: self.code,
            message: self.client_message(locale),
            fields: self
                .fields
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message.en)
    }
}

impl std::error::Error for ApiError {}

impl From<moyan_backend::middleware::error::AppError> for ApiError {
    fn from(error: moyan_backend::middleware::error::AppError) -> Self {
        use moyan_backend::middleware::error::AppError as MoyanError;
        match error {
            MoyanError::Unauthorized(_) => {
                ApiError::unauthorized("Unauthorized", "未登录或登录已失效")
            }
            MoyanError::BadRequest(message) => ApiError::bad_request(message, "请求参数错误"),
            MoyanError::NotFound(message) => ApiError::not_found(message, "资源不存在"),
            MoyanError::QuotaExceeded {
                limit,
                used,
                resets_at,
            } => ApiError::new(42900, "Daily coach quota exceeded", "今日教练额度已用完")
                .with_field("reason", "coach_quota_exceeded")
                .with_field("limit", limit.to_string())
                .with_field("used", used.to_string())
                .with_field("resets_at", resets_at),
            MoyanError::Unprocessable { reason, message } => {
                ApiError::unprocessable(message, "当前服务暂不支持该请求")
                    .with_field("reason", reason)
            }
            MoyanError::ServiceUnavailable(message) => {
                ApiError::unavailable(message, "服务暂时不可用")
            }
            MoyanError::Internal(detail) => ApiError::internal(detail),
            MoyanError::Repository(error) => ApiError::internal(error.to_string()),
            MoyanError::ImportFailed(_) => ApiError::bad_request("Import failed", "导入失败"),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let locale = current_locale();
        let status =
            StatusCode::from_u16(self.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut error = serde_json::Map::new();
        error.insert("code".to_owned(), serde_json::json!(status.as_u16()));
        error.insert(
            "message".to_owned(),
            serde_json::json!(self.client_message(locale)),
        );
        for (key, value) in &self.fields {
            error.insert(key.clone(), serde_json::json!(value));
        }
        (
            status,
            Json(serde_json::json!({ "success": false, "error": error })),
        )
            .into_response()
    }
}

pub fn success<T: serde::Serialize>(data: T) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "success": true, "data": data }))
}
