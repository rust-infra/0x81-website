//! End-to-end tests: JSON `/api/v1` forwarded over rust-micro's gRPC transport.

use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use micro_gateway::Gateway;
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

async fn echo_gateway() -> (Server, Gateway) {
    let handler = Arc::new(HandlerFunc::new("Echo.Call", |ctx, body| async move {
        let reply = serde_json::json!({
            "service": ctx.value("Micro-Service").unwrap_or_default(),
            "endpoint": ctx.value("Micro-Endpoint").unwrap_or_default(),
            "contentType": ctx.value("Content-Type").unwrap_or_default(),
            "body": String::from_utf8_lossy(&body),
        });
        Ok(Bytes::from(serde_json::to_vec(&reply).expect("json")))
    }));
    gateway_with("echo", handler).await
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
async fn reports_an_unknown_service() {
    let (server, gateway) = echo_gateway().await;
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
