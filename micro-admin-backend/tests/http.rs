//! HTTP listener tests for health and authenticated audio downloads.

use std::{sync::Arc, time::Duration};

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use micro_admin_backend::{Config, MemoryStore, Services, domain::CollectJob, http};
use tower::ServiceExt as _;

fn job(video_id: &str) -> CollectJob {
    CollectJob {
        id: "cjob_1".into(),
        url: "https://www.youtube.com/watch?v=abc1234".into(),
        proxy: None,
        status: "ready".into(),
        step: "ready".into(),
        error: None,
        video_id: Some(video_id.into()),
        title: Some("Test Video".into()),
        language: Some("en".into()),
        source_url: None,
        caption_text: Some("hello world".into()),
        draft_cards: Vec::new(),
        truncated: false,
        cancel_requested: false,
        created_at: "2027-01-02T00:00:00Z".into(),
        updated_at: "2027-01-02T00:00:00Z".into(),
        started_at: None,
        finished_at: None,
        llm_started_at: None,
        llm_chunk_done: 0,
        llm_chunk_total: 0,
    }
}

async fn test_services() -> (Services, std::path::PathBuf) {
    let cache = std::env::temp_dir().join(format!(
        "micro-admin-http-{}",
        uuid::Uuid::new_v4().simple()
    ));
    tokio::fs::create_dir_all(&cache).await.expect("cache");
    let mut config = Config::test_config();
    config.cache_dir = cache.display().to_string();
    config.admin_token = "test-admin-token".into();
    let store = MemoryStore::with_seed().await;
    store.seed_job(job("abc1234")).await;
    tokio::fs::write(cache.join("abc1234.mp3"), b"audio-bytes")
        .await
        .expect("audio");
    (Services::new(config, Arc::new(store)), cache)
}

fn request(path: &str, token: Option<&str>, language: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method("GET").uri(path);
    if let Some(token) = token {
        builder = builder.header("X-Admin-Token", token);
    }
    if let Some(language) = language {
        builder = builder.header("Accept-Language", language);
    }
    builder.body(Body::empty()).expect("request")
}

#[tokio::test]
async fn health_and_audio_download_enforce_admin_token() {
    let (services, cache) = test_services().await;
    let router = http::router(Arc::new(services));

    let health = router
        .clone()
        .oneshot(request("/health", None, None))
        .await
        .expect("health");
    assert_eq!(health.status(), StatusCode::OK);

    let missing = router
        .clone()
        .oneshot(request(
            "/api/admin/files/collect-jobs/cjob_1/audio",
            None,
            Some("zh-CN"),
        ))
        .await
        .expect("missing token");
    assert_eq!(missing.status(), StatusCode::UNAUTHORIZED);
    let body = to_bytes(missing.into_body(), usize::MAX)
        .await
        .expect("body");
    assert!(
        String::from_utf8(body.to_vec())
            .unwrap()
            .contains("缺少管理员令牌")
    );

    let wrong = router
        .clone()
        .oneshot(request(
            "/api/admin/files/collect-jobs/cjob_1/audio",
            Some("wrong"),
            Some("en"),
        ))
        .await
        .expect("wrong token");
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    let body = to_bytes(wrong.into_body(), usize::MAX).await.expect("body");
    assert!(
        String::from_utf8(body.to_vec())
            .unwrap()
            .contains("invalid admin token")
    );

    let audio = router
        .oneshot(request(
            "/api/admin/files/collect-jobs/cjob_1/audio",
            Some("test-admin-token"),
            None,
        ))
        .await
        .expect("audio");
    assert_eq!(audio.status(), StatusCode::OK);
    assert!(
        audio
            .headers()
            .get("content-disposition")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .contains("attachment")
    );
    let body = to_bytes(audio.into_body(), usize::MAX).await.expect("body");
    assert_eq!(&body[..], b"audio-bytes");

    let _ = tokio::time::sleep(Duration::from_millis(1)).await;
    let _ = tokio::fs::remove_dir_all(cache).await;
}
