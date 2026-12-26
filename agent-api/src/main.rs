//! `agent-api` binary: serves the Tact agent over rust-micro's gRPC transport.

use std::sync::Arc;

use agent_api::{
    Config, RuntimeInfo, SessionManager, generated::services::register_agent, model::build_model,
    service::AgentApi,
};
use rust_micro::prelude::*;
use tact_agent_sdk::AgentBuilder;

#[tokio::main]
async fn main() -> Result<()> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let config = Config::from_env().map_err(|err| {
        Error::internal_server_error("agent-api", format!("invalid configuration: {err}"))
    })?;
    let model = build_model(&config).map_err(|err| {
        Error::internal_server_error("agent-api", format!("invalid model configuration: {err}"))
    })?;

    let info = RuntimeInfo {
        service: config.service_name.clone(),
        version: config.service_version.clone(),
        provider: config.provider.clone(),
        model: config.model.clone(),
        max_turns: config.max_turns,
    };
    let builder = AgentBuilder::new(model)
        .system_prompt(config.system_prompt.clone())
        .max_total_turns(config.max_turns);
    let manager = SessionManager::build(builder, info).map_err(|err| {
        Error::internal_server_error("agent-api", format!("failed to build agent: {err}"))
    })?;

    let mut micro_config = rust_micro::cmd::Config::from_env_and_args()?;
    if std::env::var_os("MICRO_TRANSPORT").is_none() {
        micro_config.transport.clone_from(&config.transport);
    }

    let service = Service::builder()
        .name(config.service_name.clone())
        .version(config.service_version.clone())
        .from_config(micro_config)
        .build()?;
    register_agent(service.server(), Arc::new(AgentApi::new(manager)))?;

    tracing::info!(
        service = %config.service_name,
        version = %config.service_version,
        provider = %config.provider,
        model = %config.model,
        transport = %config.transport,
        "agent API service starting"
    );
    service.run().await
}
