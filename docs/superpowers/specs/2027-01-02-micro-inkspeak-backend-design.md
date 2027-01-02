# micro-inkspeak-backend 迁移设计

日期：2027-01-02
状态：已实现（交互验证与全量测试见文末）
关联：`2027-01-02-micro-admin-backend-design.md`、`2027-01-02-micro-auth-backend-design.md`、`2027-01-02-micro-rehearse-backend-design.md`、`2026-12-29-inkspeak-web-design.md`

> **2027-01-02 后续迁移更新**：`moyan-web` 已收敛为只保留打字训练
> （`/type`、`/mistakes`、`/login`），打字 RPC 由 `TypeService` 接入本服务；
> 现有 `moyan` Postgres 数据保留，`moyan-backend` 不再作为独立服务部署，仅作为本服务
> 依赖的共享业务库 crate。`/internal/users/ensure` 已迁入本服务，`micro-auth-backend`
> 的 `AUTH_MOYAN_INTERNAL_URL` 指向 `http://micro-inkspeak-backend:4330`。

## 1. 目标与范围

### 1.1 迁移前现状

- InkSpeak 没有独立后端：App 的业务 JSON 请求直接调用 `moyan-backend`（词库/学习、设置、AI 教练、YouTube 播客），课程播客请求调用 `rehearse.0x81.uk`（`micro-rehearse-backend` 的 HTTP 兼容层）。
- 登录已独立到 `micro-auth-backend`；`micro-gateway` 只支持 rust-micro JSON unary RPC，不能直接代理 `moyan-backend` 的 REST 路由。
- 课程播客的字幕翻译和数字人片段原先随 `micro-rehearse-backend` 提供，后续要从该服务下线。

### 1.2 要做

- 新建 `micro-inkspeak-backend`（Rust + rust-micro，proto-first），服务名 `micro-inkspeak-backend`。
- InkSpeak 的业务 JSON API 统一改走 `micro-gateway` 的 `POST https://api.0x81.uk/api/v1`，请求头携带 `Micro-Service: micro-inkspeak-backend` 与 `Micro-Method: <Service>.<Method>`。
- 复用 `moyan-backend` 的库层（词库、学习、设置、配置、AI 教练、YouTube 播客），直接操作共享 Postgres `moyan` 库，不复制业务实现。
- 课程播客字幕缓存与数字人代理在 `micro-inkspeak-backend` 内独立实现，**不复用 `micro-rehearse-backend`**；字幕缓存使用 `moyan` 库的 `inkspeak_podcast_translations` 表。
- STT/TTS、YouTube 音频、数字人视频/海报等二进制/multipart 端点由 `inkspeak.0x81.uk` 的 Caddy `/api/*` 反代到 `micro-inkspeak-backend:4330`，业务 JSON 仍只走网关。
- 限流统一放到 `micro-gateway`：规则可按 `Micro-Service` / `Micro-Method` / `userId` 匹配与分桶，服务内不保留 `RateLimiter`。
- 用户 JWT 校验与 `X-User-*` 身份注入沿用网关 + `micro-auth-backend`；业务 RPC handler 只读身份头。

### 1.3 明确不做

- 不迁移 `moyan-web` 对 `moyan-backend` REST 的调用；`moyan-backend` 保留现有 `/api/*` 路由继续服务墨言 Web。
- 不改 `users`、`decks`、`cards`、`user_settings`、`coach_usage`、`admin_settings` 等既有表结构。
- 不把旧 `rehearse` 库的 `rehearse_podcast_translations` 数据批量搬到 `moyan` 库；新表按需重新生成缓存即可。
- 不在本服务内做限流、JWT 验签或 `Accept-Language` 之外的鉴权逻辑。
- 本期不删除 `micro-rehearse-backend` 的旧播客代码与旧兼容 HTTP 路由（由后续单独清理）；InkSpeak 已不依赖它。

## 2. 总体架构

```text
InkSpeak App（Flutter）
   │
   ├─ JSON RPC：POST https://api.0x81.uk/api/v1
   │     Micro-Service: micro-inkspeak-backend
   │     Micro-Method: VocabularyService.ListDecks / PodcastService.ResolveYouTube ...
   │     Authorization: Bearer <JWT> · Accept-Language: zh-CN
   ▼
Cloudflare → website-rs → micro-gateway :8080
   │  1. 用户 JWT：调 micro-auth-backend AuthService.VerifyToken
   │  2. 限流：Redis 固定窗口，按 (Micro-Service, Micro-Method, userId) 计数
   │  3. 剥离伪造 X-User-*，注入 X-User-Id / X-User-Status / ...
   ▼
micro-inkspeak-backend :4330（RPC + 内部 HTTP 兼容监听）
   ├─► Postgres moyan-postgres / database `moyan`
   │     ├─ 复用 moyan-backend 库层：词库、学习、设置、教练、配置、YouTube 播客
   │     └─ inkspeak_podcast_translations：课程播客字幕缓存
   ├─► 共享音频缓存卷 `/data/podcast`（YouTube 播客音频）
   └─► DIGITAL_HUMAN_URL（课程播客片段/海报）

InkSpeak App 媒体请求
   │  https://inkspeak.0x81.uk/api/coach/transcribe
   │  https://inkspeak.0x81.uk/api/coach/tts
   │  https://inkspeak.0x81.uk/api/podcast/audio/{video_id}
   │  https://inkspeak.0x81.uk/api/inkspeak/podcast/clips/{key}/video
   │  https://inkspeak.0x81.uk/api/inkspeak/podcast/poster
   ▼
Cloudflare → website-rs → inkspeak-web Caddy :4328 → micro-inkspeak-backend :4330
```

## 3. 协议设计（proto-first）

目录：`micro-inkspeak-backend/proto/inkspeak/v1/*.proto`；`build.rs` 用 `micro-build`
（`emit_json(true)`）生成 prost 消息、服务 trait 与 JSON descriptor。

| Service | RPC |
| --- | --- |
| `VocabularyService` | `ListDecks`、`CreateDeck`、`UpdateDeck`、`DeleteDeck`、`ListCards`、`CreateCard`、`UpdateCard`、`DeleteCard`、`ListStudyCards`、`GetStudyQueue`、`UpsertCardProgress`、`CreateReviewLog`、`GetDailyTrend` |
| `UserSettingsService` | `GetSettings`、`UpdateSettings` |
| `AppConfigService` | `GetAppConfig` |
| `ScenarioService` | `ListScenarios` |
| `CoachService` | `GetQuota`、`DraftScenario`、`Turn`、`Summary`、`InterviewProfile` |
| `PodcastService` | `ResolveYouTube`、`TranslateYouTube`、`GetCourseTranslations`、`GenerateCourseTranslations`、`CreateClip`、`GetClip` |
| `HealthService` | `Health` |

约定：

- 请求和响应使用 proto3 JSON（camelCase）。Flutter `InkApiClient.microRequest` 在发送前把 Dart 的 snake_case map 递归转成 camelCase，收到响应后递归转回 snake_case，保持现有模型层不变。
- 业务错误放在 `common.v1.Result`（字段 100）：`errCode == 0` 表示成功；非零时前三位是 HTTP 状态。`message` 按 `Accept-Language` 选择中英文。
- 网关 `Micro-Error`（401/429/503 等）按现有 `InkApiClient` 的错误解析逻辑映射为 `ApiException`，并携带 `reason` / `fields`。
- 课程播客请求/响应字段对齐 `rehearse` 旧协议（`episode_id`、`source_hash`、`turns`、`translations`、`cached`），但由本服务独立实现。

## 4. 业务与数据设计

### 4.1 复用 `moyan-backend` 库层

- `moyan-backend` 新增 `src/lib.rs`，公开 `middleware` / `models` / `repositories` / `services`；`micro-inkspeak-backend` 以 path 依赖复用 `Services`、Postgres Repository 与领域逻辑。
- 这样词库权限、学习队列、SRS 进度、设置校验、教练提示词与额度、YouTube 播客缓存语义都与 `moyan-backend` 保持一致，不维护第二套业务实现。
- `moyan-backend` 现有 HTTP 服务不变，继续服务 `moyan-web`；`micro-inkspeak-backend` 只提供 micro 协议入口。

### 4.2 课程播客与数字人

- `CoursePodcastService` 在本服务 `src/domain/podcast.rs` 内实现：校验 `episode_id` / 64 位 `source_hash`、按 turn 校验长度、调用 `moyan-backend` 的 LLM 客户端（使用 `admin_settings` 中配置的 LLM）翻译整集、按 `episode_id + source_hash` 读写 `inkspeak_podcast_translations`。
- `DigitalHumanService` 代理 `DIGITAL_HUMAN_URL` 的 `/v1/clips`、`/v1/clips/{key}`、`/v1/clips/{key}/video`、`/v1/poster`；返回的片段 URL 指向 `/api/inkspeak/podcast/clips/{key}/video`。
- 原有 `micro-rehearse-backend` 的播客代码暂保留供旧调用方过渡，后续下线时直接删除；`micro-inkspeak-backend` 不依赖它。

### 4.3 数据库

- 共享 Postgres 实例上的 `moyan` 库：复用 `moyan-backend` 的表；新增 `inkspeak_podcast_translations`（`moyan-backend/migrations/postgres/0004_inkspeak_podcast.sql`）。
- `micro-inkspeak-backend` 启动时由 `PostgresRepositories::connect` 应用迁移，并对 `inkspeak_podcast_translations` 做幂等建表兜底。
- 共享音频缓存：compose 挂载 `${MOYAN_DATA_DIR:-./moyan-backend/data}:/data:Z`，`PODCAST_CACHE_DIR=/data/podcast`。
- 不在本服务内执行 `moyan-backend` 的 SQLite → Postgres 迁移；生产使用 Postgres。

### 4.4 限流

限流器移到 `micro-gateway`（`micro-gateway/src/rate_limit.rs`）：

- 配置 `GATEWAY_RATE_LIMITS`：`service:method:limit:window_secs[:user_id]`，逗号/换行分隔。`service`、`method`、`user_id` 支持 `*`、前缀/后缀通配。
- 计数由共享 Redis（`GATEWAY_REDIS_URL`，compose 中为 `micro-redis:6379`）实现：原子 Lua 脚本对键执行 `INCR` + `PEXPIRE`，形成固定窗口计数；键包含规则序号 + `Micro-Service` + `Micro-Method` + 已验证 `userId`（未认证为 `-`），因此同一方法对不同用户独立计数，多个网关副本共享同一份计数。
- 超限返回 HTTP `429`、`Retry-After` 和本地化 `Micro-Error`；Redis 不可用时命中规则的请求返回 `503`；网关先鉴权再限流。
- 默认 compose 规则：
  - `micro-inkspeak-backend:PodcastService.GenerateCourseTranslations:6:60`
  - `micro-rehearse-backend:PodcastService.GenerateTranslations:6:60`
  - `micro-rehearse-backend:CoachService.Translate:60:60`
- `micro-inkspeak-backend` 内不再有 `RateLimiter`。

## 5. InkSpeak 客户端切换

- `AppConfig`：
  - `apiBase`：`https://api.0x81.uk`（本地 `http://localhost:8080`）
  - `authBase`：`https://auth.0x81.uk`（本地 `http://localhost:4329`）
  - `httpApiBase`：`https://inkspeak.0x81.uk`（本地 `http://localhost:4330`）
  - 支持 `--dart-define=API_URL` / `AUTH_URL` / `HTTP_API_URL` 覆盖。
- `InkApi` 的 JSON 方法全部改为 `client.microRequest('micro-inkspeak-backend', '<Service>.<Method>', ...)`。
- `InkApiClient` 保留 REST 方法仅供 `micro-auth-backend` 的登录/轮询接口使用；新增 `microRequest` 负责 proto3 JSON 键名转换、`common.v1.Result` 错误处理与 `Accept-Language`。
- 二进制/multipart 方法使用 `httpApiBase`：STT/TTS、`/api/podcast/audio/{video_id}`、课程播客海报与片段视频。
- 登录接口仍走 `micro-auth-backend`，不经过网关。

## 6. 部署与运维

- `docker-compose.yml` / `docker-compose.prod.yml` 新增 `micro-inkspeak-backend`（容器内 `:4330`；本地映射 `4330:4330`，生产不发布宿主端口）。
- `micro-gateway`：`GATEWAY_USER_AUTH_SERVICES` 默认加入 `micro-inkspeak-backend`；`GATEWAY_RATE_LIMITS` 提供默认规则；`GATEWAY_REDIS_URL` 指向 `micro-redis`，`depends_on` 等待 `micro-redis` 健康。
- `micro-redis`：`redis:7-alpine`，仅 compose 内网供网关限流；本地 compose 映射到 `127.0.0.1:56379`，生产不发布宿主端口且不持久化计数。
- `inkspeak-web` Caddy：新增 `/api/*` → `micro-inkspeak-backend:4330`；`inkspeak-web` 依赖该服务启动。
- 镜像：新增 GHCR package `0x81-website-micro-inkspeak-backend`；CI 矩阵、`scripts/release-images.sh`、README 同步到 17 个服务。

## 7. 迁移与验证

1. RPC 端到端测试覆盖词库/卡片/进度/复习/趋势、设置、配置、场景、配额、课程字幕缓存；内存 SQLite 仓库 + 内存播客缓存。
2. 网关单元/集成测试覆盖按 service/method/user 分桶、通配、429 与 `Retry-After`、中英文错误。
3. Flutter `flutter analyze` / `flutter test` 覆盖模型、环境切换与 API 客户端相关行为。
4. 部署前检查：`docker compose config --quiet`、`docker compose -f docker-compose.prod.yml config --quiet`、各 Rust crate 的 fmt/clippy/test、InkSpeak 镜像构建。

## 8. 风险与后续

- `micro-inkspeak-backend` 与 `moyan-backend` 共用库代码与 Postgres 表，修改 `moyan-backend` 领域逻辑时必须同时回归 InkSpeak RPC。
- 课程播客旧缓存存在 `rehearse_podcast_translations`，新服务使用 `moyan` 库的 `inkspeak_podcast_translations`；上线后首次访问会重新生成字幕缓存。
- `/api/podcast/audio/{video_id}` 保持公开（与现有播放器行为一致），不要求 JWT；后续如改为鉴权，需要同步支持播放器带 `Authorization` 头。
- 后续清理 `micro-rehearse-backend` 的播客 RPC/HTTP 代码与 `rehearse_podcast_translations` 表。
