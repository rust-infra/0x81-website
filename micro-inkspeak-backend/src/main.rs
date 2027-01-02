//! `micro-inkspeak-backend` binary: proto RPC services + internal HTTP listener.

use std::sync::Arc;

use micro_inkspeak_backend::{
    App, Config, PostgresPodcastStore, dao::PostgresRepositories, domain::Services, handler,
};
use rust_micro::{Error, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let config = Config::from_env().map_err(|error| {
        Error::internal_server_error(
            "micro-inkspeak-backend",
            format!("invalid configuration: {error}"),
        )
    })?;
    let database_url = config.database_url.clone().ok_or_else(|| {
        Error::internal_server_error(
            "micro-inkspeak-backend",
            "INKSPEAK_DATABASE_URL is required",
        )
    })?;
    let repository = PostgresRepositories::connect(&database_url)
        .await
        .map_err(|error| {
            Error::internal_server_error(
                "micro-inkspeak-backend",
                format!("database connection failed: {error}"),
            )
        })?;
    let services = Arc::new(Services::new(Arc::new(repository)));
    let podcast_store = PostgresPodcastStore::connect(&database_url)
        .await
        .map_err(|error| {
            Error::internal_server_error(
                "micro-inkspeak-backend",
                format!("podcast store connection failed: {error}"),
            )
        })?;
    let app = Arc::new(App::new(config.clone(), services, Arc::new(podcast_store)));

    let cache_cleanup = micro_inkspeak_backend::domain::cache_cleanup::CachePruneConfig::from_env();
    tracing::info!(
        cache_dir = %cache_cleanup.cache_dir.display(),
        max_age_secs = cache_cleanup.max_age.as_secs(),
        max_bytes = cache_cleanup.max_bytes,
        interval_secs = cache_cleanup.interval.as_secs(),
        enabled = cache_cleanup.enabled(),
        "podcast cache cleanup configured"
    );
    tokio::spawn(
        micro_inkspeak_backend::domain::cache_cleanup::run_podcast_cache_pruner(cache_cleanup),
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
        internal_api = config.internal_token.is_some(),
        "micro-inkspeak-backend starting"
    );

    let service = rust_micro::service::Service::builder()
        .name(config.service_name.clone())
        .version(config.service_version.clone())
        .from_config(micro_config)
        .build()?;
    handler::register(service.server(), Arc::clone(&app))?;

    let http_app = Arc::clone(&app);
    let http_addr = config.http_addr.clone();
    let http_task = async move {
        handler::http::serve(&http_addr, http_app)
            .await
            .map_err(|error| {
                Error::internal_server_error("micro-inkspeak-backend", error.to_string())
            })
    };

    tokio::select! {
        result = service.run() => result,
        result = http_task => result,
    }
}
