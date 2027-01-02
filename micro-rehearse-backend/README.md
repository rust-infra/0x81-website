# micro-rehearse-backend

职演（Rehearse）后端：proto-first rust-micro RPC + 内部 HTTP 兼容层。

## RPC 服务

| Service | 方法 |
| --- | --- |
| `CoachService` | `WhoAmI`、`GetQuota`、`Turn`、`Summary`、`Translate`、`DraftScenario` |
| `ScenarioService` | `ListScenarios` |
| `MaterialService` | `Profile` |
| `UserSettingsService` | `GetSettings`、`UpdateSettings` |
| `PodcastService` | `GetTranslations`、`GenerateTranslations`、`CreateClip`、`GetClip` |
| `HealthService` | `Health` |

RPC 身份来自网关注入的 `X-User-Id` / `X-User-Email` / `X-User-Name` / `X-User-Status`；本服务不验 JWT、不持有 `AUTH_JWT_SECRET`。缺失 `X-User-Id` 按内部错误处理。

限流由 `micro-gateway` 通过共享 Redis（`micro-redis`）按 `(Micro-Service, Micro-Method, userId)` 执行：`/api/v1` RPC 用 `GATEWAY_RATE_LIMITS`（如 `PodcastService.GenerateTranslations` 6 次/分钟、`CoachService.Translate` 60 次/分钟）；`/api/rehearse/*` 兼容 HTTP 端点由 `rehearse-web` Caddy 先 `forward_auth` 到 `micro-gateway:8081`，使用 `GATEWAY_HTTP_RATE_LIMITS`（method 为 `http.<方法>.<路径>`）。本服务内不保留进程内 `RateLimiter`。

业务错误放在各响应的 `common.v1.Result`（字段号 `100`）：`errCode` 是语言无关的 5 位错误码；`message` 按 `Accept-Language` 渲染（`zh` / `zh-*` → 中文，`en` / `en-*` / 缺失 → 英文）。旧 REST 兼容层返回的 `{success:false,error:{code,message}}` 同样按 `Accept-Language` 本地化。

## 内部 HTTP（`REHEARSE_HTTP_ADDR`，默认 `0.0.0.0:4324`）

- `GET /health`：返回 `status`、`database`、`dialect`、`database_defaulted`。
- 旧 REST 兼容层：`/api/rehearse/*`（`whoami`、`scenarios`、`quota`、`turn`、`summary`、`interpret/translate`、`scenario/draft`、`material/profile`、`settings`、`podcast/translations*`）。
- 兼容层通过 `AUTH_SERVICE_URL` 调用 `micro-auth-backend` 内部 `POST /internal/auth/verify` 校验 Bearer JWT（默认 `http://micro-auth-backend:4331`）；未配置时 fail closed（503）。
- `POST /api/rehearse/material/text`：multipart 上传；`images` 优先走视觉 OCR，否则解析第一份 `docs`（仅 `.pdf` / `.docx`，10 MiB 上限，全程内存处理）。
- 数字人代理：`POST /api/rehearse/podcast/clips`、`GET /api/rehearse/podcast/clips/{key}`、`GET /api/rehearse/podcast/clips/{key}/video`（支持 `Range`，响应体流式转发）、`GET /api/rehearse/podcast/poster`（流式转发）；上游未配置时返回 503。

## 数据库

连接 `moyan-postgres` 的 `rehearse` 库，启动时执行 `migrations/`（表结构沿用 Go 版）：

- `rehearse_usage`
- `rehearse_settings`
- `rehearse_user_settings`
- `rehearse_podcast_translations`

## 环境变量

| 变量 | 必填 | 说明 |
| --- | --- | --- |
| `REHEARSE_DATABASE_URL` | 是 | 指向 `rehearse` 库（兼容 `DATABASE_URL`） |
| `REHEARSE_HTTP_ADDR` | 否 | 默认 `0.0.0.0:4324` |
| `REHEARSE_LLM_BASE_URL` / `REHEARSE_LLM_API_KEY` / `REHEARSE_LLM_MODEL` | 否 | LLM 兜底配置；`rehearse_settings.llm` 为权威 |
| `AUTH_SERVICE_URL` | HTTP 兼容层需要 | 默认 `http://micro-auth-backend:4331`；用于校验旧 REST/multipart/视频/海报请求的 JWT |
| `DIGITAL_HUMAN_URL` | 否 | 数字人片段服务；为空时片段接口返回 503，配置后代理 `/v1/clips`、`/v1/clips/{key}`、`/v1/clips/{key}/video`、`/v1/poster` |
| `MICRO_TRANSPORT` / `MICRO_REGISTRY` | 否 | 默认 `grpc` / `mdns` |

## 错误本地化

- `domain/i18n.rs` 维护 `Locale` 解析、`MessageKey` 中英文消息目录与参数渲染。
- 领域层只返回 `MessageKey` + 参数；日志保持英文规范消息与 `errCode`，不记录本地化文案。
- RPC handler 从 `Context` 读取 `Accept-Language`；内部 HTTP 由 task-local 中间件注入 locale。
- `errCode`、`fields.reason`（如 `coach_quota_exceeded`、`vision_not_supported`）保持语言无关。

## 验证

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```
