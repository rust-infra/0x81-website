// Cargo.toml
// [dependencies]
// axum = "0.8"
// tokio = { version = "1", features = ["full"] }
// tower = "0.5"
// tower-http = { version = "0.6", features = ["trace", "cors", "compression"] }
// tracing = "0.1"
// tracing-subscriber = "0.3"
// serde = { version = "1", features = ["derive"] }
// serde_json = "1"

use axum::{
    Json, Router,
    body::Body,
    extract::Request,
    http::{HeaderMap, StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::get,
};
use axum_server::tls_rustls::RustlsConfig;
use futures_util::StreamExt;
use http_body::Body as HttpBody;
use prometheus::{
    Encoder, HistogramOpts, HistogramVec, IntCounterVec, Opts, Registry, TextEncoder,
};
use std::net::SocketAddr;
use std::sync::{
    Arc, LazyLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use tracing::{Level, info};

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn root() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

const HTTP_DURATION_BUCKETS: &[f64] = &[
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0, 120.0,
];

struct Metrics {
    registry: Registry,
    requests: IntCounterVec,
    request_duration: HistogramVec,
}

static METRICS: LazyLock<Metrics> = LazyLock::new(|| {
    let registry = Registry::new();
    let requests = IntCounterVec::new(
        Opts::new(
            "website_rs_http_requests_total",
            "Total HTTP requests observed by website-rs",
        ),
        &["host", "method", "route", "status"],
    )
    .expect("valid HTTP request counter");
    let request_duration = HistogramVec::new(
        HistogramOpts::new(
            "website_rs_http_request_duration_seconds",
            "HTTP request duration observed by website-rs",
        )
        .buckets(HTTP_DURATION_BUCKETS.to_vec()),
        &["host", "method", "route"],
    )
    .expect("valid HTTP request duration histogram");

    registry
        .register(Box::new(requests.clone()))
        .expect("register HTTP request counter");
    registry
        .register(Box::new(request_duration.clone()))
        .expect("register HTTP request duration histogram");

    Metrics {
        registry,
        requests,
        request_duration,
    }
});

fn metrics_host_label(host: &str) -> &str {
    if resolve_upstream(host).is_some() {
        host
    } else {
        "unknown"
    }
}

fn metrics_method_label(method: &str) -> &str {
    match method {
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS" => method,
        _ => "OTHER",
    }
}

const MAX_METRIC_ROUTE_SEGMENTS: usize = 6;

fn normalize_metric_route(path: &str) -> String {
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.is_empty() {
        return "/".to_string();
    }

    let mut route = String::with_capacity(path.len());
    for segment in segments.iter().take(MAX_METRIC_ROUTE_SEGMENTS) {
        route.push('/');
        if is_dynamic_metric_segment(segment) {
            route.push_str(":id");
        } else {
            route.push_str(segment);
        }
    }
    if segments.len() > MAX_METRIC_ROUTE_SEGMENTS {
        route.push_str("/*");
    }
    route
}

fn is_dynamic_metric_segment(segment: &str) -> bool {
    if segment.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    if segment.len() == 36
        && segment.char_indices().all(|(index, c)| match index {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
    {
        return true;
    }
    if segment.len() >= 8 && segment.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    segment.len() >= 16 && segment.chars().any(|c| c.is_ascii_digit())
}

fn record_http_request(
    host: &str,
    method: &str,
    path: &str,
    status: StatusCode,
    elapsed: Duration,
) {
    let host = metrics_host_label(host);
    let method = metrics_method_label(method);
    let route = normalize_metric_route(path);
    let status = status.as_u16().to_string();

    METRICS
        .requests
        .with_label_values(&[host, method, &route, &status])
        .inc();
    METRICS
        .request_duration
        .with_label_values(&[host, method, &route])
        .observe(elapsed.as_secs_f64());
}

async fn metrics() -> Response {
    let encoder = TextEncoder::new();
    let families = METRICS.registry.gather();
    let mut buffer = Vec::new();
    if let Err(err) = encoder.encode(&families, &mut buffer) {
        tracing::error!(error = %err, "failed to encode Prometheus metrics");
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, encoder.format_type())
        .body(Body::from(buffer))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// 解析请求的目标主机名（小写、去掉端口）。
///
/// **为什么不能只看 `Host` 头**：HTTP/2 里没有 `Host` 头，authority 在 `:authority`，
/// hyper 会把它放进请求 URI 的 authority（URI 呈绝对形式 `https://host/path`），
/// 于是 `Host` 头为空。Cloudflare 回源默认走 h2，只读 `Host` 头会让**所有 HTTPS 请求**
/// 都匹配不到上游，静默落到本服务的占位路由（`/`、`/health`）——那里返回 200 的
/// `{"status":"ok"}`，看起来像成功，实际整站都变成了这段 JSON。h1 请求则相反：
/// URI 是 origin-form（`/path`，没有 authority），只能靠 `Host` 头。
fn request_host(req: &Request) -> String {
    if let Some(host) = req.uri().host() {
        return host.to_ascii_lowercase();
    }

    let raw = req
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // h1 的 Host 可能带端口（如 localhost:4321）；只有纯数字端口才剥掉，
    // 免得把 IPv6 字面量（[::1]）切坏。
    match raw.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => host.to_ascii_lowercase(),
        _ => raw.to_ascii_lowercase(),
    }
}

async fn log_request(req: Request, next: middleware::Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let path = uri.path().to_string();
    let start = Instant::now();
    let host = {
        let host = request_host(&req);
        if host.is_empty() {
            "-".to_string()
        } else {
            host
        }
    };

    let response = next.run(req).await;
    let elapsed = start.elapsed();
    let status = response.status();

    info!(
        method = %method,
        path = %path,
        status = status.as_u16(),
        duration_ms = elapsed.as_secs_f64() * 1000.0,
        host = %host,
        "request"
    );
    record_http_request(&host, method.as_str(), &path, status, elapsed);

    response
}

static PROXY_CLIENT: std::sync::LazyLock<reqwest::Client> = std::sync::LazyLock::new(|| {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .build()
        .expect("build proxy client")
});

const DEFAULT_MAX_BODY_BYTES: usize = 32 * 1024 * 1024;

static MAX_BODY_BYTES: LazyLock<usize> = LazyLock::new(|| {
    parse_max_body_bytes(std::env::var("WEBSITE_RS_MAX_BODY_BYTES").ok().as_deref())
});

fn parse_max_body_bytes(raw: Option<&str>) -> usize {
    raw.and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(DEFAULT_MAX_BODY_BYTES)
}

/// Host →（上游环境变量名，默认端口）。
///
/// **抽成纯函数是为了可测。** 这张表是本服务唯一的业务逻辑，而它出错的表现是
/// 「静默落到占位路由」：`/` 与 `/health` 返回 200 的 `{"status":"ok"}`，其它路径
/// 返回 404——不报错、不告警（只有一条 warn），最费时间的一类故障。下面的测试把
/// 这张表钉住，避免「加了 DNS 但忘了加路由」这种事再发生。
///
/// 端口是默认值：环境变量只覆盖主机名，端口写死在代码里（见 `proxy_upstream_host`）。
fn resolve_upstream(host: &str) -> Option<(&'static str, u16)> {
    match host {
        "tact.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_TACT", 4321)),
        "crab.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_CRAB", 4322)),
        "moyan.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_MOYAN", 5000)),
        // 现行域名是 `admin-moyan.0x81.uk`：一层子域，被 Universal SSL 的 *.0x81.uk
        // 覆盖，DNS 已生效、https 可直连。旧名 `admin.moyan.0x81.uk` 是两层子域，
        // *.0x81.uk 覆盖不到（边缘直接握手失败，Full (strict) 下 526），其 DNS 记录
        // 已删除；这里仍然接受它只是零成本兼容，真要恢复可用得重新加记录并配自有证书。
        "admin-moyan.0x81.uk" | "admin.moyan.0x81.uk" => {
            Some(("PROXY_UPSTREAM_HOST_MOYAN_ADMIN", 5001))
        }
        // 统一登录入口，直连独立的 `micro-auth-backend`（内部 HTTP :4326）。
        // 与 `moyan.0x81.uk`（墨言产品前端）保持分离：前者是跨产品登录能力，
        // 后者是产品本身。
        // 设计：docs/superpowers/specs/2027-01-02-micro-auth-backend-design.md
        "auth.0x81.uk" => Some(("PROXY_UPSTREAM_AUTH", 4326)),
        // 职演（Rehearse）的入口。现在指向 Web 容器 `rehearse-web`，它内部
        // **也监听 4324**，并把 `/api/v1` 反代到 `micro-gateway`、`/api/rehearse/*`
        // 反代到 `micro-rehearse-backend`、`/api/auth/*` 反代到 `micro-auth-backend`。
        // 端口保持 4324 是刻意的：这张表的端口写死在二进制里，改端口要发新的
        // Rust tag；让 Web 容器占用同一个端口，就只需要改 compose 里的上游主机名。
        // 现有 App 打的就是它（`API_URL=https://rehearse.0x81.uk`），路径不变。
        "rehearse.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_REHEARSE", 4324)),
        // Docker 管理面板（Portainer）。容器只在内网提供 :9000（HTTP），不向宿主机
        // publish 端口；公网访问前必须由 Cloudflare Access 保护（挂 docker.sock
        // 等于宿主机 root）。website-rs 只做普通 HTTP 反代，WebSocket 终端/实时
        // 日志不经过这里（镜像/容器管理与删除走 REST，正常可用）。
        "docker.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_DOCKER", 9000)),
        // Prometheus 自带 UI / API。抓取仍走内网 website-rs:9100，页面由网关暴露。
        "prometheus.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_PROMETHEUS", 9090)),
        // Agent API（`micro-gateway` 的 HTTP `/api/v1` 入口）。`agent-api` 本身是
        // rust-micro 的 gRPC transport 服务，不能被 website-rs 的普通 HTTP 反代直连；
        // 由 micro-gateway 把 HTTP `/api/v1` 转成 gRPC 后再转发给 agent-api。
        "agent.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_AGENT", 8080)),
        // 通用 micro-gateway 公网入口：按 `Micro-Service` / `Micro-Method` 把
        // ANY `/api/v1` 转发给 compose 内的 rust-micro 服务（agent-api、
        // micro-admin-backend、micro-rehearse-backend 等；鉴权由 micro-gateway
        // 按服务列表完成）。`agent.0x81.uk` 保留为 Agent API 的专用别名。
        "api.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_API", 8080)),
        // rust-micro 产品站（`micro-web`，Astro 静态站，监听 4326）。
        // 一层子域，被 Universal SSL 的 *.0x81.uk 覆盖。
        "rust-micro.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_MICRO", 4326)),
        // auto-memory-rs 产品站（`memory-web`，Astro 静态站，监听 4327）。
        // 一层子域，被 Universal SSL 的 *.0x81.uk 覆盖。
        "memory.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_MEMORY", 4327)),
        // InkSpeak 产品站（`inkspeak-web`，Astro 静态站，监听 4328）。
        // 一层子域，被 Universal SSL 的 *.0x81.uk 覆盖。
        "inkspeak.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_INKSPEAK", 4328)),
        "0x81.uk" | "www.0x81.uk" => Some(("PROXY_UPSTREAM_HOST_INDEX", 4320)),
        _ => None,
    }
}

async fn proxy_or_next(req: Request, next: middleware::Next) -> Response {
    let host = request_host(&req);

    if let Some((env_key, port)) = resolve_upstream(&host) {
        let upstream = proxy_upstream_host(env_key);
        // 管理面板要保留原始 Host（Portainer / Prometheus 用 Host 生成同源链接与校验），
        // 并且它们的响应不能进任何缓存。
        let preserve_host = should_preserve_host(&host).then_some(host.as_str());
        let no_store = is_no_store_host(&host);
        return proxy_request(req, &upstream, port, preserve_host, no_store).await;
    }

    // 没匹配上任何上游 = 有请求打到了没配置的 Host（或主机名解析又漏了一种情况）。
    // 必须告警：下面落到本服务的占位路由时会返回 200 的 {"status":"ok"}（`/`、`/health`）
    // 或 404（其它路径），表现为"站点打不开但一切正常"，最费时间。
    // 健康检查走 localhost，不吵它。
    if !matches!(host.as_str(), "" | "localhost" | "127.0.0.1" | "[::1]") {
        tracing::warn!("no upstream configured for host {host:?}; falling through to local routes");
    }
    next.run(req).await
}

fn proxy_upstream_host(up_stream_host: &'static str) -> String {
    std::env::var(up_stream_host).unwrap_or_else(|_| "127.0.0.1".into())
}

fn should_preserve_host(host: &str) -> bool {
    matches!(host, "docker.0x81.uk" | "prometheus.0x81.uk")
}

async fn proxy_request(
    req: Request,
    up_stream_host: &String,
    port: u16,
    preserve_host: Option<&str>,
    no_store: bool,
) -> Response {
    proxy_request_with_limit(
        req,
        up_stream_host,
        port,
        preserve_host,
        no_store,
        *MAX_BODY_BYTES,
    )
    .await
}

async fn proxy_request_with_limit(
    req: Request,
    up_stream_host: &String,
    port: u16,
    preserve_host: Option<&str>,
    no_store: bool,
    max_body_bytes: usize,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let headers = req.headers().clone();
    let path = uri.path().to_string();

    if let Some(content_length) = content_length(&headers)
        && content_length > max_body_bytes as u64
    {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }

    let path_and_query = uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");
    let target_url = format!("http://{up_stream_host}:{port}{}", path_and_query);

    let body_limit_hit = Arc::new(AtomicBool::new(false));
    let body = req.into_body();
    if body
        .size_hint()
        .exact()
        .is_some_and(|length| length > max_body_bytes as u64)
    {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }
    let body = request_body(
        &method,
        &headers,
        body,
        max_body_bytes,
        Arc::clone(&body_limit_hit),
    );
    let mut proxy_req = PROXY_CLIENT.request(method, &target_url).body(body);

    for (key, value) in headers.iter() {
        let key_str = key.as_str();
        if is_hop_by_hop_header(key_str) {
            continue;
        }
        proxy_req = proxy_req.header(key_str, value.as_bytes());
    }
    match preserve_host {
        Some(host) => proxy_req = proxy_req.header("host", host),
        None => proxy_req = proxy_req.header("host", format!("localhost:{port}")),
    }

    match proxy_req.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::OK);
            let cache_control = cache_control_for(&path, status, no_store);

            let mut response_builder = Response::builder().status(status);

            for (key, value) in resp.headers().iter() {
                let key_str = key.as_str();
                if is_hop_by_hop_header(key_str) || key_str.eq_ignore_ascii_case("cache-control") {
                    continue;
                }
                response_builder = response_builder.header(key_str, value.as_bytes());
            }

            response_builder = response_builder.header("cache-control", cache_control);

            response_builder
                .body(Body::from_stream(resp.bytes_stream()))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
        Err(err) => {
            if body_limit_hit.load(Ordering::Relaxed) {
                return StatusCode::PAYLOAD_TOO_LARGE.into_response();
            }
            tracing::error!("proxy request failed: {}", err);
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}

fn request_body(
    method: &axum::http::Method,
    headers: &HeaderMap,
    body: Body,
    max_body_bytes: usize,
    limit_hit: Arc<AtomicBool>,
) -> reqwest::Body {
    let empty = body.size_hint().exact() == Some(0)
        || (!headers.contains_key(header::CONTENT_LENGTH)
            && !headers.contains_key(header::TRANSFER_ENCODING)
            && matches!(*method, axum::http::Method::GET | axum::http::Method::HEAD));
    if empty {
        return reqwest::Body::from(Vec::<u8>::new());
    }

    let stream = Box::pin(body.into_data_stream());
    let limited = futures_util::stream::unfold(
        (stream, max_body_bytes as u64, limit_hit),
        move |(mut stream, mut remaining, limit_hit)| async move {
            let chunk = stream.as_mut().next().await?;
            let item = match chunk {
                Ok(bytes) => {
                    let len = bytes.len() as u64;
                    if len > remaining {
                        limit_hit.store(true, Ordering::Relaxed);
                        tracing::warn!(
                            max_body_bytes,
                            "proxy request body exceeded configured limit"
                        );
                        Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "request body limit exceeded",
                        ))
                    } else {
                        remaining -= len;
                        Ok(bytes)
                    }
                }
                Err(err) => Err(std::io::Error::other(err.to_string())),
            };
            Some((item, (stream, remaining, limit_hit)))
        },
    );
    reqwest::Body::wrap_stream(limited)
}

fn content_length(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
}

/// Conservative Cache-Control for proxied static sites.
/// Astro hashed assets under `/_astro/` are safe to cache forever; HTML stays short.
fn cache_control_for(path: &str, status: StatusCode, no_store: bool) -> &'static str {
    if no_store || !status.is_success() {
        return "no-store";
    }

    if path.starts_with("/_astro/") {
        return "public, max-age=31536000, immutable";
    }

    let file_name = path.rsplit('/').next().unwrap_or(path);
    let ext = file_name
        .rsplit_once('.')
        .filter(|(stem, _)| !stem.is_empty())
        .map(|(_, ext)| ext.to_ascii_lowercase());

    match ext.as_deref() {
        // Documents: revalidate quickly so deploys show up soon.
        None | Some("html") | Some("htm") => "public, max-age=60, must-revalidate",
        // Low-churn static assets: one day is enough and still conservative.
        Some("svg") | Some("ico") | Some("png") | Some("jpg") | Some("jpeg") | Some("webp")
        | Some("gif") | Some("woff") | Some("woff2") | Some("ttf") | Some("otf") => {
            "public, max-age=86400"
        }
        // Unknown extensions: short browser cache only.
        Some(_) => "public, max-age=60",
    }
}

/// Hosts whose responses must never enter any cache: admin UI and API endpoints.
fn is_no_store_host(host: &str) -> bool {
    matches!(
        host,
        "docker.0x81.uk" | "prometheus.0x81.uk" | "agent.0x81.uk" | "api.0x81.uk"
    )
}

fn is_hop_by_hop_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "host"
            | "connection"
            | "keep-alive"
            | "proxy-connection"
            | "transfer-encoding"
            | "upgrade"
            | "te"
            | "trailer"
    )
}

// --- Main ---
#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("failed to install rustls crypto provider");

    // 占位路由：**只服务没匹配上上游的请求**（健康检查走 localhost，还有配错的域名）。
    // 它们的存在让「Host 没配对」这件事不报错，所以 `proxy_or_next` 里的 warn 是唯一信号。
    let app = Router::new()
        .route("/health", get(health))
        .route("/", get(root))
        .layer(middleware::from_fn(proxy_or_next))
        .layer(TraceLayer::new_for_http()) // logging
        .layer(CompressionLayer::new()) // gzip
        .layer(CorsLayer::permissive()) // CORS
        .layer(middleware::from_fn(log_request)); // must wrap proxy_or_next

    let handle = axum_server::Handle::new();
    tokio::spawn({
        let handle = handle.clone();
        async move {
            shutdown_signal().await;
            handle.graceful_shutdown(Some(std::time::Duration::from_secs(10)));
        }
    });

    let metrics_port = std::env::var("METRICS_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(9100);
    let metrics_addr = SocketAddr::from(([0, 0, 0, 0], metrics_port));
    tokio::spawn(async move {
        let metrics_app = Router::new().route("/metrics", get(metrics));
        info!("Metrics listening on {}", metrics_addr);
        if let Err(err) = axum_server::bind(metrics_addr)
            .serve(metrics_app.into_make_service())
            .await
        {
            tracing::error!(error = %err, "metrics server failed");
        }
    });

    let http_addr = SocketAddr::from(([0, 0, 0, 0], 80));
    info!("HTTP listening on {}", http_addr);
    let http = axum_server::bind(http_addr)
        .handle(handle.clone())
        .serve(app.clone().into_make_service());

    // Cloudflare Full (strict) needs an HTTPS origin: serve 443 with the
    // Cloudflare Origin Certificate when cert/key paths are provided.
    let tls_paths = std::env::var("TLS_CERT_PATH")
        .ok()
        .zip(std::env::var("TLS_KEY_PATH").ok())
        .filter(|(cert, key)| {
            let both_exist =
                std::path::Path::new(cert).is_file() && std::path::Path::new(key).is_file();
            if !both_exist {
                tracing::warn!("TLS cert/key not found at {cert} / {key}; serving HTTP only");
            }
            both_exist
        });

    match tls_paths {
        Some((cert_path, key_path)) => {
            let tls_config = RustlsConfig::from_pem_file(&cert_path, &key_path)
                .await
                .unwrap_or_else(|err| {
                    panic!("failed to load TLS cert/key ({cert_path}, {key_path}): {err}")
                });
            let https_addr = SocketAddr::from(([0, 0, 0, 0], 443));
            info!("HTTPS listening on {}", https_addr);
            let https = axum_server::bind_rustls(https_addr, tls_config)
                .handle(handle)
                .serve(app.into_make_service());

            let (http_result, https_result) = tokio::join!(http, https);
            http_result.unwrap();
            https_result.unwrap();
        }
        None => {
            info!("TLS_CERT_PATH / TLS_KEY_PATH not set; serving HTTP only");
            http.await.unwrap();
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("signal received, starting graceful shutdown");
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_MAX_BODY_BYTES, cache_control_for, is_no_store_host, metrics, metrics_host_label,
        normalize_metric_route, parse_max_body_bytes, proxy_request_with_limit,
        record_http_request, request_host, resolve_upstream, should_preserve_host,
    };
    use axum::body::{Body, Bytes};
    use axum::extract::Request;
    use axum::http::StatusCode;
    use futures_util::StreamExt as _;
    use std::sync::Arc;
    use std::time::Duration;

    /// h1 请求：URI 是 origin-form，主机名只在 `Host` 头里。
    fn h1_request(host_header: &str) -> Request {
        Request::builder()
            .uri("/api/auth/me")
            .header("host", host_header)
            .body(Body::empty())
            .unwrap()
    }

    /// h2 请求：**没有 `Host` 头**，authority 在 URI 里（hyper 会写成绝对形式）。
    fn h2_request(authority: &str) -> Request {
        Request::builder()
            .uri(format!("https://{authority}/api/auth/me"))
            .body(Body::empty())
            .unwrap()
    }

    /// 路由表必须与 `docker-compose.yml` 里 `website-rs` 的环境变量一一对应。
    /// 加域名时两处都要改——这张表就是那份清单的可执行版本。
    #[test]
    fn routing_table_maps_every_configured_host() {
        for (host, env_key, port) in [
            ("tact.0x81.uk", "PROXY_UPSTREAM_HOST_TACT", 4321u16),
            ("crab.0x81.uk", "PROXY_UPSTREAM_HOST_CRAB", 4322),
            ("moyan.0x81.uk", "PROXY_UPSTREAM_HOST_MOYAN", 5000),
            (
                "admin-moyan.0x81.uk",
                "PROXY_UPSTREAM_HOST_MOYAN_ADMIN",
                5001,
            ),
            // 旧名：零成本兼容，已无 DNS 记录（见 resolve_upstream 的注释）
            (
                "admin.moyan.0x81.uk",
                "PROXY_UPSTREAM_HOST_MOYAN_ADMIN",
                5001,
            ),
            // 统一登录入口，直连 micro-auth-backend 而不是前端
            ("auth.0x81.uk", "PROXY_UPSTREAM_AUTH", 4326),
            // 职演入口（rehearse-web，内部监听 4324，/api 再反代到后端）
            ("rehearse.0x81.uk", "PROXY_UPSTREAM_HOST_REHEARSE", 4324),
            // Docker 管理面板（Portainer 内部 HTTP 9000）
            ("docker.0x81.uk", "PROXY_UPSTREAM_HOST_DOCKER", 9000),
            // Prometheus UI / API（内部 HTTP 9090）
            ("prometheus.0x81.uk", "PROXY_UPSTREAM_HOST_PROMETHEUS", 9090),
            // Agent API（micro-gateway 的 HTTP → gRPC 入口，内部监听 8080）
            ("agent.0x81.uk", "PROXY_UPSTREAM_HOST_AGENT", 8080),
            // 通用 micro-gateway 公网入口（同样反代到网关 :8080）
            ("api.0x81.uk", "PROXY_UPSTREAM_HOST_API", 8080),
            // rust-micro 产品站（micro-web，内部监听 4326）
            ("rust-micro.0x81.uk", "PROXY_UPSTREAM_HOST_MICRO", 4326),
            // auto-memory-rs 产品站（memory-web，内部监听 4327）
            ("memory.0x81.uk", "PROXY_UPSTREAM_HOST_MEMORY", 4327),
            // InkSpeak 产品站（inkspeak-web，内部监听 4328）
            ("inkspeak.0x81.uk", "PROXY_UPSTREAM_HOST_INKSPEAK", 4328),
            ("0x81.uk", "PROXY_UPSTREAM_HOST_INDEX", 4320),
            ("www.0x81.uk", "PROXY_UPSTREAM_HOST_INDEX", 4320),
        ] {
            assert_eq!(
                resolve_upstream(host),
                Some((env_key, port)),
                "{host} 的路由丢了——加域名时记得同时改这里和 docker-compose.yml"
            );
        }
    }

    /// 没配的 Host 必须返回 `None`（落到占位路由并打 warn），
    /// 而不是悄悄命中某条分支。
    #[test]
    fn unknown_hosts_have_no_upstream() {
        for host in [
            "",
            "localhost",
            "127.0.0.1",
            "[::1]",
            "example.com",
            "auth.0x81.uk.",
        ] {
            assert_eq!(resolve_upstream(host), None, "{host:?} 不该匹配到上游");
        }
    }

    /// `auth.0x81.uk` 与 `moyan.0x81.uk` 指向**不同的**上游：
    /// 前者是直连后端的能力域名，后者是产品域名（指向前端）。混了就白拆了。
    #[test]
    fn auth_domain_does_not_share_moyan_product_route() {
        assert_ne!(
            resolve_upstream("auth.0x81.uk"),
            resolve_upstream("moyan.0x81.uk")
        );
    }

    /// 管理面板永远不能被缓存（API / 登录态 / 镜像列表都可能带动态状态）。
    #[test]
    fn docker_admin_ui_disables_cache() {
        assert_eq!(
            cache_control_for("/api/endpoints", StatusCode::OK, true),
            "no-store"
        );
        assert_eq!(cache_control_for("/", StatusCode::OK, true), "no-store");
        assert_eq!(
            cache_control_for("/", StatusCode::OK, false),
            "public, max-age=60, must-revalidate"
        );
    }

    /// `agent.0x81.uk` 与 `api.0x81.uk` 都是 API 入口，任何响应都不能进缓存。
    #[test]
    fn agent_api_host_disables_cache() {
        assert_eq!(
            cache_control_for("/api/v1", StatusCode::OK, is_no_store_host("agent.0x81.uk")),
            "no-store"
        );
        assert_eq!(
            cache_control_for("/api/v1", StatusCode::OK, is_no_store_host("api.0x81.uk")),
            "no-store"
        );
        assert!(is_no_store_host("docker.0x81.uk"));
        assert!(is_no_store_host("prometheus.0x81.uk"));
        assert!(!is_no_store_host("moyan.0x81.uk"));
    }

    #[test]
    fn admin_panels_preserve_original_host() {
        assert!(should_preserve_host("docker.0x81.uk"));
        assert!(should_preserve_host("prometheus.0x81.uk"));
        assert!(!should_preserve_host("moyan.0x81.uk"));
    }

    #[test]
    fn metric_routes_collapse_dynamic_segments_and_cap_depth() {
        assert_eq!(normalize_metric_route("/"), "/");
        assert_eq!(normalize_metric_route("/api/auth/login"), "/api/auth/login");
        assert_eq!(
            normalize_metric_route("/api/rehearse/scenarios/42"),
            "/api/rehearse/scenarios/:id"
        );
        assert_eq!(
            normalize_metric_route("/api/decks/550e8400-e29b-41d4-a716-446655440000/words"),
            "/api/decks/:id/words"
        );
        assert_eq!(normalize_metric_route("/a/b/c/d/e/f/g"), "/a/b/c/d/e/f/*");
    }

    #[test]
    fn metric_host_label_rejects_unknown_hosts() {
        assert_eq!(metrics_host_label("moyan.0x81.uk"), "moyan.0x81.uk");
        assert_eq!(metrics_host_label("attacker.example"), "unknown");
    }

    #[tokio::test]
    async fn metrics_endpoint_exposes_request_latency() {
        record_http_request(
            "moyan.0x81.uk",
            "GET",
            "/api/rehearse/scenarios/123",
            StatusCode::OK,
            Duration::from_millis(25),
        );

        let response = metrics().await;
        assert_eq!(response.status(), StatusCode::OK);
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        assert!(content_type.starts_with("text/plain"));

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("metrics body");
        let text = String::from_utf8(body.to_vec()).expect("utf-8 metrics");
        assert!(text.contains("website_rs_http_requests_total"));
        assert!(text.contains("website_rs_http_request_duration_seconds_bucket"));
        assert!(text.contains("route=\"/api/rehearse/scenarios/:id\""));
        assert!(text.contains("status=\"200\""));
    }

    /// h1：`Host` 头可能带端口，纯数字端口要剥掉。
    #[test]
    fn request_host_strips_port_from_h1_host_header() {
        assert_eq!(
            request_host(&h1_request("auth.0x81.uk:443")),
            "auth.0x81.uk"
        );
        assert_eq!(request_host(&h1_request("AUTH.0x81.UK")), "auth.0x81.uk");
    }

    /// IPv6 字面量不能被端口剥离逻辑切坏（`[::1]` 里的冒号不是端口分隔符）。
    #[test]
    fn request_host_keeps_ipv6_literal_intact() {
        assert_eq!(request_host(&h1_request("[::1]")), "[::1]");
    }

    /// h2：**没有 `Host` 头**，主机名只能从 URI authority 取。
    /// 这条是整条 HTTPS 流量的命门——只读 `Host` 头会让所有 h2 请求静默落到占位路由。
    #[test]
    fn request_host_falls_back_to_uri_authority_for_h2() {
        assert_eq!(request_host(&h2_request("auth.0x81.uk")), "auth.0x81.uk");
    }

    #[test]
    fn max_body_bytes_defaults_and_parses_positive_values() {
        assert_eq!(parse_max_body_bytes(None), DEFAULT_MAX_BODY_BYTES);
        assert_eq!(parse_max_body_bytes(Some("0")), DEFAULT_MAX_BODY_BYTES);
        assert_eq!(parse_max_body_bytes(Some("bad")), DEFAULT_MAX_BODY_BYTES);
        assert_eq!(parse_max_body_bytes(Some(" 1024 ")), 1024);
    }

    async fn echo_body(body: Body) -> Body {
        let bytes = axum::body::to_bytes(body, usize::MAX)
            .await
            .expect("read upstream body");
        Body::from(bytes)
    }

    #[tokio::test]
    async fn proxy_streams_request_body_to_upstream() {
        let app = axum::Router::new().route("/echo", axum::routing::post(echo_body));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind upstream");
        let port = listener.local_addr().expect("upstream addr").port();
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve upstream");
        });

        let response = proxy_request_with_limit(
            Request::builder()
                .method("POST")
                .uri("/echo")
                .body(Body::from("hello"))
                .expect("request"),
            &"127.0.0.1".to_string(),
            port,
            None,
            false,
            1024,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("proxy response body");
        assert_eq!(body.as_ref(), b"hello");
    }

    #[tokio::test]
    async fn proxy_streams_response_before_upstream_finishes() {
        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, std::io::Error>>(4);
        let rx = Arc::new(tokio::sync::Mutex::new(Some(rx)));
        let app = axum::Router::new().route(
            "/stream",
            axum::routing::get(move || {
                let rx = Arc::clone(&rx);
                async move {
                    let rx = rx.lock().await.take().expect("receiver");
                    let stream = futures_util::stream::unfold(rx, |mut rx| async move {
                        rx.recv().await.map(|item| (item, rx))
                    });
                    Body::from_stream(stream)
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind upstream");
        let port = listener.local_addr().expect("upstream addr").port();
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve upstream");
        });

        tx.send(Ok(Bytes::from_static(b"first")))
            .await
            .expect("send first chunk");
        let response = tokio::time::timeout(
            Duration::from_secs(2),
            proxy_request_with_limit(
                Request::builder()
                    .method("GET")
                    .uri("/stream")
                    .body(Body::empty())
                    .expect("request"),
                &"127.0.0.1".to_string(),
                port,
                None,
                true,
                1024,
            ),
        )
        .await
        .expect("proxy should return before response stream ends");
        assert_eq!(response.status(), StatusCode::OK);

        let mut stream = response.into_body().into_data_stream();
        let first = tokio::time::timeout(Duration::from_secs(2), stream.next())
            .await
            .expect("first chunk timeout")
            .expect("first chunk")
            .expect("first chunk bytes");
        assert_eq!(first, Bytes::from_static(b"first"));

        tx.send(Ok(Bytes::from_static(b"second")))
            .await
            .expect("send second chunk");
        drop(tx);
        let second = tokio::time::timeout(Duration::from_secs(2), stream.next())
            .await
            .expect("second chunk timeout")
            .expect("second chunk")
            .expect("second chunk bytes");
        assert_eq!(second, Bytes::from_static(b"second"));
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn proxy_rejects_oversized_known_body() {
        let response = proxy_request_with_limit(
            Request::builder()
                .method("POST")
                .uri("/upload")
                .body(Body::from("12345678"))
                .expect("request"),
            &"127.0.0.1".to_string(),
            1,
            None,
            false,
            4,
        )
        .await;
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn proxy_rejects_oversized_streaming_body() {
        let app = axum::Router::new().route("/upload", axum::routing::post(echo_body));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind upstream");
        let port = listener.local_addr().expect("upstream addr").port();
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve upstream");
        });

        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, std::io::Error>>(2);
        tx.send(Ok(Bytes::from_static(b"12345678")))
            .await
            .expect("send chunk");
        drop(tx);
        let body_stream = futures_util::stream::unfold(rx, |mut rx| async move {
            rx.recv().await.map(|item| (item, rx))
        });
        let response = tokio::time::timeout(
            Duration::from_secs(2),
            proxy_request_with_limit(
                Request::builder()
                    .method("POST")
                    .uri("/upload")
                    .body(Body::from_stream(body_stream))
                    .expect("request"),
                &"127.0.0.1".to_string(),
                port,
                None,
                false,
                4,
            ),
        )
        .await
        .expect("oversized streaming body timeout");
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}
