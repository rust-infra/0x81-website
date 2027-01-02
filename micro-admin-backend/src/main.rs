//! `micro-admin-backend` binary: serves admin RPCs and the internal HTTP endpoint.

use std::sync::Arc;

use micro_admin_backend::{Config, PostgresStore, Services, http, server};
use rust_micro::{Error, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let config = Config::from_env().map_err(|error| {
        Error::internal_server_error(
            "micro-admin-backend",
            format!("invalid configuration: {error}"),
        )
    })?;
    let store = PostgresStore::connect(&config.moyan_database_url, &config.rehearse_database_url)
        .await
        .map_err(|error| {
            Error::internal_server_error(
                "micro-admin-backend",
                format!("database connection failed: {error}"),
            )
        })?;
    let services = Arc::new(Services::new(config.clone(), Arc::new(store)));
    match services.recover_interrupted_jobs().await {
        Ok(recovered) if recovered > 0 => {
            tracing::info!(recovered, "recovered interrupted collect jobs");
        }
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(error = %error, "failed to recover interrupted collect jobs");
        }
    }

    let mut micro_config = rust_micro::cmd::Config::from_env_and_args()?;
    if std::env::var_os("MICRO_TRANSPORT").is_none() {
        micro_config.transport.clone_from(&config.transport);
    }
    tracing::info!(
        service = %config.service_name,
        version = %config.service_version,
        http_addr = %config.http_addr,
        transport = %config.transport,
        "micro-admin-backend starting"
    );
    let service = server::rpc(&config, micro_config, Arc::clone(&services))?;
    let http_addr = config.http_addr.clone();
    let http_task = async move {
        http::serve(&http_addr, services)
            .await
            .map_err(|error| Error::internal_server_error("micro-admin-backend", error.to_string()))
    };
    tokio::select! {
        result = service.run() => result,
        result = http_task => result,
    }
}
