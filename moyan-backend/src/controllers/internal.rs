use axum::{Json, extract::State};
use serde::Deserialize;

use crate::middleware::error::{AppError, AppState, success};

#[derive(Debug, Deserialize)]
pub struct EnsureUserRequest {
    pub user_id: String,
}

/// Initialize per-user seeds (system vocabulary decks) after `micro-auth-backend`
/// creates or logs in a user.
pub async fn ensure_user(
    State(state): State<AppState>,
    Json(request): Json<EnsureUserRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let user_id = request.user_id.trim();
    if user_id.is_empty() {
        return Err(AppError::BadRequest("user_id is required".to_string()));
    }
    state
        .services
        .system_decks
        .ensure_available(user_id)
        .await?;
    Ok(success(serde_json::json!({ "user_id": user_id })))
}
