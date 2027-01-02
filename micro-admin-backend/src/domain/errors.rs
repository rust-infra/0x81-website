//! Business error codes and localized RPC result helpers.

use std::{collections::BTreeMap, fmt};

use crate::generated::common::v1::Result as RpcResult;

use super::i18n::{Locale, Message, MessageKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ErrorCode {
    BadRequest = 40000,
    Unauthorized = 40100,
    Forbidden = 40300,
    NotFound = 40400,
    Conflict = 40900,
    InvalidInput = 42200,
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
}

#[derive(Debug)]
pub struct AppError {
    code: ErrorCode,
    message: Message,
    detail: Option<String>,
    fields: BTreeMap<String, String>,
    import_errors: Vec<super::model::ImportErrorItem>,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<Message>) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
            fields: BTreeMap::new(),
            import_errors: Vec::new(),
            source: None,
        }
    }

    pub fn bad_request(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::BadRequest, message)
    }

    pub fn invalid_input(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::InvalidInput, message)
    }

    pub fn unauthorized(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::Unauthorized, message)
    }

    pub fn not_found(message: impl Into<Message>) -> Self {
        Self::new(ErrorCode::NotFound, message)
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
            import_errors: Vec::new(),
            source: None,
        }
    }

    pub fn repository(error: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self {
            code: ErrorCode::Internal,
            message: Message::new(MessageKey::InternalError),
            detail: Some("Database error".to_owned()),
            fields: BTreeMap::new(),
            import_errors: Vec::new(),
            source: Some(Box::new(error)),
        }
    }

    pub fn import_failed(
        import_errors: Vec<super::model::ImportErrorItem>,
        locale: Locale,
    ) -> Self {
        let mut error = Self::new(
            ErrorCode::InvalidInput,
            Message::new(MessageKey::ImportValidationFailed),
        );
        for item in &import_errors {
            let key = format!("errors.{}.{}", item.sheet, item.row);
            error.fields.insert(key, item.message.clone());
        }
        if locale == Locale::ZhCn {
            error.fields.insert(
                "count".to_owned(),
                format!("共 {} 条导入错误", import_errors.len()),
            );
        } else {
            error.fields.insert(
                "count".to_owned(),
                format!("{} import error(s)", import_errors.len()),
            );
        }
        error.import_errors = import_errors;
        error
    }

    pub fn with_field(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }

    pub fn code(&self) -> i32 {
        self.code.code()
    }

    pub fn import_errors(&self) -> &[super::model::ImportErrorItem] {
        &self.import_errors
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
            tracing::error!(error = %self, detail = ?self.detail, "admin rpc internal error");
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
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(detail) = &self.detail {
            write!(formatter, "{}: {}", self.message.render(Locale::En), detail)
        } else {
            formatter.write_str(&self.message.render(Locale::En))
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn std::error::Error + 'static))
    }
}
