//! End-to-end tests: JSON `/api/v1` forwarded over rust-micro's gRPC transport.

use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use micro_gateway::{Gateway, RateLimitRule, RateLimiter};
use rust_micro::{
    bytes::Bytes,
    client::Client,
    plugins::grpc::GrpcTransport,
    prelude::*,
    registry::{Registry, memory::MemoryRegistry},
    selector::RandomSelector,
    server::{HandlerFunc, Options as ServerOptions, Server},
};
use tower::ServiceExt as _;

async fn gateway_with(service_name: &str, handler: Arc<dyn Handler>) -> (Server, Gateway) {
    let registry = Arc::new(MemoryRegistry::new());
    let transport: Arc<dyn Transport> = Arc::new(GrpcTransport::new());
    let server = Server::new(ServerOptions {
        address: "127.0.0.1:0".to_owned(),
        transport: Arc::clone(&transport),
        registry: Arc::clone(&registry) as Arc<dyn Registry>,
        ..ServerOptions::new(service_name)
    });
    server.handle(handler).expect("handler");
    server.start().await.expect("start");
    server.register().await.expect("register");

    let client = Client::new(
        Arc::clone(&registry) as Arc<dyn Registry>,
        Arc::new(RandomSelector),
        transport,
    );
    (server, Gateway::new(client))
}

async fn raw_echo_gateway() -> (Server, Gateway) {
    gateway_with("echo", echo_handler()).await
}

async fn echo_gateway() -> (Server, Gateway) {
    let (server, gateway) = raw_echo_gateway().await;
    (server, gateway.with_public_services(["echo"]))
}

fn echo_handler() -> Arc<dyn Handler> {
    Arc::new(HandlerFunc::new("Echo.Call", |ctx, body| async move {
        let reply = serde_json::json!({
            "service": Context::value(&ctx, "Micro-Service").unwrap_or_default(),
            "endpoint": Context::value(&ctx, "Micro-Endpoint").unwrap_or_default(),
            "contentType": Context::value(&ctx, "Content-Type").unwrap_or_default(),
            "adminToken": Context::value(&ctx, "X-Admin-Token").unwrap_or_default(),
            "authorization": Context::value(&ctx, "Authorization").unwrap_or_default(),
            "userId": Context::value(&ctx, "X-User-Id").unwrap_or_default(),
            "userStatus": Context::value(&ctx, "X-User-Status").unwrap_or_default(),
            "userEmail": Context::value(&ctx, "X-User-Email").unwrap_or_default(),
            "userName": Context::value(&ctx, "X-User-Name").unwrap_or_default(),
            "body": String::from_utf8_lossy(&body),
        });
        Ok(Bytes::from(serde_json::to_vec(&reply).expect("json")))
    }))
}

async fn response_body(response: axum::response::Response) -> Bytes {
    to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body")
}

async fn response_json(response: axum::response::Response) -> serde_json::Value {
    serde_json::from_slice(&response_body(response).await).expect("json")
}

#[tokio::test]
async fn forwards_json_to_the_named_grpc_service_and_method() {
    let (server, gateway) = echo_gateway().await;
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .body(Body::from(r#"{"name":"rust"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
    let body = response_json(response).await;
    assert_eq!(body["service"], "echo");
    assert_eq!(body["endpoint"], "Echo.Call");
    assert_eq!(body["contentType"], "application/json");
    assert_eq!(body["body"], r#"{"name":"rust"}"#);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn accepts_legacy_aliases_and_endpoint_header() {
    let (server, gateway) = echo_gateway().await;
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v1")
                .header("X-Micro-Service", "echo")
                .header("Micro-Endpoint", "Echo.Call")
                .header("Content-Type", "application/json; charset=utf-8")
                .body(Body::from(r#"{"hello":"world"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["service"], "echo");
    assert_eq!(body["endpoint"], "Echo.Call");
    assert_eq!(body["body"], r#"{"hello":"world"}"#);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn preserves_the_request_body_byte_for_byte() {
    let (server, gateway) = echo_gateway().await;
    let raw = "{\n  \"name\": \"墨言\",\n  \"n\": 1\n}";
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .body(Body::from(raw))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await["body"], raw);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn returns_the_backend_json_verbatim() {
    let raw = br#"{ "answer" : 42, "ok" : true }"#;
    let handler = Arc::new(HandlerFunc::new(
        "Echo.Call",
        move |_ctx, _body| async move { Ok(Bytes::from_static(raw)) },
    ));
    let (server, gateway) = gateway_with("echo", handler).await;
    let gateway = gateway.with_public_services(["echo"]);
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
    assert_eq!(response_body(response).await, Bytes::from_static(raw));
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn requires_service_and_method_headers() {
    let (server, gateway) = echo_gateway().await;
    let app = gateway.router();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Method", "Echo.Call")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    assert_eq!(body["code"], 400);
    assert_eq!(body["detail"], "missing Micro-Service header");

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    assert_eq!(body["code"], 400);
    assert_eq!(body["detail"], "missing Micro-Method header");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn default_gateway_denies_unlisted_services() {
    let (server, gateway) = raw_echo_gateway().await;
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body = response_json(response).await;
    assert_eq!(body["code"], 403);
    assert_eq!(body["status"], "Forbidden");
    assert_eq!(body["detail"], "service is not allowed");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn default_denial_localizes_and_cannot_be_bypassed_with_aliases() {
    let (server, gateway) = raw_echo_gateway().await;
    let app = gateway.router();

    for header in ["Micro-Service", "X-Micro-Service"] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1")
                    .header(header, "ECHO")
                    .header("Micro-Method", "Echo.Call")
                    .header("Content-Type", "application/json")
                    .body(Body::from("{}"))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Accept-Language", "zh-CN")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(response_json(response).await["detail"], "网关未放行该服务");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn reports_an_unknown_allowed_service() {
    let (server, gateway) = echo_gateway().await;
    let gateway = gateway.with_public_services(["echo", "missing"]);
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "missing")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn enforces_the_configured_body_limit() {
    let (server, gateway) = echo_gateway().await;
    let response = gateway
        .with_max_body_bytes(4)
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .body(Body::from(r#"{"x":1}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn health_endpoint_reports_ok() {
    let (server, gateway) = echo_gateway().await;
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["status"], "ok");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn rejects_non_json_content_types() {
    let (server, gateway) = echo_gateway().await;
    let app = gateway.router();

    for content_type in [None, Some("application/protobuf"), Some("text/plain")] {
        let mut request = Request::builder()
            .method("POST")
            .uri("/api/v1")
            .header("Micro-Service", "echo")
            .header("Micro-Method", "Echo.Call");
        if let Some(content_type) = content_type {
            request = request.header("Content-Type", content_type);
        }
        let response = app
            .clone()
            .oneshot(request.body(Body::from("{}")).expect("request"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|value| value.to_str().ok()),
            Some("application/json")
        );
        let body = response_json(response).await;
        assert_eq!(body["code"], 415);
        assert_eq!(body["detail"], "Content-Type must be application/json");
    }
    server.stop().await.expect("stop");
}

async fn auth_gateway(services: &[&str], token: &str) -> (Server, Gateway) {
    let (server, gateway) = raw_echo_gateway().await;
    (
        server,
        gateway.with_auth(
            services.iter().map(|service| service.to_string()),
            "X-Admin-Token",
            token,
        ),
    )
}

fn auth_request(service: &str, method: &str, token: Option<&str>) -> Request<Body> {
    let mut request = Request::builder()
        .method("POST")
        .uri("/api/v1")
        .header("Micro-Service", service)
        .header("Micro-Method", method)
        .header("Content-Type", "application/json");
    if let Some(token) = token {
        request = request.header("X-Admin-Token", token);
    }
    request.body(Body::from("{}")).expect("request")
}

#[tokio::test]
async fn auth_rejects_missing_or_wrong_tokens() {
    let (server, gateway) = auth_gateway(&["echo"], "secret").await;
    let app = gateway.router();

    for token in [None, Some(""), Some("wrong")] {
        let response = app
            .clone()
            .oneshot(auth_request("echo", "Echo.Call", token))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|value| value.to_str().ok()),
            Some("application/json")
        );
        let body = response_json(response).await;
        assert_eq!(body["id"], "micro-gateway");
        assert_eq!(body["code"], 401);
        assert_eq!(body["detail"], "invalid admin token");
        assert_eq!(body["status"], "Unauthorized");
    }
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_accepts_matching_token_and_forwards_it() {
    let (server, gateway) = auth_gateway(&["echo"], "secret").await;
    let response = gateway
        .router()
        .oneshot(auth_request("echo", "Echo.Call", Some("secret")))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["adminToken"], "secret");
    assert_eq!(body["endpoint"], "Echo.Call");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_fails_closed_when_token_is_not_configured() {
    let (server, gateway) = auth_gateway(&["echo"], "").await;
    let response = gateway
        .router()
        .oneshot(auth_request("echo", "Echo.Call", Some("secret")))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = response_json(response).await;
    assert_eq!(body["code"], 503);
    assert_eq!(body["detail"], "gateway auth token is not configured");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_cannot_be_bypassed_with_service_alias_or_case() {
    let (server, gateway) = auth_gateway(&["echo"], "secret").await;
    let app = gateway.router();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("X-Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response = app
        .oneshot(auth_request("ECHO", "Echo.Call", None))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_leaves_unlisted_services_denied() {
    let (server, gateway) = auth_gateway(&["micro-admin-backend"], "secret").await;
    let response = gateway
        .router()
        .oneshot(auth_request("echo", "Echo.Call", None))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_list_takes_precedence_over_public_services() {
    let (server, gateway) = echo_gateway().await;
    let gateway = gateway.with_auth(["echo"], "X-Admin-Token", "secret");
    let response = gateway
        .router()
        .oneshot(auth_request("echo", "Echo.Call", None))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_localizes_errors_by_accept_language() {
    let (server, gateway) = auth_gateway(&["echo"], "secret").await;
    let app = gateway.router();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(response_json(response).await["detail"], "管理员令牌无效");

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Accept-Language", "en-US")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response_json(response).await["detail"],
        "invalid admin token"
    );

    let (server_zh, gateway_zh) = auth_gateway(&["echo"], "").await;
    let response = gateway_zh
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Accept-Language", "zh")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        response_json(response).await["detail"],
        "网关未配置管理令牌"
    );
    server.stop().await.expect("stop");
    server_zh.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_rejects_repeated_auth_headers() {
    let (server, gateway) = auth_gateway(&["echo"], "secret").await;
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("X-Admin-Token", "secret")
                .header("X-Admin-Token", "secret")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn auth_uses_the_configured_header_name() {
    let (server, gateway) = echo_gateway().await;
    let gateway = gateway.with_auth(["echo"], "X-Custom-Token", "secret");
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("X-Custom-Token", "secret")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    server.stop().await.expect("stop");
}

fn user_auth_handler() -> Arc<dyn Handler> {
    Arc::new(HandlerFunc::new(
        "AuthService.VerifyToken",
        |_ctx, body| async move {
            let request: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|_| Error::bad_request("micro-auth-backend", "invalid JSON"))?;
            let token = request["token"].as_str().unwrap_or_default();
            let claims = match token {
                "valid-token" => serde_json::json!({
                    "userId": "user-1",
                    "email": "user@example.com",
                    "name": "User One",
                    "status": "active",
                }),
                "second-user-token" => serde_json::json!({
                    "userId": "user-3",
                    "email": "user3@example.com",
                    "name": "User Three",
                    "status": "active",
                }),
                "inactive-token" => serde_json::json!({
                    "userId": "user-2",
                    "email": "disabled@example.com",
                    "name": "Disabled User",
                    "status": "disabled",
                }),
                _ => {
                    return Err(Error::new(
                        "micro-auth-backend",
                        401,
                        "invalid token",
                        "Unauthorized",
                    ));
                }
            };
            Ok(Bytes::from(serde_json::to_vec(&claims).expect("json")))
        },
    ))
}

async fn gateway_with_user_auth() -> (Server, Server, Gateway) {
    let registry = Arc::new(MemoryRegistry::new());
    let transport: Arc<dyn Transport> = Arc::new(GrpcTransport::new());

    let auth_server = Server::new(ServerOptions {
        address: "127.0.0.1:0".to_owned(),
        transport: Arc::clone(&transport),
        registry: Arc::clone(&registry) as Arc<dyn Registry>,
        ..ServerOptions::new("micro-auth-backend")
    });
    auth_server
        .handle(user_auth_handler())
        .expect("auth handler");
    auth_server.start().await.expect("start auth");
    auth_server.register().await.expect("register auth");

    let echo_server = Server::new(ServerOptions {
        address: "127.0.0.1:0".to_owned(),
        transport: Arc::clone(&transport),
        registry: Arc::clone(&registry) as Arc<dyn Registry>,
        ..ServerOptions::new("echo")
    });
    echo_server.handle(echo_handler()).expect("echo handler");
    echo_server.start().await.expect("start echo");
    echo_server.register().await.expect("register echo");

    let client = Client::new(
        Arc::clone(&registry) as Arc<dyn Registry>,
        Arc::new(RandomSelector),
        transport,
    );
    let gateway = Gateway::new(client).with_user_auth(["echo"], "micro-auth-backend");
    (echo_server, auth_server, gateway)
}

fn user_auth_request(service: &str, authorization: Option<&str>) -> Request<Body> {
    let mut request = Request::builder()
        .method("POST")
        .uri("/api/v1")
        .header("Micro-Service", service)
        .header("Micro-Method", "Echo.Call")
        .header("Content-Type", "application/json");
    if let Some(authorization) = authorization {
        request = request.header("Authorization", authorization);
    }
    request.body(Body::from("{}")).expect("request")
}

#[tokio::test]
async fn user_auth_rejects_missing_or_invalid_bearer_tokens() {
    let (echo_server, auth_server, gateway) = gateway_with_user_auth().await;
    let app = gateway.router();

    for authorization in [
        None,
        Some(""),
        Some("Bearer "),
        Some("Bearer wrong-token"),
        Some("Basic valid-token"),
    ] {
        let response = app
            .clone()
            .oneshot(user_auth_request("echo", authorization))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = response_json(response).await;
        assert_eq!(body["code"], 401);
        assert_eq!(body["detail"], "invalid user token");
    }

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Authorization", "Bearer valid-token")
                .header("Authorization", "Bearer valid-token")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    echo_server.stop().await.expect("stop echo");
    auth_server.stop().await.expect("stop auth");
}

#[tokio::test]
async fn user_auth_injects_verified_identity_and_strips_spoofed_headers() {
    let (echo_server, auth_server, gateway) = gateway_with_user_auth().await;
    let response = gateway
        .router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Authorization", "Bearer valid-token")
                .header("X-User-Id", "attacker")
                .header("X-User-Status", "disabled")
                .header("X-User-Email", "attacker@example.com")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["userId"], "user-1");
    assert_eq!(body["userStatus"], "active");
    assert_eq!(body["userEmail"], "user@example.com");
    assert_eq!(body["userName"], "User One");
    assert_eq!(body["authorization"], "");

    echo_server.stop().await.expect("stop echo");
    auth_server.stop().await.expect("stop auth");
}

#[tokio::test]
async fn user_auth_rejects_inactive_accounts() {
    let (echo_server, auth_server, gateway) = gateway_with_user_auth().await;
    let response = gateway
        .router()
        .oneshot(user_auth_request("echo", Some("Bearer inactive-token")))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response_json(response).await["detail"],
        "invalid user token"
    );

    echo_server.stop().await.expect("stop echo");
    auth_server.stop().await.expect("stop auth");
}

#[tokio::test]
async fn user_auth_maps_auth_service_failure_to_503() {
    let (server, gateway) = echo_gateway().await;
    let gateway = gateway.with_user_auth(["echo"], "missing-auth");
    let response = gateway
        .router()
        .oneshot(user_auth_request("echo", Some("Bearer valid-token")))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = response_json(response).await;
    assert_eq!(body["code"], 503);
    assert_eq!(body["detail"], "auth service unavailable");
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn user_auth_leaves_unlisted_services_denied() {
    let (server, gateway) = raw_echo_gateway().await;
    let gateway = gateway.with_user_auth(["micro-rehearse-backend"], "micro-auth-backend");
    let response = gateway
        .router()
        .oneshot(user_auth_request("echo", None))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn user_auth_list_takes_precedence_over_public_services() {
    let (server, gateway) = echo_gateway().await;
    let gateway = gateway.with_user_auth(["echo"], "micro-auth-backend");
    let response = gateway
        .router()
        .oneshot(user_auth_request("echo", None))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn production_allowlist_does_not_expose_internal_services() {
    let (server, gateway) = raw_echo_gateway().await;
    let gateway = gateway
        .with_auth(["micro-admin-backend"], "X-Admin-Token", "secret")
        .with_user_auth(
            [
                "micro-rehearse-backend",
                "micro-inkspeak-backend",
                "agent-api",
            ],
            "micro-auth-backend",
        );
    let app = gateway.router();

    for service in ["micro-auth-backend", "micro-gateway", "echo"] {
        let response = app
            .clone()
            .oneshot(auth_request(service, "Echo.Call", Some("secret")))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    let response = app
        .oneshot(auth_request("agent-api", "AgentService.Run", None))
        .await
        .expect("agent auth response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response_json(response).await["detail"],
        "invalid user token"
    );
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn rate_limits_by_service_method_and_user() {
    let (echo_server, auth_server, gateway) = gateway_with_user_auth().await;
    let limiter =
        RateLimiter::in_memory_for_tests(vec![RateLimitRule::new("echo", "Echo.Call", 2, 60)]);
    let gateway = gateway.with_rate_limiter(limiter);
    let app = gateway.router();

    for _ in 0..2 {
        let response = app
            .clone()
            .oneshot(user_auth_request("echo", Some("Bearer valid-token")))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
    }

    let response = app
        .clone()
        .oneshot(user_auth_request("echo", Some("Bearer valid-token")))
        .await
        .expect("rate limited");
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.headers().get("retry-after").is_some());
    let body = response_json(response).await;
    assert_eq!(body["code"], 429);
    assert_eq!(body["detail"], "rate limit exceeded");

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1")
                .header("Micro-Service", "echo")
                .header("Micro-Method", "Echo.Call")
                .header("Content-Type", "application/json")
                .header("Authorization", "Bearer valid-token")
                .header("Accept-Language", "zh-CN")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("localized rate limited");
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        response_json(response).await["detail"],
        "请求过于频繁，请稍后再试"
    );

    let response = app
        .clone()
        .oneshot(user_auth_request("echo", Some("Bearer second-user-token")))
        .await
        .expect("other user");
    assert_eq!(response.status(), StatusCode::OK);

    echo_server.stop().await.expect("stop echo");
    auth_server.stop().await.expect("stop auth");
}

fn direct_rate_limit_request(
    service: &str,
    authorization: Option<&str>,
    client_ip: Option<&str>,
    method: &str,
    uri: &str,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method("GET")
        .uri(format!("/internal/rate-limit/{service}"))
        .header("X-Forwarded-Method", method)
        .header("X-Forwarded-Uri", uri);
    if let Some(authorization) = authorization {
        builder = builder.header("Authorization", authorization);
    }
    if let Some(client_ip) = client_ip {
        builder = builder.header("CF-Connecting-IP", client_ip);
    }
    builder.body(Body::empty()).expect("request")
}

#[tokio::test]
async fn direct_rate_limit_checks_forwarded_method_path_and_identity() {
    let (echo_server, auth_server, gateway) = gateway_with_user_auth().await;
    let limiter = RateLimiter::in_memory_for_tests(vec![
        RateLimitRule::new("micro-inkspeak-backend", "http.post./api/coach/tts", 2, 60),
        RateLimitRule::new("micro-inkspeak-backend", "http.*", 5, 60),
    ]);
    let app = gateway.with_rate_limiter(limiter).internal_router();

    for _ in 0..2 {
        let response = app
            .clone()
            .oneshot(direct_rate_limit_request(
                "micro-inkspeak-backend",
                Some("Bearer valid-token"),
                None,
                "POST",
                "/api/coach/tts?ignored=1",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    let response = app
        .clone()
        .oneshot(direct_rate_limit_request(
            "micro-inkspeak-backend",
            Some("Bearer valid-token"),
            None,
            "POST",
            "/api/coach/tts?ignored=1",
        ))
        .await
        .expect("rate limited");
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.headers().get("retry-after").is_some());
    let body = response_json(response).await;
    assert_eq!(body["code"], 429);
    assert_eq!(body["detail"], "rate limit exceeded");

    let response = app
        .clone()
        .oneshot(direct_rate_limit_request(
            "micro-inkspeak-backend",
            Some("Bearer second-user-token"),
            None,
            "POST",
            "/api/coach/tts?ignored=1",
        ))
        .await
        .expect("other user");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    for _ in 0..5 {
        let response = app
            .clone()
            .oneshot(direct_rate_limit_request(
                "micro-inkspeak-backend",
                None,
                Some("203.0.113.10"),
                "GET",
                "/api/podcast/audio/abc?range=1",
            ))
            .await
            .expect("anonymous response");
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
    let response = app
        .clone()
        .oneshot(direct_rate_limit_request(
            "micro-inkspeak-backend",
            None,
            Some("203.0.113.10"),
            "GET",
            "/api/podcast/audio/abc",
        ))
        .await
        .expect("anonymous rate limited");
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);

    let response = app
        .clone()
        .oneshot(direct_rate_limit_request(
            "micro-inkspeak-backend",
            None,
            Some("203.0.113.11"),
            "GET",
            "/api/podcast/audio/abc",
        ))
        .await
        .expect("other client ip");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    echo_server.stop().await.expect("stop echo");
    auth_server.stop().await.expect("stop auth");
}

#[tokio::test]
async fn direct_rate_limit_requires_forwarded_method_and_uri() {
    let (server, gateway) = echo_gateway().await;
    let app = gateway.internal_router();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/internal/rate-limit/micro-inkspeak-backend")
                .header("X-Forwarded-Uri", "/api/coach/tts")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await["detail"],
        "missing X-Forwarded-Method header"
    );

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/internal/rate-limit/micro-inkspeak-backend")
                .header("X-Forwarded-Method", "POST")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await["detail"],
        "missing X-Forwarded-Uri header"
    );

    server.stop().await.expect("stop");
}

#[tokio::test]
async fn direct_rate_limit_uses_admin_token_identity() {
    let (server, gateway) = echo_gateway().await;
    let limiter = RateLimiter::in_memory_for_tests(vec![RateLimitRule::new(
        "micro-admin-backend",
        "http.get./api/admin/files/collect-jobs/*",
        2,
        60,
    )]);
    let app = gateway
        .with_auth(["echo"], "X-Admin-Token", "secret")
        .with_rate_limiter(limiter)
        .internal_router();

    let request = |admin_token: &str| {
        Request::builder()
            .method("GET")
            .uri("/internal/rate-limit/micro-admin-backend")
            .header("X-Forwarded-Method", "GET")
            .header(
                "X-Forwarded-Uri",
                "/api/admin/files/collect-jobs/job-1/audio",
            )
            .header("X-Admin-Token", admin_token)
            .body(Body::empty())
            .expect("request")
    };

    for _ in 0..2 {
        let response = app
            .clone()
            .oneshot(request("secret"))
            .await
            .expect("admin response");
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
    let response = app
        .clone()
        .oneshot(request("secret"))
        .await
        .expect("admin rate limited");
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);

    let response = app
        .oneshot(request("wrong"))
        .await
        .expect("anonymous fallback");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    server.stop().await.expect("stop");
}
