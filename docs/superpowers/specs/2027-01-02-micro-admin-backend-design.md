# micro-admin-backend 迁移设计

日期：2027-01-02
状态：已实现并完成收尾（2027-01-02；proto-first RPC、`moyan-admin` 切换、共享缓存音频下载端点、compose/CI/README、`moyan-backend` 旧 `/api/admin` 路由与采集 worker 移除；15 个测试通过，镜像可构建）
关联：`2026-07-22-moyan-admin-design.md`、`2026-10-02-rehearse-design.md`、`2027-01-02-micro-rehearse-backend-design.md`、`2027-01-02-micro-auth-backend-design.md`

## 1. 目标与范围

### 1.1 迁移前现状

管理后台 `moyan-admin` 的接口分散在两个后端：

- `moyan-backend`：`/api/admin/*`（词库/卡片、用户、LLM/Coach/STT/TTS/Podcast 设置、通用配置、YouTube 采集），共约 3300 行（`routes/admin.rs`、`controllers/admin.rs`、`services/admin*.rs`、`models/admin*.rs`）。
- `rehearse-backend`：`/api/admin/settings/rehearse`，由 `moyan-admin/Caddyfile` 按路径分流。
- `micro-admin-backend/` 迁移前只有 `micro new` 生成的 Hello 脚手架。

### 1.2 要做

- 把 admin 后端迁到 `micro-admin-backend`，作为 rust-micro 服务运行。
- `rehearse-backend`（Go）同步迁到 `micro-rehearse-backend`（rust-micro），用户侧接口另行设计，见 [`2027-01-02-micro-rehearse-backend-design.md`](2027-01-02-micro-rehearse-backend-design.md)；管理端的职演设置仍归 `micro-admin-backend`。
- 用 proto 定义全部管理接口，重新设计成 micro 风格（按聚合拆 service、RPC 方法即动作、`common.v1.Result` 错误信封）。
- 前端统一经 `micro-gateway` 的 `POST /api/v1` 调用，不再按 REST 路径直连两个后端。
- 统一管理端错误处理：后端按 `Accept-Language` 返回本地化 `message`，前端直接 toast，不维护错误码文案表。

### 1.3 明确不做

- 不把 `moyan-backend` 整体迁到 rust-micro（本次只迁 admin 面；`rehearse-backend` 则整体迁到 `micro-rehearse-backend`）。
- 数据库统一用 Postgres，但**库名隔离**：同一个 Postgres 实例上保留 `moyan` 与 `rehearse` 两个 database；`micro-admin-backend` 用两个连接池分别直接读写 `moyan` 库的 `admin_settings`、`app_configs`、`collect_jobs` 等表和 `rehearse` 库的 `rehearse_settings` 表，不做表结构改造。墨言表零迁移，职演现有数据做一次迁入。
- 不做 REST 兼容层；`moyan-admin` 一次性切到 `/api/v1`。
- 不改 `micro-gateway` 的既有路由契约（仍为 `ANY /api/v1` + `GET /health`）；只新增按服务的鉴权检查。
- 不做管理端 RBAC；仍使用单一 `X-Admin-Token`。
- 用户 JWT 由网关 + `micro-auth-backend` 处理（见配套设计稿），不在本服务处理；本服务只接收网关校验后的管理端请求。

## 2. 总体架构

```text
moyan-admin（React）
   │  POST /api/v1
   │  Micro-Service: micro-admin-backend
   │  Micro-Method: <Service>.<Method>
   │  X-Admin-Token / Accept-Language
   ▼
micro-gateway :8080（内部）
   │  按目标服务校验 X-Admin-Token（失败直接 401/503）
   │  rust-micro gRPC transport
   ▼
micro-admin-backend（生产内部无宿主端口；dev compose 映射 4325）
   ├─► Postgres 实例 moyan-postgres
   │     ├─ database `moyan`（与 moyan-backend 共用）
   │     └─ database `rehearse`（与 micro-rehearse-backend 共用）
   └─► yt-dlp / ffmpeg + 共享音频缓存卷（与 moyan-backend 共用）

moyan-backend ──► moyan-postgres / `moyan`
micro-rehearse-backend ──► moyan-postgres / `rehearse`
micro-auth-backend ──► moyan-postgres / `moyan`（users；用户 JWT 签发与校验）
```

`moyan-admin` 的 Caddy（以及本地 `vite.config.ts` 代理）把 `/api/admin/files/*` 反代到 `micro-admin-backend:4325`，其余 `/api/*` 反代到 `micro-gateway:8080`；旧 `/api/admin/settings/rehearse*` 按路径分流已删除。`moyan-backend` 已删除 `/api/admin` 路由与采集 worker 启动，仅保留业务接口与 `admin_settings`/`app_configs` 读取方。`micro-rehearse-backend` 的 `REHEARSE_DATABASE_URL` 指向同一个 Postgres 实例的 `rehearse` 库。

公网统一 API 入口为 `api.0x81.uk`：Cloudflare → `website-rs` → `micro-gateway:8080`（`agent.0x81.uk` 保留为 Agent API 专用别名，二者共用同一网关）；`moyan-admin` 自身仍通过 `admin-moyan.0x81.uk` 的同源 `/api/v1` 访问网关。

## 3. 协议设计（proto-first）

### 3.1 目录与生成

对齐 `agent-api`：`build.rs` 调 `micro-build` 编译 proto，生成 prost 消息、服务 trait、客户端 stub 和 JSON descriptor（`emit_json(true)`）。

```text
micro-admin-backend/
├── build.rs
├── proto/
│   ├── common/v1/result.proto
│   └── admin/v1/
│       ├── admin.proto          # AdminService.Ping
│       ├── vocabulary.proto     # VocabularyService（decks/cards/导入导出）
│       ├── user.proto           # UserService
│       ├── settings.proto       # SettingsService（llm/coach/stt/tts/podcast）
│       ├── config.proto         # ConfigService
│       ├── collect.proto        # CollectService（YouTube 采集任务）
│       ├── rehearse.proto       # RehearseSettingsService
│       └── model.proto          # 共享 wire 模型
├── src/
│   ├── main.rs / lib.rs / server.rs / app.rs / config.rs / convert.rs
│   ├── handler.rs               # 各 proto service handler（注册见 server.rs）
│   ├── http.rs                  # /health + 音频下载内部 HTTP
│   ├── repository.rs            # AdminStore trait、PostgresStore（双连接池）、MemoryStore（测试）
│   ├── domain/{errors,i18n,model}.rs
│   └── services/{mod,excel,llm,youtube}.rs
└── tests/{admin,http}.rs
```

`Cargo.toml` 已对齐 `agent-api` 的 git 依赖（实际文件还包含 `axum`、`reqwest`、`subtle`、`calamine`、`rust_xlsxwriter`、`zip = "=2.4.2"` 等，详见 `micro-admin-backend/Cargo.toml`）：

```toml
rust-micro = { git = "https://github.com/rust-infra/rust-micro.git", branch = "main", features = ["grpc", "mdns"] }
micro-build = { git = "https://github.com/rust-infra/rust-micro.git", branch = "main" }
prost = "0.14"
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "tls-rustls-ring", "chrono", "uuid"] }
```

`micro-admin-backend/AGENTS.md` 已写明：本项目协议由 proto 定义，使用 `micro-build` 生成 trait 并注册 handler，不引入 `#[rust_micro::service]` 平行接口；并包含 `micro describe` / `micro call` 示例。

### 3.2 服务拆分

按聚合拆成多个 proto `service`，注册到同一个 `micro-admin-backend` 进程；endpoint 为 `<Service>.<Method>`：

| Service | 职责 |
| --- | --- |
| `AdminService` | `Ping`（数据库连通与 `{ok}` 返回；管理令牌鉴权由网关完成） |
| `VocabularyService` | 词库、卡片 CRUD，模板/导出/导入 |
| `UserService` | 用户列表、详情、状态/角色修改 |
| `SettingsService` | LLM / Coach / STT / TTS / Podcast 设置 |
| `ConfigService` | 通用配置 `app_configs` |
| `CollectService` | YouTube 字幕抓取、卡片抽取、导入、采集任务 |
| `RehearseSettingsService` | 职演配额与 LLM 设置（直接读写 `rehearse_settings`） |

### 3.3 错误信封

复用 `agent-api/proto/common/v1/result.proto`：

```proto
syntax = "proto3";
package common.v1;

message Result {
  int32 err_code = 1;               // 前三位 HTTP 状态，后两位业务子码
  string message = 2;               // 按请求语言本地化
  map<string, string> fields = 3;   // 字段级校验错误，key 稳定、value 本地化
}
```

每个响应消息在字段号 `100` 携带 `common.v1.Result result`：

```proto
message ListDecksResponse {
  repeated Deck items = 1;
  uint32 page = 2;
  uint32 page_size = 3;
  uint64 total = 4;
  common.v1.Result result = 100;
}
```

约定：

- `result` 未设置表示成功；设置且 `err_code != 0` 表示失败；`err_code == 0` 按成功处理。
- 错误码沿用 5 位规则（与 `agent-api` 一致）：

| err_code | 含义 |
| --- | --- |
| `40000` | BadRequest |
| `40100` | Unauthorized（枚举保留；RPC 鉴权失败由网关处理，HTTP 附件端点用 401 `Micro-Error`） |
| `40300` | Forbidden |
| `40400` | NotFound |
| `40900` | Conflict |
| `42200` | InvalidInput（配合 `fields`；词库导入校验失败时同时带 `errors` 列表） |
| `50000` | Internal（`message` 固定本地化内部错误文案，detail 只写日志） |
| `50301` | Unavailable（下游依赖不可用或数据库不可用） |

进入 handler 后的预期业务错误走 `Result`；鉴权失败由 `micro-gateway` 在转发前处理，返回 HTTP 401/503 + `Micro-Error` JSON（`{id, code, detail, status}`）；传输、编解码、框架错误和未预期内部错误也走 `rust_micro::Error`，由网关映射为 HTTP 非 2xx。`ImportVocabulary` 的 `response.errors` 同时返回结构化 `ImportErrorItem`，`result.fields` 带 `errors.{sheet}.{row}` 与 `count`，便于表单展示。

### 3.4 字段与命名约定

- 资源 id 放请求字段（`deck_id`、`card_id`、`job_id`），不放 URL path。
- 动作即 RPC 方法名（`PauseJob`、`CopyJob`、`ImportVocabulary`），不用 REST 子资源。
- 局部更新用 proto3 `optional` 区分“未传”与“传空/清空”，尤其是设置更新与 `clear_api_key`。
- 分页统一 `query / page / page_size / total`。
- proto3 JSON 使用 camelCase（`deckId`、`pageSize`、`apiKeySet`、`createdAt`），`moyan-admin` 类型同步改；不使用 `json_name` 强行保留 snake_case。
- 所有 RPC 均为 unary；采集任务进度由前端轮询 `GetJob`，不引入流式。

### 3.5 错误消息本地化

请求头使用标准 `Accept-Language`（如 `zh-CN`、`en`）。`micro-gateway` 会把所有非 hop-by-hop header（`x-user-*` 除外）复制进 `Context` metadata，下游服务直接读取；网关自身的鉴权错误也按同一规则本地化 `detail`。

- 实现：`micro-admin-backend`（`domain/i18n.rs`）与网关均按请求头中逗号分隔的顺序取第一个支持的语言；`zh` / `zh-*` → 中文，`en` / `en-*` → 英文；缺失或不支持时回退 `en`。
- `err_code` 与 `fields` 的 key 语言无关；`message` 与 `fields` 的 value 按语言渲染。
- 服务端维护按 `ErrorCode` / `MessageKey` 的静态消息目录（`domain/i18n.rs`），业务代码只传 code + 参数，不散落文案；动态消息（如“词库不存在：{id}”）使用模板参数。
- 日志记录英文规范消息 + `err_code`，不记录本地化文案。
- 不引入 `finish` 统一包装：handler 内联构造错误响应，从 `Context` 读取 locale：

```rust
async fn create_deck(&self, ctx: Context, req: CreateDeckRequest) -> MicroResult<CreateDeckResponse> {
    let locale = Locale::from_ctx(&ctx);
    match self.service.create_deck(req).await {
        Ok(deck) => Ok(CreateDeckResponse { deck: Some(deck), result: None }),
        Err(err) => Ok(CreateDeckResponse {
            result: Some(err.to_rpc_result(locale)),
            ..Default::default()
        }),
    }
}
```

网关鉴权失败不进入 handler：token 缺失/错误 → HTTP 401，网关未配置 token → HTTP 503，`detail` 按 `Accept-Language` 渲染。handler 只处理进入服务后的业务错误。

## 4. API 映射

| 旧接口 | 新 RPC |
| --- | --- |
| `GET /api/admin/ping` | `AdminService.Ping` |
| `GET /api/admin/decks` | `VocabularyService.ListDecks` |
| `POST /api/admin/decks` | `VocabularyService.CreateDeck` |
| `PUT / DELETE /api/admin/decks/{id}` | `VocabularyService.UpdateDeck` / `DeleteDeck` |
| `GET / POST /api/admin/decks/{id}/cards` | `VocabularyService.ListCards` / `CreateCard` |
| `PUT / DELETE /api/admin/cards/{id}` | `VocabularyService.UpdateCard` / `DeleteCard` |
| `GET /api/admin/vocabulary/template.xlsx` | `VocabularyService.DownloadTemplate` |
| `GET /api/admin/vocabulary/export.xlsx` | `VocabularyService.ExportVocabulary(format = xlsx)` |
| `GET /api/admin/vocabulary/export.json` | `VocabularyService.ExportVocabulary(format = json)` |
| `POST /api/admin/vocabulary/import?mode=` | `VocabularyService.ImportVocabulary`（`bytes content` base64 + `mode` 字符串；失败带 `errors` + `result`） |
| `GET /api/admin/users` | `UserService.ListUsers` |
| `GET / PATCH /api/admin/users/{id}` | `UserService.GetUser` / `UpdateUser` |
| `GET / PUT /api/admin/settings/llm` | `SettingsService.GetLlmSettings` / `UpdateLlmSettings` |
| `GET / PUT /api/admin/settings/coach` | `SettingsService.GetCoachSettings` / `UpdateCoachSettings` |
| `GET / PUT /api/admin/settings/stt` | `SettingsService.GetSttSettings` / `UpdateSttSettings` |
| `GET / PUT /api/admin/settings/tts` | `SettingsService.GetTtsSettings` / `UpdateTtsSettings` |
| `GET / PUT /api/admin/settings/podcast` | `SettingsService.GetPodcastSettings` / `UpdatePodcastSettings` |
| `GET /api/admin/configs` | `ConfigService.ListConfigs` |
| `GET / PUT / DELETE /api/admin/configs/{key}` | `ConfigService.GetConfig` / `UpsertConfig` / `DeleteConfig` |
| `POST /api/admin/collect/youtube/captions` | `CollectService.FetchCaptions` |
| `POST /api/admin/collect/youtube/extract` | `CollectService.ExtractCards` |
| `POST /api/admin/collect/youtube/import` | `CollectService.ImportCards` |
| `GET / POST /api/admin/collect/youtube/jobs` | `CollectService.ListJobs` / `CreateJob` |
| `GET / DELETE /api/admin/collect/youtube/jobs/{id}` | `CollectService.GetJob` / `DeleteJob` |
| `POST .../jobs/{id}/pause` | `CollectService.PauseJob` |
| `POST .../jobs/{id}/copy` | `CollectService.CopyJob` |
| `GET .../jobs/{id}/captions` | `CollectService.GetJobCaptions` |
| `GET .../jobs/{id}/audio` | `CollectService.GetJobAudio`（返回下载信息，见 §5.3） |
| `GET / PUT /api/admin/settings/rehearse`（rehearse-backend） | `RehearseSettingsService.GetSettings` / `UpdateSettings` |

说明：`SettingsService.UpdateCoachSettings` 的请求字段为 `optional`（局部更新，未传字段保持原值），避免 LLM 表单保存时重置配额。`RehearseSettingsResponse` 通过嵌套的 `settings` 消息返回（不是扁平字段）；`ConfigEntry.value_json` 以 JSON 字符串传输（proto3 没有任意 JSON 类型），`moyan-admin` 在 API 边界 `JSON.parse` / `JSON.stringify`。

`RehearseSettingsService.UpdateSettings` 局部更新职演 `rehearse_settings`（配额字段与/或 LLM 字段）；LLM 表单仍由前端双写：先 `SettingsService.UpdateLlmSettings`（墨言库），再 `RehearseSettingsService.UpdateSettings`（职演库，只带 LLM 字段）。

## 5. 关键实现约定

### 5.1 鉴权

鉴权集中在 `micro-gateway`，`micro-admin-backend` 的 handler 不再逐个校验 token。

**网关配置**（见 §7.2）：

- `GATEWAY_AUTH_SERVICES`：需要管理端令牌鉴权的目标服务列表，逗号分隔，默认 `micro-admin-backend`；置空只是不再校验管理令牌，未列入任何名单的服务仍被默认拒绝。
- `GATEWAY_AUTH_HEADER`：鉴权头名，默认 `X-Admin-Token`。
- `GATEWAY_AUTH_TOKEN`：共享的管理令牌；`GATEWAY_AUTH_SERVICES` 非空时必填，为空则对受保护服务 fail closed（返回 503）。
- `GATEWAY_USER_AUTH_SERVICES`：需要用户 JWT 的服务列表（见 `micro-auth` 设计）。
- `GATEWAY_PUBLIC_SERVICES`：显式允许匿名访问的服务列表，默认空；鉴权名单优先。

**校验流程**（`micro-gateway/src/lib.rs` 的 `forward`）：

1. 先解析 `Micro-Service`（含 `X-Micro-Service` 别名）和 `Micro-Method`（或 `Micro-Endpoint`），检查目标服务是否列入任一策略名单；未列入 `GATEWAY_AUTH_SERVICES` / `GATEWAY_USER_AUTH_SERVICES` / `GATEWAY_PUBLIC_SERVICES` 的服务返回 403。必须用解析后的服务名做大小写不敏感判断，避免通过别名或大小写绕过。通过策略检查后再校验 `Content-Type: application/json`（否则 415）。请求体上限由 `GATEWAY_MAX_BODY_BYTES` 控制（默认 16 MiB）。
2. 受保护服务：
   - 配置的 token 为空 → HTTP 503 + `Micro-Error`（`code: 503`，`detail` 本地化，如“网关未配置管理令牌”）；
   - 请求头缺失、为空或与配置不一致 → HTTP 401 + `Micro-Error`（`code: 401`，`detail` 本地化，如“管理员令牌无效”）；
   - 比较使用常量时间比较（`subtle`），不记录 token 值；多值 header 一律拒绝。
3. 校验通过后照常转发，`X-Admin-Token` 仍保留在 `Context` metadata 中（admin 的 HTTP 下载端点不经网关，自行校验同一个 token）。
4. 未列入 `GATEWAY_AUTH_SERVICES` 的服务不再默认放行：只有列入 `GATEWAY_USER_AUTH_SERVICES`（如 `agent-api`、职演、InkSpeak）或 `GATEWAY_PUBLIC_SERVICES` 才会转发，否则返回 403；`micro-auth-backend` 等内部服务不在名单中。

用户 JWT 鉴权使用另一组配置（`GATEWAY_USER_AUTH_SERVICES` / `GATEWAY_USER_AUTH_SERVICE`，见 [micro-auth 设计](2027-01-02-micro-auth-backend-design.md)），与 `GATEWAY_AUTH_SERVICES` 可同时生效；同一服务同时列入鉴权名单与 `GATEWAY_PUBLIC_SERVICES` 时鉴权名单优先。

网关自身的 401/503 响应读取 `Accept-Language`，只维护中英文两条文案，不引入完整 i18n 框架。

**边界**：网关鉴权只保护 HTTP 前门；`micro-admin-backend` 在生产 compose 不发布宿主端口，`docker-compose.yml` 本地开发映射 `4325:4325` 以便 `moyan-admin` 的 Vite 代理调试下载端点。若后续允许集群内其他服务直连其 gRPC，再补服务级鉴权或 mTLS。

### 5.2 共享状态

rust-micro 的 macro receiver 每次请求重建，`PgPool`、`reqwest::Client`、配置、缓存路径等放在 `Arc<AppState>`，由各 handler 结构体持有，通过 `register_<service>(service.server(), Arc::new(...))` 注册（与 `agent-api` 的 `AgentServiceHandler` 一致）。

### 5.3 二进制与大文件

- 网关只接受 JSON，请求体默认 16 MiB，`bytes` 在 JSON 中为 base64（体积约 +33%）。
- 词库模板、xlsx 导出/导入通常较小，走 `bytes` + base64；导入校验失败时响应携带 `repeated ImportErrorItem errors` 且 `result.err_code = 42200`。
- **音频不走 RPC**：现有实现是“按需确保缓存存在，再把缓存文件作为附件返回”——`ensure_audio_cached` 先查 `PODCAST_CACHE_DIR` 下的 `{video_id}.{mp3,m4a,webm,opus,ogg}`，缺失才用 yt-dlp 下载并写入缓存；播客侧 `/api/podcast/audio/{video_id}` 读的是同一个缓存目录。
- **已定方案（共享缓存卷 + admin 自建下载端点）**：
  - `moyan-backend` 与 `micro-admin-backend` 都挂载 `${MOYAN_DATA_DIR:-./moyan-backend/data}:/data:Z`；两者分别设置 `PODCAST_CACHE_DIR=/data/podcast` 与 `ADMIN_CACHE_DIR=/data/podcast`，因此共享同一容器内缓存目录；同一视频只下载一次，播客接口与 admin 下载共用文件。
  - `micro-admin-backend` 额外监听内部 HTTP（`ADMIN_HTTP_ADDR`，默认 `0.0.0.0:4325`），提供 `GET /api/admin/files/collect-jobs/{id}/audio`：校验单一 `X-Admin-Token`（常量时间比较；未配置 token 返回 503、缺失/错误返回 401，错误为本地化的 `Micro-Error` JSON），只读共享缓存文件，返回 `Content-Disposition: attachment`（ASCII 回退 + RFC5987 文件名）与按扩展名推断的音频 `Content-Type`（`m4a`→`audio/mp4`、`webm`、`opus/ogg`→`audio/ogg`，其余 `audio/mpeg`）。
  - `GetJobAudio` RPC 先调用缓存确保逻辑（缺失时由 yt-dlp 下载），返回 `{filename, content_type, download_url}`（`download_url` 为 `/api/admin/files/collect-jobs/{id}/audio`）；前端用 `fetch` 带 `X-Admin-Token` 取 blob 下载，沿用现有下载逻辑。
  - 缓存清理沿用现有策略（当前没有自动淘汰），不在本次新增。
- `GetJobCaptions` 文本较小，直接返回 `{filename, text}`。

### 5.4 数据访问

**决策：共用同一个 Postgres 实例，库名隔离（`moyan` / `rehearse`），`micro-admin-backend` 直接操作两个库。**

admin 操作的数据（`decks`、`cards`、`users`、`admin_settings`、`app_configs`、`collect_jobs` 等）目前属于墨言域，`moyan-backend` 的用户侧代码也在读同一批表（LLM/STT/TTS/Coach/Podcast 设置、访谈画像等）。`moyan-backend` 仍是 Axum 单体、没有内部 RPC，本次不引入服务间调用，直接连库读写，墨言表零迁移；职演的表放在同一个 Postgres 实例的独立 `rehearse` 库（§5.6）。

- `micro-admin-backend` 持有两个连接池：`ADMIN_MOYAN_DATABASE_URL` → `moyan` 库，`ADMIN_REHEARSE_DATABASE_URL` → `rehearse` 库。
- 把 `moyan-backend/src/repositories/postgres.rs` 中 admin 相关 SQL 迁到 `micro-admin-backend/src/repository.rs`；表结构、迁移脚本不改，`moyan` 库迁移仍由 `moyan-backend` 启动时执行（`rehearse` 库由 `micro-rehearse-backend` 启动时迁移）。
- `moyan-backend` 读取 `admin_settings` / `app_configs` 的现有代码（LLM、STT、TTS、Coach、Podcast、访谈画像等）保持不变，admin 写入立即生效。
- 写入口已收敛：`moyan-backend` 已删除 `/api/admin` 路由与采集 worker 启动，admin 写操作只走 `micro-admin-backend`；`moyan-backend` 只保留业务侧读取和写入。
- `micro-admin-backend` 只支持 Postgres；本地 SQLite / Mongo 不属于共享部署路径。切换期保留过旧 `/api/admin` 路由作为回滚手段，2027-01-02 收尾已完成删除。
- 后续 `moyan-backend` 迁 rust-micro 时，再把 `admin_settings`、`app_configs`、`collect_jobs` 等 admin 自有表抽到独立库。

当前各表的读写方：

| 表 | `moyan-backend` | `micro-admin-backend` |
| --- | --- | --- |
| `users` | 写 `system_decks_initialized_at` 等业务字段（经内部 ensure）；读取用户资料 | 写（status/role 管理）；`micro-auth-backend` 另写建号/资料/`last_login_at` |
| `decks` / `cards` | 写（用户词库接口） | 写（admin 词库/卡片管理） |
| `card_progress`、`review_logs`、`user_settings`、`coach_usage`、`type_*`、`sync_history` | 写 | 不访问 |
| `admin_settings`、`app_configs` | 只读（业务配置） | 写（admin 设置/配置管理） |
| `collect_jobs` | 不访问（旧路由与 worker 启动已移除） | 读写（采集任务 worker） |
| `rehearse_settings`（`rehearse` 库） | 不访问 | 写（职演配额/LLM 设置）；`micro-rehearse-backend` 读取 |
| `rehearse_usage`、`rehearse_user_settings`、`rehearse_podcast_translations` | 不访问 | 不访问（仅 `micro-rehearse-backend` 读写） |

`decks` / `cards` / `users` 仍会被两个服务写，但入口不同（用户接口 vs admin 接口）；切换后 admin 写操作不再经过 `moyan-backend`。

`micro-rehearse-backend` 与 `micro-admin-backend` 共用 `rehearse` 库的 `rehearse_settings` 表：admin 写 `llm` 与 `rehearse` 两个键，职演服务读取生效。

### 5.5 采集 worker

- 采集 worker、YouTube 字幕抓取、LLM 抽卡、xlsx 解析/生成已迁到 `micro-admin-backend/src/services/{mod,youtube,llm,excel}.rs`；`moyan-backend` 不再启动采集恢复/worker。
- `micro-admin-backend` 启动时调用 `recover_interrupted_jobs()`，重新拉起 `queued` / `fetching_captions` / `extracting` 任务（跳过 `cancel_requested`）；镜像安装 `yt-dlp`、`ffmpeg`、`python3` 并挂载共享缓存卷；保持**单副本**（任务恢复逻辑假设只有一个 worker）。
- 环境变量：`ADMIN_MOYAN_DATABASE_URL`、`ADMIN_REHEARSE_DATABASE_URL`、`ADMIN_YTDLP_PATH`、`ADMIN_LLM_PROXY`、`ADMIN_CACHE_DIR`、`ADMIN_HTTP_ADDR`、`ADMIN_TOKEN`（`ADMIN_TOKEN` 仅用于 HTTP 下载端点校验，RPC 鉴权仍只在网关）；yt-dlp 代理按请求 `proxy` → `ADMIN_YTDLP_PROXY` → `MOYAN_YTDLP_PROXY` → 标准代理环境变量顺序回退。
- 测试/本地 stub：`ADMIN_COLLECT_STUB=1`（兼容 `MOYAN_COLLECT_STUB=1`）会让字幕抓取、抽卡与音频下载走确定性 stub；生产不设置。

### 5.6 职演设置

**已定：统一到一个 Postgres 实例，但 `rehearse` 库独立；admin 直接操作 `rehearse_settings`，不再做 HTTP 代理。**

- **数据库隔离**：同一个 Postgres 实例（compose 内的 `moyan-postgres`）上建两个库：`moyan` 与 `rehearse`。`moyan-backend` 连 `moyan`，`micro-rehearse-backend` 连 `rehearse`；`micro-admin-backend` 用 `ADMIN_MOYAN_DATABASE_URL` 与 `ADMIN_REHEARSE_DATABASE_URL` 两个连接池分别连接。职演的三张表 `rehearse_usage` / `rehearse_settings` / `rehearse_user_settings` 全部在 `rehearse` 库。
- **迁移**：
  - compose 的 `rehearse-db-init` 一次性容器幂等创建 `rehearse` 库（已有数据卷也会补建）；外部 Postgres 需人工执行一次 `CREATE DATABASE rehearse`。
  - 职演表结构由迁入后的 `micro-rehearse-backend` 的 sqlx 迁移管理（表与 SQL 不变，见配套设计稿），`micro-admin-backend` 不执行 DDL。
  - 上线前把职演现有库（SQLite 或外部 Postgres/Supabase）里的 `rehearse_settings`、`rehearse_usage`、`rehearse_user_settings` 数据导入 `rehearse` 库；`rehearse_settings` 只需保留最新的 `llm`、`rehearse` 两个键。
  - 若生产职演原本用 Supabase pooler，迁到 compose 内 Postgres 的 `rehearse` 库后，备份/高可用改由 `moyan-postgres` 的数据盘负责，需确认备份策略。
- **`rehearse_settings` 形状**（与职演代码逐字对齐，admin 直接写）：
  - 表结构：`key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`。
  - 键 `llm`：`{"base_url","api_key","model","temperature"}`，与墨言 `admin_settings.llm` 的 `LlmSettingsStored` 同形；读取时若 `base_url`/`api_key`/`model` 为空，按 `REHEARSE_LLM_*` → `OPENAI_*` 顺序补默认值，`temperature` 默认 `0.3`；`UpdateSettings` 写入时夹取到 `0.0..=2.0`。
  - 键 `rehearse`：`{"daily_turn_limit": u32, "enabled": bool}`；默认 `100` / `true`，上限 `100000`（admin 写入时 `min(100000)` 夹取），`daily_turn_limit = 0` 表示不限量。
- **RPC 行为**：
  - `RehearseSettingsService.GetSettings`：读 `rehearse_settings` 的 `llm` 与 `rehearse` 两个键，返回嵌套的 `settings` 消息（`daily_turn_limit`、`enabled`、`base_url`、`model`、`temperature`、`api_key_set`、`api_key_masked`）。
  - `RehearseSettingsService.UpdateSettings`：局部更新 `rehearse_settings`，接受可选配额字段（`daily_turn_limit`、`enabled`）和可选 LLM 字段（`base_url`、`api_key`、`model`、`temperature`、`clear_api_key`）；`daily_turn_limit` 上限夹取到 `100000`，`temperature` 夹取到 `0.0..=2.0`，空白 `api_key` 不覆盖已存值（清空需 `clear_api_key=true`），缺失字段保持原值。只写 `rehearse` 库，在本地事务内按需更新 `rehearse` / `llm` 键。
  - `SettingsService.UpdateLlmSettings`：只写墨言 `moyan` 库的 `admin_settings.llm`，返回墨言 LLM 设置。
  - `SettingsService.GetLlmSettings` 仍返回墨言设置；职演卡片用 `RehearseSettingsService.GetSettings` 展示自己的 LLM 状态。
- **跨库不做分布式事务**：LLM 表单沿用现有双写——先 `SettingsService.UpdateLlmSettings`（墨言库），再 `RehearseSettingsService.UpdateSettings`（职演库，只带 LLM 字段）；`clear_api_key` 同样调两次。一边失败不回滚另一边，前端保留“哪一边失败”的提示。配额卡片只调 `RehearseSettingsService.UpdateSettings`（只带配额字段）。
- **鉴权**：管理端 RPC 入口仍由网关校验 `X-Admin-Token`；管理端接口不再由 `micro-rehearse-backend` 提供。
- **Caddy**：删除 `moyan-admin/Caddyfile` 的 `/api/admin/settings/rehearse*` 分流，全部走网关。
- 职演后端本身也迁到 `micro-rehearse-backend`（配套设计稿）：`micro-rehearse-backend` 读写 `rehearse` 库的 `rehearse_usage` / `rehearse_user_settings` / `rehearse_podcast_translations`，并读取 `rehearse_settings`；`micro-admin-backend` 继续直接写 `rehearse_settings`，两者共用同一个 `rehearse` 库，不做服务间 RPC。

## 6. 前端改造（moyan-admin）

### 6.1 microCall

`src/api/client.ts` 用 `microCall(service, method, body, options)` 替代 `adminFetch(path)`：

```http
POST /api/v1
Micro-Service: micro-admin-backend
Micro-Method: VocabularyService.ListDecks
Content-Type: application/json
X-Admin-Token: <token>
Accept-Language: zh-CN
```

请求体为 proto3 JSON（camelCase）。`Accept-Language` 取 `document.documentElement.lang`，缺省 `zh-CN`；token 存于 `sessionStorage`（`moyan_admin_token`）。请求基址可用 `VITE_API_URL` 覆盖。

### 6.2 响应与错误处理

- **先看 HTTP 状态**：`401` → 清除 token 并跳转 `/login`（`redirectOnUnauthorized` 可关闭），并抛出网关 `detail`；其他非 2xx（网关/传输错误，`Micro-Error` JSON）→ 优先取 `detail`，否则取 `error.message`，兜底“请求失败 (status)”。
- HTTP 200 时再判断 `result`：不存在或 `result.errCode === 0` 视为成功（proto3 JSON 成功时通常省略 `result`）；`result.errCode !== 0` 即失败，抛 `ApiError(message, errCode, fields)`，现有页面 `catch` 里的 `message.error(err.message)` 直接 toast 后端文案。
- 不维护 `ERROR_MESSAGES` 或 `errCode → 文案` 映射；新增错误码时后端返回什么就显示什么。
- 词库导入校验失败（`42200` 且响应带 `errors`）时，`importVocabulary` 将 `ApiError` 转成 `ImportValidationError`，`ImportExportPage` 展示后端 `message` 与结构化错误行；普通场景仍 toast `message`。
- 下载类接口：模板/导出/字幕走 RPC 的 `bytes`/文本结果；音频由 `GetJobAudio` 返回 `downloadUrl`，再经 `downloadAdminFile` 请求 `/api/admin/files/...`（`fetch` 带 `X-Admin-Token` 与 `Accept-Language`，401 清 token 跳登录）。

### 6.3 类型迁移

线上协议按 proto3 JSON 使用 camelCase；`moyan-admin/src/api/admin.ts` 在 API 边界完成 camelCase ↔ snake_case 映射（与 `rehearse-app` 的 `rehearse-wire.ts` 同一做法），页面继续使用已有的 snake_case 领域类型。已删除 `parseEnvelope` 的 `{success, data}` 解包逻辑，直接读取响应消息字段；`ConfigEntry.valueJson` 字符串在边界与页面 JSON 对象互转。

设置页的 LLM 表单仍双写：先调 `SettingsService.UpdateLlmSettings`（墨言库），再调 `RehearseSettingsService.UpdateSettings`（职演库，只带 LLM 字段）；保留“墨言已保存，但职演写入失败”的提示。职演配额卡片单独调 `RehearseSettingsService.UpdateSettings`（只带配额字段）。

## 7. 部署与配置

### 7.1 micro-admin-backend 环境变量

| 变量 | 默认值 | 说明 |
| --- | --- | --- |
| `ADMIN_SERVICE_NAME` | `micro-admin-backend` | 注册服务名 |
| `ADMIN_SERVICE_VERSION` | `1.0.0` | 注册版本 |
| `ADMIN_MOYAN_DATABASE_URL` | 无（必填，缺省启动失败） | 指向 `moyan` 库，与 `moyan-backend` 同库 |
| `ADMIN_REHEARSE_DATABASE_URL` | 无（必填，缺省启动失败） | 指向 `rehearse` 库，与 `micro-rehearse-backend` 同库 |
| `ADMIN_CACHE_DIR` | `/data/podcast` | 音频缓存目录，与 `moyan-backend` 的 `PODCAST_CACHE_DIR` 指向同一卷 |
| `ADMIN_HTTP_ADDR` | `0.0.0.0:4325` | 内部 HTTP 附件下载端口 |
| `ADMIN_TOKEN` | 无（必填，缺省启动失败） | 仅用于 HTTP 下载端点校验 `X-Admin-Token`；compose 映射 `AUTH_ADMIN_TOKEN` |
| `ADMIN_YTDLP_PATH` | `yt-dlp` | yt-dlp 可执行文件 |
| `ADMIN_LLM_PROXY` | 无 | LLM 出站代理（无请求级 proxy 时使用） |
| `ADMIN_YTDLP_PROXY` / `MOYAN_YTDLP_PROXY` | 无 | yt-dlp 出站代理回退（也可由请求 `proxy` 字段覆盖） |
| `MICRO_TRANSPORT` | `grpc` | rust-micro transport |
| `MICRO_REGISTRY` | `mdns` | rust-micro 服务发现（框架读取） |
| `MICRO_SERVER_ADDRESS` | 框架默认 | rust-micro 监听地址；compose 设为 `0.0.0.0:0` 避免 mDNS 注册到 loopback |

数据读取的 env 兜底（仅在数据库对应字段为空时生效）：墨言 LLM 用 `ADMIN_LLM_*` / `MOYAN_LLM_*` / `OPENAI_*`，职演 LLM 用 `REHEARSE_LLM_*` / `OPENAI_*`，STT/TTS 用 `ADMIN_STT_*` / `ADMIN_TTS_*`（及 `MOYAN_*` 回退）。

### 7.2 micro-gateway 环境变量

| 变量 | 默认值 | 说明 |
| --- | --- | --- |
| `GATEWAY_AUTH_SERVICES` | `micro-admin-backend` | 需要管理端令牌的服务名列表，逗号分隔；置空不再校验管理令牌，但未列入其它名单的服务仍返回 403 |
| `GATEWAY_AUTH_HEADER` | `X-Admin-Token` | 鉴权头名 |
| `GATEWAY_AUTH_TOKEN` | 无（列表非空时必填；为空对受保护服务返回 503） | 管理令牌；compose 中映射 `AUTH_ADMIN_TOKEN` |
| `GATEWAY_USER_AUTH_SERVICES` | 代码默认空；compose 默认 `micro-rehearse-backend,micro-inkspeak-backend,agent-api` | 需要用户 JWT 校验的服务名列表 |
| `GATEWAY_PUBLIC_SERVICES` | 空 | 显式允许匿名访问的服务列表；默认拒绝未列名服务 |
| `GATEWAY_USER_AUTH_SERVICE` | `micro-auth-backend` | 用户 JWT 校验服务名 |
| `GATEWAY_MAX_BODY_BYTES` | `16777216`（16 MiB） | 请求体上限；超过返回 413 |
| `GATEWAY_LISTEN_ADDR` | `0.0.0.0:8080` | 网关监听地址 |

### 7.3 compose 与 Caddy

- `docker-compose.yml` / `docker-compose.prod.yml` 新增 `micro-admin-backend`：生产不发布宿主端口（本地 dev 映射 `4325:4325`），加入现有 bridge 网络，挂载共享数据卷，配置 `/health` healthcheck；依赖 `moyan-postgres`、`rehearse-db-init` 与 `micro-rehearse-backend`（healthy）。
- `micro-gateway` 配置 `GATEWAY_AUTH_SERVICES=micro-admin-backend`、`GATEWAY_AUTH_TOKEN=${AUTH_ADMIN_TOKEN:?}`、`GATEWAY_USER_AUTH_SERVICES=${GATEWAY_USER_AUTH_SERVICES:-micro-rehearse-backend,micro-inkspeak-backend,agent-api}`、`GATEWAY_PUBLIC_SERVICES=${GATEWAY_PUBLIC_SERVICES:-}`、`GATEWAY_USER_AUTH_SERVICE=${GATEWAY_USER_AUTH_SERVICE:-micro-auth-backend}`；依赖 `agent-api`、`micro-auth-backend`、`micro-admin-backend`、`micro-inkspeak-backend`。
- 数据库统一实例、库名隔离：`moyan-postgres` 上 `moyan` 库由 `moyan-backend` 迁移管理，`rehearse` 库由 `rehearse-db-init` 幂等创建、`micro-rehearse-backend` 启动时执行 sqlx 迁移。`micro-admin-backend` 用 `ADMIN_MOYAN_DATABASE_URL` / `ADMIN_REHEARSE_DATABASE_URL` 连接两个库，不执行 DDL。Go `rehearse-backend` 不再部署，`rehearse-data` 卷移除。
- 共享音频缓存：`moyan-backend` 与 `micro-admin-backend` 都挂载 `${MOYAN_DATA_DIR:-./moyan-backend/data}:/data:Z`（dev 与 prod 一致），分别设置 `PODCAST_CACHE_DIR=/data/podcast` 与 `ADMIN_CACHE_DIR=/data/podcast`（共享 `/data/podcast`）。
- `moyan-admin/Caddyfile`：`/api/admin/files/*` → `micro-admin-backend:4325`（置于 `/api/*` 之前）；其余 `/api/*` → `micro-gateway:8080`；`moyan-admin/vite.config.ts` 本地代理同规则；旧的 `/api/admin/settings/rehearse*` 分流已删除。
- `moyan-backend`：已删除 `routes/admin.rs`、`controllers/admin.rs`、`middleware/admin_auth.rs` 与 `/api/admin` 挂载，也移除了采集 worker 启动；保留业务接口与 `admin_settings`/`app_configs` 读取方，JWT 校验改调 `micro-auth-backend`。
- `micro-gateway` 通过 `MICRO_REGISTRY=mdns` 发现 `micro-admin-backend`；`micro-auth-backend` / `micro-admin-backend` / `micro-rehearse-backend` 在 compose 设 `MICRO_SERVER_ADDRESS=0.0.0.0:0`（`agent-api` 固定 `0.0.0.0:4325`），避免容器内 mDNS 注册 loopback 导致网关 503。

## 8. 实施阶段

以下阶段均已在 2027-01-02 落地：

1. ✅ **契约**：已写 `proto/common/v1/result.proto` 与 `proto/admin/v1/*.proto`，接 `micro-build` + `build.rs`，更新 `AGENTS.md` 与 `Cargo.toml`。
2. ✅ **网关鉴权**：`micro-gateway` 已加 `GATEWAY_AUTH_*`、`GATEWAY_USER_AUTH_SERVICES`、`GATEWAY_PUBLIC_SERVICES` 与 `forward` 前置校验，默认拒绝未列名服务；测试覆盖默认拒绝 403、缺 token 401、错 token 401、未配置 503、别名/大小写不可绕过、策略优先级、`micro-auth-backend` 不暴露、`Accept-Language` 本地化、重复 header 拒绝、自定义 header 名等。
3. ✅ **骨架**：`config`、`domain::{errors,i18n}`、`repository`（`PostgresStore` 双连接池 + `MemoryStore`）、`handler`、`server` 已落地；测试用 memory registry/transport。
4. ✅ **只读切流**：`ListDecks`、`ListCards`、`ListUsers`、`GetUser`、`Get*Settings`、`ListConfigs`、`ListJobs`、`GetJob` 等已完成并经网关联调；前端改 `microCall` + camelCase；Caddy/Vite 指向网关。
5. ✅ **写接口**：deck/card CRUD、用户修改、设置更新（Coach 为局部更新）、config upsert/delete、词库导入导出已完成。
6. ✅ **职演并库**：`rehearse-db-init` 建 `rehearse` 库；由 `micro-rehearse-backend` 接管职演表与迁移；`RehearseSettingsService` 直接读写 `rehearse_settings`；前端 LLM 表单保持双写。
7. ✅ **采集与文件**：worker 已迁入并带启动恢复；共享音频缓存卷与 `micro-admin-backend` HTTP 附件端点已落地并经测试/联调。
8. ✅ **收尾**：已删除 `moyan-backend` 旧 `/api/admin` 路由/控制器/中间件与采集 worker 启动，删除 Caddy 旧分流；更新 compose、README、CI、健康检查；`AGENTS.md`/README 包含 `micro describe` 与调用示例；删除退役 Go `rehearse-backend` 的 `go-checks.yml`。

回滚：旧 `/api/admin` 路由已从当前源码删除；需要回滚时重新部署迁移前的 `moyan-backend` 镜像、恢复 `moyan-admin` 旧 Caddy/Vite 分流，并保留 `moyan`/`rehearse` 两库（表结构未改，数据兼容，无需回滚 schema）。

## 9. 遗留约束与运维风险

- **共享音频缓存卷**：两个容器必须挂同一宿主机目录（`MOYAN_DATA_DIR`）且都使用 `/data/podcast`，否则会出现重复下载或 404。当前 compose 已统一；已有缓存可重建。
- **共享实例、库名隔离**：三个服务共用一个 Postgres 实例，但 `moyan` / `rehearse` 两库独立；`micro-admin-backend` 同时持有两个库连接，schema 变更必须同时考虑所有读写方；`rehearse_settings` 的 `llm` / `rehearse` JSON 形状必须与职演代码保持一致。
- **跨库一致性**：`moyan` 与 `rehearse` 是两个 database，LLM 双写无法用单个事务保证；一边成功一边失败时保留现有提示，不做自动回滚。
- **职演并库与备份**：`rehearse` 库由 `rehearse-db-init` 幂等创建，表由 `micro-rehearse-backend` 的 sqlx 迁移管理；若生产原用外部 Postgres/Supabase，迁入 compose 内 `moyan-postgres` 后备份/高可用改由该实例数据盘承担，需确认备份策略；`micro-admin-backend` 不执行 DDL。
- **前端破坏性变更**：字段命名与信封结构已一次性切换到 proto3 JSON + `common.v1.Result`，没有与旧 REST `/api/admin` 混用路径；改契约需同步更新 `moyan-admin/src/api/admin.ts`。
- **网关 16 MiB / base64**：xlsx 过大时同样会超限；必要时提高 `GATEWAY_MAX_BODY_BYTES` 或改为 HTTP 上传/下载。
- **采集 worker 单副本**：`micro-admin-backend` 不能横向扩容到多副本，否则同一任务可能被重复处理；启动恢复与暂停逻辑已有 stub 流程测试覆盖（`tests/admin.rs`）。
- **网关鉴权边界**：网关只保护 HTTP 前门，集群内直连 `micro-admin-backend` 的 gRPC 不受保护；生产依赖不发布宿主端口 + 内部网络隔离（dev 映射 4325 仅本机），后续需要时补 mTLS 或服务级校验。
- **鉴权错误形态**：网关鉴权失败是 HTTP 401/503 + `Micro-Error`，handler 业务失败是 HTTP 200 + `Result`；前端必须两条路径都处理（§6.2）。
