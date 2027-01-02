use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    app::App,
    convert,
    domain::{ApiError, Locale},
    generated::{
        inkspeak::v1 as pb,
        services::{AppConfigServiceService, UserSettingsServiceService},
    },
    handler::user_id,
};

#[derive(Clone)]
pub struct UserSettingsHandler {
    pub app: Arc<App>,
}

#[rust_micro::async_trait]
impl UserSettingsServiceService for UserSettingsHandler {
    async fn get_settings(
        &self,
        ctx: Context,
        _request: pb::GetSettingsRequest,
    ) -> MicroResult<pb::SettingsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self.app.services.settings.get(&user_id).await {
            Ok(settings) => Ok(pb::SettingsResponse {
                settings: Some(convert::settings_to_pb(settings)),
                result: None,
            }),
            Err(error) => Ok(pb::SettingsResponse {
                settings: None,
                result: Some(ApiError::internal(error.to_string()).to_rpc_result(locale)),
            }),
        }
    }

    async fn update_settings(
        &self,
        ctx: Context,
        request: pb::UpdateSettingsRequest,
    ) -> MicroResult<pb::SettingsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let settings = convert::settings_from_pb(request.settings.unwrap_or_default());
        match self.app.services.settings.save(&user_id, &settings).await {
            Ok(settings) => Ok(pb::SettingsResponse {
                settings: Some(convert::settings_to_pb(settings)),
                result: None,
            }),
            Err(error) => Ok(pb::SettingsResponse {
                settings: None,
                result: Some(ApiError::internal(error.to_string()).to_rpc_result(locale)),
            }),
        }
    }
}

#[derive(Clone)]
pub struct AppConfigHandler {
    pub app: Arc<App>,
}

#[rust_micro::async_trait]
impl AppConfigServiceService for AppConfigHandler {
    async fn get_app_config(
        &self,
        ctx: Context,
        _request: pb::GetAppConfigRequest,
    ) -> MicroResult<pb::GetAppConfigResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        match self.app.services.podcast.config().await {
            Ok(config) => Ok(pb::GetAppConfigResponse {
                config: Some(convert::app_config_to_pb(config)),
                result: None,
            }),
            Err(error) => Ok(pb::GetAppConfigResponse {
                config: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }
}
