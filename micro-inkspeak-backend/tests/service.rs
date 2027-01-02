//! End-to-end RPC tests against the in-memory SQLite repository.

use std::sync::Arc;

use micro_inkspeak_backend::{
    App, Config, MemoryPodcastStore,
    generated::{
        inkspeak::v1 as pb,
        services::{
            AppConfigServiceClient, CoachServiceClient, HealthServiceClient, PodcastServiceClient,
            ScenarioServiceClient, UserSettingsServiceClient, VocabularyServiceClient,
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
