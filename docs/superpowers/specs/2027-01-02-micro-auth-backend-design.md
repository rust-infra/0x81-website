# micro-auth-backend 设计（用户认证与 JWT 独立服务）

日期：2027-01-02
状态：已实现并完成收尾（2027-01-02；网关 + auth 鉴权、网关注入 `X-User-*` 身份头、`moyan-backend` 改调 `/internal/auth/verify` 并删除 `/api/auth` 与 JWT 依赖、`/internal/users/ensure` 落地；12 个测试通过）
关联：`2026-10-02-gateway-auth-design.md`、`2027-01-02-micro-rehearse-backend-design.md`、`2027-01-02-micro-admin-backend-design.md`

> **2027-01-02 后续迁移更新**：`/internal/users/ensure` 已从 `moyan-backend`
> 迁到 `micro-inkspeak-backend`（内部 HTTP `:4330`），`AUTH_MOYAN_INTERNAL_URL`
> 默认改为 `http://micro-inkspeak-backend:4330`；数据库仍沿用保留的 `moyan` 库。
>
> **2027-01-03 安全收敛**：`/internal/auth/verify` 拆到独立内部监听
> `AUTH_INTERNAL_HTTP_ADDR`（默认 `0.0.0.0:4331`）；公开监听 `AUTH_HTTP_ADDR`
> （默认 `0.0.0.0:4326`）只保留 `/api/auth/*` 与 `/health`，`AUTH_SERVICE_URL`
> 默认改为 `http://micro-auth-backend:4331`。

## 1. 目标与范围

### 1.1 迁移前现状

- 登录与 JWT 签发在 `moyan-backend`：`/api/auth/*`（Google、Kimi Device Flow、Telegram Mini App），HS256，claims 为 `{sub, email, name, status, exp, iat}`。
- 用户 JWT 校验散落在各业务服务：`moyan-backend` 的 `jwt_middleware`、`rehearse-backend`（Go）和未来的 `micro-rehearse-backend` 都各自读取 `AUTH_JWT_SECRET` 验签。
- `micro-gateway` 只做管理端静态令牌鉴权（`X-Admin-Token`），尚未接用户 JWT。
- `auth.0x81.uk` 目前指向 `moyan-backend`。

### 1.2 要做

- 新建 `micro-auth-backend`（Rust + rust-micro，proto-first），作为**用户认证与 JWT 的唯一归属**。
- 由它接管登录/OAuth、JWT 签发、JWT 校验、`/api/auth/*` 对外接口与 `users` 表的账号开通。
- 鉴权收口到 **网关 + `micro-auth-backend`**：RPC 用户侧由网关调用 auth 服务校验用户 JWT、统一返回 401/503 并注入 `X-User-*`；不经网关的直连 HTTP 层（`moyan-backend` 的受保护 `/api/*`、`micro-rehearse-backend` 旧 REST 兼容层）调用 auth 的内部 HTTP `/internal/auth/verify`。
- 业务服务**不持有 `AUTH_JWT_SECRET`、不本地验签**；rust-micro RPC handler 只信任网关注入的身份头（内部调用直接带身份上下文）。
- 保持现有 token 兼容：迁移期继续使用 HS256 与现有 `AUTH_JWT_SECRET` 值，claims 不变，已发出的 token 不失效。

### 1.3 明确不做

- 不改 `users` 表结构，不引入新数据库；`micro-auth-backend` 连接 `moyan` 库。
- 不做管理端鉴权迁移：管理端仍由网关校验 `X-Admin-Token`，不走用户 JWT。
- 不做 Cookie / Session；继续 Bearer token。
- 不新增 OAuth provider，不改现有登录流程的对外路径与响应形状。
- 不把 JWT 签发/验签逻辑放回网关：网关只调用 auth 服务做校验，不读取 `AUTH_JWT_SECRET`。
- rust-micro 业务服务的 RPC handler 不重复实现鉴权中间件，只读取网关注入的身份头（缺失 `X-User-Id` 视为内部错误 500）；不经网关的直连 HTTP 层（`moyan-backend` 的 `/api/*`、`micro-rehearse-backend` 的旧 REST 兼容层）改为调用本服务的 `/internal/auth/verify`。
- 本期不切 RS256 / JWKS；先把 HS256 的签发与校验收口到独立服务，后续可无感升级。

## 2. 总体架构

```text
浏览器 / App / Mini App
   │  /api/auth/*（登录、me、stats）
   ▼
website-rs / 各产品 Caddy
   │  auth.0x81.uk → micro-auth-backend:4326
   ▼
micro-auth-backend（Rust + rust-micro）
   ├─► Postgres 实例 moyan-postgres / database `moyan`（users；stats 只读 user_cards/user_decks/review_logs*）
   ├─► POST {AUTH_MOYAN_INTERNAL_URL}/internal/users/ensure（登录后初始化系统词库）
   └─► 内部 HTTP :4326（登录 REST、/internal/auth/verify、/health）

业务 RPC 请求（如 micro-rehearse-backend）
   │  POST /api/v1 + Authorization: Bearer <JWT>
   ▼
micro-gateway :8080
   │  调 micro-auth-backend AuthService.VerifyToken
   │  失败 → 统一 401/503
   │  成功 → 剥离客户端伪造的 X-User-*，注入 X-User-Id / X-User-Status 等
   ▼
rust-micro 业务后端（内部服务，不再校验 token，只读身份头）

直连 HTTP 请求（moyan-backend /api/*、micro-rehearse-backend 旧 /api/rehearse/*）
   │  Authorization: Bearer <JWT>
   ▼
业务后端自调用 POST micro-auth-backend:4326/internal/auth/verify
   │  校验失败返回自己的 401 JSON；auth 不可达返回 503
   ▼
业务处理
```

`micro-auth-backend` 同时提供两种入口：

- **内部 HTTP `:4326`**：承载浏览器跳转/OAuth 回调/Device Flow 等 REST 接口，以及给非 rust-micro 调用方（`moyan-backend` 的受保护 `/api/*`、`micro-rehearse-backend` 旧 REST/multipart 兼容层）使用的 `/internal/auth/verify`。
- **rust-micro RPC**：给 `micro-gateway` 调用 `AuthService.VerifyToken`；服务名 `micro-auth-backend`。

网关公网入口为 `api.0x81.uk`（经 `website-rs` 反代到 `micro-gateway:8080`；`agent.0x81.uk` 保留为 Agent API 专用别名）。`auth.0x81.uk` 仍直连 `micro-auth-backend:4326`，不经过网关。

## 3. 职责边界

### 3.1 `micro-auth-backend`

- Google OAuth（callback / mobile）、Kimi Device Flow、Telegram Mini App 登录。Kimi 保留旧实现语义：access token 从不透传客户端；userinfo 拒绝 ES256 token 时回退 `refresh_token` 复核（校验 `iss=kimi-auth`、`type=access`），兜底路径不覆盖已有账号资料，userinfo 恢复后仍按新资料 upsert；旧 `POST /api/auth/kimi` 固定返回 410。
- `users` 表的账号查找/创建、`last_login_at` 更新、账号 `status` 读取。
- JWT 签发与校验（HS256，`AUTH_JWT_SECRET` 只存在于本服务）。
- `/api/auth/*` 对外 REST：路径与现有响应形状保持不变（`{success, data}`、snake_case）。
- `AuthService.VerifyToken` RPC（供网关调用）与 `POST /internal/auth/verify` 内部校验接口（供直连 HTTP 层调用）。
- `/health`。

### 3.2 业务服务（`moyan-backend`、`micro-rehearse-backend` 等）

- **rust-micro RPC 服务**（`micro-rehearse-backend` 的 RPC handler）：作为内部服务不做用户鉴权，不解析 `Authorization`、不验签、不调用 auth；从网关注入的内部头读取身份：`X-User-Id`（JWT `sub`）、`X-User-Status`、`X-User-Email`、`X-User-Name`；请求体不传 `user_id`。不持有 `AUTH_JWT_SECRET`，不引入 `jsonwebtoken`。
- **`moyan-backend`（Axum REST）**：不经过 micro-gateway，受保护 `/api/*` 路由通过 `AUTH_SERVICE_URL` 调 auth 的 `POST /internal/auth/verify` 校验 Bearer JWT，拿到 `{userId, email, name, status}` 后写入 request extensions；已删除 `/api/auth/*` 与 `/api/admin/*`、`JWT_SECRET` 和 `jsonwebtoken` 依赖。仅本地开发可设 `ALLOW_LEGACY_TOKEN_AUTH=1`：auth 返回 401（非 inactive）时把 Bearer 值按哈希自动建号；生产关闭。
- **`micro-rehearse-backend` 的直连 HTTP 兼容层**（旧 REST、multipart、片段视频/海报）：同样不走网关，调用 auth 的 `/internal/auth/verify`；校验失败返回 `{success:false,error:{code:401,message}}`，auth 不可达返回 503；不信任外部传入的 `X-User-*`。
- 内部服务间调用直接传递身份上下文，不做 token 校验；依赖内部网络隔离（生产不发布宿主端口）。

### 3.3 `micro-gateway`

- 网关默认拒绝未配置策略的服务（403）：目标服务必须列入 `GATEWAY_AUTH_SERVICES`、`GATEWAY_USER_AUTH_SERVICES` 或 `GATEWAY_PUBLIC_SERVICES` 之一；`micro-auth-backend` 自身不列入，不能经 `api.0x81.uk` 访问内部 RPC。
- 管理端服务（`GATEWAY_AUTH_SERVICES`）继续做 `X-Admin-Token` 静态令牌校验。
- 用户侧服务（`GATEWAY_USER_AUTH_SERVICES`）要求 `Authorization: Bearer <JWT>`，调用 `micro-auth-backend` 的 `AuthService.VerifyToken` 校验；失败统一返回 HTTP 401/503 + `Micro-Error`。
- 校验通过后剥离客户端传入的 `X-User-*` 伪造头，再注入 `X-User-Id` / `X-User-Status` / `X-User-Email` / `X-User-Name`；不读取 `AUTH_JWT_SECRET`、不本地验签。
- 透传 `Accept-Language`；用户鉴权通过后从 `Context` metadata 中移除 `Authorization` 与客户端伪造的 `X-User-*`，不把用户 token 转发给后端；鉴权名单优先于 `GATEWAY_PUBLIC_SERVICES`，显式公开服务按原样透传。

### 3.4 登录后的学习域初始化

`moyan-backend` 登录时原本会调用 `SystemDecksService.ensure_available(user_id)` 初始化系统词库。该逻辑属于墨言学习域，不复制到 auth 服务，已按如下方式落地：

- `micro-auth-backend` 创建/查到用户并更新 `last_login_at` 后，调用 `POST {AUTH_MOYAN_INTERNAL_URL}/internal/users/ensure`（JSON `{"user_id":"..."}`，带 `Authorization: Bearer {AUTH_MOYAN_INTERNAL_TOKEN}`），再签发 JWT。compose 默认 `AUTH_MOYAN_INTERNAL_URL=http://moyan-backend:4323`，`AUTH_MOYAN_INTERNAL_TOKEN` 默认复用 `AUTH_ADMIN_TOKEN`。
- `moyan-backend` 的 `/internal/users/ensure` 由 `MOYAN_INTERNAL_TOKEN`（compose 同样复用 `AUTH_ADMIN_TOKEN`）保护：未配置 token 返回 503、缺失/错误返回 401（常量时间比较）；成功后执行 `SystemDecksService.ensure_available(user_id)`（种系统词库、写 `users.system_decks_initialized_at` 并 touch `last_login_at`）。
- 初始化失败则登录失败，不签发 token；未配置 `AUTH_MOYAN_INTERNAL_URL` 时跳过该调用（测试/独立运行用），compose 始终配置。

## 4. 协议与接口

### 4.1 目录

```text
micro-auth-backend/
├── build.rs
├── proto/
│   ├── common/v1/result.proto
│   └── auth/v1/auth.proto          # AuthService
├── src/
│   ├── main.rs / lib.rs / server.rs / config.rs / service.rs
│   ├── handler.rs                  # AuthService RPC
│   ├── http.rs                     # /api/auth/*、/internal/auth/verify、/health
│   ├── domain/{claims,errors,models,telegram}.rs
│   ├── repository.rs               # sqlx Postgres + MemoryAuthRepository（测试）
│   └── service.rs                  # AuthDomain（登录编排、内部 ensure）
└── tests/auth.rs
```

依赖对齐 `agent-api` / `micro-admin-backend`：`rust-micro`（git main，features `grpc`、`mdns`）、`micro-build`（git main）、`prost 0.14`、`sqlx`（Postgres）、`reqwest`、`jsonwebtoken`、`axum`（内部 HTTP 监听）、`hmac` / `sha2` / `hex`（Telegram initData 校验）。

### 4.2 RPC

```proto
service AuthService {
  rpc VerifyToken(VerifyTokenRequest) returns (VerifyTokenResponse);
  rpc Health(HealthRequest) returns (HealthResponse);
}

message VerifyTokenRequest {
  string token = 1;
}

message VerifyTokenResponse {
  string user_id = 1;
  string email = 2;
  string name = 3;
  string status = 4;
  int64 expires_at = 5;
  int64 issued_at = 6;
  common.v1.Result result = 100;
}

message HealthResponse {
  string status = 1;
  string service = 2;
  string version = 3;
  common.v1.Result result = 100;
}
```

- 校验通过返回 claims 的可公开字段；不返回 token 本身。
- 缺失/签名错误/过期/`status != "active"` 返回 `rust_micro::Error` 401（`invalid or expired token` / `account is inactive`）；正常响应 `result` 为空。
- auth 服务不可达属于传输错误，网关映射为 503，不降级放行。
- `VerifyToken` 每次实时校验，不做跨请求缓存；账号被禁用后下一次请求即失效。
- 唯一 RPC 调用方是 `micro-gateway`；业务服务不直接调用 RPC。`Health` 返回 `{status:"ok",service,version}`。

### 4.3 内部 HTTP 校验接口

`POST /internal/auth/verify`，仅监听内网，不经网关/Caddy 暴露：

```json
// 请求
{ "token": "<JWT>" }

// 200
{ "userId": "...", "email": "...", "name": "...", "status": "active", "expiresAt": 123, "issuedAt": 123 }
```

- 校验失败返回 HTTP 401，body 为 `{ "success": false, "error": { "code": 401, "message": "Invalid or expired token" | "Account is inactive" } }`；认证服务本身不可达由调用方映射为 503（本接口不做 DB 访问）。
- 调用方：`moyan-backend` 的所有受保护 `/api/*` 路由（`AUTH_SERVICE_URL`），以及 `micro-rehearse-backend` 的旧 REST 兼容层（含 multipart/视频/海报）；网关走 RPC，业务 RPC handler 不走此接口。
- 日志不打印 token 与完整 claims。

### 4.4 对外登录 REST

`/api/auth/*` 保持现有路径与 JSON 形状，客户端无感：

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/api/auth/google/callback` | Google OAuth 回调 |
| `POST` | `/api/auth/google/mobile` | Google 移动端登录 |
| `POST` | `/api/auth/kimi/device` | Kimi Device Flow 发起 |
| `POST` | `/api/auth/kimi/token` | Kimi Device Flow 轮询换 token |
| `POST` | `/api/auth/kimi` | 已废弃，固定返回 410 `{success:false,error}` |
| `POST` | `/api/auth/telegram` | Telegram Mini App initData 登录 |
| `GET` | `/api/auth/me` | 当前用户信息（JWT） |
| `GET` | `/api/auth/stats` | 当前用户统计（JWT，读 `moyan` 库） |

响应形状保持旧契约：成功 `{success:true,data}`，错误 `{success:false,error:{code,message}}`；`me` 的 `data` 字段为 `id/email/name/avatar/provider/created_at/last_sync_at`，`stats` 为 `{cards_count,decks_count,reviews_count}`；`GET /health` 返回 `{status:"ok"}`。

## 5. 数据与 JWT

### 5.1 数据库

- `micro-auth-backend` 连接 `moyan-postgres` 的 `moyan` 库（`AUTH_DATABASE_URL`）：读写 `users` 表（登录 upsert、`last_login_at`、`/me`、`status` 校验）；`/api/auth/stats` 只读 `user_cards`、`user_decks`、`review_logs`、`review_logs_v2` 聚合计数；不执行 DDL。
- 账号字段 `provider`、`provider_id`、`email`、`name`、`avatar`、`last_login_at` 由 auth 服务写入；`status`、`role` 仍可由 `micro-admin-backend` 修改；`moyan-backend` 继续读取用户资料、更新同步相关字段，并在内部 ensure 中写 `system_decks_initialized_at` / `last_login_at`。
- 表结构不变，不新增迁移；`users` 表仍由 `moyan-backend` 的迁移管理。

### 5.2 JWT

- 算法 HS256，密钥 `AUTH_JWT_SECRET`；迁移期沿用现有值，**不重新生成**，避免已登录用户全部掉线。
- claims 不变：`sub`、`email`、`name`、`status`、`exp`、`iat`；有效期仍为 30 天。
- 只有 `micro-auth-backend` 读取 `AUTH_JWT_SECRET`；`moyan-backend`、`micro-rehearse-backend`、`micro-gateway` 均移除该配置。
- `ALLOW_LEGACY_TOKEN_AUTH` 这类非 JWT 兜底不迁入 auth 服务，仍只存在于 `moyan-backend` 的本地开发路径（默认关闭；仅 `dev-run.sh` 或根 `.env` 显式开启时会接受 auth 返回 401 的 Bearer 值并按哈希建号），生产 compose 不注入该变量。

## 6. 错误与 401 语义

- 用户侧 RPC 鉴权失败由网关统一返回 HTTP 401/503 + `Micro-Error`（`detail` 按 `Accept-Language` 本地化，默认英文）；RPC 业务服务不再自行返回鉴权 401。网关默认拒绝未列名服务（403）；服务列入 `GATEWAY_USER_AUTH_SERVICES` 才要求用户 JWT，列入 `GATEWAY_PUBLIC_SERVICES` 才允许匿名访问，鉴权名单优先。
- `moyan-backend` 与 `micro-rehearse-backend` 的直连 HTTP 层保留各产品自己的 401 JSON（`{success:false,error:{code:401,message}}` / 旧 REST 形状），但 token 校验统一调用 auth 的 `/internal/auth/verify`；auth 不可达时返回 503，不 fail open。
- 业务 RPC 缺少网关注入的 `X-User-Id` 时按内部错误（HTTP 500 / `rust_micro::Error` internal）处理，不当作“匿名用户”放行；`micro-rehearse-backend` 的 `WhoAmI` 等只返回网关注入的身份字段。
- 客户端语义不变：收到 401 清 token 并跳登录。
- 登录接口的业务错误仍由 auth 服务按现有 `{success:false, error}` 形状返回（不套 `common.v1.Result`），客户端契约不变；后续如需统一另行设计。

## 7. 配置与部署

| 变量 | 服务 | 说明 |
| --- | --- | --- |
| `AUTH_SERVICE_NAME` / `AUTH_SERVICE_VERSION` | `micro-auth-backend` | 注册服务名/版本，默认 `micro-auth-backend` / `1.0.0` |
| `AUTH_DATABASE_URL` | `micro-auth-backend` | 必填；指向 `moyan` 库（compose 默认 `postgres://moyan:...@moyan-postgres:5432/moyan`） |
| `AUTH_JWT_SECRET` | `micro-auth-backend` | 必填；沿用现有 HS256 密钥，仅本服务持有 |
| `AUTH_HTTP_ADDR` | `micro-auth-backend` | 内部 HTTP 监听，默认 `0.0.0.0:4326` |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` / `GOOGLE_REDIRECT_URL` | `micro-auth-backend` | Google OAuth（dev 默认回调 `http://localhost:4329/api/auth/google/callback`，prod 默认 `https://auth.0x81.uk/api/auth/google/callback`） |
| `GOOGLE_MOBILE_CLIENT_ID` / `GOOGLE_MOBILE_CLIENT_SECRET` / `GOOGLE_MOBILE_REDIRECT_URL` | `micro-auth-backend` | Google 移动端 OAuth |
| `AUTH_GOOGLE_TOKEN_URL` / `AUTH_GOOGLE_USERINFO_URL` | `micro-auth-backend` | 可覆盖 Google token/userinfo 端点（测试桩用，默认官方地址） |
| `AUTH_KIMI_BASE_URL`（兼容 `MOYAN_KIMI_BASE_URL`） | `micro-auth-backend` | Kimi Device Flow 基址，默认 `https://auth.kimi.com` |
| `TELEGRAM_BOT_TOKEN` | `micro-auth-backend` | Telegram Mini App 登录；未配置时 `/api/auth/telegram` 返回 503 |
| `AUTH_MOYAN_INTERNAL_URL` | `micro-auth-backend` | 登录后初始化系统词库的地址；compose 默认 `http://moyan-backend:4323`，置空跳过 ensure |
| `AUTH_MOYAN_INTERNAL_TOKEN` | `micro-auth-backend` | 调用 `/internal/users/ensure` 的 Bearer token；compose 默认复用 `AUTH_ADMIN_TOKEN` |
| `MICRO_REGISTRY` / `MICRO_TRANSPORT` / `MICRO_SERVER_ADDRESS` | `micro-auth-backend` | 默认 `mdns` / `grpc`；compose 设 `MICRO_SERVER_ADDRESS=0.0.0.0:0` |
| `AUTH_SERVICE_URL` | `moyan-backend`、`micro-rehearse-backend` HTTP 兼容层 | `http://micro-auth-backend:4326`；用于调用 `/internal/auth/verify`（网关走 registry，不读该变量） |
| `MOYAN_INTERNAL_TOKEN` | `moyan-backend` | `/internal/users/ensure` 的共享令牌；compose 复用 `AUTH_ADMIN_TOKEN` |
| `GATEWAY_USER_AUTH_SERVICES` | `micro-gateway` | 需要用户 JWT 校验的服务列表；代码默认空，compose 默认 `micro-rehearse-backend,micro-inkspeak-backend,agent-api` |
| `GATEWAY_PUBLIC_SERVICES` | `micro-gateway` | 显式允许匿名访问的服务列表；默认空，未列名服务返回 403 |
| `GATEWAY_USER_AUTH_SERVICE` | `micro-gateway` | 校验服务名，默认 `micro-auth-backend` |
| `PROXY_UPSTREAM_AUTH` | `website-rs` / compose | `micro-auth-backend`（`auth.0x81.uk` 映射到 4326） |
| `VITE_AUTH_URL` | `moyan-web` 本地开发 | 如 `http://127.0.0.1:4329`；生产同源留空，由 Caddy `/api/auth/*` 分流 |

- compose 新增 `micro-auth-backend`：容器内监听 `4326`；本地 dev 映射 `4329:4326`，生产不发布宿主端口。`website-rs` 的 `PROXY_UPSTREAM_AUTH` 已切到 `micro-auth-backend`。
- `moyan-web`、`rehearse-web` 的 Caddy 都把 `/api/auth/*` 反代到 `micro-auth-backend:4326`；`rehearse-app` 未配置 `AUTH_URL` 时本地回落 `http://<host>:4329`。
- `moyan-backend` 已删除 `/api/auth/*`、`/api/admin/*`、`JWT_SECRET` / `AUTH_JWT_SECRET` 与 `jsonwebtoken` 依赖，改为 `AUTH_SERVICE_URL` + `MOYAN_INTERNAL_TOKEN`；`micro-rehearse-backend` 不持有 `AUTH_JWT_SECRET`。
- 网关只新增用户鉴权服务列表与身份头配置，不读取 `AUTH_JWT_SECRET`；`micro-gateway` 默认 `GATEWAY_USER_AUTH_SERVICES` 为空，compose 设为 `micro-rehearse-backend,micro-inkspeak-backend,agent-api`，并默认拒绝未列名服务。

## 8. 实施阶段

以下阶段均已在 2027-01-02 落地：

1. ✅ **服务骨架与契约**：`micro-auth-backend` proto（`AuthService.VerifyToken` / `Health`）、`build.rs`、config、`moyan` 库连接、claims/JWT 模块、内部 HTTP 监听。
2. ✅ **迁移登录接口**：Google / Kimi / Telegram / me / stats 与 `users` 仓储逻辑已迁到 `micro-auth-backend`；路径与响应形状保持；测试覆盖 Telegram/Google/Kimi device flow、RPC VerifyToken、内部 verify、登录→ensure 调用。
3. ✅ **切换登录入口**：`website-rs` 的 `PROXY_UPSTREAM_AUTH`、`moyan-web`/`rehearse-web` Caddy、`moyan-web`/`rehearse-app` 的 auth base 已切到 `micro-auth-backend`；token 与 `AUTH_JWT_SECRET` 兼容。
4. ✅ **收口校验**：`VerifyToken` RPC 与 `/internal/auth/verify` 已上线；`micro-gateway` 对 `GATEWAY_USER_AUTH_SERVICES` 调用 auth 校验并注入身份头；业务 RPC handler 读取身份头、不做 token 校验；`moyan-backend` 已改调 `/internal/auth/verify`（未保留本地验签）。
5. ✅ **清理**：已删除 `moyan-backend` 的 `/api/auth` 路由、旧 `/api/admin` 路由、JWT 密钥配置与 `jsonwebtoken` 依赖；其他服务已清理 `AUTH_JWT_SECRET`；`/internal/users/ensure` 已实现并接入 compose；更新 compose、README、ARCHITECTURE、DEPLOY 与 QA 记录。

回滚：当前源码已删除 `moyan-backend` 旧登录实现与旧 `/api/auth` 路由；回滚需要恢复迁移前的 `moyan-backend` 镜像并恢复 `PROXY_UPSTREAM_AUTH`/Caddy `/api/auth/*` 指向它。token 格式与 `AUTH_JWT_SECRET` 未变，密钥保持不变时回滚不需要重新登录。

## 9. 遗留约束与运维风险

- **每次请求一次校验调用**：网关不缓存时增加一次内网 RPC 开销；`moyan-backend` 与职演 HTTP 兼容层也按请求调用 `/internal/auth/verify`。v1 接受，先保证禁用立即生效；若压测显示瓶颈，再评估 5–10 秒短 TTL 缓存并明确禁用延迟。
- **auth 服务成为强依赖**：auth 不可达时网关返回 503 而不是放行；需要 healthcheck、重启策略与告警。
- **身份头信任边界**：rust-micro 业务服务信任 `X-User-*` 的前提是只能经网关访问、且网关剥离客户端伪造头；生产不发布内部 RPC 端口。`moyan-backend` 与职演 HTTP 兼容层不信任外部 `X-User-*`，统一走 auth 校验。
- **直连 HTTP 端点例外**：`micro-rehearse-backend` 的旧 REST、multipart、二进制端点仍由 Caddy 直连 `:4324`，当前兼容阶段必须调用 auth 校验；不能直接信任外部传入的 `X-User-*`。
- **登录入口切换**：`auth.0x81.uk` 与各产品 Caddy 的 `/api/auth/*` 已同步切到 `micro-auth-backend`；验收打 `/api/auth/me` 断言 401 而不是 404。
- **系统词库初始化**：`moyan-backend` 的 `POST /internal/users/ensure` 已用共享 Bearer token 保护（compose 复用 `AUTH_ADMIN_TOKEN`），仅内网调用、不经网关/Caddy 暴露；若 token 未配置则 503 fail closed。
- **`/api/auth/stats` 归属**：为保持路径兼容放在 auth 服务，直接读 `moyan` 库的 `user_cards`/`user_decks`/`review_logs*`；如果统计查询继续膨胀，再迁回 `moyan-backend` 并改路径。
- **密钥与 token 兼容**：`AUTH_JWT_SECRET` 必须原样保留；换值会让所有已发出的 token 立即失效。
- **本地开发 legacy 兜底**：`moyan-backend` 的 `ALLOW_LEGACY_TOKEN_AUTH` 仍存在（默认关闭，仅 dev-run.sh/本地 `.env` 可开），不是 auth 分支；生产 compose 不注入。
- **后续升级 RS256**：可改为 auth 服务签发 RS256、业务服务通过 JWKS 本地验签；本期不做，避免迁移范围扩大。
