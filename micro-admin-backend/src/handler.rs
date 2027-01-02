//! Generated rust-micro RPC handlers for all admin services.

use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    domain::{
        AdminCreateDeckRequest, AdminUpdateDeckRequest, AppError, CardExampleInput,
        CollectImportTarget, ImportMode, Locale, Message, MessageKey, PageQuery,
        PatchAdminUserRequest, PodcastConfigUpdate, UpdateCardRequest, UpdateLlmSettingsRequest,
        UpdateRehearseSettingsRequest, UpdateSttSettingsRequest, UpdateTtsSettingsRequest,
        YoutubeImportRequest,
    },
    generated::{
        admin::v1 as pb,
        services::{
            AdminServiceService, CollectServiceService, ConfigServiceService,
            RehearseSettingsServiceService, SettingsServiceService, UserServiceService,
            VocabularyServiceService, register_admin_service, register_collect_service,
            register_config_service, register_rehearse_settings_service, register_settings_service,
            register_user_service, register_vocabulary_service,
        },
    },
    services::Services,
};

pub fn register(server: &rust_micro::server::Server, services: Arc<Services>) -> MicroResult<()> {
    register_admin_service(
        server,
        Arc::new(AdminHandler {
            services: Arc::clone(&services),
        }),
    )?;
    register_vocabulary_service(
        server,
        Arc::new(VocabularyHandler {
            services: Arc::clone(&services),
        }),
    )?;
    register_user_service(
        server,
        Arc::new(UserHandler {
            services: Arc::clone(&services),
        }),
    )?;
    register_settings_service(
        server,
        Arc::new(SettingsHandler {
            services: Arc::clone(&services),
        }),
    )?;
    register_config_service(
        server,
        Arc::new(ConfigHandler {
            services: Arc::clone(&services),
        }),
    )?;
    register_collect_service(
        server,
        Arc::new(CollectHandler {
            services: Arc::clone(&services),
        }),
    )?;
    register_rehearse_settings_service(server, Arc::new(RehearseSettingsHandler { services }))?;
    Ok(())
}

fn page_query(q: Option<String>, page: u32, page_size: u32) -> PageQuery {
    PageQuery::from_request(q, page, page_size, None, None)
}

fn error_result(error: AppError, ctx: &Context) -> crate::generated::common::v1::Result {
    error.to_rpc_result(Locale::from_ctx(ctx))
}

#[derive(Clone)]
struct AdminHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl AdminServiceService for AdminHandler {
    async fn ping(&self, ctx: Context, _request: pb::PingRequest) -> MicroResult<pb::PingResponse> {
        match self.services.ping().await {
            Ok(()) => Ok(pb::PingResponse {
                ok: true,
                result: None,
            }),
            Err(error) => Ok(pb::PingResponse {
                ok: false,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }
}

#[derive(Clone)]
struct VocabularyHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl VocabularyServiceService for VocabularyHandler {
    async fn list_decks(
        &self,
        ctx: Context,
        request: pb::ListDecksRequest,
    ) -> MicroResult<pb::ListDecksResponse> {
        match self
            .services
            .list_decks(page_query(request.q, request.page, request.page_size))
            .await
        {
            Ok(page) => Ok(pb::ListDecksResponse {
                items: page.items.into_iter().map(Into::into).collect(),
                page: page.page,
                page_size: page.page_size,
                total: page.total.max(0) as u64,
                result: None,
            }),
            Err(error) => Ok(pb::ListDecksResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn create_deck(
        &self,
        ctx: Context,
        request: pb::CreateDeckRequest,
    ) -> MicroResult<pb::DeckResponse> {
        match self
            .services
            .create_deck(AdminCreateDeckRequest {
                name: request.name,
                description: request.description,
                color: request.color,
                source_key: request.source_key,
                is_active: request.is_active,
                sort_order: request.sort_order,
            })
            .await
        {
            Ok(deck) => Ok(pb::DeckResponse {
                deck: Some(deck.into()),
                result: None,
            }),
            Err(error) => Ok(pb::DeckResponse {
                deck: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_deck(
        &self,
        ctx: Context,
        request: pb::UpdateDeckRequest,
    ) -> MicroResult<pb::DeckResponse> {
        match self
            .services
            .update_deck(
                &request.deck_id,
                AdminUpdateDeckRequest {
                    name: request.name,
                    description: request.description,
                    color: request.color,
                    source_key: request.source_key,
                    is_active: request.is_active,
                    sort_order: request.sort_order,
                },
            )
            .await
        {
            Ok(deck) => Ok(pb::DeckResponse {
                deck: Some(deck.into()),
                result: None,
            }),
            Err(error) => Ok(pb::DeckResponse {
                deck: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn delete_deck(
        &self,
        ctx: Context,
        request: pb::DeleteDeckRequest,
    ) -> MicroResult<pb::DeleteDeckResponse> {
        match self.services.delete_deck(&request.deck_id).await {
            Ok(()) => Ok(pb::DeleteDeckResponse { result: None }),
            Err(error) => Ok(pb::DeleteDeckResponse {
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn list_cards(
        &self,
        ctx: Context,
        request: pb::ListCardsRequest,
    ) -> MicroResult<pb::ListCardsResponse> {
        match self
            .services
            .list_cards(
                &request.deck_id,
                page_query(request.q, request.page, request.page_size),
            )
            .await
        {
            Ok(page) => Ok(pb::ListCardsResponse {
                items: page.items.into_iter().map(Into::into).collect(),
                page: page.page,
                page_size: page.page_size,
                total: page.total.max(0) as u64,
                result: None,
            }),
            Err(error) => Ok(pb::ListCardsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn create_card(
        &self,
        ctx: Context,
        request: pb::CreateCardRequest,
    ) -> MicroResult<pb::CardResponse> {
        let examples: Vec<CardExampleInput> =
            request.examples.into_iter().map(input_from_pb).collect();
        match self
            .services
            .create_card(
                &request.deck_id,
                crate::domain::CreateCardRequest {
                    front: request.front,
                    back: request.back,
                    pronunciation: request.pronunciation,
                    tags: (!request.tags.is_empty()).then_some(request.tags),
                    examples: (!examples.is_empty()).then_some(examples),
                },
            )
            .await
        {
            Ok(card) => Ok(pb::CardResponse {
                card: Some(card.into()),
                result: None,
            }),
            Err(error) => Ok(pb::CardResponse {
                card: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_card(
        &self,
        ctx: Context,
        request: pb::UpdateCardRequest,
    ) -> MicroResult<pb::CardResponse> {
        let examples = request
            .examples
            .map(|list| list.items.into_iter().map(input_from_pb).collect());
        match self
            .services
            .update_card(
                &request.card_id,
                UpdateCardRequest {
                    front: request.front,
                    back: request.back,
                    pronunciation: request.pronunciation,
                    tags: request.tags.map(|list| list.items),
                    examples,
                },
            )
            .await
        {
            Ok(card) => Ok(pb::CardResponse {
                card: Some(card.into()),
                result: None,
            }),
            Err(error) => Ok(pb::CardResponse {
                card: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn delete_card(
        &self,
        ctx: Context,
        request: pb::DeleteCardRequest,
    ) -> MicroResult<pb::DeleteCardResponse> {
        match self.services.delete_card(&request.card_id).await {
            Ok(()) => Ok(pb::DeleteCardResponse { result: None }),
            Err(error) => Ok(pb::DeleteCardResponse {
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn download_template(
        &self,
        ctx: Context,
        _request: pb::DownloadTemplateRequest,
    ) -> MicroResult<pb::FileContentResponse> {
        match self.services.build_vocabulary_template_xlsx() {
            Ok(content) => Ok(pb::FileContentResponse {
                content,
                filename: "vocabulary-template.xlsx".into(),
                content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                    .into(),
                result: None,
            }),
            Err(error) => Ok(pb::FileContentResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn export_vocabulary(
        &self,
        ctx: Context,
        request: pb::ExportVocabularyRequest,
    ) -> MicroResult<pb::FileContentResponse> {
        let format = if request.format.trim().is_empty() {
            "xlsx"
        } else {
            request.format.trim()
        };
        let result = match format {
            "xlsx" => self.services.export_vocabulary_xlsx().await.map(|content| {
                (
                    content,
                    "vocabulary-export.xlsx",
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                )
            }),
            "json" => self
                .services
                .export_vocabulary_json()
                .await
                .map(|content| (content, "vocabulary-export.json", "application/json")),
            other => Err(AppError::bad_request(
                Message::new(MessageKey::UnsupportedExportFormat).arg("format", other),
            )),
        };
        match result {
            Ok((content, filename, content_type)) => Ok(pb::FileContentResponse {
                content,
                filename: filename.into(),
                content_type: content_type.into(),
                result: None,
            }),
            Err(error) => Ok(pb::FileContentResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn import_vocabulary(
        &self,
        ctx: Context,
        request: pb::ImportVocabularyRequest,
    ) -> MicroResult<pb::ImportVocabularyResponse> {
        let mode = match ImportMode::parse(&request.mode) {
            Some(mode) => mode,
            None => {
                return Ok(pb::ImportVocabularyResponse {
                    result: Some(error_result(
                        AppError::bad_request(
                            Message::new(MessageKey::InvalidImportMode).arg("value", &request.mode),
                        ),
                        &ctx,
                    )),
                    ..Default::default()
                });
            }
        };
        let locale = Locale::from_ctx(&ctx);
        match self
            .services
            .import_vocabulary(&request.content, mode, locale)
            .await
        {
            Ok(result) => Ok(pb::ImportVocabularyResponse {
                data: Some(result.into()),
                errors: Vec::new(),
                result: None,
            }),
            Err(error) => {
                let errors = error
                    .import_errors()
                    .iter()
                    .cloned()
                    .map(Into::into)
                    .collect();
                Ok(pb::ImportVocabularyResponse {
                    data: None,
                    errors,
                    result: Some(error_result(error, &ctx)),
                })
            }
        }
    }
}

fn input_from_pb(value: pb::CardExampleInput) -> CardExampleInput {
    CardExampleInput {
        id: value.id,
        sentence_en: value.sentence_en,
        translation_zh: value.translation_zh,
    }
}

#[derive(Clone)]
struct UserHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl UserServiceService for UserHandler {
    async fn list_users(
        &self,
        ctx: Context,
        request: pb::ListUsersRequest,
    ) -> MicroResult<pb::ListUsersResponse> {
        let query = PageQuery::from_request(
            request.q,
            request.page,
            request.page_size,
            request.status,
            request.role,
        );
        match self.services.list_users(query).await {
            Ok(page) => Ok(pb::ListUsersResponse {
                items: page.items.into_iter().map(Into::into).collect(),
                page: page.page,
                page_size: page.page_size,
                total: page.total.max(0) as u64,
                result: None,
            }),
            Err(error) => Ok(pb::ListUsersResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn get_user(
        &self,
        ctx: Context,
        request: pb::GetUserRequest,
    ) -> MicroResult<pb::GetUserResponse> {
        match self.services.get_user(&request.user_id).await {
            Ok(detail) => Ok(detail.into()),
            Err(error) => Ok(pb::GetUserResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn update_user(
        &self,
        ctx: Context,
        request: pb::UpdateUserRequest,
    ) -> MicroResult<pb::UserResponse> {
        match self
            .services
            .patch_user(
                &request.user_id,
                PatchAdminUserRequest {
                    status: request.status,
                    role: request.role,
                },
            )
            .await
        {
            Ok(user) => Ok(pb::UserResponse {
                user: Some(user.into()),
                result: None,
            }),
            Err(error) => Ok(pb::UserResponse {
                user: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }
}

#[derive(Clone)]
struct SettingsHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl SettingsServiceService for SettingsHandler {
    async fn get_llm_settings(
        &self,
        ctx: Context,
        _request: pb::GetLlmSettingsRequest,
    ) -> MicroResult<pb::LlmSettingsResponse> {
        match self.services.get_llm_settings().await {
            Ok(settings) => Ok(pb::LlmSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::LlmSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_llm_settings(
        &self,
        ctx: Context,
        request: pb::UpdateLlmSettingsRequest,
    ) -> MicroResult<pb::LlmSettingsResponse> {
        match self
            .services
            .update_llm_settings(UpdateLlmSettingsRequest {
                base_url: request.base_url,
                api_key: request.api_key,
                model: request.model,
                temperature: request.temperature,
                clear_api_key: request.clear_api_key,
            })
            .await
        {
            Ok(settings) => Ok(pb::LlmSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::LlmSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn get_coach_settings(
        &self,
        ctx: Context,
        _request: pb::GetCoachSettingsRequest,
    ) -> MicroResult<pb::CoachSettingsResponse> {
        match self.services.get_coach_settings().await {
            Ok(settings) => Ok(pb::CoachSettingsResponse {
                daily_turn_limit: settings.daily_turn_limit,
                enabled: settings.enabled,
                result: None,
            }),
            Err(error) => Ok(pb::CoachSettingsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn update_coach_settings(
        &self,
        ctx: Context,
        request: pb::UpdateCoachSettingsRequest,
    ) -> MicroResult<pb::CoachSettingsResponse> {
        match self
            .services
            .update_coach_settings(request.daily_turn_limit, request.enabled)
            .await
        {
            Ok(settings) => Ok(pb::CoachSettingsResponse {
                daily_turn_limit: settings.daily_turn_limit,
                enabled: settings.enabled,
                result: None,
            }),
            Err(error) => Ok(pb::CoachSettingsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn get_stt_settings(
        &self,
        ctx: Context,
        _request: pb::GetSttSettingsRequest,
    ) -> MicroResult<pb::SttSettingsResponse> {
        match self.services.get_stt_settings().await {
            Ok(settings) => Ok(pb::SttSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::SttSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_stt_settings(
        &self,
        ctx: Context,
        request: pb::UpdateSttSettingsRequest,
    ) -> MicroResult<pb::SttSettingsResponse> {
        match self
            .services
            .update_stt_settings(UpdateSttSettingsRequest {
                provider: request.provider,
                enabled: request.enabled,
                api_key: request.api_key,
                base_url: request.base_url,
                model: request.model,
                clear_api_key: request.clear_api_key,
            })
            .await
        {
            Ok(settings) => Ok(pb::SttSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::SttSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn get_tts_settings(
        &self,
        ctx: Context,
        _request: pb::GetTtsSettingsRequest,
    ) -> MicroResult<pb::TtsSettingsResponse> {
        match self.services.get_tts_settings().await {
            Ok(settings) => Ok(pb::TtsSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::TtsSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_tts_settings(
        &self,
        ctx: Context,
        request: pb::UpdateTtsSettingsRequest,
    ) -> MicroResult<pb::TtsSettingsResponse> {
        match self
            .services
            .update_tts_settings(UpdateTtsSettingsRequest {
                provider: request.provider,
                enabled: request.enabled,
                api_key: request.api_key,
                base_url: request.base_url,
                model: request.model,
                voice: request.voice,
                clear_api_key: request.clear_api_key,
            })
            .await
        {
            Ok(settings) => Ok(pb::TtsSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::TtsSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn get_podcast_settings(
        &self,
        ctx: Context,
        _request: pb::GetPodcastSettingsRequest,
    ) -> MicroResult<pb::PodcastSettingsResponse> {
        match self.services.get_podcast_config().await {
            Ok(settings) => Ok(pb::PodcastSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::PodcastSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_podcast_settings(
        &self,
        ctx: Context,
        request: pb::UpdatePodcastSettingsRequest,
    ) -> MicroResult<pb::PodcastSettingsResponse> {
        match self
            .services
            .update_podcast_config(PodcastConfigUpdate {
                app_enabled: request.app_enabled,
                web_enabled: request.web_enabled,
                youtube_api_key: request.youtube_api_key,
            })
            .await
        {
            Ok(settings) => Ok(pb::PodcastSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::PodcastSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }
}

#[derive(Clone)]
struct ConfigHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl ConfigServiceService for ConfigHandler {
    async fn list_configs(
        &self,
        ctx: Context,
        _request: pb::ListConfigsRequest,
    ) -> MicroResult<pb::ListConfigsResponse> {
        match self.services.list_configs().await {
            Ok((items, total)) => Ok(pb::ListConfigsResponse {
                items: items.into_iter().map(Into::into).collect(),
                total: total as u64,
                result: None,
            }),
            Err(error) => Ok(pb::ListConfigsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn get_config(
        &self,
        ctx: Context,
        request: pb::GetConfigRequest,
    ) -> MicroResult<pb::ConfigEntryResponse> {
        match self.services.get_config(&request.key).await {
            Ok(entry) => Ok(pb::ConfigEntryResponse {
                entry: Some(entry.into()),
                result: None,
            }),
            Err(error) => Ok(pb::ConfigEntryResponse {
                entry: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn upsert_config(
        &self,
        ctx: Context,
        request: pb::UpsertConfigRequest,
    ) -> MicroResult<pb::ConfigEntryResponse> {
        match self
            .services
            .upsert_config(&request.key, &request.value_json)
            .await
        {
            Ok(entry) => Ok(pb::ConfigEntryResponse {
                entry: Some(entry.into()),
                result: None,
            }),
            Err(error) => Ok(pb::ConfigEntryResponse {
                entry: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn delete_config(
        &self,
        ctx: Context,
        request: pb::DeleteConfigRequest,
    ) -> MicroResult<pb::DeleteConfigResponse> {
        match self.services.delete_config(&request.key).await {
            Ok(()) => Ok(pb::DeleteConfigResponse { result: None }),
            Err(error) => Ok(pb::DeleteConfigResponse {
                result: Some(error_result(error, &ctx)),
            }),
        }
    }
}

#[derive(Clone)]
struct CollectHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl CollectServiceService for CollectHandler {
    async fn fetch_captions(
        &self,
        ctx: Context,
        request: pb::FetchCaptionsRequest,
    ) -> MicroResult<pb::FetchCaptionsResponse> {
        match self
            .services
            .fetch_captions(&request.url, request.proxy.as_deref())
            .await
        {
            Ok(response) => Ok(response.into()),
            Err(error) => Ok(pb::FetchCaptionsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn extract_cards(
        &self,
        ctx: Context,
        request: pb::ExtractCardsRequest,
    ) -> MicroResult<pb::ExtractCardsResponse> {
        match self
            .services
            .extract_cards(
                &request.video_id,
                &request.title,
                &request.caption_text,
                request.proxy.as_deref(),
            )
            .await
        {
            Ok(result) => Ok(pb::ExtractCardsResponse {
                draft_cards: result.draft_cards.into_iter().map(Into::into).collect(),
                truncated: result.truncated,
                result: None,
            }),
            Err(error) => Ok(pb::ExtractCardsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn import_cards(
        &self,
        ctx: Context,
        request: pb::ImportCardsRequest,
    ) -> MicroResult<pb::ImportCardsResponse> {
        let target = match request.target {
            Some(pb::CollectImportTarget {
                mode,
                name,
                description,
                source_key,
                ..
            }) if mode == "create" => CollectImportTarget::Create {
                name: name.unwrap_or_default(),
                description,
                source_key,
            },
            Some(pb::CollectImportTarget { mode, deck_id, .. }) if mode == "merge" => {
                CollectImportTarget::Merge {
                    deck_id: deck_id.unwrap_or_default(),
                }
            }
            _ => {
                return Ok(pb::ImportCardsResponse {
                    result: Some(error_result(
                        AppError::bad_request(Message::must_not_be_empty("target")),
                        &ctx,
                    )),
                    ..Default::default()
                });
            }
        };
        let cards = request
            .cards
            .into_iter()
            .map(|card| crate::domain::DraftCard {
                front: card.front,
                back: card.back,
                pronunciation: card.pronunciation,
                tags: card.tags,
                examples: card.examples.into_iter().map(input_from_pb).collect(),
            })
            .collect();
        match self
            .services
            .import_cards(YoutubeImportRequest { target, cards })
            .await
        {
            Ok(result) => Ok(pb::ImportCardsResponse {
                deck_id: result.deck_id,
                created_cards: result.created_cards as u64,
                skipped_cards: result.skipped_cards as u64,
                result: None,
            }),
            Err(error) => Ok(pb::ImportCardsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn list_jobs(
        &self,
        ctx: Context,
        request: pb::ListJobsRequest,
    ) -> MicroResult<pb::ListJobsResponse> {
        let query = PageQuery::from_request(
            request.q,
            request.page,
            request.page_size,
            request.status,
            None,
        );
        match self.services.list_collect_jobs(query).await {
            Ok(page) => Ok(pb::ListJobsResponse {
                items: page.items.into_iter().map(Into::into).collect(),
                total: page.total.max(0) as u64,
                page: page.page,
                page_size: page.page_size,
                result: None,
            }),
            Err(error) => Ok(pb::ListJobsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn create_job(
        &self,
        ctx: Context,
        request: pb::CreateJobRequest,
    ) -> MicroResult<pb::JobResponse> {
        match self
            .services
            .create_collect_job(&request.url, request.proxy.as_deref())
            .await
        {
            Ok(job) => Ok(pb::JobResponse {
                job: Some(job.into()),
                result: None,
            }),
            Err(error) => Ok(pb::JobResponse {
                job: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn get_job(
        &self,
        ctx: Context,
        request: pb::GetJobRequest,
    ) -> MicroResult<pb::JobResponse> {
        match self.services.get_collect_job(&request.id).await {
            Ok(job) => Ok(pb::JobResponse {
                job: Some(job.into()),
                result: None,
            }),
            Err(error) => Ok(pb::JobResponse {
                job: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn delete_job(
        &self,
        ctx: Context,
        request: pb::DeleteJobRequest,
    ) -> MicroResult<pb::DeleteJobResponse> {
        match self.services.delete_collect_job(&request.id).await {
            Ok(deleted) => Ok(pb::DeleteJobResponse {
                deleted,
                result: None,
            }),
            Err(error) => Ok(pb::DeleteJobResponse {
                deleted: false,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn pause_job(
        &self,
        ctx: Context,
        request: pb::PauseJobRequest,
    ) -> MicroResult<pb::JobResponse> {
        match self.services.pause_collect_job(&request.id).await {
            Ok(job) => Ok(pb::JobResponse {
                job: Some(job.into()),
                result: None,
            }),
            Err(error) => Ok(pb::JobResponse {
                job: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn copy_job(
        &self,
        ctx: Context,
        request: pb::CopyJobRequest,
    ) -> MicroResult<pb::JobResponse> {
        match self.services.copy_collect_job(&request.id).await {
            Ok(job) => Ok(pb::JobResponse {
                job: Some(job.into()),
                result: None,
            }),
            Err(error) => Ok(pb::JobResponse {
                job: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn get_job_captions(
        &self,
        ctx: Context,
        request: pb::GetJobCaptionsRequest,
    ) -> MicroResult<pb::GetJobCaptionsResponse> {
        match self.services.job_captions_download(&request.id).await {
            Ok((text, filename)) => Ok(pb::GetJobCaptionsResponse {
                filename,
                text,
                result: None,
            }),
            Err(error) => Ok(pb::GetJobCaptionsResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }

    async fn get_job_audio(
        &self,
        ctx: Context,
        request: pb::GetJobAudioRequest,
    ) -> MicroResult<pb::GetJobAudioResponse> {
        match self.services.ensure_job_audio(&request.id).await {
            Ok((path, filename)) => Ok(pb::GetJobAudioResponse {
                filename,
                content_type: crate::services::youtube::audio_content_type_for_path(&path)
                    .to_string(),
                download_url: format!("/api/admin/files/collect-jobs/{}/audio", request.id),
                result: None,
            }),
            Err(error) => Ok(pb::GetJobAudioResponse {
                result: Some(error_result(error, &ctx)),
                ..Default::default()
            }),
        }
    }
}

#[derive(Clone)]
struct RehearseSettingsHandler {
    services: Arc<Services>,
}

#[rust_micro::async_trait]
impl RehearseSettingsServiceService for RehearseSettingsHandler {
    async fn get_settings(
        &self,
        ctx: Context,
        _request: pb::GetRehearseSettingsRequest,
    ) -> MicroResult<pb::RehearseSettingsResponse> {
        match self.services.get_rehearse_settings().await {
            Ok(settings) => Ok(pb::RehearseSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::RehearseSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }

    async fn update_settings(
        &self,
        ctx: Context,
        request: pb::UpdateRehearseSettingsRequest,
    ) -> MicroResult<pb::RehearseSettingsResponse> {
        match self
            .services
            .update_rehearse_settings(UpdateRehearseSettingsRequest {
                daily_turn_limit: request.daily_turn_limit,
                enabled: request.enabled,
                base_url: request.base_url,
                api_key: request.api_key,
                model: request.model,
                temperature: request.temperature,
                clear_api_key: request.clear_api_key,
            })
            .await
        {
            Ok(settings) => Ok(pb::RehearseSettingsResponse {
                settings: Some(settings.into()),
                result: None,
            }),
            Err(error) => Ok(pb::RehearseSettingsResponse {
                settings: None,
                result: Some(error_result(error, &ctx)),
            }),
        }
    }
}
