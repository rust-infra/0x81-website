//! Internal HTTP compatibility endpoint tests.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::Body,
    http::{Request, StatusCode},
    routing::post,
};
use micro_inkspeak_backend::{App, Config, MemoryPodcastStore, handler};
use moyan_backend::{
    models::UserIdentity,
    repositories::{SqliteRepositories, UserRepository, VocabularyRepository},
    services::Services,
};
use tower::ServiceExt as _;

fn config(auth_service_url: &str) -> Config {
    Config {
        service_name: "micro-inkspeak-backend".to_owned(),
        service_version: "1.0.0".to_owned(),
        http_addr: "127.0.0.1:0".to_owned(),
        database_url: None,
        auth_service_url: Some(auth_service_url.to_owned()),
        internal_token: Some("internal-secret".to_owned()),
        digital_human_url: None,
        transport: "grpc".to_owned(),
    }
}

async fn auth_stub() -> String {
    let app = Router::new().route(
        "/internal/auth/verify",
        post(|Json(body): Json<serde_json::Value>| async move {
            if body["token"] != "good-token" {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({ "error": "invalid" })),
                );
            }
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "userId": "usr_1",
                    "status": "active"
                })),
            )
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

async fn test_app_with_repo() -> (Arc<App>, Arc<SqliteRepositories>, String) {
    let auth_url = auth_stub().await;
    let repository = Arc::new(
        SqliteRepositories::connect("sqlite::memory:")
            .await
            .expect("sqlite"),
    );
    let user = repository
        .find_or_create(UserIdentity {
            provider: "test",
            provider_id: "http-test-user",
            name: "HTTP User",
            email: "http@example.com",
            avatar: None,
        })
        .await
        .expect("seed user");
    let services = Arc::new(Services::new(repository.clone()));
    let app = Arc::new(App::new(
        config(&auth_url),
        services,
        Arc::new(MemoryPodcastStore::default()),
    ));
    (app, repository, user.id)
}

async fn test_app() -> Arc<App> {
    test_app_with_repo().await.0
}

fn request(method: &str, uri: &str, token: Option<&str>, body: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("Authorization", format!("Bearer {token}"));
    }
    if body.is_some() {
        builder = builder.header("Content-Type", "application/json");
    }
    builder
        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_owned())))
        .expect("request")
}

async fn response_json(response: axum::response::Response) -> serde_json::Value {
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&body).expect("json")
}

#[tokio::test]
async fn http_health_and_auth_boundaries() {
    let app = test_app().await;
    let router = handler::http::router(app);

    let response = router
        .clone()
        .oneshot(request("GET", "/health", None, None))
        .await
        .expect("health");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await["status"], "ok");

    let response = router
        .clone()
        .oneshot(request("GET", "/api/inkspeak/podcast/poster", None, None))
        .await
        .expect("poster");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body = response_json(response).await;
    assert_eq!(body["success"], false);
    assert_eq!(body["error"]["code"], 401);

    let response = router
        .clone()
        .oneshot(request(
            "POST",
            "/api/coach/tts",
            Some("good-token"),
            Some(r#"{"text":"hello"}"#),
        ))
        .await
        .expect("tts");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = response_json(response).await;
    assert_eq!(body["success"], false);
    assert_eq!(body["error"]["code"], 503);

    let response = router
        .oneshot(request("GET", "/api/podcast/audio/not-valid", None, None))
        .await
        .expect("audio");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn internal_ensure_user_requires_token_and_initializes_system_decks() {
    let (app, repository, user_id) = test_app_with_repo().await;
    let router = handler::http::router(app);
    let body = serde_json::json!({ "user_id": user_id }).to_string();

    let response = router
        .clone()
        .oneshot(request("POST", "/internal/users/ensure", None, Some(&body)))
        .await
        .expect("unauthorized ensure");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response = router
        .clone()
        .oneshot(request(
            "POST",
            "/internal/users/ensure",
            Some("wrong-token"),
            Some(&body),
        ))
        .await
        .expect("invalid token");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response = router
        .oneshot(request(
            "POST",
            "/internal/users/ensure",
            Some("internal-secret"),
            Some(&body),
        ))
        .await
        .expect("ensure user");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["success"], true);
    assert!(
        repository
            .get_system_decks_initialized_at(&user_id)
            .await
            .expect("initialized at")
            .is_some()
    );
    assert!(repository.count_system_decks().await.expect("system decks") > 0);
}
