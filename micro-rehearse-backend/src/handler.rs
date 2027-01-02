//! Proto RPC handlers for all Rehearse services.

use std::sync::Arc;

use rust_micro::{Context, Error, Result as MicroResult};

use crate::{
    app::App,
    domain::{AppError, Locale, Message, MessageKey, model::ScenarioDraftRequest},
    generated::{
        rehearse::v1 as pb,
        services::{
            CoachServiceService, HealthServiceService, MaterialServiceService,
            PodcastServiceService, ScenarioServiceService, UserSettingsServiceService,
            register_coach_service, register_health_service, register_material_service,
            register_podcast_service, register_scenario_service, register_user_settings_service,
        },
    },
};

const SERVICE_ID: &str = "micro-rehearse-backend";

pub fn register(server: &rust_micro::server::Server, app: Arc<App>) -> MicroResult<()> {
    register_coach_service(
        server,
        Arc::new(CoachHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_scenario_service(
        server,
        Arc::new(ScenarioHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_material_service(
        server,
        Arc::new(MaterialHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_user_settings_service(
        server,
        Arc::new(UserSettingsHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_podcast_service(
        server,
        Arc::new(PodcastHandler {
            app: Arc::clone(&app),
        }),
    )?;
    register_health_service(server, Arc::new(HealthHandler { app }))?;
    Ok(())
}

fn user_id(ctx: &Context) -> Result<String, Error> {
    ctx.value("X-User-Id")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .ok_or_else(|| {
            Error::internal_server_error(
                SERVICE_ID,
                Locale::from_ctx(ctx).text(MessageKey::MissingIdentity),
            )
        })
}

fn header(ctx: &Context, name: &str) -> String {
    ctx.value(name).unwrap_or_default().to_owned()
}

#[derive(Clone)]
struct CoachHandler {
    app: Arc<App>,
}

#[rust_micro::async_trait]
impl CoachServiceService for CoachHandler {
    async fn who_am_i(
        &self,
        ctx: Context,
        _request: pb::WhoAmIRequest,
    ) -> MicroResult<pb::WhoAmIResponse> {
        Ok(pb::WhoAmIResponse {
            sub: user_id(&ctx)?,
            email: header(&ctx, "X-User-Email"),
            name: header(&ctx, "X-User-Name"),
            status: header(&ctx, "X-User-Status"),
            result: None,
        })
    }

    async fn get_quota(
        &self,
        ctx: Context,
        _request: pb::GetQuotaRequest,
    ) -> MicroResult<pb::GetQuotaResponse> {
        let user_id = user_id(&ctx)?;
        match self.app.coach.quota_view(&user_id).await {
            Ok((snapshot, llm_configured)) => Ok(pb::GetQuotaResponse {
                limit: snapshot.limit,
                used: snapshot.used,
                remaining: snapshot.remaining,
                resets_at: snapshot.resets_at,
                enabled: snapshot.enabled,
                llm_configured,
                result: None,
            }),
            Err(error) => Ok(pb::GetQuotaResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn turn(&self, ctx: Context, request: pb::TurnRequest) -> MicroResult<pb::TurnResponse> {
        let user_id = user_id(&ctx)?;
        match self.app.coach.turn(&user_id, request.into()).await {
            Ok(response) => Ok(response.into()),
            Err(error) => Ok(pb::TurnResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn summary(
        &self,
        ctx: Context,
        request: pb::SummaryRequest,
    ) -> MicroResult<pb::SummaryResponse> {
        let _ = user_id(&ctx)?;
        match self.app.coach.summary(request.into()).await {
            Ok(response) => Ok(response.into()),
            Err(error) => Ok(pb::SummaryResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn translate(
        &self,
        ctx: Context,
        request: pb::TranslateRequest,
    ) -> MicroResult<pb::TranslateResponse> {
        let user_id = user_id(&ctx)?;
        match self
            .app
            .coach
            .translate(
                &user_id,
                crate::domain::model::TranslateRequest { text: request.text },
            )
            .await
        {
            Ok(response) => Ok(pb::TranslateResponse {
                translation: response.translation,
                result: None,
            }),
            Err(error) => Ok(pb::TranslateResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn draft_scenario(
        &self,
        ctx: Context,
        request: pb::DraftScenarioRequest,
    ) -> MicroResult<pb::DraftScenarioResponse> {
        let user_id = user_id(&ctx)?;
        match self
            .app
            .coach
            .draft_scenario(
                &user_id,
                ScenarioDraftRequest {
                    description: request.description,
                    language: request.language,
                },
            )
            .await
        {
            Ok(scenario) => Ok(pb::DraftScenarioResponse {
                scenario: Some(scenario.into()),
                result: None,
            }),
            Err(error) => Ok(pb::DraftScenarioResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }
}

#[derive(Clone)]
struct ScenarioHandler {
    app: Arc<App>,
}

#[rust_micro::async_trait]
impl ScenarioServiceService for ScenarioHandler {
    async fn list_scenarios(
        &self,
        ctx: Context,
        request: pb::ListScenariosRequest,
    ) -> MicroResult<pb::ListScenariosResponse> {
        let language = if request.language.trim().is_empty() {
            "zh-CN"
        } else {
            request.language.trim()
        };
        if !crate::domain::model::ALL_LANGUAGES.contains(&language) {
            let error = AppError::bad_request(Message::one_of(
                "language",
                crate::domain::model::ALL_LANGUAGES,
            ));
            return Ok(pb::ListScenariosResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            });
        }
        Ok(pb::ListScenariosResponse {
            scenarios: self
                .app
                .catalog
                .list(language)
                .into_iter()
                .map(Into::into)
                .collect(),
            result: None,
        })
    }
}

#[derive(Clone)]
struct MaterialHandler {
    app: Arc<App>,
}

#[rust_micro::async_trait]
impl MaterialServiceService for MaterialHandler {
    async fn profile(
        &self,
        ctx: Context,
        request: pb::MaterialProfileRequest,
    ) -> MicroResult<pb::MaterialProfileResponse> {
        let user_id = user_id(&ctx)?;
        match self
            .app
            .material
            .profile(
                &user_id,
                crate::domain::model::MaterialProfileRequest {
                    kind: request.kind,
                    text: request.text,
                },
            )
            .await
        {
            Ok(response) => Ok(pb::MaterialProfileResponse {
                kind: response.kind,
                profile: response.profile,
                result: None,
            }),
            Err(error) => Ok(pb::MaterialProfileResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }
}

#[derive(Clone)]
struct UserSettingsHandler {
    app: Arc<App>,
}

#[rust_micro::async_trait]
impl UserSettingsServiceService for UserSettingsHandler {
    async fn get_settings(
        &self,
        ctx: Context,
        _request: pb::GetSettingsRequest,
    ) -> MicroResult<pb::GetSettingsResponse> {
        let user_id = user_id(&ctx)?;
        match self.app.store.user_settings_get(&user_id).await {
            Ok(raw) => Ok(pb::GetSettingsResponse {
                settings_json: raw.unwrap_or_else(|| "{}".to_owned()),
                result: None,
            }),
            Err(error) => Ok(pb::GetSettingsResponse {
                result: Some(AppError::internal(error).to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn update_settings(
        &self,
        ctx: Context,
        request: pb::UpdateSettingsRequest,
    ) -> MicroResult<pb::UpdateSettingsResponse> {
        let user_id = user_id(&ctx)?;
        let validated =
            match crate::domain::user_settings::validate_and_stamp(&request.settings_json) {
                Ok(value) => value,
                Err(error) => {
                    return Ok(pb::UpdateSettingsResponse {
                        result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                        ..Default::default()
                    });
                }
            };
        match self.app.store.user_settings_put(&user_id, &validated).await {
            Ok(()) => Ok(pb::UpdateSettingsResponse {
                settings_json: validated,
                result: None,
            }),
            Err(error) => Ok(pb::UpdateSettingsResponse {
                result: Some(AppError::internal(error).to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }
}

#[derive(Clone)]
struct PodcastHandler {
    app: Arc<App>,
}

#[rust_micro::async_trait]
impl PodcastServiceService for PodcastHandler {
    async fn get_translations(
        &self,
        ctx: Context,
        request: pb::PodcastTranslationsRequest,
    ) -> MicroResult<pb::PodcastTranslationsResponse> {
        match self.app.podcast.stored(&request.into()).await {
            Ok(response) => Ok(response.into()),
            Err(error) => Ok(pb::PodcastTranslationsResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn generate_translations(
        &self,
        ctx: Context,
        request: pb::PodcastTranslationsRequest,
    ) -> MicroResult<pb::PodcastTranslationsResponse> {
        let user_id = user_id(&ctx)?;
        match self.app.podcast.generate(&user_id, &request.into()).await {
            Ok(response) => Ok(response.into()),
            Err(error) => Ok(pb::PodcastTranslationsResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn create_clip(
        &self,
        ctx: Context,
        request: pb::PodcastClipCreateRequest,
    ) -> MicroResult<pb::PodcastClipCreateResponse> {
        let _ = user_id(&ctx)?;
        match self
            .app
            .digital_human
            .create_clip(crate::domain::digital_human::ClipCreateRequest {
                text: request.text,
                voice: request.voice,
                enqueue: request.enqueue,
            })
            .await
        {
            Ok(clip) => Ok(pb::PodcastClipCreateResponse {
                key: clip.key,
                status: clip.status,
                url: clip.url,
                error: clip.error,
                queue_position: clip.queue_position,
                version: clip.version,
                result: None,
            }),
            Err(error) => Ok(pb::PodcastClipCreateResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }

    async fn get_clip(
        &self,
        ctx: Context,
        request: pb::PodcastClipGetRequest,
    ) -> MicroResult<pb::PodcastClipGetResponse> {
        let _ = user_id(&ctx)?;
        match self.app.digital_human.get_clip(&request.key).await {
            Ok(clip) => Ok(pb::PodcastClipGetResponse {
                key: clip.key,
                status: clip.status,
                url: clip.url,
                error: clip.error,
                queue_position: clip.queue_position,
                version: clip.version,
                result: None,
            }),
            Err(error) => Ok(pb::PodcastClipGetResponse {
                result: Some(error.to_rpc_result(Locale::from_ctx(&ctx))),
                ..Default::default()
            }),
        }
    }
}

#[derive(Clone)]
struct HealthHandler {
    app: Arc<App>,
}

#[rust_micro::async_trait]
impl HealthServiceService for HealthHandler {
    async fn health(
        &self,
        _ctx: Context,
        _request: pb::HealthRequest,
    ) -> MicroResult<pb::HealthResponse> {
        let database = if self.app.store.ping().await.is_ok() {
            "ok"
        } else {
            "unreachable"
        };
        Ok(pb::HealthResponse {
            status: if database == "ok" { "ok" } else { "degraded" }.to_owned(),
            service: self.app.config.service_name.clone(),
            version: self.app.config.service_version.clone(),
            database: database.to_owned(),
            result: None,
        })
    }
}
