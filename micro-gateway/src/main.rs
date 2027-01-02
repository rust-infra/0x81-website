//! `micro-gateway` binary: serves the HTTP gateway on `GATEWAY_LISTEN_ADDR`.

use std::sync::Arc;

use micro_gateway::{Config, Gateway, RateLimiter};
use rust_micro::{client::Client, prelude::*, selector::RandomSelector, web};

#[tokio::main]
async fn main() -> Result<()> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let config = Config::from_env().map_err(|err| {
        Error::internal_server_error("micro-gateway", format!("invalid configuration: {err}"))
    })?;
    let mut micro_config = rust_micro::cmd::Config::from_env_and_args()?;
    let transport_configured = std::env::var_os("MICRO_TRANSPORT").is_some()
        || std::env::args()
            .skip(1)
            .any(|arg| arg == "--transport" || arg.starts_with("--transport="));
    if !transport_configured {
        micro_config.transport.clone_from(&config.transport);
    }

    let registry = micro_config.build_registry()?;
    let transport = micro_config.build_transport()?;
    let client = Client::new(Arc::clone(&registry), Arc::new(RandomSelector), transport)
        .with_options(micro_config.client_options());
    let mut rate_limits = config.rate_limits.clone();
    rate_limits.extend(config.http_rate_limits.clone());
    let rate_limiter = RateLimiter::connect_redis(&config.redis_url, rate_limits)
        .await
        .map_err(|err| {
            Error::internal_server_error(
                "micro-gateway",
                format!("redis rate limiter configuration: {err}"),
            )
        })?;
    let gateway = Gateway::new(client)
        .with_max_body_bytes(config.max_body_bytes)
        .with_auth(
            config.auth_services.clone(),
            config.auth_header.clone(),
            config.auth_token.clone(),
        )
        .with_public_services(config.public_services.clone())
        .with_user_auth(
            config.user_auth_services.clone(),
            config.user_auth_service.clone(),
        )
        .with_rate_limiter(rate_limiter);
    let internal_listener = tokio::net::TcpListener::bind(&config.internal_listen_addr)
        .await
        .map_err(|err| {
            Error::internal_server_error(
                "micro-gateway",
                format!("bind internal HTTP listener: {err}"),
            )
        })?;
    let internal_router = gateway.internal_router();
    let internal_address = config.internal_listen_addr.clone();
    let internal_server = tokio::spawn(async move {
        if let Err(err) = axum::serve(internal_listener, internal_router).await {
            tracing::error!(
                error = %err,
                address = %internal_address,
                "micro-gateway internal HTTP listener failed"
            );
        }
    });
    let service = web::Service::new(config.service_name.clone(), gateway.router())
        .with_version(config.service_version.clone())
        .with_registry(Arc::clone(&registry))
        .with_address(config.listen_addr.clone());

    tracing::info!(
        service = %config.service_name,
        version = %config.service_version,
        address = %config.listen_addr,
        internal_address = %config.internal_listen_addr,
        registry = %micro_config.registry,
        transport = %micro_config.transport,
        max_body_bytes = config.max_body_bytes,
        auth_services = ?config.auth_services,
        auth_header = %config.auth_header,
        public_services = ?config.public_services,
        user_auth_services = ?config.user_auth_services,
        user_auth_service = %config.user_auth_service,
        rate_limits = ?config.rate_limits,
        http_rate_limits = ?config.http_rate_limits,
        rate_limit_backend = if config.rate_limits.is_empty() && config.http_rate_limits.is_empty() {
            "disabled"
        } else {
            "redis"
        },
        "micro gateway listening"
    );
    let result = service.run().await;
    internal_server.abort();
    result
}
