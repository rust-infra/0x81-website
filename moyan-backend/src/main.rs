use axum::{
    Extension, Router,
    http::Method,
    http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderName, HeaderValue},
    routing::get,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;

mod controllers;
mod middleware;
mod models;
mod repositories;
mod routes;
mod services;

use crate::middleware::error::AppState;
use crate::repositories::repository_from_env;
use crate::routes::{coach, health, internal, podcast, settings, sync, typing, vocabulary};
use crate::services::Services;

fn parse_allowed_origins() -> Vec<HeaderValue> {
    let origins = std::env::var("ALLOWED_ORIGINS")
        .unwrap_or_else(|_| {
            "http://localhost:4323,http://localhost:5000,http://127.0.0.1:5000,http://localhost:5001,http://127.0.0.1:5001,http://localhost:5173,http://127.0.0.1:5173,http://localhost:5174,http://127.0.0.1:5174,http://localhost:8081,http://127.0.0.1:8081"
                .to_string()
        });
    origins
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| HeaderValue::from_str(s).expect("Invalid allowed origin in ALLOWED_ORIGINS"))
        .collect()
}

fn build_app(state: AppState) -> Router {
    // CORS configuration
    // Must use explicit origins when allow_credentials(true) is enabled.
    // Set ALLOWED_ORIGINS as a comma-separated list (e.g. "https://app.example.com,https://admin.example.com").
    let cors = CorsLayer::new()
        .allow_origin(parse_allowed_origins())
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
            Method::HEAD,
        ])
        .allow_headers([
            AUTHORIZATION,
            CONTENT_TYPE,
            ACCEPT,
            HeaderName::from_static("x-requested-with"),
            HeaderName::from_static("x-client-id"),
        ])
        .allow_credentials(true);

    Router::new()
        .nest("/internal", internal::routes())
        .route("/api/settings", settings::router())
        .route("/api/settings/", settings::router())
        .nest("/api/sync", sync::routes())
        .nest("/api", vocabulary::routes())
        .nest("/api/podcast", podcast::routes())
        .route("/api/config", get(crate::controllers::podcast::config))
        .nest("/api/type", typing::routes())
        .nest("/api/health", health::routes())
        .nest("/api/coach", coach::routes())
        .route("/", get(root_handler))
        .layer(Extension(state.clone()))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::{build_app, parse_allowed_origins};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use std::sync::Arc;
    use tower::ServiceExt;

    use crate::middleware::error::AppState;
    use crate::repositories::SqliteRepositories;
    use crate::services::Services;

    /// Serializes tests that mutate process-global env vars (cache dir, stub
    /// flags) so parallel runs cannot clobber each other.
    static TEST_ENV_MUTEX: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    #[test]
    fn default_allowed_origins_include_local_frontend_hosts() {
        unsafe {
            std::env::remove_var("ALLOWED_ORIGINS");
        }

        let origins = parse_allowed_origins()
            .into_iter()
            .map(|value| value.to_str().unwrap().to_string())
            .collect::<Vec<_>>();

        assert!(origins.contains(&"http://localhost:5173".to_string()));
        assert!(origins.contains(&"http://127.0.0.1:5173".to_string()));
        assert!(origins.contains(&"http://localhost:8081".to_string()));
        assert!(origins.contains(&"http://127.0.0.1:8081".to_string()));
        assert!(origins.contains(&"http://127.0.0.1:5000".to_string()));
        assert!(origins.contains(&"http://localhost:5001".to_string()));
        assert!(origins.contains(&"http://127.0.0.1:5001".to_string()));
    }

    #[tokio::test]
    async fn settings_route_matches_with_and_without_trailing_slash() -> anyhow::Result<()> {
        let repository = Arc::new(SqliteRepositories::connect("sqlite::memory:").await?);
        let state = test_state(repository);
        let app = build_app(state);

        for path in ["/api/settings", "/api/settings/"] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(path)
                        .header("authorization", format!("Bearer {}", test_bearer()))
                        .body(Body::empty())?,
                )
                .await?;
            assert_eq!(
                response.status(),
                StatusCode::OK,
                "expected {path} to match the settings route"
            );
        }
        Ok(())
    }

    /// Token accepted by `TestTokenVerifier` (replaces signed JWTs in tests).
    ///
    /// Production verifies tokens through `micro-auth-backend`; tests use the
    /// in-process verifier to keep them deterministic.
    fn test_bearer() -> String {
        test_bearer_for("test-user")
    }

    fn test_bearer_for(sub: &str) -> String {
        crate::middleware::auth::test_token(sub)
    }

    /// 预建一个测试用户并返回它的 id。
    ///
    /// `type_sessions` / `type_resume` 等表对 `users` 有外键，而 sqlx 的 SQLite
    /// 连接默认开启外键强制——只签一个合法 JWT 还不够，被写的行必须真的有主人。
    async fn seed_test_user(state: &AppState) -> String {
        state
            .services
            .auth
            .find_or_create_user(crate::models::UserIdentity {
                provider: "test",
                provider_id: "test-user",
                name: "Test User",
                email: "test@example.com",
                avatar: None,
            })
            .await
            .expect("seed test user")
            .id
    }

    fn test_state(repository: Arc<SqliteRepositories>) -> AppState {
        AppState {
            services: Services::new(repository),
            auth_verifier: Arc::new(crate::middleware::auth::TestTokenVerifier),
            internal_token: "test-internal-token".to_string(),
            allow_legacy_token_auth: false,
        }
    }

    fn valid_type_payload() -> serde_json::Value {
        serde_json::json!({
            "session": {
                "id": "ts_http_1",
                "deck_id": null,
                "deck_name": "全部词汇",
                "mode": "word",
                "total_cards": 2,
                "completed": 2,
                "skipped": 0,
                "egregious_count": 0,
                "avg_accuracy": 0.9,
                "avg_wpm": 25.0,
                "duration_ms": 60_000,
                "created_at": "2026-08-01T08:00:00Z"
            },
            "entries": [
                {
                    "id": "te_http_1",
                    "card_id": "card_a",
                    "deck_id": "deck_a",
                    "mode": "word",
                    "correct_chars": 9,
                    "wrong_chars": 1,
                    "accuracy": 0.9,
                    "wpm": 25.0,
                    "duration_ms": 4_000,
                    "egregious": false,
                    "created_at": "2026-08-01T08:00:04Z"
                }
            ]
        })
    }

    fn coach_turn_payload(user_text: &str) -> serde_json::Value {
        serde_json::json!({
            "scenario": {
                "id": "custom_x", "source": "custom", "category": "daily",
                "title": "t", "description": "d",
                "persona": { "name": "A", "role": "R", "locale": "en-US", "tone": "friendly" },
                "setting": "meeting", "opening_line": "Hi",
                "focus_points": [], "difficulty": "easy", "max_turns": 6
            },
            "history": [],
            "user_text": user_text,
            "coach_mode": "feedback"
        })
    }

    /// 超过 user_text 上限时必须在调用 LLM 之前就 400（校验先于配额与上游请求）。
    #[tokio::test]
    async fn coach_turn_rejects_overlong_user_text_before_llm() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let payload = coach_turn_payload(&"x".repeat(2_001));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/turn")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[tokio::test]
    async fn coach_turn_rejects_after_turn_limit_before_llm() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let mut payload = coach_turn_payload("One more turn");
        payload["completed_turns"] = serde_json::json!(6);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/turn")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    /// Explicit real-upstream smoke test. Run with:
    /// `cargo test real_llm_contract_smoke -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "requires real LLM credentials"]
    async fn real_llm_contract_smoke() -> anyhow::Result<()> {
        // This opt-in test must use the same admin DB the user configured,
        // not an empty in-memory settings store.
        let services = Services::new(crate::repositories::repository_from_env().await?);
        let user_id = "real-llm-smoke-user";
        let presets = crate::services::coach_scenarios::list_presets("zh-CN");
        let scenario = presets
            .iter()
            .find(|scenario| scenario.id == "standup_update")
            .expect("standup preset")
            .clone();

        let settings = services
            .admin_collect
            .llm_settings()
            .await
            .map_err(|error| anyhow::anyhow!("load LLM settings failed: {error:?}"))?;
        eprintln!(
            "real LLM config: configured={} base_host={} model={}",
            !settings.api_key.trim().is_empty()
                && !settings.base_url.trim().is_empty()
                && !settings.model.trim().is_empty(),
            settings
                .base_url
                .split("://")
                .nth(1)
                .and_then(|rest| rest.split('/').next())
                .unwrap_or("(empty)"),
            settings.model
        );
        let _direct = crate::services::llm_client::chat_json(
            &settings,
            "Return JSON only: {\"ok\":true}",
            "Return the JSON object now.",
            None,
            Some(64),
        )
        .await
        .map_err(|error| anyhow::anyhow!("direct real LLM call failed: {error:?}"))?;

        let turn = services
            .coach
            .turn(
                user_id,
                crate::models::CoachTurnRequest {
                    scenario: scenario.clone(),
                    scenario_id: Some("standup_update".into()),
                    history: vec![],
                    user_text:
                        "We finish the API yesterday and today do the UI.".into(),
                    completed_turns: None,
                    coach_mode: crate::models::CoachMode::Feedback,
                    locale: Some("zh-CN".into()),
                    interview: None,
                },
            )
            .await
            .map_err(|error| anyhow::anyhow!("real turn failed: {error:?}"))?;
        assert!(!turn.reply.trim().is_empty());
        assert!(["neutral", "friendly", "curious", "encouraging", "concerned"]
            .contains(&turn.mood.as_str()));
        eprintln!(
            "real turn ok: reply={} corrections={:?}",
            turn.reply,
            turn.feedback
                .as_ref()
                .map(|feedback| feedback.corrections.len())
                .unwrap_or(0)
        );

        let summary = services
            .coach
            .summary(crate::models::CoachSummaryRequest {
                scenario: scenario.clone(),
                scenario_id: Some("standup_update".into()),
                history: vec![
                    crate::models::CoachTurn {
                        role: crate::models::CoachRole::Coach,
                        content: scenario.opening_line.clone(),
                    },
                    crate::models::CoachTurn {
                        role: crate::models::CoachRole::User,
                        content: "We finish the API yesterday and today do the UI.".into(),
                    },
                ],
                locale: Some("zh-CN".into()),
                interview: None,
            })
            .await
            .map_err(|error| anyhow::anyhow!("real summary failed: {error:?}"))?;
        assert!(
            !summary.overall_zh.trim().is_empty() || !summary.overall_en.trim().is_empty()
        );
        eprintln!("real summary ok: {}", summary.overall_en);

        let drafted = services
            .coach
            .draft_scenario(
                user_id,
                crate::models::CoachScenarioDraftRequest {
                    description: "我想练习线上故障时给美国同事同步进展".into(),
                    locale: Some("zh-CN".into()),
                },
            )
            .await
            .map_err(|error| anyhow::anyhow!("real draft failed: {error:?}"))?;
        assert!(drafted.id.starts_with("custom_"));
        assert!(drafted.opening_line.chars().any(|ch| ch.is_ascii_alphabetic()));
        assert!(!drafted.opening_line.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch)));
        eprintln!("real draft ok: {}", drafted.id);

        let profile = services
            .interview_profile
            .profile(
                user_id,
                crate::models::InterviewProfileRequest {
                    kind: "resume".into(),
                    text: "5 years backend engineer. Built a payments gateway, reduced P99 from 800ms to 120ms.".into(),
                },
            )
            .await
            .map_err(|error| anyhow::anyhow!("real profile failed: {error:?}"))?;
        assert!(!profile.profile.trim().is_empty());
        eprintln!("real profile ok: chars={}", profile.profile.chars().count());

        // A tiny valid 1x1 PNG. With a non-vision model this must map to 422;
        // if the configured model supports vision, OCR should return text.
        let image = crate::services::llm_client::ImagePart {
            media_type: "image/png".into(),
            data_base64: "iVBORw0KGgoAAAANSUhEUgAAAMAAAAA4CAAAAACOdqivAAAAeElEQVR42u3YMQ6AIAwF0N7/0hoXB2KJoomUvD9SaHgLEGIrngAAAAAAAFgGEEfaCedYZEnX9jtfTWmaAgAAfA4Y3OLz6l0FAAAAAADAYoD+YyG98AEAAJxCAAAAAAAAAO9+5gar83wtAgAUB1QMAAAAAAAAwJ/ZAeuHviAi6SoNAAAAAElFTkSuQmCC".into(),
        };
        match services.interview_ocr.ocr(user_id, vec![image]).await {
            Ok(text) => {
                assert!(!text.trim().is_empty());
                eprintln!("real OCR ok: chars={}", text.chars().count());
            }
            Err(crate::middleware::error::AppError::Unprocessable { reason, .. }) => {
                assert_eq!(reason, "vision_not_supported");
                eprintln!("real OCR mapping ok: vision_not_supported");
            }
            Err(error) => return Err(anyhow::anyhow!("real OCR failed: {error:?}")),
        }

        Ok(())
    }

    /// Missing LLM configuration returns 503 before quota is consumed.
    #[tokio::test]
    async fn coach_turn_unconfigured_llm_does_not_consume_quota() -> anyhow::Result<()> {
        let _guard = TEST_ENV_MUTEX.lock().await;
        let _api = EnvGuard::set("MOYAN_LLM_API_KEY", "");

        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state.clone());
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/turn")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(coach_turn_payload("Hello there").to_string()))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);

        let (_, used, _) = state
            .services
            .coach_quota
            .snapshot(&sub)
            .await
            .expect("read quota snapshot");
        assert_eq!(used, 0);
        Ok(())
    }

    /// 配额用尽返回 429，且带上 limit / used / resets_at。
    #[tokio::test]
    async fn coach_quota_returns_429_with_details() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        state
            .services
            .admin_collect
            .update_llm_settings(crate::models::UpdateLlmSettingsRequest {
                base_url: Some("https://api.example.com/v1".into()),
                api_key: Some("test-key".into()),
                model: Some("test-model".into()),
                temperature: None,
                clear_api_key: false,
            })
            .await
            .expect("configure fake llm for quota test");
        state
            .services
            .coach_settings
            .update(crate::services::CoachSettings {
                daily_turn_limit: 1,
                enabled: true,
            })
            .await
            .expect("set coach quota limit");

        // 先真实消费一次额度，使 used == limit == 1
        state
            .services
            .coach_quota
            .check_and_consume(&sub)
            .await
            .expect("consume one quota unit");

        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let payload = coach_turn_payload("Hello there");

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/turn")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);

        let body = read_json(response).await?;
        assert_eq!(body["error"]["reason"], "coach_quota_exceeded");
        assert_eq!(body["error"]["limit"], 1);
        assert_eq!(body["error"]["used"], 1);
        assert!(body["error"]["resets_at"].is_string());
        Ok(())
    }

    /// The coach tab needs a read-only quota snapshot before the first turn.
    #[tokio::test]
    async fn coach_quota_status_exposes_remaining() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        state
            .services
            .coach_settings
            .update(crate::services::CoachSettings {
                daily_turn_limit: 2,
                enabled: true,
            })
            .await
            .expect("set coach quota limit");
        state
            .services
            .coach_quota
            .check_and_consume(&sub)
            .await
            .expect("consume one quota unit");
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/coach/quota")
                    .header("authorization", bearer)
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["limit"], 2);
        assert_eq!(body["data"]["used"], 1);
        assert_eq!(body["data"]["remaining"], 1);
        assert!(body["data"]["resets_at"].is_string());
        assert_eq!(body["data"]["enabled"], true);
        assert!(body["data"]["llm_configured"].is_boolean());
        assert_eq!(body["data"]["stt_configured"], false);
        assert_eq!(body["data"]["tts_configured"], false);
        Ok(())
    }

    /// `/api/coach/quota` 的 stt_configured / tts_configured 只在「已配置且已启用」时为 true。
    #[tokio::test]
    async fn coach_quota_voice_flags_require_enabled() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        state
            .services
            .stt
            .update_settings(crate::models::UpdateSttSettingsRequest {
                provider: None,
                enabled: Some(false),
                api_key: Some("sk-test".to_string()),
                base_url: None,
                model: None,
                clear_api_key: false,
            })
            .await
            .expect("configure STT");
        state
            .services
            .tts
            .update_settings(crate::models::UpdateTtsSettingsRequest {
                provider: Some("edge".to_string()),
                enabled: Some(false),
                api_key: None,
                base_url: None,
                model: None,
                voice: None,
                clear_api_key: false,
            })
            .await
            .expect("configure TTS");
        let app = build_app(state.clone());
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/coach/quota")
                    .header("authorization", bearer.clone())
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["stt_configured"], false);
        assert_eq!(body["data"]["tts_configured"], false);

        state
            .services
            .stt
            .update_settings(crate::models::UpdateSttSettingsRequest {
                provider: None,
                enabled: Some(true),
                api_key: None,
                base_url: None,
                model: None,
                clear_api_key: false,
            })
            .await
            .expect("enable STT");
        state
            .services
            .tts
            .update_settings(crate::models::UpdateTtsSettingsRequest {
                provider: None,
                enabled: Some(true),
                api_key: None,
                base_url: None,
                model: None,
                voice: None,
                clear_api_key: false,
            })
            .await
            .expect("enable TTS");

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/coach/quota")
                    .header("authorization", bearer)
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["stt_configured"], true);
        assert_eq!(body["data"]["tts_configured"], true);
        Ok(())
    }

    /// 转写接口需要 JWT；未配置 STT 时返回 503（而不是消费配额）。
    #[tokio::test]
    async fn coach_transcribe_requires_auth_and_configured_stt() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state.clone());
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/transcribe")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        // 带 JWT 但缺 audio → 400
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/transcribe")
                    .header("authorization", bearer.clone())
                    .header("content-type", "multipart/form-data; boundary=XBOUND")
                    .body(Body::from(
                        "--XBOUND\r\nContent-Disposition: form-data; name=\"language\"\r\n\r\nen-US\r\n--XBOUND--\r\n",
                    ))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // 带 audio 但未配置 STT → 503
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/transcribe")
                    .header("authorization", bearer.clone())
                    .header("content-type", "multipart/form-data; boundary=XBOUND")
                    .body(Body::from(
                        "--XBOUND\r\nContent-Disposition: form-data; name=\"audio\"; filename=\"a.m4a\"\r\nContent-Type: audio/m4a\r\n\r\nAAAA\r\n--XBOUND--\r\n",
                    ))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);

        // 配好 Key 但未启用 → 仍 503，且明确提示未启用（不发起上游请求）
        state
            .services
            .stt
            .update_settings(crate::models::UpdateSttSettingsRequest {
                provider: None,
                enabled: Some(false),
                api_key: Some("sk-test".to_string()),
                base_url: None,
                model: None,
                clear_api_key: false,
            })
            .await
            .expect("configure disabled STT");
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/transcribe")
                    .header("authorization", bearer)
                    .header("content-type", "multipart/form-data; boundary=XBOUND")
                    .body(Body::from(
                        "--XBOUND\r\nContent-Disposition: form-data; name=\"audio\"; filename=\"a.m4a\"\r\nContent-Type: audio/m4a\r\n\r\nAAAA\r\n--XBOUND--\r\n",
                    ))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = read_json(response).await?;
        assert_eq!(
            body["error"]["message"],
            "Speech recognition is disabled"
        );
        Ok(())
    }

    /// 合成接口需要 JWT；缺 text → 400；未配置 TTS → 503。
    #[tokio::test]
    async fn coach_tts_requires_auth_and_configured_tts() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state.clone());
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/tts")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"hello"}"#))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/tts")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"   "}"#))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/tts")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"hello","provider":"google"}"#))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/tts")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"hello"}"#))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);

        // Edge 无需 Key，但未启用时同样 503（启用标志是总开关）
        state
            .services
            .tts
            .update_settings(crate::models::UpdateTtsSettingsRequest {
                provider: Some("edge".to_string()),
                enabled: Some(false),
                api_key: None,
                base_url: None,
                model: None,
                voice: None,
                clear_api_key: false,
            })
            .await
            .expect("configure disabled TTS");
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/tts")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"hello"}"#))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = read_json(response).await?;
        assert_eq!(body["error"]["message"], "Speech synthesis is disabled");
        Ok(())
    }

    /// 真实调用 Edge TTS 的完整 HTTP 链路（需要网络，默认忽略）：
    /// `cargo test coach_tts_edge_live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "requires network access to speech.platform.bing.com"]
    async fn coach_tts_edge_live() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        state
            .services
            .tts
            .update_settings(crate::models::UpdateTtsSettingsRequest {
                provider: Some("edge".to_string()),
                enabled: Some(true),
                api_key: None,
                base_url: None,
                model: None,
                voice: None,
                clear_api_key: false,
            })
            .await
            .expect("enable Edge TTS for live test");
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/tts")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"text":"Hello, this is a live Edge TTS test.","provider":"edge","voice":"en-US-AriaNeural","rate":-10}"#,
                    ))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|value| value.to_str().ok()),
            Some("audio/mpeg")
        );
        let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
        assert!(body.len() > 1000, "audio too small: {}", body.len());
        println!("edge http audio bytes: {}", body.len());
        Ok(())
    }

    /// `GET /api/coach/scenarios` 需要 JWT；带合法 token 时按 locale 返回预置场景。
    /// 这一条替代了计划里的手工 curl 步骤——同样验证路由挂载与鉴权，但可重复执行。
    #[tokio::test]
    async fn coach_scenarios_require_auth_and_return_presets() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/coach/scenarios")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/coach/scenarios?locale=en")
                    .header("authorization", bearer)
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_json(response).await?;
        let items = body["data"].as_array().expect("data is an array");
        assert_eq!(items.len(), 11);
        assert_eq!(items[0]["id"], "standup_update");
        assert_eq!(items[0]["title"], "Daily Standup");
        Ok(())
    }

    async fn read_json(response: axum::response::Response) -> anyhow::Result<serde_json::Value> {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// DOCX extraction works through the real multipart route and does not consume quota.
    #[tokio::test]
    async fn interview_text_extracts_docx_without_consuming_quota() -> anyhow::Result<()> {
        use std::io::Write as _;

        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;

        let cursor = std::io::Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(cursor);
        zip.start_file(
            "word/document.xml",
            zip::write::SimpleFileOptions::default(),
        )?;
        zip.write_all(
            br#"<w:body><w:p><w:r><w:t>Alice Chen</w:t></w:r></w:p><w:p><w:r><w:t>Backend Engineer</w:t></w:r></w:p></w:body>"#,
        )?;
        let docx = zip.finish()?.into_inner();

        let boundary = "moyan-test-boundary";
        let mut body = Vec::new();
        write!(
            body,
            "--{boundary}\r\nContent-Disposition: form-data; name=\"docs\"; filename=\"resume.docx\"\r\nContent-Type: application/vnd.openxmlformats-officedocument.wordprocessingml.document\r\n\r\n"
        )?;
        body.extend_from_slice(&docx);
        write!(body, "\r\n--{boundary}--\r\n")?;

        let app = build_app(state.clone());
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/interview/text")
                    .header("authorization", bearer)
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_json(response).await?;
        assert_eq!(body["data"]["source"], "document");
        assert_eq!(body["data"]["text"], "Alice Chen\nBackend Engineer");
        assert_eq!(body["data"]["char_count"], 27);
        assert_eq!(body["data"]["likely_scanned"], true);

        let (_, used, _) = state
            .services
            .coach_quota
            .snapshot(&sub)
            .await
            .expect("read quota snapshot");
        assert_eq!(used, 0, "document extraction must not consume quota");
        Ok(())
    }

    /// Profile validation runs through the real route before quota is consumed.
    #[tokio::test]
    async fn interview_profile_rejects_invalid_kind_before_quota() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state.clone());
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/coach/interview/profile")
                    .header("authorization", bearer)
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"kind":"cv","text":"resume text"}"#))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let (_, used, _) = state
            .services
            .coach_quota
            .snapshot(&sub)
            .await
            .expect("read quota snapshot");
        assert_eq!(used, 0, "invalid profile input must not consume quota");
        Ok(())
    }

    #[tokio::test]
    async fn type_sync_saves_session_and_entries() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/sync")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&valid_type_payload())?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_json(response).await?;
        assert_eq!(body["data"]["saved_session"], true);
        assert_eq!(body["data"]["saved_entries"], 1);
        Ok(())
    }

    #[tokio::test]
    async fn type_sync_rejects_invalid_mode_with_400() -> anyhow::Result<()> {
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let mut payload = valid_type_payload();
        payload["session"]["mode"] = serde_json::json!("typing");
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/sync")
                    .header("authorization", format!("Bearer {}", test_bearer()))
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload)?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[tokio::test]
    async fn type_sync_rejects_out_of_range_accuracy_with_400() -> anyhow::Result<()> {
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let mut payload = valid_type_payload();
        payload["entries"][0]["accuracy"] = serde_json::json!(1.5);
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/sync")
                    .header("authorization", format!("Bearer {}", test_bearer()))
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload)?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[tokio::test]
    async fn type_stats_returns_practiced_mastery() -> anyhow::Result<()> {
        let repository = Arc::new(SqliteRepositories::connect("sqlite::memory:").await?);
        let state = test_state(repository.clone());
        let sub = seed_test_user(&state).await;
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/sync")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&valid_type_payload())?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/type/stats")
                    .header("authorization", bearer.clone())
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["recent_sessions"].as_array().unwrap().len(), 1);
        assert_eq!(body["data"]["mastery"].as_array().unwrap().len(), 1);
        let mastery = &body["data"]["mastery"][0];
        assert_eq!(mastery["card_id"], "card_a");
        assert!(mastery["score"].as_f64().unwrap() > 0.0);
        Ok(())
    }

    #[tokio::test]
    async fn type_mistakes_sync_and_list_round_trip() -> anyhow::Result<()> {
        let repository = Arc::new(SqliteRepositories::connect("sqlite::memory:").await?);
        let state = test_state(repository.clone());
        let sub = seed_test_user(&state).await;
        let deck = state
            .services
            .vocabulary
            .create_deck(
                &sub,
                crate::models::CreateDeckRequest {
                    name: "错题本测试".into(),
                    description: None,
                    color: None,
                },
            )
            .await
            .expect("create deck");
        let card = state
            .services
            .vocabulary
            .create_card(
                &sub,
                &deck.id,
                crate::models::CreateCardRequest {
                    front: "hello".into(),
                    back: "你好".into(),
                    pronunciation: None,
                    tags: None,
                    examples: None,
                },
            )
            .await
            .expect("create card");
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));

        // 打错一个词 → 进错题本
        let payload = serde_json::json!({
            "add": [{ "card_id": card.id, "deck_id": deck.id, "entry_id": "te_m1" }],
            "remove": []
        });
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/mistakes")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload)?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["added"], 1);
        assert_eq!(body["data"]["removed"], 0);
        assert_eq!(body["data"]["total"], 1);

        // 重试同一批 → 幂等：不重复计数，且响应里能看到被去重的条数
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/mistakes")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload)?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["deduplicated"], 1);
        assert_eq!(body["data"]["total"], 1);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/type/mistakes")
                    .header("authorization", bearer.clone())
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        let items = body["data"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["card"]["front"], "hello");
        assert_eq!(items[0]["wrong_count"], 1);

        // 打到 100% 准确率 → 移出错题本
        let payload = serde_json::json!({
            "add": [],
            "remove": [card.id]
        });
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/type/mistakes")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload)?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["removed"], 1);
        assert_eq!(body["data"]["total"], 0);
        Ok(())
    }

    fn valid_resume_payload() -> serde_json::Value {
        serde_json::json!({
            "deck_id": "deck_resume",
            "deck_name": "Rust语言核心",
            "mode": "word",
            "card_id": "card_resume",
            "target": "hello",
            "char_index": 3,
            "correct_chars": 2,
            "wrong_chars": 1,
            "typed_states": [
                { "state": "correct", "input_char": "h" },
                { "state": "wrong", "input_char": "x" },
                { "state": "correct", "input_char": "l" }
            ],
            "updated_at": "2026-08-01T08:30:00Z"
        })
    }

    #[tokio::test]
    async fn type_resume_put_get_delete_round_trip() -> anyhow::Result<()> {
        let state = test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        ));
        let sub = seed_test_user(&state).await;
        let app = build_app(state);
        let bearer = format!("Bearer {}", test_bearer_for(&sub));
        let put = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/api/type/resume")
                    .header("authorization", bearer.clone())
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&valid_resume_payload())?))?,
            )
            .await?;
        assert_eq!(put.status(), StatusCode::OK);

        let get = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/type/resume?deck_id=deck_resume")
                    .header("authorization", bearer.clone())
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(get.status(), StatusCode::OK);
        let body = read_json(get).await?;
        assert_eq!(body["data"]["resume"]["card_id"], "card_resume");
        assert_eq!(body["data"]["resume"]["char_index"], 3);
        assert_eq!(body["data"]["resume"]["typed_states"].as_array().unwrap().len(), 3);

        let del = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/type/resume?deck_id=deck_resume")
                    .header("authorization", bearer.clone())
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(del.status(), StatusCode::OK);

        let get_after = app
            .oneshot(
                Request::builder()
                    .uri("/api/type/resume?deck_id=deck_resume")
                    .header("authorization", bearer.clone())
                    .body(Body::empty())?,
            )
            .await?;
        let body = read_json(get_after).await?;
        assert!(body["data"]["resume"].is_null());
        Ok(())
    }

    #[tokio::test]
    async fn type_resume_rejects_invalid_mode_with_400() -> anyhow::Result<()> {
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let mut payload = valid_resume_payload();
        payload["mode"] = serde_json::json!("typing");
        let response = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/api/type/resume")
                    .header("authorization", format!("Bearer {}", test_bearer()))
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload)?))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[tokio::test]
    async fn study_daily_trend_route_returns_points() -> anyhow::Result<()> {
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/study/daily-trend?days=7")
                    .header("authorization", format!("Bearer {}", test_bearer()))
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert!(body["data"].is_array());
        Ok(())
    }

    #[tokio::test]
    async fn podcast_config_returns_feature_flag() -> anyhow::Result<()> {
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/config")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await?;
        assert_eq!(body["data"]["podcast"]["app_enabled"], false);
        assert_eq!(body["data"]["podcast"]["web_enabled"], false);
        assert_eq!(body["data"]["podcast"]["youtube_api_key"], "");
        Ok(())
    }

    #[tokio::test]
    async fn podcast_resolve_caches_audio_and_captions() -> anyhow::Result<()> {
        let _guard = TEST_ENV_MUTEX.lock().await;
        let cache = std::env::temp_dir().join(format!(
            "moyan-podcast-test-{}",
            uuid::Uuid::new_v4()
        ));
        unsafe {
            std::env::set_var("PODCAST_CACHE_DIR", &cache);
            std::env::set_var("MOYAN_COLLECT_STUB", "1");
        }
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let payload = serde_json::json!({
            "url": "https://www.youtube.com/watch?v=LqG1q5NpOBE"
        });
        let make_post = || {
            app.clone().oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/podcast/resolve")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
        };

        let first = make_post().await?;
        assert_eq!(first.status(), StatusCode::OK);
        let body = read_json(first).await?;
        assert_eq!(body["data"]["video_id"], "LqG1q5NpOBE");
        assert!(
            body["data"]["captions"].as_array().unwrap().len() >= 3,
            "stub captions should be parsed"
        );
        assert_eq!(
            body["data"]["audio_url"],
            "/api/podcast/audio/LqG1q5NpOBE"
        );

        // cache hit: second resolve still succeeds
        let second = make_post().await?;
        assert_eq!(second.status(), StatusCode::OK);

        // audio stream serves the cached file
        let audio = app
            .oneshot(
                Request::builder()
                    .uri("/api/podcast/audio/LqG1q5NpOBE")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(audio.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(audio.into_body(), usize::MAX).await?;
        assert_eq!(bytes.as_ref(), b"stub-audio");

        unsafe {
            std::env::remove_var("PODCAST_CACHE_DIR");
            std::env::remove_var("MOYAN_COLLECT_STUB");
        }
        let _ = std::fs::remove_dir_all(&cache);
        Ok(())
    }

    #[tokio::test]
    async fn podcast_translate_returns_translations_for_cached_video() -> anyhow::Result<()> {
        let _guard = TEST_ENV_MUTEX.lock().await;
        let cache = std::env::temp_dir().join(format!(
            "moyan-podcast-translate-test-{}",
            uuid::Uuid::new_v4()
        ));
        unsafe {
            std::env::set_var("PODCAST_CACHE_DIR", &cache);
            std::env::set_var("MOYAN_COLLECT_STUB", "1");
        }
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));
        let payload = serde_json::json!({
            "url": "https://www.youtube.com/watch?v=LqG1q5NpOBE"
        });
        let resolve = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/podcast/resolve")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await?;
        assert_eq!(resolve.status(), StatusCode::OK);

        let translate = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/podcast/translate/LqG1q5NpOBE")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(translate.status(), StatusCode::OK);
        let body = read_json(translate).await?;
        let translations = body["data"]["translations"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("translations should be an array"))?;
        assert!(
            translations.len() >= 3,
            "stub translations should cover every caption line"
        );
        assert!(translations.iter().all(|t| t.as_str().unwrap_or("").len() > 0));

        // cached translation request still succeeds
        let second = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/podcast/translate/LqG1q5NpOBE")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(second.status(), StatusCode::OK);

        unsafe {
            std::env::remove_var("PODCAST_CACHE_DIR");
            std::env::remove_var("MOYAN_COLLECT_STUB");
        }
        let _ = std::fs::remove_dir_all(&cache);
        Ok(())
    }

    /// 设置一个环境变量，测试结束（含 panic）时自动清掉。
    struct EnvGuard {
        key: &'static str,
        previous: Option<std::ffi::OsString>,
    }

    impl EnvGuard {
        fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var_os(key);
            unsafe { std::env::set_var(key, value) };
            Self { key, previous }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match &self.previous {
                Some(value) => unsafe { std::env::set_var(self.key, value) },
                None => unsafe { std::env::remove_var(self.key) },
            }
        }
    }

    #[tokio::test]
    async fn internal_ensure_user_requires_token_and_marks_initialized() -> anyhow::Result<()> {
        use crate::repositories::VocabularyRepository;

        let repo = Arc::new(SqliteRepositories::connect("sqlite::memory:").await?);
        let state = test_state(repo.clone());
        let sub = seed_test_user(&state).await;
        let app = build_app(state);
        let body = serde_json::to_vec(&serde_json::json!({ "user_id": sub }))?;

        let unauthorized = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/internal/users/ensure")
                    .header("content-type", "application/json")
                    .body(Body::from(body.clone()))?,
            )
            .await?;
        assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/internal/users/ensure")
                    .header("content-type", "application/json")
                    .header("authorization", "Bearer test-internal-token")
                    .body(Body::from(body))?,
            )
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            repo.get_system_decks_initialized_at(&sub)
                .await?
                .is_some()
        );
        Ok(())
    }

    #[tokio::test]
    async fn legacy_auth_and_admin_routes_are_removed() -> anyhow::Result<()> {
        let app = build_app(test_state(Arc::new(
            SqliteRepositories::connect("sqlite::memory:").await?,
        )));

        for (method, uri) in [
            ("GET", "/api/auth/me"),
            ("POST", "/api/auth/kimi"),
            ("GET", "/api/admin/ping"),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(uri)
                        .body(Body::empty())?,
                )
                .await?;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{method} {uri}");
        }
        Ok(())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env
    dotenvy::dotenv().ok();

    // Initialize tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .with_thread_ids(true)
        .with_file(false)
        .with_line_number(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    info!("Starting Moyan Backend API v{}", env!("CARGO_PKG_VERSION"));

    info!("Initializing repository...");
    let repository = repository_from_env().await?;
    info!(
        backend = repository.backend_name(),
        "Repository initialized"
    );

    let auth_service_url = std::env::var("AUTH_SERVICE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:4329".to_string());
    info!(auth_service = %auth_service_url, "Using auth service");

    let state = AppState {
        services: Services::new(repository),
        auth_verifier: Arc::new(crate::middleware::auth::RemoteTokenVerifier::new(
            auth_service_url,
        )),
        internal_token: std::env::var("MOYAN_INTERNAL_TOKEN").unwrap_or_default(),
        // 默认关闭：非 JWT 的 Bearer 值会被拒绝（不能自动建号）。
        // 只有 dev-run.sh 这类本地开发环境才导出 ALLOW_LEGACY_TOKEN_AUTH=1。
        allow_legacy_token_auth: crate::middleware::auth::legacy_token_auth_allowed(
            &std::env::var("ALLOW_LEGACY_TOKEN_AUTH").unwrap_or_default(),
        ),
    };

    // Build router
    let app = build_app(state);

    // Get port
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(4323u16);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    info!("Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root_handler() -> &'static str {
    "Moyan English Learning API - Rust Backend\nVisit /api/health for status check\n"
}
