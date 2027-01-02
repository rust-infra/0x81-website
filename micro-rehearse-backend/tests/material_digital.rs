//! Material multipart and digital-human proxy tests.

use std::{
    io::{Cursor, Write},
    sync::Arc,
};

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::{get, post},
};
use micro_rehearse_backend::{
    App, Config, MemoryStore,
    generated::{rehearse::v1 as pb, services::PodcastServiceClient},
    handler, http,
};
use rust_micro::{
    Context, broker::memory::MemoryBroker, cmd::Config as MicroConfig,
    registry::memory::MemoryRegistry, service::Service, transport::memory::MemoryTransport,
};
use tower::ServiceExt as _;

const CLIP_KEY: &str = "aaaaaaaaaaaaaaaaaaaaaaaa";

fn config(llm_url: Option<&str>, auth_url: Option<&str>, digital_url: Option<&str>) -> Config {
    Config {
        service_name: "micro-rehearse-backend".to_owned(),
        service_version: "1.0.0".to_owned(),
        http_addr: "127.0.0.1:0".to_owned(),
        database_url: None,
        transport: "grpc".to_owned(),
        llm_base_url: llm_url.map(ToOwned::to_owned),
        llm_api_key: llm_url.map(|_| "test-key".to_owned()),
        llm_model: llm_url.map(|_| "test-model".to_owned()),
        digital_human_url: digital_url.map(ToOwned::to_owned),
        auth_service_url: auth_url.map(ToOwned::to_owned),
    }
}

async fn start_router(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("serve");
    });
    format!("http://{address}")
}

async fn auth_stub() -> String {
    start_router(Router::new().route(
        "/internal/auth/verify",
        post(|| async {
            Json(serde_json::json!({
                "userId": "usr_1",
                "email": "user@example.com",
                "name": "User One",
                "status": "active"
            }))
        }),
    ))
    .await
}

async fn llm_vision_stub() -> String {
    start_router(Router::new().route(
        "/chat/completions",
        post(|Json(body): Json<serde_json::Value>| async move {
            let messages = body["messages"].as_array().cloned().unwrap_or_default();
            let user_content = &messages[1]["content"];
            assert!(
                user_content.is_array(),
                "vision request should use content parts"
            );
            let content = serde_json::json!({ "text": "OCR 文本" }).to_string();
            Json(serde_json::json!({
                "choices": [{ "message": { "content": content } }]
            }))
        }),
    ))
    .await
}

async fn digital_human_stub() -> String {
    start_router(
        Router::new()
            .route(
                "/v1/clips",
                post(|Json(body): Json<serde_json::Value>| async move {
                    assert_eq!(body["text"], "hello");
                    Json(serde_json::json!({
                        "key": CLIP_KEY,
                        "status": "ready",
                        "version": "v1"
                    }))
                }),
            )
            .route(
                "/v1/clips/{key}",
                get(|| async {
                    Json(serde_json::json!({
                        "key": CLIP_KEY,
                        "status": "ready",
                        "version": "v1"
                    }))
                }),
            )
            .route(
                "/v1/clips/{key}/video",
                get(|headers: axum::http::HeaderMap| async move {
                    if headers.get("range").is_some() {
                        (
                            StatusCode::PARTIAL_CONTENT,
                            [("content-range", "bytes 0-3/10")],
                            "data",
                        )
                    } else {
                        (
                            StatusCode::OK,
                            [("content-type", "video/mp4")],
                            "video-bytes",
                        )
                    }
                }),
            )
            .route(
                "/v1/poster",
                get(|| async { (StatusCode::OK, [("content-type", "image/jpeg")], "poster") }),
            ),
    )
    .await
}

fn docx_bytes() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer
        .start_file("word/document.xml", options)
        .expect("start file");
    writer
        .write_all(
            br#"<w:document><w:body><w:p><w:r><w:t>Hello &amp; welcome</w:t></w:r></w:p></w:body></w:document>"#,
        )
        .expect("write xml");
    writer.finish().expect("finish").into_inner()
}

fn multipart_body(boundary: &str, parts: &[(&str, Option<&str>, &str, &[u8])]) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, filename, content_type, data) in parts {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        let disposition = match filename {
            Some(filename) => {
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n"
                )
            }
            None => format!("Content-Disposition: form-data; name=\"{name}\"\r\n"),
        };
        body.extend_from_slice(disposition.as_bytes());
        body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

async fn response_json(response: axum::response::Response) -> serde_json::Value {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&body).expect("json")
}

#[tokio::test]
async fn material_text_supports_docx_and_image_ocr() {
    let auth_url = auth_stub().await;
    let llm_url = llm_vision_stub().await;
    let app = Arc::new(
        App::new(
            config(Some(&llm_url), Some(&auth_url), None),
            MemoryStore::shared(),
        )
        .expect("app"),
    );
    let router = http::router(app);

    let boundary = "test-boundary";
    let docx = docx_bytes();
    let body = multipart_body(
        boundary,
        &[(
            "docs",
            Some("resume.docx"),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            &docx,
        )],
    );
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rehearse/material/text")
                .header("Authorization", "Bearer good")
                .header(
                    "Content-Type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body.clone()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["text"], "Hello & welcome");
    assert_eq!(body["data"]["source"], "document");
    assert_eq!(body["data"]["likely_scanned"], true);
    assert_eq!(body["data"]["char_count"], 15);

    let image = [1u8, 2, 3, 4];
    let body = multipart_body(
        boundary,
        &[("images", Some("scan.png"), "image/png", &image)],
    );
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rehearse/material/text")
                .header("Authorization", "Bearer good")
                .header(
                    "Content-Type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["text"], "OCR 文本");
    assert_eq!(body["data"]["source"], "image");
    assert_eq!(body["data"]["likely_scanned"], false);
    assert_eq!(body["data"]["char_count"], 6);

    let body = multipart_body(
        boundary,
        &[("docs", Some("resume.txt"), "text/plain", b"hello")],
    );
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rehearse/material/text")
                .header("Authorization", "Bearer good")
                .header(
                    "Content-Type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body.clone()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await["error"]["message"],
        "only .pdf and .docx are supported; use paste or photos otherwise"
    );

    let response = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rehearse/material/text")
                .header("Authorization", "Bearer good")
                .header("Accept-Language", "zh-CN")
                .header(
                    "Content-Type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await["error"]["message"],
        "仅支持 .pdf 和 .docx；其他格式请粘贴文本或拍照上传"
    );
}

#[tokio::test]
async fn digital_human_http_and_rpc_proxy() {
    let auth_url = auth_stub().await;
    let digital_url = digital_human_stub().await;
    let cfg = config(None, Some(&auth_url), Some(&digital_url));
    let app = Arc::new(App::new(cfg.clone(), MemoryStore::shared()).expect("app"));
    let router = http::router(Arc::clone(&app));

    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rehearse/podcast/clips")
                .header("Authorization", "Bearer good")
                .header("Content-Type", "application/json")
                .body(Body::from(r#"{"text":"hello"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["key"], CLIP_KEY);
    assert_eq!(body["data"]["status"], "ready");
    assert_eq!(
        body["data"]["url"],
        format!("/api/rehearse/podcast/clips/{CLIP_KEY}/video?v=v1")
    );

    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/rehearse/podcast/clips/{CLIP_KEY}"))
                .header("Authorization", "Bearer good")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await["data"]["status"], "ready");

    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/rehearse/podcast/clips/{CLIP_KEY}/video"))
                .header("Authorization", "Bearer good")
                .header("Range", "bytes=0-3")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("video/mp4")
    );
    assert_eq!(
        response
            .headers()
            .get("content-range")
            .and_then(|value| value.to_str().ok()),
        Some("bytes 0-3/10")
    );
    assert_eq!(
        to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body"),
        "data"
    );

    let response = router
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/rehearse/podcast/poster")
                .header("Authorization", "Bearer good")
                .body(Body::empty())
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
        Some("image/jpeg")
    );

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
    let mut ctx = Context::new("rpc");
    ctx.set_value("X-User-Id", "usr_1");
    let client = PodcastServiceClient::new(service.client().clone(), "micro-rehearse-backend");
    let created = client
        .create_clip(
            &ctx,
            &pb::PodcastClipCreateRequest {
                text: "hello".to_owned(),
                voice: None,
                enqueue: None,
            },
        )
        .await
        .expect("create clip");
    assert_eq!(created.key, CLIP_KEY);
    assert_eq!(created.status, "ready");
    assert!(created.result.is_none());
    let fetched = client
        .get_clip(
            &ctx,
            &pb::PodcastClipGetRequest {
                key: CLIP_KEY.to_owned(),
            },
        )
        .await
        .expect("get clip");
    assert_eq!(
        fetched.url,
        format!("/api/rehearse/podcast/clips/{CLIP_KEY}/video?v=v1")
    );
    service.stop().await.expect("stop");
}
