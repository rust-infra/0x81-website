//! Business error codes and HTTP envelope helpers.

use std::{collections::BTreeMap, fmt};

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::generated::common::v1::Result as RpcResult;

use super::i18n::{Locale, Message, MessageKey, current_locale};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ErrorCode {
    BadRequest = 40000,
    Unauthorized = 40100,
    NotFound = 40400,
    Conflict = 40900,
    InvalidInput = 42200,
    TooManyRequests = 42900,
    Internal = 50000,
    Unavailable = 50301,
}

impl ErrorCode {
    pub const fn code(self) -> i32 {
        self as i32
    }

    pub const fn status(self) -> u16 {
        (self as u16) / 100
    }

    pub const fn message_key(self) -> MessageKey {
        match self {
            Self::BadRequest => MessageKey::BadRequest,
            Self::Unauthorized => MessageKey::Unauthorized,
            Self::NotFound => MessageKey::NotFound,
            Self::Conflict => MessageKey::Conflict,
            Self::InvalidInput => MessageKey::InvalidInput,
            Self::TooManyRequests => MessageKey::TooManyRequests,
            Self::Internal => MessageKey::InternalError,
            Self::Unavailable => MessageKey::ServiceUnavailable,
        }
    }

    pub const fn message(self) -> &'static str {
        self.message_key().template(Locale::En)
    }
}

#[derive(Debug)]
pub struct AppError {
    code: ErrorCode,
    message: Message,
    detail: Option<String>,
    fields: BTreeMap<String, String>,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<Message>) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
            fields: BTreeMap::new(),
            source: None,
        }
    }

    pub fn bad_request(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::BadRequest, message)
    }

    pub fn not_found(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    pub fn unauthorized(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::Unauthorized, message)
    }

    pub fn unavailable(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::Unavailable, message)
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Internal,
            message: Message::new(MessageKey::InternalError),
            detail: Some(detail.into()),
            fields: BTreeMap::new(),
            source: None,
        }
    }

    pub fn repository(error: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self {
            code: ErrorCode::Internal,
            message: Message::new(MessageKey::InternalError),
            detail: Some("Database error".to_owned()),
            fields: BTreeMap::new(),
            source: Some(Box::new(error)),
        }
    }

    pub fn too_many_requests(
        message: impl Into<Message>,
        reason: &str,
        fields: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let mut error = Self::new(ErrorCode::TooManyRequests, message);
        error.fields.insert("reason".to_owned(), reason.to_owned());
        for (key, value) in fields {
            error.fields.insert(key.into(), value.into());
        }
        error
    }

    pub fn with_field(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }

    pub fn code(&self) -> i32 {
        self.code.code()
    }

    pub fn status(&self) -> u16 {
        self.code.status()
    }

    pub fn message(&self) -> String {
        self.canonical_message()
    }

    fn canonical_message(&self) -> String {
        if self.code == ErrorCode::Internal
            && let Some(detail) = &self.detail
        {
            return detail.clone();
        }
        self.message.render(Locale::En)
    }

    pub fn client_message(&self, locale: Locale) -> String {
        if self.code == ErrorCode::Internal {
            MessageKey::InternalError.template(locale).to_owned()
        } else {
            self.message.render(locale)
        }
    }

    pub fn to_rpc_result(&self, locale: Locale) -> RpcResult {
        if self.code == ErrorCode::Internal {
            tracing::error!(error = %self, "rpc internal error");
        }
        RpcResult {
            err_code: self.code(),
            message: self.client_message(locale),
            fields: self
                .fields
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        }
    }

    pub fn to_micro_error(&self, id: impl Into<String>, locale: Locale) -> rust_micro::Error {
        let status = i32::from(self.status());
        let text = rust_micro::errors::status_text(status);
        rust_micro::Error::new(
            id,
            status,
            self.client_message(locale),
            if text.is_empty() {
                format!("status {status}")
            } else {
                text
            },
        )
    }

    fn into_response_with_locale(self, locale: Locale) -> Response {
        let status =
            StatusCode::from_u16(self.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        if self.code == ErrorCode::Internal {
            tracing::error!(error = %self, "internal error");
        }
        let message = self.client_message(locale);
        let mut error = serde_json::Map::new();
        error.insert("code".to_owned(), serde_json::json!(status.as_u16()));
        error.insert("message".to_owned(), serde_json::json!(message));
        for (key, value) in self.fields {
            error.insert(key, serde_json::json!(value));
        }
        (
            status,
            Json(serde_json::json!({ "success": false, "error": error })),
        )
            .into_response()
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.canonical_message())
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn std::error::Error + 'static))
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        self.into_response_with_locale(current_locale())
    }
}

pub fn success<T: Serialize>(data: T) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "success": true, "data": data }))
}
