//! `auth.v1.AuthService` RPC handler.

use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    domain::claims::micro_unauthorized,
    generated::{
        auth::v1::{HealthRequest, HealthResponse, VerifyTokenRequest, VerifyTokenResponse},
        services::{AuthServiceService, register_auth_service},
    },
    service::AuthDomain,
};

#[derive(Clone)]
pub struct AuthServiceHandler {
    domain: Arc<AuthDomain>,
}

pub fn register(server: &rust_micro::server::Server, domain: Arc<AuthDomain>) -> MicroResult<()> {
    register_auth_service(server, Arc::new(AuthServiceHandler { domain }))
}

#[rust_micro::async_trait]
impl AuthServiceService for AuthServiceHandler {
    async fn verify_token(
        &self,
        _ctx: Context,
        request: VerifyTokenRequest,
    ) -> MicroResult<VerifyTokenResponse> {
        match self.domain.verify_token(&request.token) {
            Ok(claims) => Ok(VerifyTokenResponse {
                user_id: claims.sub,
                email: claims.email,
                name: claims.name,
                status: claims.status,
                expires_at: claims.exp as i64,
                issued_at: claims.iat as i64,
                result: None,
            }),
            Err(error) => Err(micro_unauthorized(error)),
        }
    }

    async fn health(&self, _ctx: Context, _request: HealthRequest) -> MicroResult<HealthResponse> {
        let config = self.domain.config();
        Ok(HealthResponse {
            status: "ok".to_owned(),
            service: config.service_name.clone(),
            version: config.service_version.clone(),
            result: None,
        })
    }
}

pub use crate::generated::services::AuthServiceClient;
