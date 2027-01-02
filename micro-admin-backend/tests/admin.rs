//! End-to-end RPC tests against the in-memory store.

use std::sync::Arc;

use chrono::Utc;
use micro_admin_backend::{
    Config, MemoryStore, Services,
    generated::{
        admin::v1 as pb,
        services::{
            AdminServiceClient, CollectServiceClient, ConfigServiceClient,
            RehearseSettingsServiceClient, SettingsServiceClient, UserServiceClient,
            VocabularyServiceClient,
        },
    },
    handler,
};
use rust_micro::{
    Context, broker::memory::MemoryBroker, cmd::Config as MicroConfig,
    registry::memory::MemoryRegistry, service::Service, transport::memory::MemoryTransport,
};

fn test_config() -> Config {
    let mut config = Config::test_config();
    config.service_name = "micro-admin-backend".into();
    config
}

fn context(language: &str) -> Context {
    let mut context = Context::new("test-request");
    context.set_value("Accept-Language", language);
    context
}

async fn start_service(store: MemoryStore) -> Service {
    let services = Arc::new(Services::new(test_config(), Arc::new(store)));
    let service = Service::builder()
        .name("micro-admin-backend")
        .version("1.0.0")
        .registry(Arc::new(MemoryRegistry::new()))
        .transport(Arc::new(MemoryTransport::new()))
        .broker(Arc::new(MemoryBroker::new()))
        .from_config(MicroConfig {
            server_address: "127.0.0.1:0".into(),
            ..MicroConfig::default()
        })
        .build()
        .expect("service");
    handler::register(service.server(), services).expect("register");
    service.start().await.expect("start");
    service
}

#[tokio::test]
async fn admin_services_roundtrip_and_localize_errors() {
    let store = MemoryStore::with_seed().await;
    store
        .seed_user(micro_admin_backend::domain::User {
            id: "usr_1".into(),
            email: "user@example.com".into(),
            name: "User One".into(),
            provider: "google".into(),
            status: "active".into(),
            role: "user".into(),
            created_at: Utc::now(),
            last_login_at: Utc::now().into(),
            last_sync_at: None,
        })
        .await;
    let service = start_service(store).await;
    let client = service.client().clone();
    let ctx = context("zh-CN");

    let admin = AdminServiceClient::new(client.clone(), "micro-admin-backend");
    let ping = admin.ping(&ctx, &pb::PingRequest {}).await.expect("ping");
    assert!(ping.ok);
    assert!(ping.result.is_none());

    let vocabulary = VocabularyServiceClient::new(client.clone(), "micro-admin-backend");
    let empty_name = vocabulary
        .create_deck(
            &ctx,
            &pb::CreateDeckRequest {
                name: "   ".into(),
                description: None,
                color: None,
                source_key: None,
                is_active: None,
                sort_order: None,
            },
        )
        .await
        .expect("empty name");
    let result = empty_name.result.expect("result");
    assert_eq!(result.err_code, 40000);
    assert!(result.message.contains("不能为空"));

    let created = vocabulary
        .create_deck(
            &ctx,
            &pb::CreateDeckRequest {
                name: "Core".into(),
                description: Some("core words".into()),
                color: Some("#1677ff".into()),
                source_key: Some("core".into()),
                is_active: Some(true),
                sort_order: Some(1),
            },
        )
        .await
        .expect("create deck")
        .deck
        .expect("deck");
    let listed = vocabulary
        .list_decks(
            &ctx,
            &pb::ListDecksRequest {
                q: Some("core".into()),
                page: 1,
                page_size: 20,
            },
        )
        .await
        .expect("list decks");
    assert_eq!(listed.total, 1);
    assert_eq!(listed.items[0].id, created.id);

    let card = vocabulary
        .create_card(
            &ctx,
            &pb::CreateCardRequest {
                deck_id: created.id.clone(),
                front: "resilience".into(),
                back: "韧性".into(),
                pronunciation: Some("/rɪˈzɪl.i.əns/".into()),
                tags: vec!["core".into()],
                examples: vec![pb::CardExampleInput {
                    id: None,
                    sentence_en: "Resilience matters.".into(),
                    translation_zh: "韧性很重要。".into(),
                }],
            },
        )
        .await
        .expect("create card")
        .card
        .expect("card");
    assert_eq!(card.front, "resilience");
    let listed_cards = vocabulary
        .list_cards(
            &ctx,
            &pb::ListCardsRequest {
                deck_id: created.id.clone(),
                q: None,
                page: 1,
                page_size: 20,
            },
        )
        .await
        .expect("list cards");
    assert_eq!(listed_cards.total, 1);
    assert_eq!(listed_cards.items[0].examples.len(), 1);

    let template = vocabulary
        .download_template(&ctx, &pb::DownloadTemplateRequest {})
        .await
        .expect("template");
    assert!(template.result.is_none());
    assert!(!template.content.is_empty());
    let exported = vocabulary
        .export_vocabulary(
            &ctx,
            &pb::ExportVocabularyRequest {
                format: "json".into(),
            },
        )
        .await
        .expect("export");
    assert_eq!(exported.filename, "vocabulary-export.json");
    assert!(
        String::from_utf8(exported.content)
            .unwrap()
            .contains("resilience")
    );

    let users = UserServiceClient::new(client.clone(), "micro-admin-backend");
    let listed_users = users
        .list_users(
            &ctx,
            &pb::ListUsersRequest {
                q: Some("user@example.com".into()),
                page: 1,
                page_size: 20,
                status: None,
                role: None,
            },
        )
        .await
        .expect("users");
    assert_eq!(listed_users.total, 1);
    let detail = users
        .get_user(
            &ctx,
            &pb::GetUserRequest {
                user_id: "usr_1".into(),
            },
        )
        .await
        .expect("user detail");
    assert_eq!(detail.user.expect("user").email, "user@example.com");
    let invalid_role = users
        .update_user(
            &ctx,
            &pb::UpdateUserRequest {
                user_id: "usr_1".into(),
                status: None,
                role: Some("root".into()),
            },
        )
        .await
        .expect("invalid role");
    assert!(
        invalid_role
            .result
            .expect("result")
            .message
            .contains("无效的角色")
    );
    let updated_user = users
        .update_user(
            &ctx,
            &pb::UpdateUserRequest {
                user_id: "usr_1".into(),
                status: Some("disabled".into()),
                role: Some("admin".into()),
            },
        )
        .await
        .expect("update user")
        .user
        .expect("user");
    assert_eq!(updated_user.status, "disabled");
    assert_eq!(updated_user.role, "admin");

    let settings = SettingsServiceClient::new(client.clone(), "micro-admin-backend");
    let llm = settings
        .get_llm_settings(&ctx, &pb::GetLlmSettingsRequest {})
        .await
        .expect("llm")
        .settings
        .expect("settings");
    assert!(llm.api_key_set);
    assert!(llm.api_key_masked.expect("masked").contains("***"));
    let updated_llm = settings
        .update_llm_settings(
            &ctx,
            &pb::UpdateLlmSettingsRequest {
                base_url: Some("https://api.example.test/v1/".into()),
                api_key: None,
                model: Some("new-model".into()),
                temperature: Some(0.7),
                clear_api_key: false,
            },
        )
        .await
        .expect("update llm")
        .settings
        .expect("settings");
    assert_eq!(updated_llm.model, "new-model");
    assert_eq!(updated_llm.temperature, 0.7);

    let coach = settings
        .update_coach_settings(
            &ctx,
            &pb::UpdateCoachSettingsRequest {
                daily_turn_limit: Some(999_999),
                enabled: Some(false),
            },
        )
        .await
        .expect("coach");
    assert_eq!(coach.daily_turn_limit, 100_000);
    assert!(!coach.enabled);
    let coach_get = settings
        .get_coach_settings(&ctx, &pb::GetCoachSettingsRequest {})
        .await
        .expect("get coach");
    assert_eq!(coach_get.daily_turn_limit, 100_000);
    assert!(!coach_get.enabled);

    let invalid_stt = settings
        .update_stt_settings(
            &ctx,
            &pb::UpdateSttSettingsRequest {
                provider: Some("google".into()),
                enabled: None,
                api_key: None,
                base_url: None,
                model: None,
                clear_api_key: false,
            },
        )
        .await
        .expect("stt");
    assert!(
        invalid_stt
            .result
            .expect("result")
            .message
            .contains("语音识别")
    );
    let tts = settings
        .update_tts_settings(
            &ctx,
            &pb::UpdateTtsSettingsRequest {
                provider: Some("edge".into()),
                enabled: Some(true),
                api_key: None,
                base_url: None,
                model: None,
                voice: Some("en-US-AriaNeural".into()),
                clear_api_key: false,
            },
        )
        .await
        .expect("tts")
        .settings
        .expect("settings");
    assert!(tts.configured);
    let podcast = settings
        .update_podcast_settings(
            &ctx,
            &pb::UpdatePodcastSettingsRequest {
                app_enabled: Some(true),
                web_enabled: Some(false),
                youtube_api_key: Some("yt-key".into()),
            },
        )
        .await
        .expect("podcast")
        .settings
        .expect("settings");
    assert!(podcast.app_enabled);
    assert_eq!(podcast.youtube_api_key, "yt-key");

    let configs = ConfigServiceClient::new(client.clone(), "micro-admin-backend");
    let upserted = configs
        .upsert_config(
            &ctx,
            &pb::UpsertConfigRequest {
                key: "feature.rollout".into(),
                value_json: r#"{"enabled":true}"#.into(),
            },
        )
        .await
        .expect("upsert config")
        .entry
        .expect("entry");
    assert_eq!(upserted.value_json, r#"{"enabled":true}"#);
    let listed_configs = configs
        .list_configs(&ctx, &pb::ListConfigsRequest {})
        .await
        .expect("list configs");
    assert_eq!(listed_configs.total, 1);
    let missing = configs
        .get_config(
            &ctx,
            &pb::GetConfigRequest {
                key: "missing".into(),
            },
        )
        .await
        .expect("missing config");
    assert_eq!(missing.result.expect("result").err_code, 40400);
    configs
        .delete_config(
            &ctx,
            &pb::DeleteConfigRequest {
                key: "feature.rollout".into(),
            },
        )
        .await
        .expect("delete config");

    let rehearse = RehearseSettingsServiceClient::new(client, "micro-admin-backend");
    let initial = rehearse
        .get_settings(&ctx, &pb::GetRehearseSettingsRequest {})
        .await
        .expect("rehearse settings")
        .settings
        .expect("settings");
    assert_eq!(initial.daily_turn_limit, 100);
    let changed = rehearse
        .update_settings(
            &ctx,
            &pb::UpdateRehearseSettingsRequest {
                daily_turn_limit: Some(250),
                enabled: Some(false),
                base_url: Some("https://rehearse.example.test/v1".into()),
                api_key: Some("rehearse-key".into()),
                model: Some("rehearse-model".into()),
                temperature: Some(4.0),
                clear_api_key: false,
            },
        )
        .await
        .expect("update rehearse")
        .settings
        .expect("settings");
    assert_eq!(changed.daily_turn_limit, 250);
    assert!(!changed.enabled);
    assert!((changed.temperature - 2.0).abs() < f32::EPSILON);
    assert_eq!(changed.model, "rehearse-model");
}

#[tokio::test]
async fn collect_service_runs_stubbed_job_and_audio_cache() {
    // The collect tests are the only tests that consult these stub switches.
    unsafe {
        std::env::set_var("ADMIN_COLLECT_STUB", "1");
    }
    let store = MemoryStore::with_seed().await;
    let service = start_service(store).await;
    let client = service.client().clone();
    let ctx = context("zh-CN");
    let collect = CollectServiceClient::new(client, "micro-admin-backend");

    let captions = collect
        .fetch_captions(
            &ctx,
            &pb::FetchCaptionsRequest {
                url: "https://www.youtube.com/watch?v=abc1234".into(),
                proxy: None,
            },
        )
        .await
        .expect("captions");
    assert_eq!(captions.video_id, "abc1234");
    assert!(captions.caption_text.contains("English lesson"));

    let extracted = collect
        .extract_cards(
            &ctx,
            &pb::ExtractCardsRequest {
                video_id: captions.video_id.clone(),
                title: captions.title.clone(),
                caption_text: captions.caption_text.clone(),
                proxy: None,
            },
        )
        .await
        .expect("extract");
    assert_eq!(extracted.draft_cards.len(), 4);

    let created = collect
        .create_job(
            &ctx,
            &pb::CreateJobRequest {
                url: "https://www.youtube.com/watch?v=abc1234".into(),
                proxy: None,
            },
        )
        .await
        .expect("create job")
        .job
        .expect("job");
    let created_id = created.item.as_ref().expect("job item").id.clone();
    let mut finished = None;
    for _ in 0..80 {
        let current = collect
            .get_job(
                &ctx,
                &pb::GetJobRequest {
                    id: created_id.clone(),
                },
            )
            .await
            .expect("get job")
            .job
            .expect("job");
        if current
            .item
            .as_ref()
            .is_some_and(|item| item.status == "ready")
        {
            finished = Some(current);
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let finished = finished.expect("stubbed collect job should finish");
    assert_eq!(finished.draft_cards.len(), 4);

    let captions_download = collect
        .get_job_captions(
            &ctx,
            &pb::GetJobCaptionsRequest {
                id: created_id.clone(),
            },
        )
        .await
        .expect("captions download");
    assert!(captions_download.filename.ends_with(".txt"));
    assert!(captions_download.text.contains("English lesson"));

    let audio = collect
        .get_job_audio(
            &ctx,
            &pb::GetJobAudioRequest {
                id: created_id.clone(),
            },
        )
        .await
        .expect("audio");
    assert_eq!(audio.content_type, "audio/mpeg");
    assert_eq!(
        audio.download_url,
        format!("/api/admin/files/collect-jobs/{created_id}/audio")
    );
}
