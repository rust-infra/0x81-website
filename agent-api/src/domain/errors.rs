//! Errors shared by the agent API: what went wrong, not how to report it.

use std::{collections::BTreeMap, error::Error as StdError, fmt};

use tact_agent_sdk::KernelError;

use crate::generated::common::v1::Result as RpcResult;

/// Built-in public business error codes.
///
/// The first three digits are the HTTP status and the last two identify the
/// business condition within that status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ErrorCode {
    /// Malformed request.
    BadRequest = 40000,
    /// Requested session does not exist.
    NotFound = 40400,
    /// Operation conflicts with the current state.
    Conflict = 40900,
    /// Field validation failed.
    InvalidInput = 42200,
    /// Unexpected internal failure.
    Internal = 50000,
    /// Upstream or runtime dependency is unavailable.
    Unavailable = 50301,
}

impl ErrorCode {
    /// Numeric `common.v1.Result.err_code`.
    #[must_use]
    pub const fn code(self) -> i32 {
        self as i32
    }

    /// HTTP status derived from the first three digits.
    #[must_use]
    pub const fn status(self) -> u16 {
        (self as u16) / 100
    }

    /// Default human-readable message.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::BadRequest => "bad request",
            Self::NotFound => "not found",
            Self::Conflict => "conflict",
            Self::InvalidInput => "invalid input",
            Self::Internal => "internal error",
            Self::Unavailable => "service unavailable",
        }
    }

    /// Finds a built-in code by number.
    #[must_use]
    pub const fn from_code(value: i32) -> Option<Self> {
        Some(match value {
            40000 => Self::BadRequest,
            40400 => Self::NotFound,
            40900 => Self::Conflict,
            42200 => Self::InvalidInput,
            50000 => Self::Internal,
            50301 => Self::Unavailable,
            _ => return None,
        })
    }
}

/// An agent API failure with its public business code.
#[derive(Debug)]
pub struct AppError {
    code: ErrorCode,
    message: String,
    fields: Option<BTreeMap<String, String>>,
    source: Option<Box<dyn StdError + Send + Sync>>,
}

impl AppError {
    /// Builds an error with an explicit code and message.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fields: None,
            source: None,
        }
    }

    /// Builds a not-found error.
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    /// Builds a field-validation error.
    #[must_use]
    pub fn validation(fields: BTreeMap<String, String>) -> Self {
        let message = format!(
            "invalid input: {}",
            fields.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        Self {
            code: ErrorCode::InvalidInput,
            message,
            fields: Some(fields),
            source: None,
        }
    }

    /// Builds an internal error from a source.
    pub fn internal(source: impl StdError + Send + Sync + 'static) -> Self {
        Self {
            code: ErrorCode::Internal,
            message: ErrorCode::Internal.message().to_owned(),
            fields: None,
            source: Some(Box::new(source)),
        }
    }

    /// Maps a Tact kernel failure onto the public error codes.
    #[must_use]
    pub fn from_kernel(error: KernelError) -> Self {
        match error {
            KernelError::Cancelled => Self::new(ErrorCode::Conflict, "run cancelled"),
            KernelError::Model(error) => Self::new(ErrorCode::Unavailable, error.to_string()),
            other => Self::new(ErrorCode::Internal, other.to_string()),
        }
    }

    /// Business error code.
    #[must_use]
    pub fn error_code(&self) -> ErrorCode {
        self.code
    }

    /// Numeric `common.v1.Result.err_code`.
    #[must_use]
    pub fn code(&self) -> i32 {
        self.code.code()
    }

    /// Human-readable message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Message safe to show to clients.
    #[must_use]
    pub fn client_message(&self) -> &str {
        if self.is_internal() {
            "internal server error"
        } else {
            &self.message
        }
    }

    /// HTTP status derived from the error code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.code.status()
    }

    /// Field-level validation details.
    #[must_use]
    pub fn fields(&self) -> Option<&BTreeMap<String, String>> {
        self.fields.as_ref()
    }

    /// Whether this is an unexpected internal error.
    #[must_use]
    pub fn is_internal(&self) -> bool {
        self.code == ErrorCode::Internal
    }

    /// Renders the error as a `common.v1.Result`.
    #[must_use]
    pub fn to_rpc_result(&self) -> RpcResult {
        RpcResult {
            err_code: self.code(),
            message: self.client_message().to_owned(),
            fields: self
                .fields
                .as_ref()
                .map(|fields| {
                    fields
                        .iter()
                        .map(|(field, message)| (field.clone(), message.clone()))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// Rebuilds an error from a `common.v1.Result`.
    #[must_use]
    pub fn from_rpc_result(result: &RpcResult) -> Self {
        let Some(code) = ErrorCode::from_code(result.err_code) else {
            return Self::new(
                ErrorCode::Internal,
                format!("unknown RPC result err_code: {}", result.err_code),
            );
        };
        let fields: BTreeMap<String, String> = result
            .fields
            .iter()
            .map(|(field, message)| (field.clone(), message.clone()))
            .collect();
        if code == ErrorCode::InvalidInput && !fields.is_empty() {
            return Self {
                code,
                message: if result.message.is_empty() {
                    code.message().to_owned()
                } else {
                    result.message.clone()
                },
                fields: Some(fields),
                source: None,
            };
        }
        let message = if result.message.is_empty() {
            code.message().to_owned()
        } else {
            result.message.clone()
        };
        Self::new(code, message)
    }

    /// Converts to the rust-micro error envelope used for streaming and
    /// framework-level failures.
    #[must_use]
    pub fn to_micro_error(&self, id: impl Into<String>) -> rust_micro::Error {
        let status = i32::from(self.status());
        let mut text = rust_micro::errors::status_text(status);
        if text.is_empty() {
            text = format!("status {status}");
        }
        rust_micro::Error::new(id, status, self.client_message().to_owned(), text)
    }

    /// Converts a rust-micro error envelope into the closest public code.
    #[must_use]
    pub fn from_micro_error(error: rust_micro::Error) -> Self {
        let message = error.detail;
        match error.code {
            400 => Self::new(ErrorCode::BadRequest, message),
            404 => Self::new(ErrorCode::NotFound, message),
            409 => Self::new(ErrorCode::Conflict, message),
            422 => Self::new(ErrorCode::InvalidInput, message),
            503 => Self::new(ErrorCode::Unavailable, message),
            _ => Self::new(ErrorCode::Internal, message),
        }
    }
}

impl From<ErrorCode> for AppError {
    fn from(code: ErrorCode) -> Self {
        Self::new(code, code.message())
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl StdError for AppError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn StdError + 'static))
    }
}
