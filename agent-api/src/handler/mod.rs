//! Transport handlers: map rust-micro RPC requests to the agent domain.

pub mod agent_service;

pub mod pb {
    pub use crate::generated::agent::v1::*;
}

pub use agent_service::AgentServiceClient;
