# edge-gateway

边缘入口网关，使用 Caddy 2 替代原自研 `website-rs`：按 Host 反代、TLS 终止、
CORS、压缩、缓存头、请求体上限、结构化访问日志与 Prometheus 指标都在 Caddyfile 中配置。

## 文件

| 文件 | 作用 |
| --- | --- |
| `Caddyfile` | 生产配置：HTTPS `:443` + HTTP `:80`（健康检查/跳转）+ 内部 metrics `:9100` |
| `Caddyfile.http` | 本地开发配置：无证书，同样的 Host 路由只走 HTTP `:80` |
| `routes.caddy` | 生产/开发共享的站点片段、缓存策略、CORS、请求体限制 |
| `Dockerfile` | `FROM caddy:2-alpine`，复制配置并在构建期校验 `Caddyfile.http`；需要 Caddy ≥ 2.10（`request_body max_size`） |

## Host 路由

| Host | 上游（环境变量默认值） |
| --- | --- |
| `0x81.uk`, `www.0x81.uk` | `$PROXY_UPSTREAM_HOST_INDEX`（默认 `0xindex:4320`） |
| `tact.0x81.uk` | `$PROXY_UPSTREAM_HOST_TACT`（默认 `website:4321`） |
| `crab.0x81.uk` | `$PROXY_UPSTREAM_HOST_CRAB`（默认 `crab-web:4322`） |
| `rust-micro.0x81.uk` | `$PROXY_UPSTREAM_HOST_MICRO`（默认 `micro-web:4326`） |
| `memory.0x81.uk` | `$PROXY_UPSTREAM_HOST_MEMORY`（默认 `memory-web:4327`） |
| `inkspeak.0x81.uk` | `$PROXY_UPSTREAM_HOST_INKSPEAK`（默认 `inkspeak-web:4328`） |
| `moyan.0x81.uk` | `$PROXY_UPSTREAM_HOST_MOYAN`（默认 `moyan-web:5000`） |
| `admin-moyan.0x81.uk`, `admin.moyan.0x81.uk` | `$PROXY_UPSTREAM_HOST_MOYAN_ADMIN`（默认 `moyan-admin:5001`） |
| `auth.0x81.uk` | `$PROXY_UPSTREAM_AUTH`（默认 `micro-auth-backend:4326`） |
| `rehearse.0x81.uk` | `$PROXY_UPSTREAM_HOST_REHEARSE`（默认 `rehearse-web:4324`） |
| `api.0x81.uk`, `agent.0x81.uk` | `$PROXY_UPSTREAM_HOST_API` / `$PROXY_UPSTREAM_HOST_AGENT`（默认 `micro-gateway:8080`） |
| `docker.0x81.uk` | `$PROXY_UPSTREAM_HOST_DOCKER`（默认 `portainer:9000`，保留原始 Host） |
| `prometheus.0x81.uk` | `$PROXY_UPSTREAM_HOST_PROMETHEUS`（默认 `prometheus:9090`，保留原始 Host） |

未匹配域名的 HTTPS 请求只有 `/health` 返回 200，其余返回 404。

## 行为

- 请求/响应流式反代；`request_body { max_size }` 默认 32 MiB（`EDGE_GATEWAY_MAX_BODY_BYTES` 覆盖），
  `Content-Length` 超限立即 413，chunked 读取中超限也返回 413。
- 普通站点 2xx：`/_astro/*` 一年 `immutable`；HTML / 无扩展名 60 秒 `must-revalidate`；
  图片/字体一天；其它 60 秒。非 2xx 保持 `no-store`。
- `api` / `agent` / `docker` / `prometheus` 全部响应固定 `no-store`。
- 预检 `OPTIONS` 直接 204 并返回宽松 CORS 头；正常响应带 `Access-Control-Allow-Origin: *`。
- `encode zstd gzip`；比原 `website-rs` 多支持 WebSocket/SSE（`flush_interval -1`），
  标准 Caddy 不含 brotli（Cloudflare 侧已处理客户端压缩）。
- 访问日志为 JSON，Caddy 默认把 `Authorization` / `Cookie` 记为 `REDACTED`。
- `:9100/metrics` 暴露 Caddy Prometheus 指标；`metrics { per_host }` 提供 host label。
  指标名为 `caddy_http_*`，不再有原 `website_rs_http_*` 的自定义 route 归一化；
  Prometheus 查询用 `handler="subroute"` 过滤站点请求。

## 校验

```bash
scripts/check-edge-gateway.sh
```

会检查 Caddyfile 格式、生产/开发 Host 列表一致，并用临时自签证书校验两个配置。
