//! End-to-end RPC tests against the in-memory store and a stub LLM.

use std::sync::Arc;

use axum::{Json, Router, routing::post};
use micro_rehearse_backend::{
    App, Config, MemoryStore,
    generated::{
        rehearse::v1 as pb,
        services::{
            CoachServiceClient, HealthServiceClient, MaterialServiceClient, PodcastServiceClient,
            ScenarioServiceClient, UserSettingsServiceClient,
        },
    },
    handler,
};
use rust_micro::{
    Context, broker::memory::MemoryBroker, cmd::Config as MicroConfig,
    registry::memory::MemoryRegistry, service::Service, transport::memory::MemoryTransport,
};

fn test_config(llm_base_url: &str) -> Config {
    Config {
        service_name: "micro-rehearse-backend".to_owned(),
        service_version: "1.0.0".to_owned(),
        http_addr: "127.0.0.1:0".to_owned(),
        database_url: None,
        transport: "grpc".to_owned(),
        llm_base_url: Some(llm_base_url.to_owned()),
        llm_api_key: Some("test-key".to_owned()),
        llm_model: Some("test-model".to_owned()),
        digital_human_url: None,
        auth_service_url: None,
    }
}

fn user_context() -> Context {
    let mut ctx = Context::new("test-request");
    ctx.set_value("X-User-Id", "usr_1");
    ctx.set_value("X-User-Email", "user@example.com");
    ctx.set_value("X-User-Name", "User One");
    ctx.set_value("X-User-Status", "active");
    ctx
}

fn llm_reply(content: serde_json::Value) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "choices": [{
            "message": { "content": content.to_string() }
        }]
    }))
}

async fn llm_stub() -> String {
    let app = Router::new().route(
        "/chat/completions",
        post(|Json(body): Json<serde_json::Value>| async move {
            let messages = body["messages"].as_array().cloned().unwrap_or_default();
            let system = messages
                .first()
                .and_then(|message| message["content"].as_str())
                .unwrap_or_default();
            let user = messages
                .get(1)
                .and_then(|message| message["content"].as_str())
                .unwrap_or_default();
            if system.contains("You are role-playing a colleague") {
                return llm_reply(serde_json::json!({
                    "reply": "Sounds good, let's keep going.",
                    "reply_translation": "听起来不错，我们继续。",
                    "mood": "friendly",
                    "feedback": {
                        "corrections": [{"original":"I goes","corrected":"I go","explanation_zh":"主谓一致"}],
                        "better_phrasing": null,
                        "expressions": [{"text":"Let's keep going.","translation":"我们继续吧。"}]
                    },
                    "next_lines": [
                        {"text":"Sure, let's keep going.","translation":"好的，我们继续。"},
                        {"text":"Sounds good, let's keep going.","translation":"重复句"}
                    ]
                }));
            }
            if system.contains("You are an English speaking coach") {
                return llm_reply(serde_json::json!({
                    "overall_zh": "整体不错",
                    "overall_en": "Good overall",
                    "strengths": ["clear"],
                    "improvements": ["be specific"],
                    "expressions": [{"text":"Let's keep going.","translation":"我们继续吧。"}],
                    "interview_feedback": null
                }));
            }
            if system.contains("simultaneous interpreter") {
                return llm_reply(serde_json::json!({ "translation": "你好" }));
            }
            if system.contains("You design speaking-practice scenarios") {
                return llm_reply(serde_json::json!({
                    "category": "daily",
                    "title": "咖啡间闲聊",
                    "description": "和同事轻松聊天",
                    "persona": {"name":"Alex","role":"Colleague","accent":"en-US","tone":"friendly"},
                    "setting": "coffee_chat",
                    "opening_line": "Hey, how's your week going?",
                    "opening_line_translation": "嘿，这周过得怎么样？",
                    "opening_next_lines": [
                        {"text":"Pretty good, thanks!","translation":"挺好的，谢谢！"},
                        {"text":"A bit busy, but okay.","translation":"有点忙，但还行。"}
                    ],
                    "focus_points": ["small talk", "follow-up"],
                    "difficulty": "easy",
                    "max_turns": 6
                }));
            }
            if system.contains("You extract hiring-focused profiles") {
                return llm_reply(serde_json::json!({ "profile": "3 年 Rust 后端经验" }));
            }
            if system.contains("You translate an English business-English podcast") {
                let payload: serde_json::Value =
                    serde_json::from_str(user).unwrap_or_else(|_| serde_json::json!({}));
                let turns = payload["turns"].as_array().cloned().unwrap_or_default();
                let translations: Vec<serde_json::Value> = turns
                    .iter()
                    .enumerate()
                    .map(|(index, _)| {
                        serde_json::json!({
                            "turn_index": index,
                            "translation": format!("第{}句", index + 1)
                        })
                    })
                    .collect();
                return llm_reply(serde_json::json!({ "translations": translations }));
            }
            llm_reply(serde_json::json!({ "reply": "ok" }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub serve");
    });
    format!("http://{address}")
}

async fn start_service(llm_base_url: &str) -> Service {
    let app = Arc::new(App::new(test_config(llm_base_url), MemoryStore::shared()).expect("app"));
    let service = Service::builder()
        .name("micro-rehearse-backend")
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
    service
}

#[tokio::test]
async fn rpc_services_roundtrip_with_stub_llm() {
    let base = llm_stub().await;
    let service = start_service(&base).await;
    let client = service.client().clone();
    let ctx = user_context();

    let health = HealthServiceClient::new(client.clone(), "micro-rehearse-backend");
    let health_response = health
        .health(&ctx, &pb::HealthRequest {})
        .await
        .expect("health");
    assert_eq!(health_response.status, "ok");
    assert_eq!(health_response.database, "ok");

    let scenarios = ScenarioServiceClient::new(client.clone(), "micro-rehearse-backend");
    let list = scenarios
        .list_scenarios(
            &ctx,
            &pb::ListScenariosRequest {
                language: "en-US".to_owned(),
            },
        )
        .await
        .expect("list");
    assert_eq!(list.scenarios.len(), 14);
    let bad = scenarios
        .list_scenarios(
            &ctx,
            &pb::ListScenariosRequest {
                language: "fr".to_owned(),
            },
        )
        .await
        .expect("bad list");
    assert_eq!(bad.result.expect("result").err_code, 40000);

    let coach = CoachServiceClient::new(client.clone(), "micro-rehearse-backend");
    let who = coach
        .who_am_i(&ctx, &pb::WhoAmIRequest {})
        .await
        .expect("whoami");
    assert_eq!(who.sub, "usr_1");
    assert_eq!(who.email, "user@example.com");

    let quota = coach
        .get_quota(&ctx, &pb::GetQuotaRequest {})
        .await
        .expect("quota");
    assert_eq!(quota.limit, 100);
    assert_eq!(quota.used, 0);
    assert!(quota.llm_configured);

    let settings_client = UserSettingsServiceClient::new(client.clone(), "micro-rehearse-backend");
    let initial = settings_client
        .get_settings(&ctx, &pb::GetSettingsRequest {})
        .await
        .expect("get settings");
    assert_eq!(initial.settings_json, "{}");
    let updated = settings_client
        .update_settings(
            &ctx,
            &pb::UpdateSettingsRequest {
                settings_json: r#"{"theme":"dark","language":"en","speech":{"provider":"elevenlabs","speech_speed":0.9}}"#.to_owned(),
            },
        )
        .await
        .expect("update settings");
    assert!(updated.result.is_none());
    assert!(updated.settings_json.contains("\"updated_at\""));
    let invalid = settings_client
        .update_settings(
            &ctx,
            &pb::UpdateSettingsRequest {
                settings_json: r#"{"theme":"ink","language":"en","speech":{}}"#.to_owned(),
            },
        )
        .await
        .expect("invalid settings");
    assert_eq!(invalid.result.expect("result").err_code, 40000);

    let scenario = list.scenarios[0].clone();
    let turn = coach
        .turn(
            &ctx,
            &pb::TurnRequest {
                scenario: Some(scenario.clone()),
                scenario_id: Some(scenario.id.clone()),
                history: vec![],
                user_text: "Hello there".to_owned(),
                mode: "feedback".to_owned(),
                completed_turns: None,
                language: None,
                material: None,
                scripted_reply: None,
            },
        )
        .await
        .expect("turn");
    assert!(turn.result.is_none());
    assert_eq!(turn.turn_index, 1);
    assert_eq!(turn.reply, "Sounds good, let's keep going.");
    assert_eq!(turn.mood, "friendly");
    assert_eq!(turn.next_lines.len(), 1);
    assert_eq!(turn.feedback.expect("feedback").corrections.len(), 1);

    let quota = coach
        .get_quota(&ctx, &pb::GetQuotaRequest {})
        .await
        .expect("quota after turn");
    assert_eq!(quota.used, 1);
    assert_eq!(quota.remaining, Some(99));

    let translate = coach
        .translate(
            &ctx,
            &pb::TranslateRequest {
                text: "Hello".to_owned(),
            },
        )
        .await
        .expect("translate");
    assert_eq!(translate.translation, "你好");

    let summary = coach
        .summary(
            &ctx,
            &pb::SummaryRequest {
                scenario: Some(scenario.clone()),
                scenario_id: Some(scenario.id.clone()),
                history: vec![pb::Turn {
                    role: "user".to_owned(),
                    content: "Hello there".to_owned(),
                }],
                language: None,
                material: None,
            },
        )
        .await
        .expect("summary");
    assert!(summary.result.is_none());
    assert_eq!(summary.stats.expect("stats").turns, 1);
    assert_eq!(summary.strengths, vec!["clear"]);

    let draft = coach
        .draft_scenario(
            &ctx,
            &pb::DraftScenarioRequest {
                description: "咖啡间和同事闲聊".to_owned(),
                language: Some("en-US".to_owned()),
            },
        )
        .await
        .expect("draft");
    let draft_scenario = draft.scenario.expect("scenario");
    assert!(draft_scenario.id.starts_with("custom_"));
    assert_eq!(draft_scenario.source, "custom");

    let material = MaterialServiceClient::new(client.clone(), "micro-rehearse-backend");
    let profile = material
        .profile(
            &ctx,
            &pb::MaterialProfileRequest {
                kind: "resume".to_owned(),
                text: "Rust backend engineer".to_owned(),
            },
        )
        .await
        .expect("profile");
    assert_eq!(profile.profile, "3 年 Rust 后端经验");

    let podcast = PodcastServiceClient::new(client.clone(), "micro-rehearse-backend");
    let request = pb::PodcastTranslationsRequest {
        episode_id: "ep-1".to_owned(),
        source_hash: "a".repeat(64),
        title: "Episode 1".to_owned(),
        turns: vec![
            pb::PodcastTurn {
                speaker: "A".to_owned(),
                text: "Hello".to_owned(),
            },
            pb::PodcastTurn {
                speaker: "B".to_owned(),
                text: "Hi there".to_owned(),
            },
        ],
    };
    let stored = podcast
        .get_translations(&ctx, &request)
        .await
        .expect("stored");
    assert!(stored.translations.is_empty());
    assert!(stored.cached);
    let generated = podcast
        .generate_translations(&ctx, &request)
        .await
        .expect("generate");
    assert!(!generated.cached);
    assert_eq!(generated.translations.len(), 2);
    assert_eq!(generated.translations[0].translation, "第1句");
    let cached = podcast
        .generate_translations(&ctx, &request)
        .await
        .expect("cached");
    assert!(cached.cached);

    let missing_identity = Context::new("no-user");
    let error = coach
        .who_am_i(&missing_identity, &pb::WhoAmIRequest {})
        .await
        .expect_err("missing identity");
    assert_eq!(error.code, 500);

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn rpc_business_errors_follow_accept_language() {
    let base = llm_stub().await;
    let service = start_service(&base).await;
    let client = service.client().clone();

    let mut zh = Context::new("zh-request");
    zh.set_value("X-User-Id", "usr_1");
    zh.set_value("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8");

    let scenarios = ScenarioServiceClient::new(client.clone(), "micro-rehearse-backend");
    let response = scenarios
        .list_scenarios(
            &zh,
            &pb::ListScenariosRequest {
                language: "fr".to_owned(),
            },
        )
        .await
        .expect("list");
    let result = response.result.expect("result");
    assert_eq!(result.err_code, 40000);
    assert_eq!(
        result.message,
        "language 必须是以下值之一：zh-CN, en-US, en-GB, en-IN, en-AU"
    );

    let settings = UserSettingsServiceClient::new(client.clone(), "micro-rehearse-backend");
    let response = settings
        .update_settings(
            &zh,
            &pb::UpdateSettingsRequest {
                settings_json: r#"{"theme":"ink","language":"en","speech":{}}"#.to_owned(),
            },
        )
        .await
        .expect("update settings");
    let result = response.result.expect("result");
    assert_eq!(result.err_code, 40000);
    assert_eq!(result.message, "theme 必须是 light 或 dark");

    let mut en = Context::new("en-request");
    en.set_value("X-User-Id", "usr_1");
    en.set_value("Accept-Language", "en-US");
    let response = scenarios
        .list_scenarios(
            &en,
            &pb::ListScenariosRequest {
                language: "fr".to_owned(),
            },
        )
        .await
        .expect("list");
    assert_eq!(
        response.result.expect("result").message,
        "language must be one of zh-CN, en-US, en-GB, en-IN, en-AU"
    );

    service.stop().await.expect("stop");
}
