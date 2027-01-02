//! Authentication domain service: login flows, JWT issuance, and lookup.

use std::sync::Arc;

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    config::Config,
    domain::{
        AppError, AuthResponse, Claims, GoogleUserInfo, KimiDeviceResponse, KimiTokenPayload, User,
        UserIdentity, UserResponse, VerifyError, generate_jwt,
        telegram::validate_telegram_init_data, verify_token,
    },
    repository::AuthRepository,
};

const KIMI_CLIENT_ID: &str = "17e5f671-d194-4dfb-9706-5516cb48c098";
const KIMI_ISSUER: &str = "kimi-auth";

pub struct AuthDomain {
    config: Config,
    repository: Arc<dyn AuthRepository>,
    http: reqwest::Client,
}

impl AuthDomain {
    #[must_use]
    pub fn new(config: Config, repository: Arc<dyn AuthRepository>) -> Self {
        Self {
            config,
            repository,
            http: reqwest::Client::new(),
        }
    }

    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, VerifyError> {
        verify_token(&self.config.jwt_secret, token)
    }

    pub async fn current_user(&self, user_id: &str) -> Result<Option<User>, AppError> {
        Ok(self.repository.find_by_id(user_id).await?)
    }

    pub async fn stats(&self, user_id: &str) -> Result<crate::domain::UserStats, AppError> {
        Ok(self.repository.stats(user_id).await?)
    }

    pub async fn login_google_callback(&self, code: &str) -> Result<AuthResponse, AppError> {
        let user_info = self
            .exchange_google_code(
                &self.config.google_client_id,
                &self.config.google_client_secret,
                &self.config.google_redirect_url,
                code,
            )
            .await?;
        self.login_google_user(user_info).await
    }

    pub async fn login_google_mobile(&self, code: &str) -> Result<AuthResponse, AppError> {
        if self.config.google_mobile_client_id.is_empty()
            || self.config.google_mobile_client_secret.is_empty()
            || self.config.google_mobile_redirect_url.is_empty()
        {
            return Err(AppError::BadRequest(
                "Google mobile OAuth is not configured on the server".into(),
            ));
        }
        let user_info = self
            .exchange_google_code(
                &self.config.google_mobile_client_id,
                &self.config.google_mobile_client_secret,
                &self.config.google_mobile_redirect_url,
                code,
            )
            .await?;
        self.login_google_user(user_info).await
    }

    async fn login_google_user(&self, user_info: GoogleUserInfo) -> Result<AuthResponse, AppError> {
        let user = self
            .find_or_create_user(
                "google",
                &user_info.sub,
                &user_info.name,
                &user_info.email,
                user_info.picture.as_deref(),
            )
            .await?;
        self.issue_auth_response(user)
    }

    async fn exchange_google_code(
        &self,
        client_id: &str,
        client_secret: &str,
        redirect_uri: &str,
        code: &str,
    ) -> Result<GoogleUserInfo, AppError> {
        if client_id.is_empty() || client_secret.is_empty() || redirect_uri.is_empty() {
            return Err(AppError::BadRequest(
                "Google OAuth is not configured on the server".into(),
            ));
        }
        let token_response = self
            .http
            .post(&self.config.google_token_url)
            .form(&[
                ("code", code),
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("redirect_uri", redirect_uri),
                ("grant_type", "authorization_code"),
            ])
            .send()
            .await
            .map_err(|error| AppError::Internal(format!("Token exchange failed: {error}")))?;

        if !token_response.status().is_success() {
            let err_text = token_response.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Google token error: {err_text}"
            )));
        }
        let token_data: serde_json::Value = token_response.json().await?;
        let access_token = token_data["access_token"]
            .as_str()
            .ok_or_else(|| AppError::Internal("No access token in response".to_owned()))?;

        let user_info = self
            .http
            .get(&self.config.google_userinfo_url)
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|error| AppError::Internal(format!("Failed to fetch user info: {error}")))?
            .json::<GoogleUserInfo>()
            .await
            .map_err(|error| AppError::Internal(format!("Failed to parse user info: {error}")))?;
        Ok(user_info)
    }

    pub async fn kimi_device(
        &self,
        device_id: Option<String>,
    ) -> Result<KimiDeviceResponse, AppError> {
        let device_id = device_id.unwrap_or_else(|| Uuid::new_v4().to_string());
        let response = self
            .http
            .post(format!(
                "{}/api/oauth/device_authorization",
                self.config.kimi_base_url
            ))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Accept", "application/json")
            .header("X-Msh-Platform", "web")
            .header("X-Msh-Version", "1.0.0")
            .header("X-Msh-Device-Name", "MoyanRust")
            .header("X-Msh-Device-Model", "server")
            .header("X-Msh-Os-Version", "linux")
            .header("X-Msh-Device-Id", &device_id)
            .form(&[("client_id", KIMI_CLIENT_ID)])
            .send()
            .await
            .map_err(|error| AppError::Internal(format!("Kimi device auth failed: {error}")))?;

        if !response.status().is_success() {
            let err_text = response.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Kimi device auth error: {err_text}"
            )));
        }
        response
            .json::<KimiDeviceResponse>()
            .await
            .map_err(|error| AppError::Internal(format!("Parse error: {error}")))
    }

    pub async fn kimi_token_poll(
        &self,
        device_code: &str,
        device_id: Option<String>,
    ) -> Result<serde_json::Value, AppError> {
        let device_id = device_id.unwrap_or_else(|| Uuid::new_v4().to_string());
        let response = self
            .http
            .post(format!("{}/api/oauth/token", self.config.kimi_base_url))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Accept", "application/json")
            .header("X-Msh-Platform", "web")
            .header("X-Msh-Version", "1.0.0")
            .header("X-Msh-Device-Name", "MoyanRust")
            .header("X-Msh-Device-Model", "server")
            .header("X-Msh-Os-Version", "linux")
            .header("X-Msh-Device-Id", &device_id)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", device_code),
                ("client_id", KIMI_CLIENT_ID),
            ])
            .send()
            .await
            .map_err(|error| AppError::Internal(format!("Kimi token poll failed: {error}")))?;

        if !response.status().is_success() {
            let err_text = response.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(err_text));
        }
        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|error| AppError::Internal(format!("Parse error: {error}")))?;

        let Some(access_token) = data
            .get("access_token")
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned)
        else {
            return Ok(data);
        };
        let refresh_token = data
            .get("refresh_token")
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned);

        let user = match self.kimi_user_from_access_token(&access_token).await {
            Ok(user) => user,
            Err(AppError::Unauthorized(message)) => match refresh_token.as_deref() {
                Some(refresh_token) => {
                    self.kimi_user_from_refresh_verification(refresh_token, &access_token)
                        .await?
                }
                None => return Err(AppError::Unauthorized(message)),
            },
            Err(error) => return Err(error),
        };
        let token = generate_jwt(&self.config.jwt_secret, &user)?;
        Ok(serde_json::json!({
            "token": token,
            "user": UserResponse::from(user),
        }))
    }

    async fn kimi_user_from_access_token(&self, access_token: &str) -> Result<User, AppError> {
        let response = self
            .http
            .get(format!("{}/api/oauth/userinfo", self.config.kimi_base_url))
            .header("Accept", "application/json")
            .header("X-Msh-Platform", "web")
            .header("X-Msh-Version", "1.0.0")
            .header("X-Msh-Device-Name", "MoyanRust")
            .header("X-Msh-Device-Model", "server")
            .header("X-Msh-Os-Version", "linux")
            .header("Authorization", format!("Bearer {access_token}"))
            .send()
            .await
            .map_err(|error| AppError::Internal(format!("Kimi userinfo failed: {error}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let err_text = response.text().await.unwrap_or_default();
            tracing::warn!(%status, "Kimi userinfo rejected the access token");
            return Err(AppError::Unauthorized(format!(
                "Kimi rejected the access token: {err_text}"
            )));
        }
        let payload: KimiTokenPayload = response
            .json()
            .await
            .map_err(|error| AppError::Internal(format!("Parse userinfo error: {error}")))?;
        let provider_id = payload
            .sub
            .or(payload.user_id)
            .ok_or_else(|| AppError::BadRequest("Kimi userinfo missing user identifier".into()))?;
        self.kimi_user_from_identity(
            &provider_id,
            payload.name.or(payload.nickname),
            payload.email,
            payload.picture.or(payload.avatar),
        )
        .await
    }

    async fn kimi_user_from_identity(
        &self,
        provider_id: &str,
        name: Option<String>,
        email: Option<String>,
        avatar: Option<String>,
    ) -> Result<User, AppError> {
        let existing = self
            .repository
            .find_by_provider("kimi", provider_id)
            .await?;
        let name = name
            .filter(|value| !value.is_empty())
            .or_else(|| existing.as_ref().map(|user| user.name.clone()))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "Kimi User".to_owned());
        let email = email
            .filter(|value| !value.is_empty())
            .or_else(|| existing.as_ref().map(|user| user.email.clone()))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| kimi_placeholder_email(provider_id));
        let avatar = avatar
            .filter(|value| !value.is_empty())
            .or_else(|| existing.and_then(|user| user.avatar));
        self.find_or_create_user("kimi", provider_id, &name, &email, avatar.as_deref())
            .await
    }

    async fn kimi_user_from_refresh_verification(
        &self,
        refresh_token: &str,
        access_token: &str,
    ) -> Result<User, AppError> {
        let response = self
            .http
            .post(format!("{}/api/oauth/token", self.config.kimi_base_url))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Accept", "application/json")
            .header("X-Msh-Platform", "web")
            .header("X-Msh-Version", "1.0.0")
            .header("X-Msh-Device-Name", "MoyanRust")
            .header("X-Msh-Device-Model", "server")
            .header("X-Msh-Os-Version", "linux")
            .form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
                ("client_id", KIMI_CLIENT_ID),
            ])
            .send()
            .await
            .map_err(|error| {
                AppError::Internal(format!("Kimi refresh verification failed: {error}"))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            let err_text = response.text().await.unwrap_or_default();
            tracing::warn!(%status, "Kimi refused to verify the device-flow token via refresh_token");
            return Err(AppError::Unauthorized(format!(
                "Kimi rejected the access token: {err_text}"
            )));
        }

        let mut validation = Validation::new(Algorithm::HS256);
        validation.insecure_disable_signature_validation();
        validation.required_spec_claims.clear();
        validation.validate_exp = false;
        validation.validate_aud = false;
        let claims = decode::<KimiAccessTokenClaims>(
            access_token,
            &DecodingKey::from_secret(b""),
            &validation,
        )
        .map_err(|error| {
            AppError::Unauthorized(format!("Kimi access token is not a readable JWT: {error}"))
        })?
        .claims;
        if let Some(issuer) = claims.iss.as_deref()
            && issuer != KIMI_ISSUER
        {
            return Err(AppError::Unauthorized(format!(
                "Kimi access token has an unexpected issuer: {issuer}"
            )));
        }
        if let Some(token_type) = claims.token_type.as_deref()
            && token_type != "access"
        {
            return Err(AppError::Unauthorized(format!(
                "Kimi token is not an access token: type={token_type}"
            )));
        }
        let provider_id = claims.sub.or(claims.user_id).ok_or_else(|| {
            AppError::BadRequest("Kimi access token missing user identifier".into())
        })?;
        tracing::warn!(
            provider_id = %provider_id,
            "verified Kimi login via the refresh_token fallback"
        );
        self.kimi_user_from_identity(&provider_id, None, None, None)
            .await
    }

    pub async fn login_telegram(&self, init_data: &str) -> Result<AuthResponse, AppError> {
        if self.config.telegram_bot_token.is_empty() {
            return Err(AppError::ServiceUnavailable(
                "TELEGRAM_BOT_TOKEN not configured on the server".into(),
            ));
        }
        let tg_user = validate_telegram_init_data(&self.config.telegram_bot_token, init_data)?;
        let provider_id = tg_user.id.to_string();
        let email = format!("tg{provider_id}@telegram.local");
        let name = tg_user
            .first_name
            .clone()
            .map(|first| {
                tg_user
                    .last_name
                    .clone()
                    .map(|last| format!("{first} {last}"))
                    .unwrap_or(first)
            })
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Telegram User".to_owned());
        let user = self
            .find_or_create_user(
                "telegram",
                &provider_id,
                &name,
                &email,
                tg_user.photo_url.as_deref(),
            )
            .await?;
        self.issue_auth_response(user)
    }

    async fn find_or_create_user(
        &self,
        provider: &str,
        provider_id: &str,
        name: &str,
        email: &str,
        avatar: Option<&str>,
    ) -> Result<User, AppError> {
        let user = self
            .repository
            .find_or_create(UserIdentity {
                provider,
                provider_id,
                name,
                email,
                avatar,
            })
            .await?;
        self.repository.touch_last_login(&user.id).await?;
        self.maybe_ensure_moyan_user(&user.id).await?;
        Ok(user)
    }

    async fn maybe_ensure_moyan_user(&self, user_id: &str) -> Result<(), AppError> {
        let Some(base_url) = self.config.moyan_internal_url.as_deref() else {
            return Ok(());
        };
        let mut request = self
            .http
            .post(format!(
                "{}/internal/users/ensure",
                base_url.trim_end_matches('/')
            ))
            .json(&serde_json::json!({ "user_id": user_id }));
        if let Some(token) = self.config.moyan_internal_token.as_deref() {
            request = request.bearer_auth(token);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::Internal(format!("moyan user ensure failed: {error}")))?;
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Internal(format!(
                "moyan user ensure failed ({status}): {text}"
            )));
        }
        Ok(())
    }

    fn issue_auth_response(&self, user: User) -> Result<AuthResponse, AppError> {
        let token = generate_jwt(&self.config.jwt_secret, &user)?;
        Ok(AuthResponse {
            token,
            user: UserResponse::from(user),
        })
    }
}

fn kimi_placeholder_email(provider_id: &str) -> String {
    let head: String = provider_id.chars().take(8).collect();
    format!("{head}@kimi.user")
}

#[derive(Debug, Deserialize)]
struct KimiAccessTokenClaims {
    sub: Option<String>,
    user_id: Option<String>,
    iss: Option<String>,
    #[serde(rename = "type")]
    token_type: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_email_slices_chars_not_bytes() {
        assert_eq!(kimi_placeholder_email("123456789"), "12345678@kimi.user");
        assert_eq!(kimi_placeholder_email("abc"), "abc@kimi.user");
        assert_eq!(
            kimi_placeholder_email("用户名一二三四五六七八"),
            "用户名一二三四五@kimi.user"
        );
    }
}
