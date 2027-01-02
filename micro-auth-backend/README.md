# micro-auth-backend

用户认证与 JWT 独立服务：proto-first `auth.v1.AuthService` RPC、公开 HTTP `/api/auth/*`，
以及独立内部 HTTP `/internal/auth/verify`。

## RPC

| 方法 | 说明 |
| --- | --- |
| `AuthService.VerifyToken` | 校验 HS256 JWT，校验 `exp`、`status == "active"`；失败返回 `rust_micro::Error` 401。供 `micro-gateway` 调用。 |
| `AuthService.Health` | 服务健康检查。 |

## 公开 HTTP（`AUTH_HTTP_ADDR`，默认 `0.0.0.0:4326`）

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/api/auth/google/callback?code=` | Google OAuth 回调 |
| `POST` | `/api/auth/google/mobile` | Google 移动端登录 |
| `POST` | `/api/auth/kimi/device` | Kimi Device Flow 发起 |
| `POST` | `/api/auth/kimi/token` | Kimi Device Flow 轮询换 token |
| `POST` | `/api/auth/telegram` | Telegram Mini App 登录 |
| `GET` | `/api/auth/me` | 当前用户（Bearer JWT） |
| `GET` | `/api/auth/stats` | 当前用户统计（Bearer JWT） |
| `GET` | `/health` | 存活探针 |

登录接口保持 `{success, data}` / `{success:false, error}` JSON 形状。

## 内部 HTTP（`AUTH_INTERNAL_HTTP_ADDR`，默认 `0.0.0.0:4331`）

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `POST` | `/internal/auth/verify` | 内部 Bearer token 校验（供 micro-inkspeak-backend / micro-rehearse-backend 的 HTTP 兼容层调用） |
| `GET` | `/health` | 存活探针 |

`AUTH_INTERNAL_HTTP_ADDR` 只应在 compose 内网监听，不对 `auth.0x81.uk` 或 `edge-gateway` 暴露。

## 环境变量

| 变量 | 必填 | 说明 |
| --- | --- | --- |
| `AUTH_DATABASE_URL` | 是 | 指向 `moyan` 库（`users` 表） |
| `AUTH_JWT_SECRET` | 是 | 沿用现有 HS256 密钥，仅本服务持有 |
| `AUTH_HTTP_ADDR` | 否 | 默认 `0.0.0.0:4326` |
| `AUTH_INTERNAL_HTTP_ADDR` | 否 | 默认 `0.0.0.0:4331`；仅内部 `/internal/auth/verify` 使用 |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` / `GOOGLE_REDIRECT_URL` | 否 | Google OAuth |
| `GOOGLE_MOBILE_CLIENT_ID` / `GOOGLE_MOBILE_CLIENT_SECRET` / `GOOGLE_MOBILE_REDIRECT_URL` | 否 | Google 移动端 OAuth |
| `AUTH_GOOGLE_TOKEN_URL` / `AUTH_GOOGLE_USERINFO_URL` | 否 | 测试覆盖用；默认 Google 官方地址 |
| `AUTH_KIMI_BASE_URL` | 否 | 默认 `https://auth.kimi.com`；兼容 `MOYAN_KIMI_BASE_URL` |
| `TELEGRAM_BOT_TOKEN` | 否 | Telegram Mini App 登录 |
| `AUTH_MOYAN_INTERNAL_URL` | 否 | 配置后登录时调用 `micro-inkspeak-backend` 的 `POST /internal/users/ensure`（默认 `http://micro-inkspeak-backend:4330`） |
| `AUTH_MOYAN_INTERNAL_TOKEN` | 否 | 调用上述内部接口的 Bearer token |
| `MICRO_TRANSPORT` / `MICRO_REGISTRY` | 否 | 默认 `grpc` / `mdns` |

## 验证

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```
