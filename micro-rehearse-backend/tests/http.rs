//! Legacy HTTP compatibility layer tests.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::post,
};
use micro_rehearse_backend::{App, Config, MemoryStore, http};
use tower::ServiceExt as _;

fn config(auth_service_url: &str) -> Config {
    Config {
        service_name: "micro-rehearse-backend".to_owned(),
        service_version: "1.0.0".to_owned(),
        http_addr: "127.0.0.1:0".to_owned(),
        database_url: None,
        transport: "grpc".to_owned(),
        llm_base_url: None,
        llm_api_key: None,
        llm_model: None,
        digital_human_url: None,
        auth_service_url: Some(auth_service_url.to_owned()),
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
                    "email": "user@example.com",
                    "name": "User One",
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

async fn response_json(response: axum::response::Response) -> serde_json::Value {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&body).expect("json")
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

#[tokio::test]
async fn legacy_routes_verify_jwt_via_auth_service() {
    let auth_url = auth_stub().await;
    let app = Arc::new(App::new(config(&auth_url), MemoryStore::shared()).expect("app"));
    let router = http::router(app);

    let response = router
        .clone()
        .oneshot(request("GET", "/api/rehearse/whoami", None, None))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(response_json(response).await["error"]["code"], 401);

    let response = router
        .clone()
        .oneshot(request(
            "GET",
            "/api/rehearse/whoami",
            Some("good-token"),
            None,
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["sub"], "usr_1");

    let response = router
        .clone()
        .oneshot(request(
            "GET",
            "/api/rehearse/scenarios?language=en-US",
            Some("good-token"),
            None,
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_json(response).await["data"]
            .as_array()
            .expect("array")
            .len(),
        14
    );

    let response = router
        .clone()
        .oneshot(request(
            "GET",
            "/api/rehearse/settings",
            Some("good-token"),
            None,
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await["data"], serde_json::json!({}));

    let response = router
        .clone()
        .oneshot(request(
            "PUT",
            "/api/rehearse/settings",
            Some("good-token"),
            Some(r#"{"theme":"dark","language":"en","speech":{"provider":"elevenlabs","speech_speed":0.9}}"#),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["theme"], "dark");
    assert!(body["data"]["updated_at"].is_string());

    let response = router
        .oneshot(request(
            "PUT",
            "/api/rehearse/settings",
            Some("good-token"),
            Some(r#"{"theme":"ink","language":"en","speech":{}}"#),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await["error"]["message"],
        "theme must be one of light, dark"
    );
}

#[tokio::test]
async fn legacy_errors_follow_accept_language() {
    let auth_url = auth_stub().await;
    let app = Arc::new(App::new(config(&auth_url), MemoryStore::shared()).expect("app"));
    let router = http::router(app);

    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/rehearse/whoami")
                .header("Accept-Language", "zh-CN")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response_json(response).await["error"]["message"],
        "缺少授权令牌"
    );

    let response = router
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/rehearse/settings")
                .header("Authorization", "Bearer good-token")
                .header("Content-Type", "application/json")
                .header("Accept-Language", "zh-TW,zh;q=0.9")
                .body(Body::from(r#"{"theme":"ink","language":"en","speech":{}}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    assert_eq!(body["error"]["message"], "theme 必须是 light 或 dark");
    assert_eq!(body["error"]["code"], 400);
}
