use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    app::App,
    convert,
    domain::{ApiError, Locale, digital_human::ClipCreateRequest},
    generated::{inkspeak::v1 as pb, services::PodcastServiceService},
    handler::user_id,
};

#[derive(Clone)]
pub struct PodcastHandler {
    pub app: Arc<App>,
}

#[rust_micro::async_trait]
impl PodcastServiceService for PodcastHandler {
    async fn resolve_you_tube(
        &self,
        ctx: Context,
        request: pb::ResolvePodcastRequest,
    ) -> MicroResult<pb::ResolvePodcastResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        match self.app.services.podcast.resolve(&request.url).await {
            Ok(podcast) => Ok(pb::ResolvePodcastResponse {
                podcast: Some(convert::podcast_resolved_to_pb(podcast)),
                result: None,
            }),
            Err(error) => Ok(pb::ResolvePodcastResponse {
                podcast: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn translate_you_tube(
        &self,
        ctx: Context,
        request: pb::TranslatePodcastRequest,
    ) -> MicroResult<pb::TranslatePodcastResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        let result = async {
            let settings = self.app.services.llm_settings.llm_settings().await?;
            let response = self
                .app
                .services
                .podcast
                .translate(&request.video_id, &settings)
                .await?;
            Ok::<_, ApiError>(convert::podcast_translated_to_pb(response))
        }
        .await;
        match result {
            Ok(response) => Ok(response),
            Err(error) => Ok(pb::TranslatePodcastResponse {
                result: Some(error.to_rpc_result(locale)),
                ..Default::default()
            }),
        }
    }

    async fn get_course_translations(
        &self,
        ctx: Context,
        request: pb::PodcastTranslationsRequest,
    ) -> MicroResult<pb::PodcastTranslationsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        let request = convert::course_request_from_pb(request);
        match self.app.course_podcast.stored(&request).await {
            Ok(response) => Ok(convert::course_response_to_pb(response)),
            Err(error) => Ok(pb::PodcastTranslationsResponse {
                result: Some(error.to_rpc_result(locale)),
                ..Default::default()
            }),
        }
    }

    async fn generate_course_translations(
        &self,
        ctx: Context,
        request: pb::PodcastTranslationsRequest,
    ) -> MicroResult<pb::PodcastTranslationsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        let request = convert::course_request_from_pb(request);
        match self.app.course_podcast.generate(&request).await {
            Ok(response) => Ok(convert::course_response_to_pb(response)),
            Err(error) => Ok(pb::PodcastTranslationsResponse {
                result: Some(error.to_rpc_result(locale)),
                ..Default::default()
            }),
        }
    }

    async fn create_clip(
        &self,
        ctx: Context,
        request: pb::PodcastClipCreateRequest,
    ) -> MicroResult<pb::PodcastClipResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        match self
            .app
            .digital_human
            .create_clip(ClipCreateRequest {
                text: request.text,
                voice: request.voice,
                enqueue: request.enqueue,
            })
            .await
        {
            Ok(clip) => Ok(pb::PodcastClipResponse {
                clip: Some(convert::clip_to_pb(clip)),
                result: None,
            }),
            Err(error) => Ok(pb::PodcastClipResponse {
                clip: None,
                result: Some(error.to_rpc_result(locale)),
            }),
        }
    }

    async fn get_clip(
        &self,
        ctx: Context,
        request: pb::PodcastClipGetRequest,
    ) -> MicroResult<pb::PodcastClipResponse> {
        let locale = Locale::from_ctx(&ctx);
        let _ = user_id(&ctx)?;
        match self.app.digital_human.get_clip(&request.key).await {
            Ok(clip) => Ok(pb::PodcastClipResponse {
                clip: Some(convert::clip_to_pb(clip)),
                result: None,
            }),
            Err(error) => Ok(pb::PodcastClipResponse {
                clip: None,
                result: Some(error.to_rpc_result(locale)),
            }),
        }
    }
}
