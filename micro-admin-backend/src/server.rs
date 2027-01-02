//! rust-micro RPC server registration for all admin services.

use std::sync::Arc;

use rust_micro::service::Service as MicroService;

use crate::{config::Config, handler, services::Services};

pub fn rpc(
    config: &Config,
    micro_config: rust_micro::cmd::Config,
    services: Arc<Services>,
) -> rust_micro::Result<MicroService> {
    let service = MicroService::builder()
        .name(config.service_name.clone())
        .version(config.service_version.clone())
        .from_config(micro_config)
        .build()?;
    handler::register(service.server(), services)?;
    Ok(service)
}
