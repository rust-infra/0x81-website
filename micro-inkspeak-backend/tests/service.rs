//! End-to-end RPC tests against the in-memory SQLite repository.

use std::sync::Arc;

use micro_inkspeak_backend::{
    App, Config, MemoryPodcastStore,
    generated::{
        inkspeak::v1 as pb,
        services::{
            AppConfigServiceClient, CoachServiceClient, HealthServiceClient, PodcastServiceClient,
            ScenarioServiceClient, TypeServiceClient, UserSettingsServiceClient,
            VocabularyServiceClient,
        },
    },
    handler,
};
use moyan_backend::{
    models::UserIdentity,
    repositories::{Repository, SqliteRepositories},
    services::Services,
};
use rust_micro::{
    Context, broker::memory::MemoryBroker, cmd::Config as MicroConfig,
    registry::memory::MemoryRegistry, service::Service, transport::memory::MemoryTransport,
};

fn test_config() -> Config {
    Config {
        service_name: "micro-inkspeak-backend".to_owned(),
        service_version: "1.0.0".to_owned(),
        http_addr: "127.0.0.1:0".to_owned(),
        database_url: None,
        auth_service_url: None,
        internal_token: None,
        digital_human_url: None,
        transport: "grpc".to_owned(),
    }
}

fn context(user_id: &str, locale: &str) -> Context {
    let mut ctx = Context::new("test-request");
    ctx.set_value("X-User-Id", user_id);
    ctx.set_value("X-User-Email", "inkspeak@example.com");
    ctx.set_value("X-User-Name", "InkSpeak User");
    ctx.set_value("X-User-Status", "active");
    ctx.set_value("Accept-Language", locale);
    ctx
}

async fn start_service() -> (Service, String) {
    let repository: Arc<dyn Repository> = Arc::new(
        SqliteRepositories::connect("sqlite::memory:")
            .await
            .expect("sqlite"),
    );
    let user = repository
        .find_or_create(UserIdentity {
            provider: "test",
            provider_id: "inkspeak-test-user",
            name: "InkSpeak User",
            email: "inkspeak@example.com",
            avatar: None,
        })
        .await
        .expect("user");
    let services = Arc::new(Services::new(repository));
    let app = Arc::new(App::new(
        test_config(),
        services,
        Arc::new(MemoryPodcastStore::default()),
    ));
    let service = Service::builder()
        .name("micro-inkspeak-backend")
        .version("1.0.0")
        .registry(Arc::new(MemoryRegistry::new()))
        .transport(Arc::new(MemoryTransport::new()))
        .broker(Arc::new(MemoryBroker::new()))
        .from_config(MicroConfig {
            server_address: "127.0.0.1:0".to_owned(),
            ..MicroConfig::default()
        })
        .build()
        .expect("service");
    handler::register(service.server(), app).expect("register");
    service.start().await.expect("start");
    (service, user.id)
}

#[tokio::test]
async fn rpc_services_roundtrip() {
    let (service, user_id) = start_service().await;
    let client = service.client().clone();
    let ctx = context(&user_id, "zh-CN");

    let health = HealthServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let health_response = health
        .health(&ctx, &pb::HealthRequest {})
        .await
        .expect("health");
    assert_eq!(health_response.status, "ok");
    assert_eq!(health_response.database, "ok");

    let vocabulary = VocabularyServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let decks = vocabulary
        .list_decks(&ctx, &pb::ListDecksRequest {})
        .await
        .expect("list decks");
    assert!(decks.result.is_none());
    assert!(decks.decks.is_empty());

    let created_deck = vocabulary
        .create_deck(
            &ctx,
            &pb::CreateDeckRequest {
                name: "InkSpeak Deck".to_owned(),
                description: Some("Daily practice".to_owned()),
                color: Some("#ff7a59".to_owned()),
            },
        )
        .await
        .expect("create deck");
    assert!(created_deck.result.is_none());
    let deck = created_deck.deck.expect("deck");
    assert_eq!(deck.name, "InkSpeak Deck");

    let created_card = vocabulary
        .create_card(
            &ctx,
            &pb::CreateCardRequest {
                deck_id: deck.id.clone(),
                front: "resilient".to_owned(),
                back: "able to recover quickly".to_owned(),
                pronunciation: Some("/rɪˈzɪliənt/".to_owned()),
                tags: vec!["adjective".to_owned()],
                examples: vec![pb::CardExampleInput {
                    id: None,
                    sentence_en: "The team stayed resilient.".to_owned(),
                    translation_zh: "团队保持了韧性。".to_owned(),
                }],
            },
        )
        .await
        .expect("create card");
    assert!(created_card.result.is_none());
    let card = created_card.card.expect("card");
    assert_eq!(card.tags, vec!["adjective"]);
    assert_eq!(card.examples.len(), 1);

    let cards = vocabulary
        .list_cards(
            &ctx,
            &pb::ListCardsRequest {
                deck_id: deck.id.clone(),
            },
        )
        .await
        .expect("list cards");
    assert_eq!(cards.cards.len(), 1);

    let study_cards = vocabulary
        .list_study_cards(
            &ctx,
            &pb::ListStudyCardsRequest {
                deck_id: deck.id.clone(),
            },
        )
        .await
        .expect("study cards");
    assert_eq!(study_cards.cards.len(), 1);

    let queue = vocabulary
        .get_study_queue(&ctx, &pb::GetStudyQueueRequest {})
        .await
        .expect("queue");
    assert_eq!(queue.queue.expect("queue").total_cards, 1);

    let progress = vocabulary
        .upsert_card_progress(
            &ctx,
            &pb::UpsertCardProgressRequest {
                card_id: card.id.clone(),
                srs_status: "review".to_owned(),
                interval: 3.0,
                repetitions: 1,
                ease_factor: 2.5,
                due_date: "2027-01-03T00:00:00Z".to_owned(),
                last_reviewed_at: Some("2027-01-02T00:00:00Z".to_owned()),
            },
        )
        .await
        .expect("progress");
    assert!(progress.result.is_none());
    assert_eq!(progress.progress.expect("progress").srs_status, "review");

    let review = vocabulary
        .create_review_log(
            &ctx,
            &pb::CreateReviewLogRequest {
                card_id: card.id,
                deck_id: deck.id,
                rating: "good".to_owned(),
                time_ms: Some(1200),
            },
        )
        .await
        .expect("review");
    assert!(review.result.is_none());

    let trend = vocabulary
        .get_daily_trend(&ctx, &pb::GetDailyTrendRequest { days: 7 })
        .await
        .expect("trend");
    assert_eq!(trend.points.len(), 1);
    assert_eq!(trend.points[0].reviews, 1);
    assert_eq!(trend.points[0].accuracy, 1.0);

    let bad = vocabulary
        .create_deck(
            &ctx,
            &pb::CreateDeckRequest {
                name: "   ".to_owned(),
                description: None,
                color: None,
            },
        )
        .await
        .expect("bad deck");
    let result = bad.result.expect("error result");
    assert_eq!(result.err_code, 40000);
    assert_eq!(result.message, "请求参数错误");

    let settings_client = UserSettingsServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let settings = settings_client
        .get_settings(&ctx, &pb::GetSettingsRequest {})
        .await
        .expect("get settings");
    assert!(settings.result.is_none());
    let updated = settings_client
        .update_settings(
            &ctx,
            &pb::UpdateSettingsRequest {
                settings: Some(pb::UserSettings {
                    theme: Some("dark".to_owned()),
                    language: Some("en".to_owned()),
                    ..Default::default()
                }),
            },
        )
        .await
        .expect("update settings");
    let updated = updated.settings.expect("settings");
    assert_eq!(updated.theme.as_deref(), Some("dark"));
    assert_eq!(updated.language.as_deref(), Some("en"));

    let app_config = AppConfigServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let config = app_config
        .get_app_config(&ctx, &pb::GetAppConfigRequest {})
        .await
        .expect("config");
    assert!(config.result.is_none());
    assert!(config.config.expect("config").podcast.is_some());

    let scenarios = ScenarioServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let scenario_list = scenarios
        .list_scenarios(
            &ctx,
            &pb::ListScenariosRequest {
                locale: "en-US".to_owned(),
            },
        )
        .await
        .expect("scenarios");
    assert!(!scenario_list.scenarios.is_empty());

    let coach = CoachServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let quota = coach
        .get_quota(&ctx, &pb::GetQuotaRequest {})
        .await
        .expect("quota");
    assert!(quota.result.is_none());
    let quota = quota.quota.expect("quota");
    assert_eq!(quota.limit, 100);
    assert_eq!(quota.used, 0);
    assert!(!quota.llm_configured);

    let podcast = PodcastServiceClient::new(client, "micro-inkspeak-backend");
    let translations = podcast
        .get_course_translations(
            &ctx,
            &pb::PodcastTranslationsRequest {
                episode_id: "episode-1".to_owned(),
                source_hash: "a".repeat(64),
                title: "Episode 1".to_owned(),
                turns: vec![pb::PodcastTurn {
                    speaker: "Coach".to_owned(),
                    text: "Hello".to_owned(),
                }],
            },
        )
        .await
        .expect("translations");
    assert!(translations.result.is_none());
    assert!(translations.cached);
    assert!(translations.translations.is_empty());

    let unauthorized = vocabulary
        .list_decks(&Context::new("missing-user"), &pb::ListDecksRequest {})
        .await;
    assert!(unauthorized.is_err());
}

#[tokio::test]
async fn typing_services_roundtrip() {
    let (service, user_id) = start_service().await;
    let client = service.client().clone();
    let ctx = context(&user_id, "zh-CN");
    let vocabulary = VocabularyServiceClient::new(client.clone(), "micro-inkspeak-backend");
    let deck = vocabulary
        .create_deck(
            &ctx,
            &pb::CreateDeckRequest {
                name: "Typing Deck".to_owned(),
                description: None,
                color: None,
            },
        )
        .await
        .expect("create deck")
        .deck
        .expect("deck");
    let card = vocabulary
        .create_card(
            &ctx,
            &pb::CreateCardRequest {
                deck_id: deck.id.clone(),
                front: "keyboard".to_owned(),
                back: "键盘".to_owned(),
                pronunciation: None,
                tags: Vec::new(),
                examples: Vec::new(),
            },
        )
        .await
        .expect("create card")
        .card
        .expect("card");

    let typing = TypeServiceClient::new(client, "micro-inkspeak-backend");
    let sync = typing
        .sync(
            &ctx,
            &pb::SyncTypeRequest {
                session: Some(pb::TypeSession {
                    id: "ts_1".to_owned(),
                    deck_id: Some(deck.id.clone()),
                    deck_name: Some(deck.name.clone()),
                    mode: "word".to_owned(),
                    total_cards: 1,
                    completed: 1,
                    skipped: 0,
                    egregious_count: 0,
                    avg_accuracy: 1.0,
                    avg_wpm: 30.0,
                    duration_ms: 2_000,
                    created_at: "2027-01-02T00:00:00Z".to_owned(),
                }),
                entries: vec![pb::TypeEntry {
                    id: "te_1".to_owned(),
                    card_id: card.id.clone(),
                    deck_id: deck.id.clone(),
                    mode: "word".to_owned(),
                    correct_chars: 8,
                    wrong_chars: 1,
                    accuracy: 8.0 / 9.0,
                    wpm: 30.0,
                    duration_ms: 2_000,
                    egregious: false,
                    created_at: "2027-01-02T00:00:01Z".to_owned(),
                }],
            },
        )
        .await
        .expect("sync typing");
    assert!(sync.result.is_none());
    assert!(sync.saved_session);
    assert_eq!(sync.saved_entries, 1);

    let stats = typing
        .get_stats(&ctx, &pb::GetTypeStatsRequest {})
        .await
        .expect("typing stats");
    assert!(stats.result.is_none());
    assert_eq!(stats.recent_sessions.len(), 1);
    assert_eq!(stats.mastery.len(), 1);
    assert_eq!(stats.deck_accuracy.len(), 1);

    let resume = pb::TypeResume {
        deck_id: deck.id.clone(),
        deck_name: Some(deck.name.clone()),
        mode: "word".to_owned(),
        card_id: card.id.clone(),
        target: "keyboard".to_owned(),
        char_index: 1,
        correct_chars: 1,
        wrong_chars: 0,
        typed_states: vec![pb::TypedCharState {
            state: "correct".to_owned(),
            input_char: Some("k".to_owned()),
        }],
        updated_at: "2027-01-02T00:00:02Z".to_owned(),
    };
    let put = typing
        .put_resume(
            &ctx,
            &pb::PutTypeResumeRequest {
                resume: Some(resume),
            },
        )
        .await
        .expect("put resume");
    assert!(put.result.is_none());
    let got = typing
        .get_resume(
            &ctx,
            &pb::GetTypeResumeRequest {
                deck_id: deck.id.clone(),
            },
        )
        .await
        .expect("get resume")
        .resume
        .expect("resume");
    assert_eq!(got.char_index, 1);
    assert_eq!(got.typed_states.len(), 1);
    let deleted = typing
        .delete_resume(
            &ctx,
            &pb::DeleteTypeResumeRequest {
                deck_id: deck.id.clone(),
            },
        )
        .await
        .expect("delete resume");
    assert!(deleted.result.is_none());
    assert!(deleted.deleted);

    let mistakes = typing
        .sync_mistakes(
            &ctx,
            &pb::SyncTypeMistakesRequest {
                add: vec![pb::TypeMistakeAdd {
                    card_id: card.id.clone(),
                    deck_id: deck.id.clone(),
                    entry_id: Some("te_1".to_owned()),
                }],
                remove: Vec::new(),
            },
        )
        .await
        .expect("sync mistakes");
    assert!(mistakes.result.is_none());
    assert_eq!(mistakes.added, 1);
    assert_eq!(mistakes.total, 1);

    let listed = typing
        .list_mistakes(&ctx, &pb::ListTypeMistakesRequest {})
        .await
        .expect("list mistakes");
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].wrong_count, 1);
    assert_eq!(
        listed.items[0].card.as_ref().expect("card").front,
        "keyboard"
    );

    let removed = typing
        .sync_mistakes(
            &ctx,
            &pb::SyncTypeMistakesRequest {
                add: Vec::new(),
                remove: vec![card.id],
            },
        )
        .await
        .expect("remove mistake");
    assert_eq!(removed.removed, 1);
    assert_eq!(removed.total, 0);
}

#[test]
fn type_service_proto_json_roundtrips_int64_fields() {
    let schema = micro_inkspeak_backend::generated::proto_json_schema().expect("schema");
    let response = pb::GetTypeStatsResponse {
        recent_sessions: vec![pb::TypeSession {
            id: "ts_1".to_owned(),
            deck_id: None,
            deck_name: None,
            mode: "word".to_owned(),
            total_cards: 1,
            completed: 1,
            skipped: 0,
            egregious_count: 0,
            avg_accuracy: 1.0,
            avg_wpm: 20.0,
            duration_ms: 2_000,
            created_at: "2027-01-02T00:00:00Z".to_owned(),
        }],
        daily_trend: Vec::new(),
        mastery: Vec::new(),
        deck_accuracy: Vec::new(),
        result: None,
    };

    let encoded = schema
        .encode_response("application/json", &response, "TypeService.GetStats")
        .expect("encode response");
    let json: serde_json::Value = serde_json::from_slice(&encoded).expect("json");
    assert_eq!(json["recentSessions"][0]["totalCards"], "1");
    assert_eq!(json["recentSessions"][0]["durationMs"], "2000");

    let request: pb::SyncTypeRequest = schema
        .decode_request(
            "application/json",
            br#"{"session":{"id":"ts_1","mode":"word","totalCards":1,"durationMs":2000,"createdAt":"2027-01-02T00:00:00Z"},"entries":[]}"#,
            "TypeService.Sync",
        )
        .expect("decode request");
    let session = request.session.expect("session");
    assert_eq!(session.total_cards, 1);
    assert_eq!(session.duration_ms, 2_000);
}
