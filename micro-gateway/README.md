# micro-gateway

基于 rust-micro 的 HTTP (JSON) → gRPC 协议网关：对外只提供 `Content-Type: application/json`，对内通过 rust-micro 的 gRPC transport 把 JSON 原样转发给注册中心里的服务，并把服务的 JSON 响应原样返回。JSON 的编码与解码由内部服务完成。

## 公网入口

- `api.0x81.uk`：通用公网入口，经 `edge-gateway`（Caddy）反代到本容器 `:8080`，按 `Micro-Service` 路由到 `micro-admin-backend`、`micro-rehearse-backend`、`micro-inkspeak-backend`、`agent-api` 等服务。
- `agent.0x81.uk`：Agent API 专用别名，同样经 `edge-gateway` 反代到本容器 `:8080`。
- 内部监听 `GATEWAY_INTERNAL_ADDR`（默认 `:8081`）：只给 Caddy `forward_auth` 调用 `GET /internal/rate-limit/{service}`，不注册到 rust-micro registry，也不通过 `edge-gateway` 暴露。
- Cloudflare 侧使用一层子域 DNS（**Proxied**）、SSL/TLS **Full (strict)**、**Always Use HTTPS**；API 响应不能被缓存（源站已返回 `Cache-Control: no-store`，边缘仍应绕过缓存），且不要剥离 `Micro-Service`、`Micro-Method`、`X-Admin-Token`、`Authorization`、`Accept-Language`、`Content-Type` 等请求头。

## 路由契约

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `ANY` | `/api/v1` | 唯一协议入口。从 `Micro-Service`（或 `X-Micro-Service`）读取目标服务名，从 `Micro-Method`（或 `Micro-Endpoint`、`X-Micro-*`）读取目标方法名，请求与响应均为 JSON。 |
| `GET` | `/health` | 存活探针，返回 `{"status":"ok"}`。 |
| `GET` | `/internal/rate-limit/{service}` | 仅内部监听 `:8081`。Caddy `forward_auth` 子请求：读取 `X-Forwarded-Method` / `X-Forwarded-Uri`，通过共享 Redis 限流器判断；放行返回 `204`，超限返回 `429 + Retry-After`，Redis 不可用返回 `503`。 |

- 请求必须带 `Content-Type: application/json`（允许 `; charset=...` 参数），否则返回 `415` JSON 错误。
- 请求 body 原样转发给内部服务（`Content-Type: application/json`），网关不做 JSON 解析或改写。
- 响应（包括错误）一律为 `Content-Type: application/json`；内部服务的响应 body 原样返回，错误体沿用 rust-micro 的 `{id, code, detail, status}` JSON。
- 缺少 `Micro-Service` / `Micro-Method` 时返回结构化 `400`。
- 后端返回 `Micro-Error` 时，网关把错误码映射为 HTTP 状态码并返回同样的 JSON 错误。
- 请求体默认上限 16 MiB，可通过 `GATEWAY_MAX_BODY_BYTES` 调整。
- 默认拒绝：目标服务必须出现在 `GATEWAY_AUTH_SERVICES`、`GATEWAY_USER_AUTH_SERVICES`
  或 `GATEWAY_PUBLIC_SERVICES` 之一，否则返回 `403 service is not allowed`（按
  `Accept-Language` 本地化）。未列入的 `micro-auth-backend` 等内部服务不会经公网入口暴露。
- 按服务鉴权：`GATEWAY_AUTH_SERVICES` 中的服务必须带 `GATEWAY_AUTH_HEADER`
  （默认 `X-Admin-Token`）且与 `GATEWAY_AUTH_TOKEN` 一致，否则返回 `401`；
  未配置 token 时对受保护服务返回 `503`（fail closed）。`detail` 按
  `Accept-Language` 返回中英文；校验通过后 header 仍会转发给内部服务。
- 用户 JWT：`GATEWAY_USER_AUTH_SERVICES` 中的服务必须带 `Authorization: Bearer <JWT>`；
  网关调用 `GATEWAY_USER_AUTH_SERVICE`（默认 `micro-auth-backend`）的
  `AuthService.VerifyToken` 校验，失败统一返回 `401`/`503`。校验通过后网关剥离客户端
  传入的 `X-User-*` 与 `Authorization`，再注入 `X-User-Id` / `X-User-Status` /
  `X-User-Email` / `X-User-Name`。网关不持有 `AUTH_JWT_SECRET`，不本地验签。
- 策略优先级：同一服务同时出现在多个名单时，鉴权名单优先于公开名单（例如同时在
  `GATEWAY_PUBLIC_SERVICES` 与 `GATEWAY_USER_AUTH_SERVICES` 中仍要求 JWT）；
  同时出现在管理端与用户 JWT 名单时两项校验都必须通过。
- 限流：`GATEWAY_RATE_LIMITS` 按 `service:method:limit:window_secs[:user_id]` 配置规则，逗号分隔；
  `service` / `method` / `user_id` 支持 `*` 通配，计数桶按
  `(Micro-Service, Micro-Method, verified userId)` 隔离，未认证请求使用 `-`。计数由共享 Redis
  （`GATEWAY_REDIS_URL`）中的原子 Lua 脚本完成，`INCR` + `PEXPIRE` 实现固定窗口；
  超限返回 HTTP `429`、`Retry-After` 与本地化 `Micro-Error`，Redis 不可用时命中规则的请求返回 `503`。
- 直连 HTTP 端点限流：`GATEWAY_HTTP_RATE_LIMITS` 使用同一套规则格式和 Redis 限流器，
  method 为合成键 `http.<方法>.<路径>`（如 `http.post./api/coach/tts`）。Caddy 在
  `reverse_proxy` 前调用 `http://micro-gateway:8081/internal/rate-limit/{service}`，
  gateway 从 `X-Forwarded-Method` / `X-Forwarded-Uri` 还原 method，并解析限流身份：
  有效 Bearer JWT 经 `AuthService.VerifyToken` 取 `userId`；匹配 `GATEWAY_AUTH_TOKEN`
  的管理令牌使用 `admin`；否则有 `CF-Connecting-IP` 时使用 `ip:<addr>`，最后回退匿名 `-`。
  这样 multipart / 音视频流仍由 Caddy 直接反代，不经过 JSON→gRPC 转发。
- 当前只支持 unary RPC（`Client::call_raw`）；`StreamRun` 等服务端流方法暂不能通过
  `/api/v1` 调用，需要直连 rust-micro gRPC。
- 内部服务的领域错误（例如 `common.v1.Result`）由服务放在 200 JSON 响应体中，网关原样返回；
  只有 `Micro-Error` 会被映射为 HTTP 非 2xx。

内部服务需要支持 JSON 编码/解码（例如 rust-micro 的 `#[handler]` serde 服务，或
`micro-build` 生成的 proto handler——它按请求 `Content-Type` 选择 protobuf 或 proto3
JSON）。网关始终以 `application/json` 转发。

## 快速开始

```bash
# 终端 1：启动一个支持 JSON 编解码的内部服务
# 终端 2：显式放行 greeter 后启动网关
GATEWAY_PUBLIC_SERVICES=greeter cargo run
```

公网监听默认 `0.0.0.0:8080`，内部 `forward_auth` 监听默认 `0.0.0.0:8081`。注册中心与传输配置沿用 rust-micro 的 `MICRO_*` 约定：`MICRO_REGISTRY` 默认 mDNS，`MICRO_TRANSPORT` 默认 `grpc`。

```bash
curl -sS http://127.0.0.1:8080/health

# 服务名、方法名放 header，body 原样转发
curl -sS -X POST http://127.0.0.1:8080/api/v1 \
  -H 'Micro-Service: greeter' \
  -H 'Micro-Method: Greeter.Hello' \
  -H 'Content-Type: application/json' \
  -d '{"name":"rust"}'
```

返回示例：

```json
{"greeting":"hello rust"}
```

## 配置

| 变量 | 默认值 | 说明 |
| --- | --- | --- |
| `GATEWAY_SERVICE_NAME` | `micro-gateway` | 网关注册到 registry 的服务名 |
| `GATEWAY_SERVICE_VERSION` | `1.0.0` | 网关注册版本 |
| `GATEWAY_LISTEN_ADDR` | `0.0.0.0:8080` | HTTP 监听地址 |
| `GATEWAY_INTERNAL_ADDR` | `0.0.0.0:8081` | Caddy `forward_auth` 内部监听地址，不对外发布 |
| `GATEWAY_MAX_BODY_BYTES` | `16777216` | 请求体上限（字节） |
| `GATEWAY_AUTH_SERVICES` | `micro-admin-backend` | 要求管理端 token 的服务名，逗号分隔；置空后不再校验管理令牌，但未列入其它名单的服务仍被拒绝 |
| `GATEWAY_AUTH_HEADER` | `X-Admin-Token` | 鉴权头名 |
| `GATEWAY_AUTH_TOKEN` | 无（列表非空时必填） | 共享鉴权 token；为空时受保护服务返回 `503` |
| `GATEWAY_USER_AUTH_SERVICES` | 空（compose 默认 `micro-rehearse-backend,micro-inkspeak-backend,agent-api`） | 要求用户 JWT 的服务名，逗号分隔 |
| `GATEWAY_PUBLIC_SERVICES` | 空 | 显式允许匿名访问的服务名，逗号分隔；鉴权名单优先 |
| `GATEWAY_USER_AUTH_SERVICE` | `micro-auth-backend` | 提供 `AuthService.VerifyToken` 的认证服务名 |
| `GATEWAY_REDIS_URL` | `redis://127.0.0.1:6379/0` | 限流 Redis 连接串；compose 覆盖为 `redis://micro-redis:6379/0` |
| `GATEWAY_RATE_LIMITS` | 空 | 限流规则，如 `micro-inkspeak-backend:PodcastService.GenerateCourseTranslations:6:60`；`*` 可匹配任意 service/method/user |
| `GATEWAY_HTTP_RATE_LIMITS` | 空（compose 提供直连默认值） | 直连 HTTP 限流规则；method 为 `http.<方法>.<路径>`，如 `micro-inkspeak-backend:http.post./api/coach/tts:30:60` |
| `MICRO_TRANSPORT` | `grpc` | 网关对内的 rust-micro transport |
| `MICRO_REGISTRY` | 由 rust-micro 决定（mDNS） | 服务发现，如 `mdns` / `etcd` / `consul` |

其余 `MICRO_*` 环境变量与命令行参数（如 `--server_address`、`--transport`）由 `rust_micro::cmd::Config` 解析。

## 本地开发

按 `Cargo.toml` 中固定的 `rust-micro` git 分支构建（具体 commit 见 `Cargo.lock`），不再使用本地
`.cargo` 路径覆盖。Docker 镜像默认固定 `rust:1.99-bookworm`；本机 arm64 构建如遇 SWR 的
`debian:trixie-slim` 仅 amd64 层，可加
`--build-arg DEBIAN_IMAGE=debian:trixie-slim`。

## 测试

```bash
cargo test
```

`tests/gateway.rs` 使用真实 `GrpcTransport`、内存 registry 和后端 `Server` 覆盖 JSON 原样转发、响应原样返回、header 路由、别名、错误映射、body 上限、默认拒绝/显式公开/策略优先级、管理端静态令牌鉴权、用户 JWT 鉴权与 `X-User-*` 注入/伪造头剥离（401/403/503/别名绕过/语言本地化）、`/health` 以及内部 `forward_auth` 限流（method/path 匹配、userId/IP 分桶与 429/Retry-After）。

Redis 共享计数测试在设置 `GATEWAY_TEST_REDIS_URL` 时运行，例如：

```bash
GATEWAY_TEST_REDIS_URL=redis://127.0.0.1:56379/0 cargo test redis_limiter_shares_counters_across_instances
```
