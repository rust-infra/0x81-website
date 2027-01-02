use async_trait::async_trait;
use axum::{body::Body, extract::Request, middleware::Next, response::Response};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::middleware::error::{AppError, AppState};
use crate::models::UserIdentity;

/// JWT claims as returned by `micro-auth-backend`'s `/internal/auth/verify`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    #[serde(rename = "userId")]
    pub sub: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub name: String,
    /// 账号状态（`active` / `disabled`）。只放行 `active`。
    #[serde(default)]
    pub status: String,
    #[serde(rename = "expiresAt", default)]
    pub exp: usize,
    #[serde(rename = "issuedAt", default)]
    pub iat: usize,
}

/// Why a bearer token could not be accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyFailure {
    Invalid,
    Inactive,
    Unavailable,
}

#[async_trait]
pub trait TokenVerifier: Send + Sync {
    async fn verify(&self, token: &str) -> Result<Claims, VerifyFailure>;
}

/// Verifies bearer tokens through `micro-auth-backend` (`/internal/auth/verify`).
///
/// `moyan-backend` no longer holds `AUTH_JWT_SECRET` or verifies JWTs locally.
pub struct RemoteTokenVerifier {
    base_url: String,
    client: reqwest::Client,
}

impl RemoteTokenVerifier {
    pub fn new(base_url: impl Into<String>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            base_url: base_url.into(),
            client,
        }
    }
}

#[async_trait]
impl TokenVerifier for RemoteTokenVerifier {
    async fn verify(&self, token: &str) -> Result<Claims, VerifyFailure> {
        let response = self
            .client
            .post(format!(
                "{}/internal/auth/verify",
                self.base_url.trim_end_matches('/')
            ))
            .json(&serde_json::json!({ "token": token }))
            .send()
            .await
            .map_err(|_| VerifyFailure::Unavailable)?;

        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            let detail = response
                .json::<serde_json::Value>()
                .await
                .ok()
                .and_then(|body| {
                    body.pointer("/error/message")
                        .and_then(|value| value.as_str())
                        .map(str::to_owned)
                })
                .unwrap_or_default();
            if detail.to_ascii_lowercase().contains("inactive") {
                return Err(VerifyFailure::Inactive);
            }
            return Err(VerifyFailure::Invalid);
        }
        if !response.status().is_success() {
            return Err(VerifyFailure::Unavailable);
        }

        let claims = response
            .json::<Claims>()
            .await
            .map_err(|_| VerifyFailure::Unavailable)?;
        if claims.status != "active" {
            return Err(VerifyFailure::Inactive);
        }
        Ok(claims)
    }
}

/// Extract token from Authorization header
fn extract_token(req: &Request<Body>) -> Option<String> {
    req.headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|auth| auth.strip_prefix("Bearer "))
        .map(|s| s.to_string())
}

/// Legacy（非 JWT）兜底认证是否允许。**默认关闭**，只给开发环境用。
///
/// 开启时，任何无法通过 auth 服务校验的 Bearer 值都会被当成「legacy token」：中间件用
/// token 的哈希当 provider_id 自动建号（见 `legacy_claims_from_token`）。也就是说
/// 线上开着它 = 任何人随手编一个 Bearer 就能读到自己名下的词库/进度数据。2026-09-18
/// 实测确认过（`Authorization: Bearer garbage` → 200），因此改成显式开关：
/// 只由 `moyan-backend/dev-run.sh` 导出 `ALLOW_LEGACY_TOKEN_AUTH=1`，
/// compose/线上不设该变量（= 关闭）。
pub fn legacy_token_auth_allowed(raw: &str) -> bool {
    matches!(
        raw.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

/// JWT authentication middleware
pub async fn jwt_middleware(mut req: Request<Body>, next: Next) -> Result<Response, AppError> {
    let state = req.extensions().get::<AppState>().cloned().ok_or_else(|| {
        AppError::Internal("AppState missing from request extensions".to_string())
    })?;

    let token = extract_token(&req)
        .ok_or_else(|| AppError::Unauthorized("Missing authorization token".to_string()))?;

    let claims = match state.auth_verifier.verify(&token).await {
        Ok(claims) => claims,
        Err(VerifyFailure::Invalid) if state.allow_legacy_token_auth => {
            warn!("Falling back to legacy token auth (ALLOW_LEGACY_TOKEN_AUTH=1，仅限开发)");
            legacy_claims_from_token(&state, &token).await?
        }
        Err(VerifyFailure::Invalid) => {
            warn!("rejecting invalid bearer token");
            return Err(AppError::Unauthorized(
                "Invalid or expired token".to_string(),
            ));
        }
        Err(VerifyFailure::Inactive) => {
            warn!("rejecting token for non-active account");
            return Err(AppError::Unauthorized("Account is inactive".to_string()));
        }
        Err(VerifyFailure::Unavailable) => {
            return Err(AppError::ServiceUnavailable(
                "Auth service unavailable".to_string(),
            ));
        }
    };

    if claims.status != "active" {
        warn!(sub = %claims.sub, status = %claims.status, "rejecting token for non-active account");
        return Err(AppError::Unauthorized("Account is inactive".to_string()));
    }

    // Store claims in request extensions for handlers to access
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

async fn legacy_claims_from_token(state: &AppState, token: &str) -> Result<Claims, AppError> {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in token.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let provider_id = format!("legacy-{hash:016x}");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as usize)
        .unwrap_or(0);
    let email = format!("{provider_id}@moyan.local");
    let user = state
        .services
        .auth
        .find_or_create_user(UserIdentity {
            provider: "legacy",
            provider_id: &provider_id,
            name: "Legacy Token User",
            email: &email,
            avatar: None,
        })
        .await?;

    Ok(Claims {
        sub: user.id,
        name: "Legacy Token User".to_string(),
        email,
        status: user.status,
        exp: now + 60 * 60 * 24 * 365,
        iat: now,
    })
}

#[cfg(test)]
pub struct TestTokenVerifier;

#[cfg(test)]
#[async_trait]
impl TokenVerifier for TestTokenVerifier {
    async fn verify(&self, token: &str) -> Result<Claims, VerifyFailure> {
        token
            .strip_prefix("test-token:")
            .map(|sub| Claims {
                sub: sub.to_string(),
                email: "test@example.com".to_string(),
                name: "Test User".to_string(),
                status: "active".to_string(),
                exp: 4_102_444_800,
                iat: 0,
            })
            .ok_or(VerifyFailure::Invalid)
    }
}

#[cfg(test)]
pub fn test_token(sub: &str) -> String {
    format!("test-token:{sub}")
}

#[cfg(test)]
mod tests {
    use super::{RemoteTokenVerifier, TokenVerifier, VerifyFailure, legacy_token_auth_allowed};

    #[test]
    fn legacy_token_auth_is_off_by_default_and_only_truthy_values_enable_it() {
        // 线上不设该变量 → 空串 → 必须关闭（否则任意 Bearer 都能过）
        assert!(!legacy_token_auth_allowed(""));
        assert!(!legacy_token_auth_allowed(" "));
        assert!(!legacy_token_auth_allowed("0"));
        assert!(!legacy_token_auth_allowed("false"));
        assert!(!legacy_token_auth_allowed("no"));
        assert!(!legacy_token_auth_allowed("garbage"));

        assert!(legacy_token_auth_allowed("1"));
        assert!(legacy_token_auth_allowed("true"));
        assert!(legacy_token_auth_allowed("TRUE"));
        assert!(legacy_token_auth_allowed("on"));
        assert!(legacy_token_auth_allowed("yes"));
        assert!(legacy_token_auth_allowed(" 1 "));
    }

    #[test]
    fn legacy_token_hash_is_stable() {
        fn legacy_provider_id(token: &str) -> String {
            let mut hash = 0xcbf29ce484222325u64;
            for byte in token.as_bytes() {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
            format!("legacy-{hash:016x}")
        }

        let first = legacy_provider_id("legacy-token");
        let second = legacy_provider_id("legacy-token");
        let third = legacy_provider_id("another-token");

        assert_eq!(first, second);
        assert_ne!(first, third);
        assert!(first.starts_with("legacy-"));
    }

    #[tokio::test]
    async fn remote_verifier_maps_auth_service_responses() {
        use axum::{Json, Router, http::StatusCode, routing::post};

        let app = Router::new().route(
            "/internal/auth/verify",
            post(
                |Json(body): Json<serde_json::Value>| async move {
                    match body["token"].as_str() {
                        Some("good") => (
                            StatusCode::OK,
                            Json(serde_json::json!({
                                "userId": "usr_1",
                                "email": "a@b.c",
                                "name": "A",
                                "status": "active",
                                "expiresAt": 4_102_444_800u64,
                                "issuedAt": 0,
                            })),
                        ),
                        Some("inactive") => (
                            StatusCode::UNAUTHORIZED,
                            Json(serde_json::json!({
                                "success": false,
                                "error": { "message": "Account is inactive" },
                            })),
                        ),
                        _ => (
                            StatusCode::UNAUTHORIZED,
                            Json(serde_json::json!({
                                "success": false,
                                "error": { "message": "Invalid or expired token" },
                            })),
                        ),
                    }
                },
            ),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind auth stub");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let verifier = RemoteTokenVerifier::new(format!("http://{addr}"));
        let claims = verifier.verify("good").await.expect("valid claims");
        assert_eq!(claims.sub, "usr_1");
        assert_eq!(claims.status, "active");
        assert_eq!(
            verifier.verify("bad").await.expect_err("invalid"),
            VerifyFailure::Invalid
        );
        assert_eq!(
            verifier.verify("inactive").await.expect_err("inactive"),
            VerifyFailure::Inactive
        );
    }
}
