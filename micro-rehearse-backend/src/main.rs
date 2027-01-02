//! `micro-rehearse-backend` binary: RPC services + internal HTTP listener.

use std::sync::Arc;

use micro_rehearse_backend::{App, Config, PostgresStore, http, server};
use rust_micro::{Error, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let config = Config::from_env().map_err(|error| {
        Error::internal_server_error(
            "micro-rehearse-backend",
            format!("invalid configuration: {error}"),
        )
    })?;
    let database_url = config.database_url.clone().ok_or_else(|| {
        Error::internal_server_error(
            "micro-rehearse-backend",
            "REHEARSE_DATABASE_URL is required",
        )
    })?;
    let store = PostgresStore::connect(&database_url)
        .await
        .map_err(|error| {
            Error::internal_server_error(
                "micro-rehearse-backend",
                format!("database connection failed: {error}"),
            )
        })?;
    let app = Arc::new(
        App::new(config.clone(), Arc::new(store))
            .map_err(|error| Error::internal_server_error("micro-rehearse-backend", error))?,
    );

    let mut micro_config = rust_micro::cmd::Config::from_env_and_args()?;
    if std::env::var_os("MICRO_TRANSPORT").is_none() {
        micro_config.transport.clone_from(&config.transport);
    }

    tracing::info!(
        service = %config.service_name,
        version = %config.service_version,
        http_addr = %config.http_addr,
        transport = %config.transport,
        "micro-rehearse-backend starting"
    );

    let service = server::rpc(&config, micro_config, Arc::clone(&app))?;
    let http_app = Arc::clone(&app);
    let http_addr = config.http_addr.clone();
    let http_task = async move {
        http::serve(&http_addr, http_app).await.map_err(|error| {
            Error::internal_server_error("micro-rehearse-backend", error.to_string())
        })
    };

    tokio::select! {
        result = service.run() => result,
        result = http_task => result,
    }
}
