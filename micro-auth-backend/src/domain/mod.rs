//! Domain models, JWT claims, errors, and provider-specific validation.

pub mod claims;
pub mod errors;
pub mod models;
pub mod telegram;

pub use claims::{Claims, VerifyError, generate_jwt, verify_token};
pub use errors::{AppError, RepositoryError, success};
pub use models::{
    AuthResponse, GoogleUserInfo, KimiDeviceResponse, KimiTokenPayload, TelegramInitUser, User,
    UserIdentity, UserResponse, UserStats,
};
