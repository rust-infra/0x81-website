use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    app::App,
    convert,
    domain::{ApiError, Locale},
    generated::{
        inkspeak::v1 as pb,
        services::{CoachServiceService, ScenarioServiceService},
    },
    handler::user_id,
};

#[derive(Clone)]
pub struct CoachHandler {
    pub app: Arc<App>,
}

#[derive(Clone)]
pub struct ScenarioHandler {
    pub app: Arc<App>,
}

#[rust_micro::async_trait]
impl ScenarioServiceService for ScenarioHandler {
    async fn list_scenarios(
        &self,
        ctx: Context,
        request: pb::ListScenariosRequest,
    ) -> MicroResult<pb::ListScenariosResponse> {
        let _ = user_id(&ctx)?;
        let locale = if request.locale.trim().is_empty() {
            "zh-CN"
        } else {
            request.locale.trim()
        };
        let scenarios = crate::domain::coach_scenarios::list_presets(locale)
            .into_iter()
            .map(convert::scenario_to_pb)
            .collect();
        Ok(pb::ListScenariosResponse {
            scenarios,
            result: None,
        })
    }
}

#[rust_micro::async_trait]
impl CoachServiceService for CoachHandler {
    async fn get_quota(
        &self,
        ctx: Context,
        _request: pb::GetQuotaRequest,
    ) -> MicroResult<pb::GetQuotaResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let result = async {
            let (limit, used, resets_at) = self.app.services.coach_quota.snapshot(&user_id).await?;
            let settings = self.app.services.coach_quota.settings().await?;
            let llm = self.app.services.llm_settings.get_llm_settings().await?;
            let stt_configured = self.app.services.stt.is_available().await;
            let tts_configured = self.app.services.tts.is_available().await;
            let remaining = if limit == 0 {
                None
            } else {
                Some(limit.saturating_sub(used))
            };
            Ok::<_, ApiError>(pb::CoachQuota {
                limit,
                used,
                remaining,
                resets_at,
                enabled: settings.enabled,
                llm_configured: llm.api_key_set
                    && !llm.base_url.trim().is_empty()
                    && !llm.model.trim().is_empty(),
                stt_configured,
                tts_configured,
            })
        }
        .await;
        match result {
            Ok(quota) => Ok(pb::GetQuotaResponse {
                quota: Some(quota),
                result: None,
            }),
            Err(error) => Ok(pb::GetQuotaResponse {
                quota: None,
                result: Some(error.to_rpc_result(locale)),
            }),
        }
    }

    async fn draft_scenario(
        &self,
        ctx: Context,
        request: pb::DraftScenarioRequest,
    ) -> MicroResult<pb::DraftScenarioResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let request = crate::dao::CoachScenarioDraftRequest {
            description: request.description,
            locale: request.locale,
        };
        match self
            .app
            .services
            .coach
            .draft_scenario(&user_id, request)
            .await
        {
            Ok(scenario) => Ok(pb::DraftScenarioResponse {
                scenario: Some(convert::scenario_to_pb(scenario)),
                result: None,
            }),
            Err(error) => Ok(pb::DraftScenarioResponse {
                scenario: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn turn(&self, ctx: Context, request: pb::TurnRequest) -> MicroResult<pb::TurnResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let request = match convert::turn_request_from_pb(request) {
            Ok(request) => request,
            Err(error) => {
                return Ok(pb::TurnResponse {
                    turn: None,
                    result: Some(error.to_rpc_result(locale)),
                });
            }
        };
        match self.app.services.coach.turn(&user_id, request).await {
            Ok(response) => Ok(pb::TurnResponse {
                turn: Some(convert::turn_response_to_pb(response)),
                result: None,
            }),
            Err(error) => Ok(pb::TurnResponse {
                turn: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn summary(
        &self,
        ctx: Context,
        request: pb::SummaryRequest,
    ) -> MicroResult<pb::SummaryResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        let request = match convert::summary_request_from_pb(request) {
            Ok(request) => request,
            Err(error) => {
                return Ok(pb::SummaryResponse {
                    summary: None,
                    result: Some(error.to_rpc_result(locale)),
                });
            }
        };
        match self.app.services.coach.summary(request).await {
            Ok(response) => Ok(pb::SummaryResponse {
                summary: Some(convert::summary_to_pb(response)),
                result: None,
            }),
            Err(error) => Ok(pb::SummaryResponse {
                summary: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn interview_profile(
        &self,
        ctx: Context,
        request: pb::InterviewProfileRequest,
    ) -> MicroResult<pb::InterviewProfileResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let request = crate::dao::InterviewProfileRequest {
            kind: request.kind,
            text: request.text,
        };
        match self
            .app
            .services
            .interview_profile
            .profile(&user_id, request)
            .await
        {
            Ok(profile) => Ok(pb::InterviewProfileResponse {
                profile: Some(pb::InterviewProfile {
                    kind: profile.kind,
                    profile: profile.profile,
                }),
                result: None,
            }),
            Err(error) => Ok(pb::InterviewProfileResponse {
                profile: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }
}
