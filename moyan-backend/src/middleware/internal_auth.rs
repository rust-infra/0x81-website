use axum::{body::Body, extract::Request, middleware::Next, response::Response};

use crate::middleware::error::{AppError, AppState};

/// Guard `/internal/*` endpoints with a shared bearer token.
///
/// An empty configured token fails closed with 503 so the endpoint never runs
/// unauthenticated by accident.
pub async fn internal_token_middleware(
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let state = req
        .extensions()
        .get::<AppState>()
        .cloned()
        .ok_or_else(|| AppError::Internal("AppState missing from request extensions".to_string()))?;

    if state.internal_token.trim().is_empty() {
        return Err(AppError::ServiceUnavailable(
            "MOYAN_INTERNAL_TOKEN is not configured".to_string(),
        ));
    }

    let provided = req
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim);

    match provided {
        Some(token) if constant_time_eq(token.as_bytes(), state.internal_token.as_bytes()) => {
            Ok(next.run(req).await)
        }
        _ => Err(AppError::Unauthorized("Invalid internal token".to_string())),
    }
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::constant_time_eq;

    #[test]
    fn constant_time_eq_compares_bytes() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(!constant_time_eq(b"secret", b"secreT"));
        assert!(!constant_time_eq(b"secret", b"secret-longer"));
    }
}
