//! The agent-api rust-micro service: `AgentService` over the gRPC transport.

use std::sync::Arc;

use rust_micro::service::Service as MicroService;

use crate::{config::Config, domain::SessionManager, handler::agent_service};

/// Canonical rust-micro service name.
pub const NAME: &str = "agent-api";

/// Builds the rust-micro service that exposes `AgentService`.
///
/// # Errors
/// Fails when the service cannot be built or the handlers cannot be registered.
pub fn rpc(
    config: &Config,
    micro_config: rust_micro::cmd::Config,
    manager: Arc<SessionManager>,
) -> rust_micro::Result<MicroService> {
    let service = MicroService::builder()
        .name(config.service_name.clone())
        .version(config.service_version.clone())
        .from_config(micro_config)
        .build()?;
    agent_service::register(service.server(), manager)?;
    Ok(service)
}
