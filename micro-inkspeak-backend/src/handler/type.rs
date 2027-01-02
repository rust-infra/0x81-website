use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    app::App,
    convert,
    domain::{ApiError, Locale},
    generated::{inkspeak::v1 as pb, services::TypeServiceService},
    handler::user_id,
};

#[derive(Clone)]
pub struct TypeHandler {
    pub app: Arc<App>,
}

fn error_sync(locale: Locale, error: ApiError) -> pb::SyncTypeResponse {
    pb::SyncTypeResponse {
        saved_session: false,
        saved_entries: 0,
        result: Some(error.to_rpc_result(locale)),
    }
}

#[rust_micro::async_trait]
impl TypeServiceService for TypeHandler {
    async fn sync(
        &self,
        ctx: Context,
        request: pb::SyncTypeRequest,
    ) -> MicroResult<pb::SyncTypeResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let Some(session_pb) = request.session else {
            return Ok(error_sync(
                locale,
                ApiError::bad_request("session is required", "session 不能为空"),
            ));
        };
        let session = match convert::type_session_from_pb(session_pb) {
            Ok(session) => session,
            Err(error) => return Ok(error_sync(locale, error)),
        };
        let entries = match request
            .entries
            .into_iter()
            .map(convert::type_entry_from_pb)
            .collect::<Result<Vec<_>, _>>()
        {
            Ok(entries) => entries,
            Err(error) => return Ok(error_sync(locale, error)),
        };
        match self
            .app
            .moyan
            .typing
            .sync(
                &user_id,
                moyan_backend::models::TypeSyncRequest { session, entries },
            )
            .await
        {
            Ok(response) => Ok(pb::SyncTypeResponse {
                saved_session: response.saved_session,
                saved_entries: i64::try_from(response.saved_entries).unwrap_or(i64::MAX),
                result: None,
            }),
            Err(error) => Ok(error_sync(locale, ApiError::from(error))),
        }
    }

    async fn get_stats(
        &self,
        ctx: Context,
        _request: pb::GetTypeStatsRequest,
    ) -> MicroResult<pb::GetTypeStatsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self.app.moyan.typing.stats(&user_id).await {
            Ok(stats) => Ok(pb::GetTypeStatsResponse {
                recent_sessions: stats
                    .recent_sessions
                    .into_iter()
                    .map(convert::type_session_to_pb)
                    .collect(),
                daily_trend: stats
                    .daily_trend
                    .into_iter()
                    .map(convert::type_daily_trend_to_pb)
                    .collect(),
                mastery: stats
                    .mastery
                    .into_iter()
                    .map(convert::type_mastery_to_pb)
                    .collect(),
                deck_accuracy: stats
                    .deck_accuracy
                    .into_iter()
                    .map(convert::type_deck_accuracy_to_pb)
                    .collect(),
                result: None,
            }),
            Err(error) => Ok(pb::GetTypeStatsResponse {
                recent_sessions: Vec::new(),
                daily_trend: Vec::new(),
                mastery: Vec::new(),
                deck_accuracy: Vec::new(),
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn get_resume(
        &self,
        ctx: Context,
        request: pb::GetTypeResumeRequest,
    ) -> MicroResult<pb::GetTypeResumeResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self
            .app
            .moyan
            .typing
            .get_resume(&user_id, &request.deck_id)
            .await
        {
            Ok(response) => Ok(pb::GetTypeResumeResponse {
                resume: response.resume.map(convert::type_resume_to_pb),
                result: None,
            }),
            Err(error) => Ok(pb::GetTypeResumeResponse {
                resume: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn put_resume(
        &self,
        ctx: Context,
        request: pb::PutTypeResumeRequest,
    ) -> MicroResult<pb::PutTypeResumeResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let Some(resume_pb) = request.resume else {
            return Ok(pb::PutTypeResumeResponse {
                result: Some(
                    ApiError::bad_request("resume is required", "resume 不能为空")
                        .to_rpc_result(locale),
                ),
            });
        };
        let resume = match convert::type_resume_from_pb(resume_pb) {
            Ok(resume) => resume,
            Err(error) => {
                return Ok(pb::PutTypeResumeResponse {
                    result: Some(error.to_rpc_result(locale)),
                });
            }
        };
        match self.app.moyan.typing.put_resume(&user_id, resume).await {
            Ok(()) => Ok(pb::PutTypeResumeResponse { result: None }),
            Err(error) => Ok(pb::PutTypeResumeResponse {
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn delete_resume(
        &self,
        ctx: Context,
        request: pb::DeleteTypeResumeRequest,
    ) -> MicroResult<pb::DeleteTypeResumeResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self
            .app
            .moyan
            .typing
            .delete_resume(&user_id, &request.deck_id)
            .await
        {
            Ok(()) => Ok(pb::DeleteTypeResumeResponse {
                deleted: true,
                result: None,
            }),
            Err(error) => Ok(pb::DeleteTypeResumeResponse {
                deleted: false,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn list_mistakes(
        &self,
        ctx: Context,
        _request: pb::ListTypeMistakesRequest,
    ) -> MicroResult<pb::ListTypeMistakesResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self.app.moyan.typing.mistakes(&user_id).await {
            Ok(response) => Ok(pb::ListTypeMistakesResponse {
                items: response
                    .items
                    .into_iter()
                    .map(convert::type_mistake_to_pb)
                    .collect(),
                result: None,
            }),
            Err(error) => Ok(pb::ListTypeMistakesResponse {
                items: Vec::new(),
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn sync_mistakes(
        &self,
        ctx: Context,
        request: pb::SyncTypeMistakesRequest,
    ) -> MicroResult<pb::SyncTypeMistakesResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let add = request
            .add
            .into_iter()
            .map(|item| moyan_backend::models::TypeMistakeAdd {
                card_id: item.card_id,
                deck_id: item.deck_id,
                entry_id: item.entry_id,
            })
            .collect();
        match self
            .app
            .moyan
            .typing
            .mistakes_sync(
                &user_id,
                moyan_backend::models::TypeMistakeSyncRequest {
                    add,
                    remove: request.remove,
                },
            )
            .await
        {
            Ok(response) => Ok(pb::SyncTypeMistakesResponse {
                added: i64::try_from(response.added).unwrap_or(i64::MAX),
                removed: i64::try_from(response.removed).unwrap_or(i64::MAX),
                total: response.total,
                deduplicated: i64::try_from(response.deduplicated).unwrap_or(i64::MAX),
                result: None,
            }),
            Err(error) => Ok(pb::SyncTypeMistakesResponse {
                added: 0,
                removed: 0,
                total: 0,
                deduplicated: 0,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }
}
