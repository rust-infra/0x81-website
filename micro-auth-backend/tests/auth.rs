//! Integration tests for HTTP login endpoints and RPC VerifyToken.

use std::sync::Arc;

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{Request, StatusCode},
    routing::{get, post},
};
use chrono::Utc;
use hmac::{Hmac, Mac};
use micro_auth_backend::{
    AuthDomain, Config, MemoryAuthRepository,
    domain::{User, generate_jwt},
    handler::{AuthServiceClient, register},
    http,
};
use rust_micro::{
    Context, broker::memory::MemoryBroker, cmd::Config as MicroConfig, codec::CONTENT_TYPE_JSON,
    registry::memory::MemoryRegistry, service::Service, transport::memory::MemoryTransport,
};
use sha2::Sha256;
use tower::ServiceExt as _;

type HmacSha256 = Hmac<Sha256>;
const TEST_JWT_SECRET: &str = concat!("test", "-secret");

fn test_config(base_url: &str) -> Config {
    Config {
        service_name: "micro-auth-backend".to_owned(),
        service_version: "1.0.0".to_owned(),
        http_addr: "127.0.0.1:0".to_owned(),
        internal_http_addr: "127.0.0.1:0".to_owned(),
        database_url: None,
        jwt_secret: TEST_JWT_SECRET.to_owned(),
        transport: "grpc".to_owned(),
        google_client_id: "google-id".to_owned(),
        google_client_secret: "google-secret".to_owned(),
        google_redirect_url: "http://localhost/api/auth/google/callback".to_owned(),
        google_mobile_client_id: "mobile-id".to_owned(),
        google_mobile_client_secret: "mobile-secret".to_owned(),
        google_mobile_redirect_url: "http://localhost/api/auth/google/mobile".to_owned(),
        google_token_url: format!("{base_url}/token"),
        google_userinfo_url: format!("{base_url}/userinfo"),
        kimi_base_url: base_url.to_owned(),
        telegram_bot_token: "123456:TESTTOKEN".to_owned(),
        moyan_internal_url: None,
        moyan_internal_token: None,
    }
}

fn domain_with(config: Config) -> Arc<AuthDomain> {
    let repository = MemoryAuthRepository::shared();
    Arc::new(AuthDomain::new(config, repository))
}

fn router_with(config: Config) -> Router {
    http::public_router(domain_with(config))
}

async fn response_json(response: axum::response::Response) -> serde_json::Value {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&body).expect("json")
}

fn build_init_data(bot_token: &str, user_json: &str, auth_date: i64) -> String {
    let mut mac = HmacSha256::new_from_slice(bot_token.as_bytes()).expect("hmac");
    mac.update(b"WebAppData");
    let secret = mac.finalize().into_bytes();
    let check = format!("auth_date={auth_date}\nuser={user_json}");
    let mut mac2 = HmacSha256::new_from_slice(&secret).expect("hmac");
    mac2.update(check.as_bytes());
    let hash = hex::encode(mac2.finalize().into_bytes());
    format!("auth_date={auth_date}&user={user_json}&hash={hash}")
}

#[tokio::test]
async fn telegram_login_me_stats_and_internal_verify() {
    let domain = domain_with(test_config("http://127.0.0.1:9"));
    let app = http::public_router(Arc::clone(&domain));
    let internal = http::internal_router(domain);
    let user = r#"{"id":123456789,"first_name":"Test","last_name":"User"}"#;
    let init_data = build_init_data("123456:TESTTOKEN", user, Utc::now().timestamp());
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/telegram")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "init_data": init_data }).to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["user"]["provider"], "telegram");
    assert_eq!(body["data"]["user"]["email"], "tg123456789@telegram.local");
    let token = body["data"]["token"].as_str().expect("token").to_owned();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/auth/me")
                .header("Authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let me = response_json(response).await;
    assert_eq!(me["data"]["name"], "Test User");
    assert_eq!(me["data"]["provider"], "telegram");

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/auth/stats")
                .header("Authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await["data"]["cards_count"], 0);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/internal/auth/verify")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "token": token }).to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let response = internal
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/internal/auth/verify")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "token": token }).to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("internal response");
    assert_eq!(response.status(), StatusCode::OK);
    let verified = response_json(response).await;
    assert_eq!(verified["status"], "active");
    assert_eq!(verified["email"], "tg123456789@telegram.local");
    assert!(
        verified["userId"]
            .as_str()
            .is_some_and(|id| id.starts_with("usr_"))
    );

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/auth/me")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body = response_json(response).await;
    assert_eq!(body["success"], false);
    assert_eq!(body["error"]["code"], 401);
}

async fn start_stub(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("stub serve");
    });
    format!("http://{address}")
}

async fn google_stub() -> String {
    let app = Router::new()
        .route(
            "/token",
            post(|| async {
                axum::Json(serde_json::json!({
                    "access_token": "google-access",
                    "token_type": "Bearer"
                }))
            }),
        )
        .route(
            "/userinfo",
            get(|headers: axum::http::HeaderMap| async move {
                let authorization = headers
                    .get("authorization")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or_default();
                if authorization != "Bearer google-access" {
                    return (
                        StatusCode::UNAUTHORIZED,
                        axum::Json(serde_json::json!({ "error": "bad token" })),
                    );
                }
                (
                    StatusCode::OK,
                    axum::Json(serde_json::json!({
                        "sub": "google-1",
                        "email": "google@example.com",
                        "name": "Google User",
                        "picture": "https://example.com/avatar.png"
                    })),
                )
            }),
        );
    start_stub(app).await
}

#[tokio::test]
async fn google_mobile_and_callback_login() {
    let base = google_stub().await;
    let app = router_with(test_config(&base));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/google/mobile")
                .header("Content-Type", "application/json")
                .body(Body::from(r#"{"code":"mobile-code"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["user"]["provider"], "google");
    assert_eq!(body["data"]["user"]["email"], "google@example.com");

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/auth/google/callback?code=callback-code")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["user"]["provider"], "google");
}

async fn kimi_stub() -> String {
    let app = Router::new()
        .route(
            "/api/oauth/device_authorization",
            post(|| async {
                axum::Json(serde_json::json!({
                    "device_code": "device-code",
                    "user_code": "USER",
                    "verification_uri": "https://example.com/device",
                    "verification_uri_complete": "https://example.com/device?code=USER",
                    "expires_in": 900,
                    "interval": 5
                }))
            }),
        )
        .route(
            "/api/oauth/token",
            post(|body: Bytes| async move {
                let body = String::from_utf8_lossy(&body);
                if body.contains("device_code=pending") {
                    return axum::Json(serde_json::json!({
                        "error": "authorization_pending"
                    }));
                }
                axum::Json(serde_json::json!({
                    "access_token": "kimi-access",
                    "refresh_token": "kimi-refresh",
                    "token_type": "Bearer"
                }))
            }),
        )
        .route(
            "/api/oauth/userinfo",
            get(|headers: axum::http::HeaderMap| async move {
                let authorization = headers
                    .get("authorization")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or_default();
                if authorization != "Bearer kimi-access" {
                    return (
                        StatusCode::UNAUTHORIZED,
                        axum::Json(serde_json::json!({ "error": "bad token" })),
                    );
                }
                (
                    StatusCode::OK,
                    axum::Json(serde_json::json!({
                        "sub": "kimi-1",
                        "name": "Kimi User",
                        "email": "kimi@example.com"
                    })),
                )
            }),
        );
    start_stub(app).await
}

#[tokio::test]
async fn kimi_device_flow_login_and_pending_passthrough() {
    let base = kimi_stub().await;
    let app = router_with(test_config(&base));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/kimi/device")
                .header("Content-Type", "application/json")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["device_code"], "device-code");

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/kimi/token")
                .header("Content-Type", "application/json")
                .body(Body::from(r#"{"device_code":"pending"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_json(response).await["data"]["error"],
        "authorization_pending"
    );

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/kimi/token")
                .header("Content-Type", "application/json")
                .body(Body::from(r#"{"device_code":"good"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["user"]["provider"], "kimi");
    assert_eq!(body["data"]["user"]["email"], "kimi@example.com");
}

async fn start_rpc(config: Config) -> (Service, AuthServiceClient) {
    let domain = Arc::new(AuthDomain::new(config, MemoryAuthRepository::shared()));
    let service = Service::builder()
        .name("micro-auth-backend")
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
    register(service.server(), domain).expect("register");
    service.start().await.expect("start");
    let client = AuthServiceClient::new(service.client().clone(), "micro-auth-backend");
    (service, client)
}

fn user(status: &str) -> User {
    let now = Utc::now();
    User {
        id: "usr_1".to_owned(),
        email: "user@example.com".to_owned(),
        name: "User One".to_owned(),
        avatar: None,
        provider: "telegram".to_owned(),
        provider_id: "1".to_owned(),
        created_at: now,
        updated_at: now,
        last_sync_at: None,
        status: status.to_owned(),
        role: "user".to_owned(),
        last_login_at: None,
        system_decks_initialized_at: None,
    }
}

#[tokio::test]
async fn rpc_verify_token_returns_claims_and_json_camel_case() {
    let (service, client) = start_rpc(test_config("http://127.0.0.1:9")).await;
    let ctx = Context::default();
    let token = generate_jwt(TEST_JWT_SECRET, &user("active")).expect("token");

    let response = client
        .verify_token(
            &ctx,
            &micro_auth_backend::generated::auth::v1::VerifyTokenRequest {
                token: token.clone(),
            },
        )
        .await
        .expect("verify");
    assert_eq!(response.user_id, "usr_1");
    assert_eq!(response.email, "user@example.com");
    assert_eq!(response.status, "active");
    assert!(response.result.is_none());

    let body = service
        .client()
        .call_raw(
            &ctx,
            "micro-auth-backend",
            "AuthService.VerifyToken",
            Bytes::from(serde_json::json!({ "token": token }).to_string()),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("raw verify");
    let json: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(json["userId"], "usr_1");
    assert_eq!(json["email"], "user@example.com");
    assert_eq!(json["status"], "active");

    let disabled = generate_jwt(TEST_JWT_SECRET, &user("disabled")).expect("token");
    let error = client
        .verify_token(
            &ctx,
            &micro_auth_backend::generated::auth::v1::VerifyTokenRequest { token: disabled },
        )
        .await
        .expect_err("inactive rejected");
    assert_eq!(error.code, 401);

    let error = client
        .verify_token(
            &ctx,
            &micro_auth_backend::generated::auth::v1::VerifyTokenRequest {
                token: "not-a-token".to_owned(),
            },
        )
        .await
        .expect_err("invalid rejected");
    assert_eq!(error.code, 401);

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn login_calls_moyan_internal_ensure_with_shared_token() {
    use std::sync::{Arc, Mutex};

    type Captured = Arc<Mutex<Option<(Option<String>, String)>>>;

    let captured: Captured = Arc::new(Mutex::new(None));
    let captured_by_handler = Arc::clone(&captured);
    let stub = Router::new().route(
        "/internal/users/ensure",
        post(move |headers: axum::http::HeaderMap, body: String| {
            let captured = Arc::clone(&captured_by_handler);
            async move {
                *captured.lock().expect("lock") = Some((
                    headers
                        .get("authorization")
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_owned),
                    body,
                ));
                axum::Json(serde_json::json!({ "success": true }))
            }
        }),
    );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, stub).await;
    });

    let mut config = test_config("http://127.0.0.1:9");
    config.moyan_internal_url = Some(format!("http://{addr}"));
    config.moyan_internal_token = Some("internal-token".to_owned());
    let domain = Arc::new(AuthDomain::new(config, MemoryAuthRepository::shared()));
    let user_json = r#"{"id":123456789,"first_name":"Test"}"#;
    let init_data = build_init_data("123456:TESTTOKEN", user_json, Utc::now().timestamp());

    let response = domain.login_telegram(&init_data).await.expect("login");
    assert!(!response.token.is_empty());

    let (authorization, body) = captured
        .lock()
        .expect("lock")
        .clone()
        .expect("ensure called");
    assert_eq!(authorization.as_deref(), Some("Bearer internal-token"));
    let json: serde_json::Value = serde_json::from_str(&body).expect("json body");
    assert_eq!(json["user_id"], response.user.id);
}
