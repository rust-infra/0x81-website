# micro-rehearse-backend 迁移设计

日期：2027-01-02
状态：已实现并完成收尾（2027-01-02；RPC + 内部 HTTP 兼容层、`rehearse-app` 切换、管理端职演设置由 `micro-admin-backend` 直写 `rehearse_settings`、Go `rehearse-backend` 退役；12 个测试通过）
关联：`2026-10-02-rehearse-design.md`、`2027-01-02-micro-admin-backend-design.md`、`2027-01-02-micro-auth-backend-design.md`

## 1. 目标与范围

### 1.1 迁移前现状

- `rehearse-backend`：Go + gin，监听 `:4324`，用户侧接口 `/api/rehearse/*`（JWT）、管理端 `/api/admin/settings/rehearse`（`X-Admin-Token`）、`/health`。
- 数据库三张表：`rehearse_usage`、`rehearse_settings`、`rehearse_user_settings`，另有 `rehearse_podcast_translations`；迁移前默认 SQLite，生产可指向外部 Postgres（Supabase pooler）。
- 客户端：`rehearse-app`（Expo 原生 + Telegram Mini App）与 `rehearse-web`（Expo Web，Caddy 反代 `/api` 到 `:4324`）；登录走 `/api/auth/*`（迁移后由 `micro-auth-backend` 提供）。
- `micro-rehearse-backend/` 迁移前只有 `micro new` 生成的 Hello 脚手架。

### 1.2 要做

- 用 Rust + rust-micro 重写 `rehearse-backend`，服务名 `micro-rehearse-backend`。
- 协议用 proto 定义（`micro-build` 生成），对外经 `micro-gateway` 的 `POST /api/v1` 调用。
- 数据库统一到 `moyan-postgres` 实例上的独立 `rehearse` 库（库名隔离，见 admin 设计稿 §5.6），表结构不变。
- 管理端 `/api/admin/settings/rehearse` 不再由职演服务提供：`micro-admin-backend` 直接读写 `rehearse` 库的 `rehearse_settings`；Go `rehearse-backend` 已退役，不再部署。
- 用户 JWT 由网关 + `micro-auth-backend` 统一校验；`micro-rehearse-backend` 作为内部服务不做 token 校验，只读取网关注入的身份头（`X-User-Id` / `X-User-Status` 等）。
- 保持现有业务语义：配额、护栏、LLM 提示词、材料解析、播客字幕/数字人片段。

### 1.3 明确不做

- 不改登录/发 token（由 `micro-auth-backend` 负责，见配套设计稿）。
- 不在业务服务内做 JWT 验签，也不保留 `AUTH_JWT_SECRET`；网关只调用 auth 服务校验，不本地验签。
- 不改表结构；现有职演数据只做一次迁入。
- 不把职演管理端接口放进 `micro-rehearse-backend`（归 `micro-admin-backend`）。
- 不新增功能；Go 版已有的护栏、校验顺序、错误语义按原样移植。
- 不做服务端流式（当前所有业务接口都是 unary；播客片段轮询保持现状）。
- 课程播客（字幕缓存与数字人片段）后续归属 `micro-inkspeak-backend`，不再由本服务承接；本服务现有播客代码与 `rehearse_podcast_translations` 在后续清理中下线。

## 2. 总体架构

```text
rehearse-app（原生 / Telegram Mini App）
rehearse-web（Expo Web，Caddy）
   │  POST /api/v1
   │  Micro-Service: micro-rehearse-backend
   │  Micro-Method: <Service>.<Method>
   │  Authorization: Bearer <JWT>
   ▼
micro-gateway :8080
   │  调 micro-auth-backend VerifyToken（失败统一 401/503）
   │  注入 X-User-Id / X-User-Status，剥离伪造头
   │  rust-micro gRPC transport
   ▼
micro-rehearse-backend（生产内部无宿主端口；dev compose 映射 4324）
   ├─► Postgres 实例 moyan-postgres / database `rehearse`
   ├─► LLM provider（rehearse_settings.llm + REHEARSE_LLM_* 兜底）
   ├─► 数字人服务（DIGITAL_HUMAN_URL）
   └─► 内部 HTTP 监听 :4324（兼容旧 REST、multipart 上传、片段视频/海报、/health）
```

`micro-gateway` 把 `micro-rehearse-backend` 加入 `GATEWAY_USER_AUTH_SERVICES`：网关调用 `micro-auth-backend` 校验用户 JWT，失败统一返回 401/503，成功后注入 `X-User-*` 身份头。`micro-rehearse-backend` 的 RPC handler 不再校验 token，只信任网关/内网传入的身份头。

直连 HTTP 层（旧 REST 兼容、`material/text` multipart、片段视频/海报）不经网关，改由 `AUTH_SERVICE_URL` 调 `micro-auth-backend` 的 `POST /internal/auth/verify` 校验 JWT；`Authorization` 不信任、不解析外部 `X-User-*`。

公网统一 API 入口为 `api.0x81.uk`：Cloudflare → `website-rs` → `micro-gateway:8080`（`agent.0x81.uk` 保留为 Agent API 专用别名）；`rehearse.0x81.uk` 的 Web/Mini App 同源 `/api/v1` 继续经 `rehearse-web` Caddy 转发到同一网关。

## 3. 协议设计（proto-first）

### 3.1 目录

```text
micro-rehearse-backend/
├── build.rs
├── proto/
│   ├── common/v1/result.proto
│   └── rehearse/v1/
│       ├── coach.proto          # CoachService
│       ├── scenario.proto       # ScenarioService
│       ├── material.proto       # MaterialService
│       ├── user_settings.proto  # UserSettingsService
│       ├── podcast.proto        # PodcastService
│       ├── health.proto         # HealthService
│       └── model.proto          # 共享 wire 模型
├── migrations/                  # 0001_init.sql / 0002_user_settings.sql / 0003_podcast_translations.sql
├── scenarios_data/              # 14 个预置场景 JSON
└── src/
    ├── main.rs / lib.rs / config.rs / server.rs / app.rs / convert.rs
    ├── handler.rs               # 各 proto service handler（注册见 server.rs）
    ├── http.rs                  # 兼容旧 REST + multipart/二进制端点 + /health
    ├── llm.rs / scenarios.rs    # LLM 客户端、场景目录
    ├── repository.rs            # Store trait、PostgresStore（启动时 sqlx migrate）、MemoryStore
    └── domain/                  # errors、i18n、guards、quota、settings、material、podcast、digital_human 等
└── tests/{rehearse,http,material_digital,postgres}.rs
```

依赖对齐 `agent-api` / `micro-admin-backend`：`rust-micro`（git main，features `grpc`、`mdns`）、`micro-build`（git main）、`prost 0.14`、`sqlx`（Postgres/tls-rustls-ring/chrono/uuid/json/migrate）、`reqwest`（json/rustls-tls/stream）、`axum`（含 multipart，内部 HTTP 监听）。不引入 `jsonwebtoken`；RPC 只读身份头，直连 HTTP 端点调用 auth 服务内部 HTTP 接口。

### 3.2 服务拆分

| Service | RPC |
| --- | --- |
| `CoachService` | `WhoAmI`、`GetQuota`、`Turn`、`Summary`、`Translate`、`DraftScenario` |
| `ScenarioService` | `ListScenarios` |
| `MaterialService` | `Profile` |
| `UserSettingsService` | `GetSettings`、`UpdateSettings` |
| `PodcastService` | `GetTranslations`、`GenerateTranslations`、`CreateClip`、`GetClip` |
| `HealthService` | `Health` |

### 3.3 错误与语言

- 复用 `common.v1.Result`（字段号 `100`），业务错误走 `Result`。`ErrorCode` 枚举：`40000` BadRequest、`40100` Unauthorized（仅 HTTP 兼容层鉴权错误使用）、`40400` NotFound、`40900` Conflict、`42200` InvalidInput、`42900` TooManyRequests（配额超限/限流）、`50000` Internal、`50301` Unavailable。内部错误 `message` 固定为本地化文案，detail 只写日志。
- **用户鉴权失败**由网关统一返回 HTTP 401/503 + `Micro-Error`，不进入本服务；本服务只处理业务错误，不返回鉴权 401。RPC 缺少 `X-User-Id` 按内部错误（500）处理，不放行匿名身份。
- `Accept-Language` 决定 `Result.message` 与 HTTP 错误 `error.message` 语言（`zh`/`zh-*` → 中文，`en`/`en-*` → 英文，按请求头顺序取第一个支持语言，默认 en），与 admin 同一套 `Locale` / 消息目录实现；`errCode` 语言无关。HTTP 兼容层错误仍为 `{success:false,error:{code,message,...fields}}`。
- 请求/响应字段沿用 `rehearse-backend/internal/model/*.go` 的语义，但按 proto3 JSON 输出 **camelCase**（如 `reply_translation` → `replyTranslation`、`opening_line` → `openingLine`）；这是客户端需要同步修改的破坏性变更。

### 3.4 字段约定

- 用户身份从网关注入的 `X-User-Id`（JWT `sub`）取，不放请求体；RPC 请求不传 `user_id`。
- 局部更新用 `optional`（如用户设置文档、播客翻译请求）。
- 长文本/历史轮次沿用 Go 版的字符数上限与护栏（`history`、`user_text` 等），在 Rust 领域层原样实现。
- 枚举值（category / language / mode / role / source / material kind）在 proto 中用 string 或 enum 固化，非法值返回 `40000`/`42200`，与 Go 版错误语义对齐。

## 4. 旧接口 → 新 RPC

| 旧接口（`rehearse-backend`） | 新接口 |
| --- | --- |
| `GET /api/rehearse/whoami` | `CoachService.WhoAmI` |
| `GET /api/rehearse/scenarios?language=` | `ScenarioService.ListScenarios` |
| `GET /api/rehearse/quota` | `CoachService.GetQuota` |
| `POST /api/rehearse/turn` | `CoachService.Turn` |
| `POST /api/rehearse/summary` | `CoachService.Summary` |
| `POST /api/rehearse/interpret/translate` | `CoachService.Translate` |
| `POST /api/rehearse/scenario/draft` | `CoachService.DraftScenario` |
| `POST /api/rehearse/material/profile` | `MaterialService.Profile` |
| `POST /api/rehearse/material/text`（multipart，10 MiB） | HTTP `POST /api/rehearse/material/text`（保留 multipart，不走 JSON RPC） |
| `GET /api/rehearse/settings` | `UserSettingsService.GetSettings` |
| `PUT /api/rehearse/settings` | `UserSettingsService.UpdateSettings` |
| `POST /api/rehearse/podcast/translations` | `PodcastService.GetTranslations` |
| `POST /api/rehearse/podcast/translations/generate` | `PodcastService.GenerateTranslations` |
| `POST /api/rehearse/podcast/clips` | `PodcastService.CreateClip` |
| `GET /api/rehearse/podcast/clips/{key}` | `PodcastService.GetClip` |
| `GET /api/rehearse/podcast/clips/{key}/video` | HTTP `GET /api/rehearse/podcast/clips/{key}/video`（二进制，代理数字人服务） |
| `GET /api/rehearse/podcast/poster` | HTTP `GET /api/rehearse/podcast/poster`（二进制，代理数字人服务） |
| `GET /health` | `HealthService.Health` + HTTP `GET /health`（compose healthcheck） |
| `GET/PUT /api/admin/settings/rehearse` | 删除；由 `micro-admin-backend` 直接读写 `rehearse` 库的 `rehearse_settings` |

## 5. 关键实现约定

### 5.1 鉴权

- `micro-rehearse-backend` 的 RPC handler 不做用户鉴权：不解析 `Authorization`、不验签、不调用 auth 服务。
- 网关调用 `micro-auth-backend` 校验 JWT 后，剥离客户端传入的 `X-User-*`，再注入 `X-User-Id`（`sub`）、`X-User-Status`、`X-User-Email`、`X-User-Name`；本服务只读取这些头。
- 本服务不持有 `AUTH_JWT_SECRET`，不引入 `jsonwebtoken`；RPC handler 缺少 `X-User-Id` 返回本地化的内部错误（`rust_micro::Error` 500），不放行匿名身份。`WhoAmI` 返回 `sub/email/name/status`。
- 内部服务间调用直接传递身份上下文，不做 token 校验；依赖内部网络隔离，RPC 端口不发布宿主端口。
- **例外**：旧 REST 兼容层、multipart 上传、片段视频/海报等 HTTP 端点由 Caddy 直连 `:4324`，通过 `AUTH_SERVICE_URL` 调 `POST /internal/auth/verify`（JSON `{token}`）校验 JWT：未配 `AUTH_SERVICE_URL`/auth 不可达返回 503，401 或 `status != "active"` 返回 401，成功后把 `userId/email/name/status` 转成 snake_case 身份对象交给同一领域服务；不信任外部传入的 `X-User-*`。等旧端点迁到网关或退役后删除。
- 不校验 `X-Admin-Token`；管理端接口不在本服务。

### 5.2 数据库与迁移

- 连接 `moyan-postgres` 的 `rehearse` 库（`REHEARSE_DATABASE_URL`，兼容回退 `DATABASE_URL`，指向 `.../rehearse`），sqlx Postgres 连接池。
- 迁移 SQL 已搬到 `micro-rehearse-backend/migrations/`：`0001_init.sql`、`0002_user_settings.sql`、`0003_podcast_translations.sql`，表结构不变；`PostgresStore::connect` 启动时执行 `sqlx::migrate!("./migrations")`（没有独立 migrate 命令），`micro-admin-backend` 不执行 DDL。`rehearse` 数据库由 compose 的 `rehearse-db-init` 幂等创建。
- 表：`rehearse_usage`、`rehearse_settings`、`rehearse_user_settings`（按 `user_sub`）、`rehearse_podcast_translations`；`rehearse_settings` 由 `micro-admin-backend` 写（键 `rehearse` / `llm`）、本服务读（配额与 LLM 配置）。
- 本地开发与生产都连 `moyan-postgres` 的 `rehearse` 库（Postgres）；不再使用 SQLite 默认值。

### 5.3 业务逻辑移植

- `scenarios`：预置场景目录与 `Guidance()` 不随客户端响应下发；`ListScenarios` 按 `language` 过滤（缺省 `zh-CN`，非法值返回 `40000`），排序与 Go 版一致。
- `coach`：`Turn` / `Summary` / `Translate` / `DraftScenario` 的提示词、护栏、额度扣减顺序原样移植；`Turn` 消耗 `rehearse_usage`（UTC+8 自然日，默认 100，`0` = 不限量，上限 100000，原子消费）。
- `material`：`Profile` 走 LLM；`material/text` 保留 HTTP multipart：最多取第一份 `docs`，`images` 可多张且优先于 `docs`（有图片时先 OCR 图片，不处理文档），整体 body 上限 10 MiB、单文件也校验 10 MiB，全程内存处理不落盘；PDF/DOCX 解析与视觉模型逻辑移植。
- `user_settings`：`settings` 文档按 JSONB 原样存取；校验 `theme`（`light`/`dark`）、`language`（`zh-CN`/`en`）、`speech.provider`（`webspeech`/`google`/`elevenlabs`/`aliyun`）、`speech.sttProvider`（`system`/`google-cloud`/`gemini`）、`speech.speech_speed`（`0.1..=2.0`），拒绝 `googleKey`/`elevenLabsKey`/`aliyunKey`/`googleCloudServiceAccountJson`/`geminiApiKey` 等凭据键；写入时盖 `updated_at`；无记录返回 `{}`。
- `podcast`：`rehearse_podcast_translations` 读写与 `source_hash` 失效逻辑不变；`GenerateTranslations` 幂等（已缓存直接返回）；`CreateClip` / `GetClip` 代理 `DIGITAL_HUMAN_URL`（`POST /v1/clips`、`GET /v1/clips/{key}`），`ready` 片段的 `url` 规范化为 `/api/rehearse/podcast/clips/{key}/video?v=...`；视频（`/v1/clips/{key}/video`，支持 `Range` → 200/206，`video/mp4`）与海报（`/v1/poster`，`image/jpeg`）走 HTTP 二进制端点；上游超时 15s，`DIGITAL_HUMAN_URL` 未配置返回 503 `DigitalHumanNotConfigured`，上游 404 映射 NotFound。
- `llm`：`rehearse_settings.llm` 为权威，`REHEARSE_LLM_BASE_URL` / `REHEARSE_LLM_API_KEY` / `REHEARSE_LLM_MODEL` 仅对空字段兜底；chat + vision 客户端移植到 Rust（`reqwest`），温度夹取 `0.0..=2.0`，错误映射与 Go 版一致。

### 5.4 内部 HTTP 监听（`:4324`）

`micro-rehearse-backend` 除 rust-micro RPC 外，启动一个内部 axum 监听（`REHEARSE_HTTP_ADDR=0.0.0.0:4324`），承载不适合 JSON RPC 的接口与旧版客户端兼容层：

- `GET /health`（compose healthcheck，返回 `{status, database, dialect:"postgres", database_defaulted:false}`）
- `POST /api/rehearse/material/text`（multipart，`images` 优先、`docs` 取第一份，10 MiB 上限；其余路由全局 body 上限 2 MiB）
- `GET /api/rehearse/podcast/clips/{key}/video`（支持 `Range` 代理）、`GET /api/rehearse/podcast/poster`（二进制代理）
- **旧 REST 兼容适配层**：完整保留 `/api/rehearse/whoami`、`/api/rehearse/scenarios`、`/api/rehearse/quota`、`/api/rehearse/turn`、`/api/rehearse/summary`、`/api/rehearse/interpret/translate`、`/api/rehearse/scenario/draft`、`/api/rehearse/material/profile`、`GET/PUT /api/rehearse/settings`、`POST /api/rehearse/podcast/translations`、`POST /api/rehearse/podcast/translations/generate`、`POST /api/rehearse/podcast/clips`、`GET /api/rehearse/podcast/clips/{key}`，响应保持 snake_case（`{success:true,data}` / `{success:false,error:{code,message,...}}`）。
- 该端口由 Caddy 直连、不经网关，所有业务路由（除 `/health`）都先调用 `micro-auth-backend` `/internal/auth/verify` 校验 Bearer JWT（见 §5.1）；新客户端除 `material/text`、视频/海报外全部走 `/api/v1`，等旧 App 版本退役后移除 REST 适配层。

### 5.5 客户端与部署

- `rehearse-app` 已切换：`rehearse-api.ts` / `rehearse-api-runtime.ts` 通过 `microRequest` 走 `POST /api/v1`（`Micro-Service: micro-rehearse-backend`、`Micro-Method: <Service>.<Method>`、`Authorization: Bearer`、`Accept-Language`），`rehearse-wire.ts` 在边界做 camelCase ↔ snake_case 映射；业务错误按 `result.errCode` 转 `ApiError`（`status = errCode / 100`），401 触发 `onUnauthorized` 清 token。HTTP 仅保留 `POST /api/rehearse/material/text`（multipart 上传）与 `GET /api/rehearse/podcast/poster`（旧版/海报二进制）及 `CreateClip` 返回的 `video` URL。
- 本地端口：`getApiBase()` 指向 `http://<host>:4324`（HTTP 兼容/上传），`getMicroBase()` 指向 `:8080`（网关），`getAuthBase()` 指向 `:4329`（本地映射的 auth）；Web 构建注入 `API_URL=https://rehearse.0x81.uk`、`AUTH_URL=https://rehearse.0x81.uk` 由 Caddy 同源分流（原生构建可把 `AUTH_URL` 指向 `https://auth.0x81.uk`）。
- `rehearse-web`（`rehearse-app/Caddyfile.web`，容器内监听 `:4324`）：`/api/v1` → `micro-gateway:8080`；`/api/rehearse/*` → `micro-rehearse-backend:4324`；`/api/auth/*` → `micro-auth-backend:4326`；`/health` → `micro-rehearse-backend:4324`；其余 `/api/*` 返回 JSON 404。
- `website-rs` 仍把 `rehearse.0x81.uk` 指向 `rehearse-web`（`PROXY_UPSTREAM_HOST_REHEARSE`，端口 4324），不需要改路由。
- compose：`micro-rehearse-backend` 替换 Go `rehearse-backend`（Dockerfile `rust:1.99-bookworm` + cargo-chef）；`REHEARSE_DATABASE_URL` 指向 `moyan-postgres` 的 `rehearse` 库；环境变量：`REHEARSE_LLM_BASE_URL` / `_API_KEY` / `_MODEL`、`DIGITAL_HUMAN_URL`、`REHEARSE_HTTP_ADDR=0.0.0.0:4324`、`AUTH_SERVICE_URL`（HTTP 兼容层校验）、`MICRO_TRANSPORT=grpc`、`MICRO_REGISTRY=mdns`、`MICRO_SERVER_ADDRESS=0.0.0.0:0`；不注入 `AUTH_JWT_SECRET`。网关侧 `GATEWAY_USER_AUTH_SERVICES=micro-rehearse-backend`。依赖 `moyan-postgres`、`rehearse-db-init`、`micro-auth-backend`。
- 端口：生产 `micro-rehearse-backend` 不发布 4324 宿主端口（由 `rehearse-web` 反代）；本地 dev 发布 `4324:4324` 方便原生 App/模拟器直连，`rehearse-web` 映射 `5002:4324`。
- 不再需要 Go `rehearse-backend` 的 `/migrate` 步骤与 `rehearse-data` 卷；Go 源码保留在仓库仅作回滚参考，已从 compose、镜像发布脚本、CI（`go-checks.yml`）移除。

## 6. 实施阶段

以下阶段均已在 2027-01-02 落地：

1. ✅ **契约与骨架**：`proto/common/v1/result.proto`、`proto/rehearse/v1/*.proto`、`build.rs`、`config`、`domain/errors`、`domain/i18n`、身份头提取（`X-User-*`）、sqlx 连接池与启动迁移。
2. ✅ **领域逻辑移植**：scenarios、guards、quota、settings、user_settings、podcast translations 已移植，包含 14 个预置场景 JSON（按语言过滤后向客户端返回对应场景）与 parity 单测/集成测试。
3. ✅ **LLM 与材料**：LLM chat/vision、material profile、文档解析、数字人代理已落地；用 stub HTTP 服务/内存 store 做确定性测试（`tests/material_digital.rs` 等）。
4. ✅ **RPC 与 HTTP**：各 proto handler 注册到 rust-micro 服务；内部 axum 监听文件端点 + 旧 REST 兼容层 + `/health`。
5. ✅ **客户端切换**：`rehearse-app` 已改 `/api/v1` + camelCase，`rehearse-web` Caddy 切到网关并保留兼容层；已与真实进程做 scenarios/quota/turn/summary/settings 联调（见 QA 记录）。
6. ✅ **收尾**：compose 已用 `micro-rehearse-backend` 替换 Go 服务，移除 Go 镜像/迁移步骤/CI（`go-checks.yml` 已删除）；Go 源码保留用于回滚（不再部署）；旧 App 版本退役后移除 REST 兼容层；README 已更新。

回滚：当前 compose 已无 Go `rehearse-backend` 服务定义，CI/镜像脚本也已移除；回滚需恢复迁移前的 compose 定义与 Go 镜像（`rehearse-web` Caddy 上游切回 Go `:4324` 或恢复旧分流）。数据库表结构不变，回滚无需改 schema。

## 7. 遗留约束与运维风险

- **原生 App 兼容**：旧版本只认 REST 形状；当前仍保留 §5.4 的兼容层（含 JWT 校验），旧版本退役后可删除。新客户端只对 multipart/视频海报使用 HTTP。
- **LLM 行为一致性**：提示词、temperature、vision 细节、错误映射需对照 Go 版与测试；`turn` 的护栏顺序与额度扣减时机是兼容性约束。
- **长请求**：`GenerateTranslations` 与 `Turn` 是同步 LLM 调用，经网关有超时上限；必要时把生成改成后台任务（二期）。
- **上传大小**：`material/text` 10 MiB multipart 不经过 JSON 网关，保留 HTTP 端点；若以后走 RPC，需注意 base64 + 16 MiB 限制。
- **迁移所有权切换**：Go `/migrate` 已不再部署；`rehearse` 库由 `rehearse-db-init` 创建，Rust `sqlx::migrate!` 启动时执行；切换/回滚前仍应备份 `rehearse` 库，迁移脚本保持幂等。
- **数字人二进制**：片段视频/海报由内部 HTTP 代理（15s 上游超时，视频支持 Range，`video/mp4` / `image/jpeg`），走 JWT 校验；`DIGITAL_HUMAN_URL` 为空时返回 503 `DigitalHumanNotConfigured`（RPC 与 HTTP 一致），客户端保留回退 TTS 的行为。
- **鉴权与身份头边界**：RPC 信任网关注入的 `X-User-*`，前提是业务 RPC 端口不对外、网关剥离客户端伪造头并从 metadata 移除 `Authorization`；Caddy 直连的 HTTP 兼容层（`:4324`）必须调用 `micro-auth-backend` 校验 JWT，不能直接信任外部身份头。
