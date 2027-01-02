//! rust-micro RPC server registration for Rehearse services.

use std::sync::Arc;

use rust_micro::service::Service as MicroService;

use crate::{app::App, config::Config, handler};

pub fn rpc(
    config: &Config,
    micro_config: rust_micro::cmd::Config,
    app: Arc<App>,
) -> rust_micro::Result<MicroService> {
    let service = MicroService::builder()
        .name(config.service_name.clone())
        .version(config.service_version.clone())
        .from_config(micro_config)
        .build()?;
    handler::register(service.server(), app)?;
    Ok(service)
}
