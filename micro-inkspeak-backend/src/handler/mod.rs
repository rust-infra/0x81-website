//! Proto RPC and HTTP handlers.

use std::sync::Arc;

use rust_micro::{Context, Error, Result as MicroResult};

use crate::{
    app::App,
    domain::Locale,
    generated::services::{
        register_app_config_service, register_coach_service, register_health_service,
        register_podcast_service, register_scenario_service, register_type_service,
        register_user_settings_service, register_vocabulary_service,
    },
};

pub mod coach;
pub mod health;
pub mod http;
pub mod podcast;
pub mod settings;
pub mod r#type;
pub mod vocabulary;

pub const SERVICE_ID: &str = "micro-inkspeak-backend";

pub fn register(server: &rust_micro::server::Server, app: Arc<App>) -> MicroResult<()> {
    register_vocabulary_service(
        server,
        Arc::new(vocabulary::VocabularyHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_user_settings_service(
        server,
        Arc::new(settings::UserSettingsHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_app_config_service(
        server,
        Arc::new(settings::AppConfigHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_coach_service(
        server,
        Arc::new(coach::CoachHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_scenario_service(
        server,
        Arc::new(coach::ScenarioHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_podcast_service(
        server,
        Arc::new(podcast::PodcastHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_type_service(
        server,
        Arc::new(r#type::TypeHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_health_service(server, Arc::new(health::HealthHandler { app }))?;
    Ok(())
}

pub(crate) fn user_id(ctx: &Context) -> MicroResult<String> {
    ctx.value("X-User-Id")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .ok_or_else(|| {
            Error::internal_server_error(
                SERVICE_ID,
                match Locale::from_ctx(ctx) {
                    Locale::En => "missing X-User-Id metadata",
                    Locale::ZhCn => "缺少 X-User-Id 身份信息",
                },
            )
        })
}
