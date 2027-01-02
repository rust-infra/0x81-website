use crate::dao::{ImportErrorItem, RepositoryError};

#[derive(Debug)]
pub enum AppError {
    Unauthorized(String),
    BadRequest(String),
    NotFound(String),
    Internal(String),
    ServiceUnavailable(String),
    QuotaExceeded {
        limit: u32,
        used: u32,
        resets_at: String,
    },
    Unprocessable {
        reason: &'static str,
        message: String,
    },
    ImportFailed(Vec<ImportErrorItem>),
    Repository(RepositoryError),
}

impl From<RepositoryError> for AppError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::BadRequest(format!("JSON parse error: {error}"))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(error: reqwest::Error) -> Self {
        Self::Internal(format!("HTTP request error: {error}"))
    }
}
