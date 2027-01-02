//! `micro-auth-backend` binary: serves the RPC service and internal HTTP API.

use std::sync::Arc;

use micro_auth_backend::{AuthDomain, Config, PostgresAuthRepository, http, server};
use rust_micro::{Error, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let config = Config::from_env().map_err(|error| {
        Error::internal_server_error(
            "micro-auth-backend",
            format!("invalid configuration: {error}"),
        )
    })?;
    let database_url = config.database_url.clone().ok_or_else(|| {
        Error::internal_server_error("micro-auth-backend", "AUTH_DATABASE_URL is required")
    })?;
    let repository = PostgresAuthRepository::connect(&database_url)
        .await
        .map_err(|error| {
            Error::internal_server_error(
                "micro-auth-backend",
                format!("database connection failed: {error}"),
            )
        })?;
    let domain = Arc::new(AuthDomain::new(config.clone(), Arc::new(repository)));

    let mut micro_config = rust_micro::cmd::Config::from_env_and_args()?;
    if std::env::var_os("MICRO_TRANSPORT").is_none() {
        micro_config.transport.clone_from(&config.transport);
    }

    tracing::info!(
        service = %config.service_name,
        version = %config.service_version,
        http_addr = %config.http_addr,
        internal_http_addr = %config.internal_http_addr,
        transport = %config.transport,
        "micro-auth-backend starting"
    );

    let service = server::rpc(&config, micro_config, Arc::clone(&domain))?;
    let http_domain = Arc::clone(&domain);
    let http_addr = config.http_addr.clone();
    let http_task = async move {
        http::serve(&http_addr, http_domain)
            .await
            .map_err(|error| Error::internal_server_error("micro-auth-backend", error.to_string()))
    };
    let internal_http_domain = Arc::clone(&domain);
    let internal_http_addr = config.internal_http_addr.clone();
    let internal_http_task = async move {
        http::serve_internal(&internal_http_addr, internal_http_domain)
            .await
            .map_err(|error| Error::internal_server_error("micro-auth-backend", error.to_string()))
    };

    tokio::select! {
        result = service.run() => result,
        result = http_task => result,
        result = internal_http_task => result,
    }
}
