//! HS256 JWT issuance and verification.

use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use super::{AppError, User};

const SERVICE_ID: &str = "micro-auth-backend";
const TOKEN_TTL_DAYS: i64 = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub name: String,
    #[serde(default)]
    pub status: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    Invalid,
    Inactive,
}

pub fn generate_jwt(secret: &str, user: &User) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + chrono::Duration::days(TOKEN_TTL_DAYS);
    let claims = Claims {
        sub: user.id.clone(),
        email: user.email.clone(),
        name: user.name.clone(),
        status: user.status.clone(),
        exp: exp.timestamp() as usize,
        iat: now.timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|error| AppError::Internal(format!("JWT generation failed: {error}")))
}

pub fn verify_token(secret: &str, token: &str) -> Result<Claims, VerifyError> {
    let validation = Validation::new(Algorithm::HS256);
    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| VerifyError::Invalid)?
    .claims;
    if claims.status != "active" {
        return Err(VerifyError::Inactive);
    }
    Ok(claims)
}

pub fn micro_unauthorized(error: VerifyError) -> rust_micro::Error {
    let detail = match error {
        VerifyError::Invalid => "invalid or expired token",
        VerifyError::Inactive => "account is inactive",
    };
    rust_micro::Error::new(SERVICE_ID, 401, detail, "Unauthorized")
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    fn user(status: &str) -> User {
        let now = Utc::now();
        User {
            id: "usr_1".to_owned(),
            email: "user@example.com".to_owned(),
            name: "User One".to_owned(),
            avatar: None,
            provider: "telegram".to_owned(),
            provider_id: "1".to_owned(),
            created_at: now,
            updated_at: now,
            last_sync_at: None,
            status: status.to_owned(),
            role: "user".to_owned(),
            last_login_at: None,
            system_decks_initialized_at: None,
        }
    }

    #[test]
    fn issues_and_verifies_active_tokens() {
        let token = generate_jwt("test-secret", &user("active")).expect("token");
        let claims = verify_token("test-secret", &token).expect("claims");
        assert_eq!(claims.sub, "usr_1");
        assert_eq!(claims.status, "active");
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn rejects_wrong_secret_and_inactive_accounts() {
        let token = generate_jwt("test-secret", &user("active")).expect("token");
        assert_eq!(
            verify_token("other-secret", &token).unwrap_err(),
            VerifyError::Invalid
        );

        let disabled = generate_jwt("test-secret", &user("disabled")).expect("token");
        assert_eq!(
            verify_token("test-secret", &disabled).unwrap_err(),
            VerifyError::Inactive
        );
    }
}
