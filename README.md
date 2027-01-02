# 0x81-website

Host 分流网关 + 多个产品站点与服务：

| 域名 | 服务 | 说明 |
|------|------|------|
| `0x81.uk` / `www.0x81.uk` | `0xindex` | 产品索引站（`ai.0x81`） |
| `tact.0x81.uk` | `website` | tact 产品落地页 |
| `crab.0x81.uk` | `crab-web` | CrabBridge 产品落地页 |
| `rust-micro.0x81.uk` | `micro-web` | **rust-micro 产品落地页**。go-micro v5 的地道 Rust 移植（`micro-web/`，Astro 静态站，端口 `4326`） |
| `memory.0x81.uk` | `memory-web` | **auto-memory-rs 产品落地页**。本地优先的 Rust 知识库，Obsidian Markdown 经 SQLite 与 MCP 提供给 AI Agent（`memory-web/`，Astro 静态站，端口 `4327`） |
| `inkspeak.0x81.uk` | `inkspeak-web` | **InkSpeak 产品落地页 / 媒体 API**。暖纸 / 暮色双主题、中英双语（`inkspeak-web/`，Astro 静态站 + Caddy，端口 `4328`）；`/api/*` → `micro-inkspeak-backend:4330` 二进制/multipart 兼容端点 |
| `moyan.0x81.uk` | `moyan-web` | **墨言打字训练**（`/type`、`/mistakes`、`/login`）；`/api/v1` → `micro-gateway:8080`，`/api/auth/*` → `micro-auth-backend:4326`，其余业务已迁到 InkSpeak |
| `admin-moyan.0x81.uk` | `moyan-admin` | 墨言 / 职演管理后台（`:5001`；`/api/admin/files/*` → `micro-admin-backend:4325`，其余 `/api/*` → `micro-gateway:8080`）。旧名 `admin.moyan.0x81.uk` 也路由到 5001 |
| `auth.0x81.uk` | `micro-auth-backend` | **统一登录 / JWT 入口**。独立 auth 服务公开 HTTP `:4326`、内部校验 `:4331`（均不经前端）；Google / Kimi / Telegram 登录、`/api/auth/*` 与 `AuthService.VerifyToken` 都在这里。设计见 `docs/superpowers/specs/2027-01-02-micro-auth-backend-design.md` |
| `rehearse.0x81.uk` | `rehearse-web` | **职演 Web / API**。域名指向 Caddy（`rehearse-web`，容器内部监听 `:4324`）：`/api/v1` → `micro-gateway:8080`，`/api/rehearse/*` → `micro-rehearse-backend:4324`，`/api/auth/*` → `micro-auth-backend:4326`，其余路径是 Expo Web 产物（Telegram Mini App）。设计见 `docs/superpowers/specs/2027-01-02-micro-rehearse-backend-design.md` |
| `docker.0x81.uk` | `portainer` | Docker 管理面板（Portainer，容器内 HTTP `:9000`，不对外发布宿主机端口）。经 `edge-gateway` 反代；**必须套 Cloudflare Access**（挂 `docker.sock` = 宿主机 root 等价） |
| `prometheus.0x81.uk` | `prometheus` | 监控查询 UI（Prometheus 自带页面，容器内 HTTP `:9090`，不对外发布宿主机端口）。抓取 `edge-gateway:9100`；UI 经 `edge-gateway` 反代，**必须套 Cloudflare Access** |
| `api.0x81.uk` | `micro-gateway` | **通用 API 公网入口**。`ANY /api/v1` 按 `Micro-Service` / `Micro-Method` header 路由；**默认拒绝未配置策略的服务（403）**，仅放行 `GATEWAY_AUTH_SERVICES` / `GATEWAY_USER_AUTH_SERVICES` / `GATEWAY_PUBLIC_SERVICES` 中的服务，并执行鉴权与限流。不发布宿主机端口 |
| `agent.0x81.uk` | `micro-gateway` → `agent-api` | **Agent API**。`micro-gateway` 暴露 HTTP `ANY /api/v1`，要求用户 JWT 后经 rust-micro gRPC transport 转发给 `agent-api`（Tact agent，内部 `:4325`）。两者都不发布宿主机端口 |

## 架构

可视化架构图见 [`docs/architecture.svg`](docs/architecture.svg)。

```text
Internet / 浏览器 / App / Telegram Mini App
        │ HTTPS
        ▼
Cloudflare（Proxied / Full (strict) / Always Use HTTPS）
        │
        ▼
edge-gateway :80/:443（Caddy：Host 路由 / TLS / 流式反代 / CORS / 压缩）
  ├─ 0x81.uk / www.0x81.uk        → 0xindex :4320（Astro/Bun）
  ├─ tact.0x81.uk                 → website :4321（Astro/Bun）
  ├─ crab.0x81.uk                 → crab-web :4322（Astro/Bun）
  ├─ rust-micro.0x81.uk           → micro-web :4326（Caddy）
  ├─ memory.0x81.uk               → memory-web :4327（Caddy）
  ├─ inkspeak.0x81.uk             → inkspeak-web :4328（Caddy；/api/* → micro-inkspeak-backend :4330）
  ├─ moyan.0x81.uk                → moyan-web :5000（Caddy）
  ├─ auth.0x81.uk                 → micro-auth-backend :4326（统一登录 / JWT；内部校验 :4331）
  ├─ api.0x81.uk                  → micro-gateway :8080（通用 /api/v1）
  ├─ agent.0x81.uk                → micro-gateway :8080（Agent 专用别名）
  ├─ admin-moyan.0x81.uk          → moyan-admin :5001（Caddy）
  ├─ rehearse.0x81.uk             → rehearse-web :4324（Caddy）
  ├─ docker.0x81.uk               → portainer :9000（必须 Cloudflare Access）
  └─ prometheus.0x81.uk           → prometheus :9090（必须 Cloudflare Access）

API 请求路径：
  api.0x81.uk / agent.0x81.uk
  admin-moyan Caddy /api/*
  rehearse-web Caddy /api/v1
  moyan-web Caddy /api/v1
        └──► micro-gateway :8080（按 Micro-Service / Micro-Method 路由）
               ├─ 未列入任何策略名单 → 403（默认拒绝）
               ├─ 管理端 X-Admin-Token 校验 → micro-admin-backend（RPC + :4325 音频下载）
               ├─ 用户 JWT：调 micro-auth-backend VerifyToken → 注入 X-User-* → micro-rehearse-backend（RPC + :4324 兼容 HTTP）
               ├─ 用户 JWT：调 micro-auth-backend VerifyToken → 注入 X-User-* → micro-inkspeak-backend（InkSpeak + 墨言打字 RPC + :4330 兼容 HTTP）
               ├─ 用户 JWT：调 micro-auth-backend VerifyToken → 注入 X-User-* → agent-api :4325（Tact agent，gRPC transport）
               ├─ 限流：Redis 固定窗口，按 (Micro-Service, Micro-Method, userId) 计数
               └─ 显式 GATEWAY_PUBLIC_SERVICES → 匿名转发（默认空）
  Caddy 直连兼容端点（/api/admin/files/*、/api/rehearse/*、/api/*、/api/auth/*）
        └──► forward_auth micro-gateway :8081（复用同一 Redis 限流器，method=http.<方法>.<路径>）
               └──► 对应后端 HTTP 兼容端点（multipart / 音视频 / 音频下载 / 登录）

持久层
  ├─ Postgres moyan-postgres
  │    ├─ database `moyan`    ← micro-auth-backend / micro-admin-backend / micro-inkspeak-backend（原 moyan 数据保留）
  │    └─ database `rehearse` ← micro-rehearse-backend / micro-admin-backend（rehearse_settings）
  ├─ Redis micro-redis        ← micro-gateway 限流计数（共享固定窗口，TTL 到期自动清理）
  └─ 共享缓存卷 `/data/podcast` ← micro-admin-backend / micro-inkspeak-backend
```

Caddy 内部分流：

- `moyan-admin`：`/api/admin/files/*` 先 `forward_auth micro-gateway:8081` 限流，再直连 `micro-admin-backend:4325`；其余 `/api/*` → `micro-gateway:8080`。
- `rehearse-web`：`/api/v1` → `micro-gateway:8080`；`/api/rehearse/*`、`/api/auth/*` 先 `forward_auth micro-gateway:8081` 限流，再分别反代到 `micro-rehearse-backend:4324`、`micro-auth-backend:4326`。
- `inkspeak-web`：`/api/*` 先 `forward_auth micro-gateway:8081` 限流，再直连 `micro-inkspeak-backend:4330`；其余是静态站页面。
- `moyan-web`：`/api/v1` → `micro-gateway:8080`；`/api/auth/*` 先 `forward_auth micro-gateway:8081` 限流，再直连 `micro-auth-backend:4326`；其余 `/api/*` 返回 404。

旧名 `admin.moyan.0x81.uk` 网关仍收、同样路由到 `moyan-admin:5001`，但它已无 DNS 记录
（现状见「管理后台的域名与 TLS」）。

基础镜像默认走华为云 SWR 转发的 Docker Hub（`swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/...`），避免直连 docker.io / DaoCloud 超时或 401。

### 仓库结构

```
0x81-website/
├── edge-gateway/     # 入口网关（Caddy 2 :80/:443；路由与缓存策略见 Caddyfile）
├── 0xindex/          # 主站 ai.0x81（Astro → Bun :4320）
├── website/          # tact 站（Astro → Bun :4321）
├── crab-web/         # CrabBridge 站（Astro → Bun :4322）
├── micro-web/        # rust-micro 站（Astro → Caddy :4326）
├── memory-web/       # auto-memory-rs 站（Astro → Caddy :4327）
├── inkspeak-web/     # InkSpeak 站（Astro → Caddy :4328）
├── moyan-web/        # 墨言打字前端（Vite → Caddy :5000；只保留 /type、/mistakes、/login）
├── moyan-admin/      # 墨言管理后台（Vite → Caddy :5001）
├── inkspeak-app/     # InkSpeak App（Flutter；iOS / Android）
├── micro-auth-backend/     # 统一登录 / JWT 服务（rust-micro；公开 HTTP :4326 / 内部 :4331）
├── micro-admin-backend/    # 墨言 / 职演管理端 RPC + 音频附件（rust-micro；内部 HTTP :4325）
├── micro-rehearse-backend/ # 职演新后端（rust-micro RPC + 内部 HTTP :4324）
├── micro-inkspeak-backend/ # InkSpeak + 墨言打字 API（rust-micro RPC + 内部 HTTP :4330）
├── rehearse-backend/       # 已退役 Go 实现（仅保留源码回滚，不再部署）
├── rehearse-app/     # 职演 App（Expo / React Native；设计稿在 design/）
├── agent-api/        # Agent API（rust-micro gRPC transport + Tact agent；内部 :4325）
├── micro-gateway/    # HTTP /api/v1 → gRPC 协议网关（内部 :8080；用户 JWT 由它调 auth 校验并注入身份头）
├── monitoring/       # Prometheus 抓取配置
├── promo-video/      # 竖版演示视频模板（Remotion + 模拟器录屏）
├── archive/          # 已退役项目归档（含旧 Expo 版 moyan-app）
├── docs/             # 设计稿与实现计划
└── docker-compose.yml
```

### 请求路径

1. 流量进入 `edge-gateway:80/:443`（生产 TLS 终止用 Cloudflare Origin Certificate；本地 dev 走 `Caddyfile.http` 仅 HTTP :80）
2. Caddy 按 Host 路由到对应上游（`edge-gateway/Caddyfile` 的 `import https_*` 列表；`routes.caddy` 提供共享片段）
3. 转发时默认将 `Host` 改写为 `localhost:<port>`；Portainer / Prometheus 保留原始 `Host`
4. 请求体经 `request_body { max_size }` 流式限制（`EDGE_GATEWAY_MAX_BODY_BYTES` 默认 32 MiB，超限 413）；请求/响应均流式转发
5. 响应注入 `Cache-Control`，带宽松 CORS 头（预检 `OPTIONS` 直接 204），并用 `encode zstd gzip` 压缩
6. JSON access log 记录 `request.host` / `request.method` / `request.uri` / `status` / `duration`（`Authorization`/`Cookie` 默认脱敏为 `REDACTED`）

Compose 环境变量：

- `PROXY_UPSTREAM_HOST_INDEX=0xindex`
- `PROXY_UPSTREAM_HOST_TACT=website`
- `PROXY_UPSTREAM_HOST_CRAB=crab-web`
- `PROXY_UPSTREAM_HOST_MOYAN=moyan-web`
- `PROXY_UPSTREAM_HOST_MOYAN_ADMIN=moyan-admin`
- `PROXY_UPSTREAM_AUTH=micro-auth-backend`（统一登录入口，公开 HTTP 4326；内部校验 4331）
- `PROXY_UPSTREAM_HOST_REHEARSE=rehearse-web`（职演 Web/API 入口；容器内部监听 4324，`/api/v1` 再反代到 gateway）
- `PROXY_UPSTREAM_HOST_DOCKER=portainer`（Docker 管理面板；端口写死 9000，不发布宿主机端口）
- `PROXY_UPSTREAM_HOST_PROMETHEUS=prometheus`（Prometheus UI/API；端口写死 9090，不发布宿主机端口）
- `EDGE_GATEWAY_MAX_BODY_BYTES=33554432`（请求体上限，字节；响应流不缓冲）
- `edge-gateway` 在容器内网固定 `:9100/metrics` 暴露 Prometheus 指标，不发布宿主机端口
- `PROXY_UPSTREAM_HOST_API=micro-gateway`（通用 micro-gateway 公网入口；HTTP `/api/v1` 按服务路由，响应固定 `no-store`）
- `PROXY_UPSTREAM_HOST_AGENT=micro-gateway`（Agent API 专用别名；HTTP `/api/v1` 由 micro-gateway 转成 gRPC 再打给 agent-api）
- `PROXY_UPSTREAM_HOST_MICRO=micro-web`（rust-micro 产品站；端口写死 4326）
- `PROXY_UPSTREAM_HOST_MEMORY=memory-web`（auto-memory-rs 产品站；端口写死 4327）
- `PROXY_UPSTREAM_HOST_INKSPEAK=inkspeak-web`（InkSpeak 产品站；端口写死 4328）

### 网关横切能力

| 能力 | 说明 |
|------|------|
| Host 路由 | `0x81.uk` → 4320，`tact` → 4321，`crab` → 4322，`rust-micro` → 4326，`memory` → 4327，`inkspeak` → 4328，`moyan` → 5000，`admin-moyan` → 5001，**`auth` → 4326（micro-auth-backend）**，**`rehearse` → 4324（rehearse-web；内部再分流 gateway / rehearse / auth）**，**`docker` → 9000（portainer，内部 HTTP）**，**`prometheus` → 9090（监控查询 UI）**，**`api` → 8080（micro-gateway 通用入口）**，**`agent` → 8080（micro-gateway → agent-api 专用别名）**。Caddy 同时处理 HTTP/1.1 `Host` 与 HTTP/2 `:authority`；未匹配域名的 HTTPS 请求只有 `/health` 200，其余 404 |
| TLS | Caddy 监听 443，加载 `TLS_CERT_PATH` / `TLS_KEY_PATH`（Cloudflare Origin Certificate）；证书缺失或错误时容器启动失败（fail closed），本地 dev 用 `Caddyfile.http` 仅 HTTP |
| 压缩 | `encode zstd gzip`（标准 Caddy 不含 brotli；Cloudflare 侧负责客户端压缩） |
| CORS | 预检 `OPTIONS` 返回 204 + 宽松头；正常响应带 `Access-Control-Allow-Origin: *` |
| 缓存头 | `/_astro/*` 一年 `immutable`；HTML / 无扩展名 `max-age=60, must-revalidate`；图片/字体一天；其它 60 秒；错误与 `api`/`agent`/`docker`/`prometheus` 固定 `no-store` |
| 耗时日志 | Caddy JSON access log：`request.host` / `request.method` / `request.uri` / `status` / `duration`；敏感头默认 `REDACTED` |
| 指标 | `edge-gateway:9100/metrics`（仅 Compose 内网）暴露 Caddy Prometheus 指标（`caddy_http_*`），由 Prometheus 抓取 |
| 请求体/流式 | 流式反代；`EDGE_GATEWAY_MAX_BODY_BYTES` 默认 32 MiB，超限 413；支持 WebSocket / SSE（原 website-rs 不支持 upgrade） |
| 健康检查 | `GET /health` |

### HTTPS（Cloudflare Full (strict)）

1. Cloudflare → SSL/TLS → **Origin Server** → Create Certificate，覆盖 `0x81.uk, *.0x81.uk`
2. 证书存为 `certs/origin.pem`，私钥存为 `certs/origin-key.pem`（`certs/` 已 gitignore，不入库）。
   Cloudflare 下载页给的两个文件默认叫 `example.com.pem` / `example.com.key`，要**按内容**改名：
   `example.com.pem` → `certs/origin.pem`，`example.com.key` → `certs/origin-key.pem`
   （私钥以 `-----BEGIN PRIVATE KEY-----` 开头；**别把 pem 改名成 key**）
3. 放上服务器（证书和仓库根 `.env` 一样是**纯手工部署件**：不进 git、也不进 release 资产，
   见「环境变量（仓库根 `.env`）」）。
   本仓库在这台服务器上的部署目录就是 `/root/Projects/0x81-website`，compose 只挂它的
   `./certs`，所以证书必须落在**那个**目录的 `certs/` 里：
   ```bash
   scp certs/origin.pem certs/origin-key.pem <server>:/root/Projects/0x81-website/certs/
   ssh <server> 'chmod 600 /root/Projects/0x81-website/certs/origin-key.pem'
   ssh <server> 'cd /root/Projects/0x81-website && docker compose restart edge-gateway'
   ```
   ⚠️ 路径写错时 docker 会把不存在的宿主目录新建出来，Caddy 读不到证书会直接启动失败（fail closed）。
   只重启 `docker compose up -d` 也不够——挂载内容变化不触发重建，要 `restart edge-gateway`。
4. `docker compose up -d` 后 Caddy 在 443 提供 HTTPS（80 只做健康检查与跳 HTTPS），然后**跑一次自检**：`scripts/check-tls.sh`
   （本地开发不需要证书，用 `--allow-http` 让它只告警）
5. Cloudflare SSL/TLS 加密模式切到 **Full (strict)**，并开启 **Always Use HTTPS**

Cloudflare Origin Certificate 有效期最长 15 年，**不需要续期自动化**，只有换证书时才走上面第 3 步。

⚠️ 生产 `Caddyfile` 固定加载 `/certs/origin.pem` 与 `/certs/origin-key.pem`，缺证书或内容错误时
容器直接启动失败，不再像旧 `website-rs` 那样静默退回仅 HTTP。compose 挂载一个不存在的宿主目录时
docker 会自己建一个空目录，所以"`certs/` 目录存在"**不代表**"证书在里面"；把 `origin.pem` 复制成
`origin-key.pem` 也是换证书时的常见错位。`scripts/check-tls.sh` 会依次检查宿主侧文件是否存在 →
`openssl` 校验确实是私钥且与证书配对 → 容器状态与日志 → 容器内 https 探针，并给出对应修法。

## 前端应用

构建模式相同：**Docker 多阶段 = `npm install` → `astro build` → Caddy 直接托管 `dist/`**。

Dockerfile 默认使用官方镜像名（前端与 `edge-gateway` 用 `node:20-alpine` / `caddy:2-alpine`；Rust 服务 `agent-api` / `micro-gateway` / `micro-auth-backend` / `micro-admin-backend` / `micro-rehearse-backend` / `micro-inkspeak-backend` 固定 `rust:1.99-bookworm`，`x402-gateway` 固定 `rust:1.85`，runtime 是 `debian:trixie-slim`）。如果本机 Docker 已配置阿里云等镜像加速器，会自动生效；如需指定自定义镜像源，也可通过 build args 覆盖。

⚠️ `DEBIAN_IMAGE` 不要跨服务统一覆盖：`edge-gateway`/前端不消费该参数；Rust 服务按各自 Dockerfile 使用 `debian:trixie-slim`。`.github/workflows/docker-build.yml` 因此是按服务分别传这个参数的。

### 产品站分享按钮约定（默认）

新建或重做任何前端站时，默认加一个悬浮分享按钮（除非明确不做）：

- 固定在右下角，移动端避开 safe-area；点击打开分享面板。
- 面板包含复制当前页面链接、系统分享（`navigator.share` 可用时）、X / Telegram / 微博；支持点击外部与 Esc 关闭，打开后聚焦首个操作，关闭后焦点回到按钮。
- 按钮与面板沿用站点自己的视觉语言；文案放在 i18n 的 `shareFab` 键，中英文同步。
- 验收：1440 / 390 / 320 不遮挡关键操作、不横向溢出，复制、社交链接、原生分享与关闭交互正常。

参考实现：`memory-web`、`website`、`crab-web`、`micro-web`、`inkspeak-web`、`0xindex` 的 `ShareFab.astro`。

### `0xindex`（产品索引）

```
0xindex/src/
├── pages/index.astro      # /    EN
├── pages/zh/index.astro   # /zh  ZH
├── data/products.ts       # 产品目录
├── i18n/{en,zh}.json      # 文案
└── components/            # Nav · Hero · ProductMatrixIDE · Footer
```

- 品牌：`ai.0x81`，matrix-first（青黑 IDE）
- tact / crab 外链到各自产品站
- 改产品需同步：`products.ts` + `en.json` + `zh.json`（`products.<id>.blurb`）

### `website`（tact）

- 暖纸底色 + Tact 蓝的产品官网：`/` 英文、`/zh` 中文，端口 `4321`
- 终端优先叙事：Hero 默认展示 TUI（可切 ACP / Desktop）→ Terminal（TUI 交互 / 无头双模式）→ Acp（T3 Code 客户端视图 / ACP wire log）→ Runtime → Why → Features → Principles → Desktop（后置）→ Install
- Astro 静态 + Bun `server.ts`；本地字体（IBM Plex Sans / Lilex）、图标与 TUI 截图（`public/tui*.png`）来自 tact 仓库
- 组件：`Nav` · `Hero`（`HeroConsole`，默认 Terminal）· `Terminal`（TUI 实拍截图 / 功能演示 / 无头三视图、14 套主题与 4 个 TUI 特性）· `Acp`（ACP v2 客户端 / 协议日志、4 个 ACP 特性与构建命令）· `Runtime` · `Why` · `Features` · `Principles` · `Desktop`（`DesktopMock`，可切主题与检查器标签）· `Install` · `Footer`
- 文案在 `src/i18n/{en,zh}.json`，两侧 key 与数组长度必须保持一致
- 设计说明：`docs/superpowers/specs/2026-12-24-tact-website-design.md`

### `crab-web`（CrabBridge）

- 琥珀 TUI 视觉与组件结构（沿用旧版 tact 站风格），端口 `4322`
- 产品：[rust-infra/crab-bridge-rs](https://github.com/rust-infra/crab-bridge-rs) — Codex ↔ DeepSeek / Kimi Responses 代理
- 设计说明：`docs/superpowers/specs/2026-07-14-crab-web-design.md`

### `micro-web`（rust-micro）

- 蓝图纸 + Rust 橙的产品官网：`/` 英文、`/zh` 中文，端口 `4326`，域名 `rust-micro.0x81.uk`
- 叙事：Hero 三视图（服务定义 / Proto / mucp 协议日志）→ Define（宏与 micro-build 双模）→ Wire（RPC / 错误信封 / 注册记录 / mDNS TXT）→ Architecture（分层 crate 与门面）→ Drivers（内置与按 feature 启用，含重连恢复）→ Interop（24 个 Go ↔ Rust 互通叶子用例）→ CLI → Principles → Install
- 视觉：蓝图纸底色 + Rust 橙强调 + 深色协议面板，与 tact（暖纸蓝）、crab（琥珀 CRT）区分
- Astro 静态 + Caddy；本地字体（IBM Plex Sans / Lilex）与 icon 来自 `micro-web/public/`
- 文案在 `src/i18n/{en,zh}.json`，两侧 key 与数组长度必须保持一致
- 设计说明：`docs/superpowers/specs/2026-12-27-micro-web-design.md`

### `memory-web`（auto-memory-rs）

- 索引卡片纸面 + 电光鸢尾 + 荧光笔黄的产品官网：`/` 英文、`/zh` 中文，端口 `4327`，域名 `memory.0x81.uk`
- 叙事：Hero 三视图 Memory Lens（Markdown / SQLite 索引 / MCP 召回）→ Source（Markdown 真源、派生索引与恢复契约）→ Search（FTS5 / 向量 / 混合，真实 fixture 分数）→ Graph（可点击的 fixture 知识图谱）→ Agents（生命周期、MCP 传输、7 个宿主插件）→ Local（四层架构与能力清单）→ Install（三步安装与 MCP 配置）
- 分享：`/share` 与 `/zh/share` 提供可传播的分享卡片、复制链接、系统分享与 X / Telegram / 微博入口；`/share-card` 与 `/zh/share-card` 作为 1200×630 OG 图源，主站元数据已改为 `summary_large_image`
- 视觉：冷紫纸面 + 深紫控制台 + 荧光笔黄，与 tact（暖纸蓝）、crab（琥珀 CRT）、rust-micro（蓝图纸橙）区分
- Astro 静态 + Caddy；本地字体（Bricolage Grotesque / Atkinson Hyperlegible Next / Azeret Mono）与 icon 在 `memory-web/public/`
- 文案在 `src/i18n/{en,zh}.json`，两侧 key 与数组长度必须保持一致
- 设计说明：`docs/superpowers/specs/2026-12-27-memory-web-design.md`

### `inkspeak-web`（InkSpeak）

- 暖纸 / 暮色双主题、珊瑚橙 + 暮色蓝的产品官网：`/` 英文、`/zh` 中文，端口 `4328`，域名 `inkspeak.0x81.uk`
- 叙事：Hero Focus Walk 三站预览（词汇 / AI 陪练 / 播客）→ 一张书桌三种练习 → 三轮脚本化口语演示（选项 / 反馈 / 复盘）→ AI 面试官 → 产品原则 → CTA
- 视觉：延续 App 的 Focus Walk · Cozy Diorama；复用真实播客封面、狐狸头像与阶段图；支持暖纸 / 暮色主题切换与移动端
- 交互：Hero 三站切换、三轮陪练（选项 / 反馈 / 复盘 / 重开）、主题持久化、移动菜单、悬浮分享面板
- 说明：InkSpeak App 尚在开发中，站点不提供伪造的商店下载链接；主 CTA 指向站内可用演示
- Astro 静态 + Caddy；本地字体（Bricolage Grotesque / Atkinson Hyperlegible Next / Azeret Mono）与素材在 `inkspeak-web/public/`
- 文案在 `src/i18n/{en,zh}.json`，两侧 key 与数组长度必须保持一致
- 设计说明：`docs/superpowers/specs/2026-12-29-inkspeak-web-design.md`

### InkSpeak API（`micro-inkspeak-backend`）

- InkSpeak App 的业务 JSON API 统一走 `https://api.0x81.uk/api/v1`：`Micro-Service: micro-inkspeak-backend`，`Micro-Method: <Service>.<Method>`，带 `Authorization: Bearer <JWT>` 与 `Accept-Language`
- RPC 覆盖词库/卡片/学习队列、用户设置、App 配置、AI 教练、YouTube 播客解析/翻译、课程播客字幕、数字人片段，以及墨言打字训练 `TypeService`（同步/统计/续训/错题本）；课程播客由本服务独立实现，**不复用 `micro-rehearse-backend`**（其播客能力后续下线）
- 原墨言后端业务已迁入本服务的 `src/dao`（模型 / 仓储）与 `src/domain`（业务服务），继续直接读写保留的共享 `moyan` Postgres 库；课程播客字幕缓存落在 `inkspeak_podcast_translations`；YouTube 音频缓存与 `micro-admin-backend` 共享 `/data/podcast`
- 同时承接 `micro-auth-backend` 登录后的 `POST /internal/users/ensure`（`MOYAN_INTERNAL_TOKEN` 保护），负责系统词库初始化
- 二进制与 multipart 端点由 `inkspeak-web` Caddy 的 `/api/*` 反代到 `micro-inkspeak-backend:4330`：`/api/coach/transcribe`、`/api/coach/tts`、`/api/podcast/audio/{video_id}`、`/api/inkspeak/podcast/clips/{key}/video`、`/api/inkspeak/podcast/poster`；反代前先经 `forward_auth micro-gateway:8081` 限流
- 限流集中在 `micro-gateway` 的 Redis 限流器（`micro-redis`）：`/api/v1` RPC 用 `GATEWAY_RATE_LIMITS`，直连 HTTP 兼容端点用 `GATEWAY_HTTP_RATE_LIMITS`（合成 method `http.<方法>.<路径>`），由 Caddy `forward_auth` 调用 `GET /internal/rate-limit/{service}`。计数按 `Micro-Service` / 方法或路径 / `userId` 隔离（无有效 JWT 时回退 `CF-Connecting-IP` 或匿名）
- 共享缓存卷自动清理：`micro-inkspeak-backend` 启动即清理一次，之后每 `PODCAST_CACHE_PRUNE_INTERVAL_SECS`（默认 21600 = 6 小时）扫描 `PODCAST_CACHE_DIR`（容器内 `/data/podcast`，宿主 `$MOYAN_DATA_DIR/podcast`）。删除 mtime 超过 `PODCAST_CACHE_MAX_AGE_DAYS`（默认 7 天，0 = 关闭）的文件；剩余总量超过 `PODCAST_CACHE_MAX_BYTES`（默认 1073741824 = 1 GiB，0 = 关闭）时按最旧优先删到阈值内，最近 10 分钟写入的文件不参与容量淘汰。仅删音频/字幕/译文缓存，下次请求会按需重新生成
- 设计说明：`docs/superpowers/specs/2027-01-02-micro-inkspeak-backend-design.md`

### `moyan-web` / `moyan-admin` / `micro-admin-backend`（墨言）

- 前端：Vite 构建 + Caddy，主机映射 `5000:5000`，域名 `moyan.0x81.uk`；已收敛为只保留打字训练 `/type`、错题本 `/mistakes`、登录 `/login`，根路径重定向到 `/type`
- `moyan-web` 的业务请求走同源 `/api/v1`（`micro-gateway`）与 `/api/auth/*`（`micro-auth-backend`）；构建参数 `VITE_SERVER_MODE=1` 保持服务端模式，`VITE_API_URL` / `VITE_MICRO_URL` 线上留空
- 管理后台：Vite 构建 + Caddy，主机映射 `5001:5001`，域名 **`https://admin-moyan.0x81.uk`**；登录页输入 `X-Admin-Token`（Compose 环境变量 **`AUTH_ADMIN_TOKEN`**）。管理 RPC 走 `micro-gateway` 的 `POST /api/v1`，前端按 `common.v1.Result.errCode` 判断失败并直接展示后端按 `Accept-Language` 返回的 `message`，不再维护错误码文案表
- 管理后端：`micro-admin-backend`（Rust + rust-micro，proto-first），同时连接同一 Postgres 实例上的 `moyan` 与 `rehearse` 两个库；提供词库/卡片、用户、设置、配置、YouTube 采集 worker、职演设置与音频下载端点。音频下载为 `GET /api/admin/files/collect-jobs/{id}/audio`，由 `moyan-admin` Caddy 先经 `forward_auth` 限流，再直连内部 HTTP `:4325` 并校验 `X-Admin-Token`
- 独立墨言后端已删除：`moyan-backend` 目录、进程与镜像均已移除，其模型 / 仓储 / 服务 / Postgres migrations 已并入 `micro-inkspeak-backend`；旧 `/api/admin/*`、`/api/auth/*`、`/api/sync/*` 不再部署
- 数据库保留：现有 `moyan` Postgres 库和数据不清理、不迁移；`micro-inkspeak-backend` 启动时继续执行原有 `migrations/postgres/`。SQLite→Postgres 迁移逻辑未迁入新服务
- 后端鉴权：用户 Bearer **JWT（HS256）由 `micro-auth-backend` 唯一签发与校验**，`AUTH_JWT_SECRET` 只注入 auth 服务（`openssl rand -hex 32`；compose 用 `:?`，漏配直接报错退出）；`micro-gateway` 对 `micro-inkspeak-backend` 等用户 RPC 调 `AuthService.VerifyToken` 后注入 `X-User-*`
- JWT claims 是 `{sub,email,name,status,exp,iat}`。`status` 不是 `active` 的 token 一律 401（auth 校验、网关、职演兼容层、墨言后端统一生效）；**升级后没有 `status` 的旧 token 全部失效，已登录用户需要重新登录一次**
- Google OAuth 生产回调设为 `https://auth.0x81.uk/api/auth/google/callback`（`MOYAN_GOOGLE_REDIRECT_URL`；本地默认 `http://localhost:4329/api/auth/google/callback`），由 `micro-auth-backend` 处理
- CORS：墨言 Web 走同源 `/api/v1` 与 `/api/auth/*`；独立墨言后端已删除，不再提供独立 CORS 入口

### `micro-rehearse-backend` / `rehearse-app`（职演）

- 定位：职场演练（面试 / 汇报答辩 / 高压对话 / 日常协作）；原生 App + Telegram Mini App（Expo Web），共用一个后端
- Web / Telegram Mini App：`rehearse-web`（`rehearse-app/Dockerfile.web`，Expo Web 产物 + Caddy）。容器内部监听 **4324**，`/api/v1` 反代到 `micro-gateway:8080`，`/api/rehearse/*` 和 `/api/auth/*` 先 `forward_auth micro-gateway:8081` 限流，再分别反代到 `micro-rehearse-backend:4324` 与 `micro-auth-backend:4326`。构建注入的 `API_URL` / `AUTH_URL` 都是 `https://rehearse.0x81.uk`，浏览器侧因此同源
- Telegram 登录：客户端在 `rehearse-app/src/lib/auth.tsx` 检测到 `initData` 后自动调 `POST /api/auth/telegram`，服务端用 `TELEGRAM_BOT_TOKEN` 验 HMAC-SHA256（24h 防重放）。**服务器根 `.env` 必须设 `TELEGRAM_BOT_TOKEN`**（@BotFather → `/newbot`），否则该接口返回 503，Mini App 会退回普通登录页。入口在 @BotFather 的 `/setmenubutton` 或 `/newapp` 填 `https://rehearse.0x81.uk`
- 用户后端：`micro-rehearse-backend`（Rust + rust-micro，`/api/v1` RPC + 内部 HTTP `:4324` 兼容层）。列表/配额/回合/复盘/翻译/设置/播客字幕/数字人代理都在这里；错误信息按 `Accept-Language` 返回中文或英文，`common.v1.Result.errCode` 与语言无关
- 认证：`micro-auth-backend` 是 JWT 唯一归属；网关对 `GATEWAY_USER_AUTH_SERVICES` 调 `AuthService.VerifyToken`，成功后剥离客户端伪造的 `X-User-*` 并注入身份头。旧兼容 HTTP 端点（multipart 上传、视频/海报）在过渡期调用 `AUTH_SERVICE_URL` 的 `/internal/auth/verify`，并由 `rehearse-web` Caddy 先经 `forward_auth` 限流
- `micro-auth-backend` 的公开 `/api/auth/*` 与内部 `/internal/auth/verify` 分端口监听：公开 `:4326` 供 `auth.0x81.uk` / Caddy 登录入口使用，内部 `:4331`（`AUTH_INTERNAL_HTTP_ADDR`）只供 `AUTH_SERVICE_URL` 在 compose 内网调用，`auth.0x81.uk/internal/*` 不可达
- 数据库：统一 Postgres，库名隔离在 `moyan-postgres` 的 `rehearse` 库；`micro-rehearse-backend` 启动时自动跑 sqlx 迁移（`rehearse_usage` / `rehearse_settings` / `rehearse_user_settings` / `rehearse_podcast_translations`）。首次启动由 `rehearse-db-init` 幂等建库
- Go `rehearse-backend` 已退役，不再由 compose / CI 构建或部署；管理端职演设置由 `micro-admin-backend` 直接读写 `rehearse_settings`
- LLM 配置：DB 里的 `rehearse_settings` 是权威，`REHEARSE_LLM_BASE_URL` / `_API_KEY` / `_MODEL` 只在 DB 没配时兜底。管理端在 `moyan-admin` 的「职演」卡片里改（LLM 表单保存时**双写**墨言与职演，一边失败不回滚另一边）
- 用户设置同步：`UserSettingsService.GetSettings` / `UpdateSettings`（旧客户端仍可走 `GET|PUT /api/rehearse/settings`），按 JWT 的 `sub` 隔离；主题 / 界面语言 / 语音偏好跨设备同步，**凭据永不上传**
- 管理端分流：`moyan-admin` 的 Caddyfile 把 `/api/admin/files/*` 先 `forward_auth` 限流再反代到 `micro-admin-backend:4325`，其余 `/api/*` 全部反代到 `micro-gateway:8080`。改了 Caddyfile 必须**重建** `moyan-admin` 镜像
- App：`rehearse-app/`，Expo + expo-router，dev client。`createCoachApi` 走 `microRequest`（`POST /api/v1`，`Accept-Language` 取当前 UI 语言），UI 内部模型仍是 snake_case，由 `lib/rehearse-wire.ts` 与 proto3 JSON camelCase 互转；multipart 上传与视频/海报继续打到 `/api/rehearse/*`
- 本地启动：`docker compose up -d micro-auth-backend micro-rehearse-backend micro-gateway micro-admin-backend` 后跑 `npx expo start --dev-client --port 8083`；本地映射端口为业务 `4324`、网关 `8080`、认证 `4329`（容器内 `4326`，避开 `micro-web` 的 4326）、管理端 HTTP `4325`
- 设计稿与 PRD：`docs/superpowers/specs/2026-10-02-rehearse-design.md`、`2026-10-02-rehearse-prd.md`；UI 稿 `rehearse-app/design/index.html`

## 生产部署（私有 GHCR 镜像）

生产 VPS **不构建任何镜像**：镜像在 GitHub Actions 或本地强机构建后推送到私有 GHCR，VPS
只拉镜像并按 `docker-compose.prod.yml` 运行。`docker-compose.yml` 保留给本地开发（`build`；
`edge-gateway` 本地构建 Caddy 镜像），不再用于生产发布。

### 镜像与 tag

- 16 个服务各一个 GHCR package：`ghcr.io/rust-infra/0x81-website-<service>`（`website`、`0xindex`、
  `crab-web`、`micro-web`、`memory-web`、`inkspeak-web`、`moyan-web`、`moyan-admin`、`micro-admin-backend`、`rehearse-web`、`edge-gateway`、
  `agent-api`、`micro-gateway`、`micro-auth-backend`、`micro-rehearse-backend`、`micro-inkspeak-backend`）。
- 每次构建推不可变 tag **`sha-<完整 commit>`**；推 `v*` tag 时再推一个同名 tag（如 `v0.2.0`）。
  不生成 `latest`，部署只用不可变 tag。
- 每个镜像写入标准 OCI labels，用来回答「这是哪份代码、什么时候打的」：
  `org.opencontainers.image.revision`（完整 commit）、`org.opencontainers.image.created`
  （UTC 构建时间）、`org.opencontainers.image.source`（仓库地址）、
  `org.opencontainers.image.version`（镜像 tag）。GitHub Actions 由 `docker/metadata-action`
  生成；本地 `release-images.sh` 用 `--label` 写入同一组键。
  查看方式：

  ```bash
  docker image inspect ghcr.io/rust-infra/0x81-website-edge-gateway:v0.2.1 \
    --format '{{json .Config.Labels}}'
  # 运行中的容器直接继承镜像 labels：
  docker inspect "$(docker compose -f docker-compose.prod.yml ps -q edge-gateway)" \
    --format '{{index .Config.Labels "org.opencontainers.image.revision"}} {{index .Config.Labels "org.opencontainers.image.created"}}'
  ```
- 平台固定 `linux/amd64`；服务器若为 arm64，需要同步 `docker-build.yml` 与
  `scripts/release-images.sh` 的平台设置。
- 仓库是私有的，GHCR package 也应为 Private。GitHub 官方当前文档注明 Container registry 的
  镜像存储与带宽免费；VPS 拉取用只读 `read:packages` token。

### 谁来构建

| 方式 | 命令 / 触发 | 说明 |
|------|-------------|------|
| GitHub Actions（CI） | 推 `main`：构建并推全部 16 个镜像；推 `develop`：只验证构建；推 `v*` tag：构建并推送（另加同名 tag）；Actions 手动 Run workflow：勾选 `push_images` 才推送 | `.github/workflows/docker-build.yml`。Rust 重编译在私有仓库会消耗免费分钟数，见下方本地构建 |
| 本地强机构建 | `scripts/release-images.sh` | 走与 CI 相同的 Dockerfile / build-arg / tag，推同一套 GHCR。适合 Rust 编译重、或不想烧 Actions 分钟时 |

本地发布：

```bash
echo "$GHCR_WRITE_TOKEN" | docker login ghcr.io -u <github-user> --password-stdin
scripts/release-images.sh --dry-run                  # 先看会执行哪些 docker buildx 命令
scripts/release-images.sh                            # 全部 16 个服务，tag=sha-<完整 HEAD>
scripts/release-images.sh edge-gateway micro-inkspeak-backend   # 只构建指定服务
scripts/release-images.sh --tag v0.2.0               # 指定 tag
```

`release-images.sh` 要求工作区干净（镜像必须对应一个已提交 commit），默认 `linux/amd64`。
Mac arm64 上构建 amd64 的 Rust 会走 QEMU、很慢；优先用 x86 构建机（或在 Actions 里构建）。
只传部分服务适合补推同一 tag 下遗漏/失败的镜像；部署前该 tag 的 16 个镜像必须齐全
（`docker-compose.prod.yml` 统一用同一个 `IMAGE_TAG`，缺任何一个都会在 `pull` 阶段失败）。
首次推送后在 GitHub → Packages 确认各 package 的 Visibility 为 Private。

Rust 镜像（`agent-api` / `micro-gateway` / `micro-auth-backend` / `micro-admin-backend` / `micro-rehearse-backend` / `micro-inkspeak-backend` / `x402-gateway`）的 Dockerfile 使用 `cargo-chef`：依赖编译在稳定的 recipe/cook 层，源码变更只重编各自 crate，不再每次冷编译整棵依赖图。`micro-*` 与 `agent-api` 固定 `rust:1.99-bookworm`，`x402-gateway` 固定 `rust:1.85`（因此使用兼容 1.85 的 `cargo-chef 0.1.71`）；原墨言后端已并入 `micro-inkspeak-backend`，不再单独构建镜像。

### VPS 准备（一次性）

1. 创建只读 token（classic PAT，范围 `read:packages`；组织要求 SSO 时需授权），在 VPS 上用
   **实际运行 docker/compose 的用户**登录一次：

   ```bash
   echo "$GHCR_READ_TOKEN" | docker login ghcr.io -u <github-user> --password-stdin
   chmod 600 ~/.docker/config.json
   ```

   凭证按用户保存在 `~/.docker/config.json`；root 登录的凭证不会被普通用户复用。
2. 仓库根 `.env` 与 `certs/` 仍只手工放在服务器上（不进 git、不进镜像、部署 workflow 也不会上传）。
   `AUTH_JWT_SECRET` / `AUTH_ADMIN_TOKEN` 缺一不可，否则 compose 在 `:?` 处直接失败。
3. 部署目录需有 `docker-compose.prod.yml`、`monitoring/`、`scripts/{deploy-images.sh,rollback-images.sh,prune-images.sh,check-tls.sh,backup-moyan-db.py}` 与 `scripts/systemd/{moyan-db-backup.service,moyan-db-backup.timer}`；
   可用下面的 Deploy Production workflow 自动同步，也可手动 `git pull` / scp。
4. **公网入口只有 `edge-gateway` 的 80/443**：生产 compose 不为其它前端/后端发布宿主机端口。VPS 防火墙/安全组必须只允许 Cloudflare IPv4/IPv6 访问 80/443（以及你的 SSH 来源），否则可直接绕过 `edge-gateway`/Cloudflare Access，且匿名限流使用的 `CF-Connecting-IP` 可被伪造。Cloudflare 官方 IP 列表以 <https://www.cloudflare.com/ips/> 为准。

### 部署与回滚

```bash
scripts/deploy-images.sh                  # 先 pull 本地 main 最新代码，再部署其 commit
scripts/deploy-images.sh sha-<commit>     # 显式指定不可变镜像
scripts/deploy-images.sh v0.2.0           # 显式指定 tag
```

- 不传参数且未设置 `IMAGE_TAG` 时，脚本要求部署目录是 git checkout：自动切到本地 `main`，
  执行 `git pull --ff-only origin main` 拉取最新代码，再用本地 `HEAD` 生成 `sha-<commit>` 部署。
  位置参数和 `IMAGE_TAG` 仍然优先，且显式指定时不会执行 `git pull`。
  若部署目录不是 git 仓库，请显式传 tag，或走 Deploy Production workflow（它直接传不可变 tag）。
- 若刚推送 `main`、CI 镜像还没构建完，`git pull` 成功后会在 `pull` 镜像阶段安全失败且不改动
  现有容器，稍后重试即可。
- 服务器脚本依次执行：`git checkout main` + `git pull --ff-only origin main` + 取 `HEAD`
  （未显式指定 tag 时）→
  `docker compose -f docker-compose.prod.yml config -q` → 部署前
`scripts/prune-images.sh <当前 tag>`（先腾出除当前版本外的旧镜像空间）→ `pull`（失败不动现有
容器）→ `up -d --remove-orphans --wait`（失败自动回滚到上一次成功 tag）→ `scripts/check-tls.sh`
（失败同样回滚）→ 成功后写 `.deploy/current` 与 `.deploy/previous`（已 gitignore）→ 再次
`scripts/prune-images.sh <新 tag>` 清理旧版本（默认只保留新版本）。

- 业务层面回滚：`scripts/rollback-images.sh`（默认回到 `.deploy/previous`，也可显式指定 tag；
  回滚成功后 previous 变成回滚前的版本，可来回切）。旧 tag 本地被清理后，回滚会重新从 GHCR
  `pull`，因此需要网络和足够容纳「旧版本」的磁盘空间。
- ⚠️ **入口从 `website-rs` 改为 `edge-gateway` 的首次部署**：改名前的旧 tag 没有
  `ghcr.io/rust-infra/0x81-website-edge-gateway` 镜像，`deploy-images.sh` 无法自动回滚跨越这次改名。
  升级前先确认新 tag 的 `edge-gateway` 镜像已构建推送并验证配置；若新版本启动失败，需要恢复旧版
  `docker-compose.prod.yml` 与旧 tag 才能回到 `website-rs`。
- 本地/特殊场景要跳过 TLS 自检：`SKIP_TLS_CHECK=1 scripts/deploy-images.sh <tag>`。
- 旧镜像自动清理：默认只保留当前 tag 的 16 个镜像；`KEEP_PREVIOUS_IMAGES=1` 同时保留
  `.deploy/previous`（离线回滚更快，但多占一份空间）；`PRUNE_OLD_IMAGES=0` 关闭自动清理。
  只匹配 `ghcr.io/rust-infra/0x81-website-*`，不会动其它镜像/容器/卷。
- 手动清理（立即释放旧空间或 dry-run 查看）：

  ```bash
  DRY_RUN=1 scripts/prune-images.sh "$(cat .deploy/current)"   # 只看将删除哪些
  scripts/prune-images.sh                                      # 保留 .deploy/current，删旧 tag
  ```

- `micro-rehearse-backend` 启动时会自动应用 sqlx 迁移（迁移失败会直接退出，避免旧 schema 接流量）；
  `rehearse-db-init` 负责在 `moyan-postgres` 上幂等创建 `rehearse` 库；`micro-admin-backend` 通过独立连接池直接读写该库。

- 从旧的本地构建部署切换过来：除入口已改名为 `edge-gateway` 外，`docker-compose.prod.yml` 与
  `docker-compose.yml` 服务名相同（Compose 项目名同为目录名），`up -d --remove-orphans` 会替换同名
  容器并移除旧的 `website-rs`；`rehearse-data` 卷、
  `MOYAN_DATA_DIR` 数据目录、`.env` 与 `certs/` 全部保留。生产不再使用 `./bin/*` 或任何运行时二进制挂载。
  历史上本地构建的 `0x81/...:local` 镜像和 BuildKit 缓存不会自动回收，可在确认没有容器使用后
  `docker image rm <旧镜像>`、`docker builder prune -f`，并用 `docker system df -v` 查看占用；
  **不要 `docker volume prune`**（会碰数据卷）。

### GitHub Actions 一键部署（可选）

`.github/workflows/deploy-production.yml` 是 `workflow_dispatch`（输入 `image_tag`）：

- 在 GitHub-hosted runner 上 checkout 当前 ref，把 `docker-compose.prod.yml`、`monitoring/` 与
  `scripts/{deploy-images.sh,rollback-images.sh,prune-images.sh,check-tls.sh}` 用 scp 同步到 `PROD_DIR`，再 SSH
  执行部署脚本。**VPS 不需要 git 凭据，也不会 git pull**（私有仓库同样可用）。
- 仓库 Secrets：`PROD_HOST`、`PROD_USER`、`PROD_DIR`（绝对路径）、`PROD_SSH_KEY`、
  `PROD_KNOWN_HOSTS`（`ssh-keyscan -H <host>` 的输出，非 22 端口加 `-p <port>`）；
  `PROD_PORT` 可选，默认 22。
- GitHub Free 私有仓库没有 Environments 保护规则；`workflow_dispatch` 只对写权限成员开放，
  生产发布请配合保护 `main` / `v*` tag 与手动触发使用。
- 生产 compose 的镜像 tag 来自 workflow 输入；不会在 VPS 上构建任何东西。

### Docker 管理面板（docker.0x81.uk）

- `portainer` 服务同时在 `docker-compose.yml` 与 `docker-compose.prod.yml` 中：只在 Compose
  内网监听 `:9000`（HTTP），**不向宿主机 publish 任何端口**；`edge-gateway` 用
  `PROXY_UPSTREAM_HOST_DOCKER=portainer` 反代，端口 9000 写在 `edge-gateway/Caddyfile`。
- `docker.0x81.uk` 已有 Cloudflare 代理 DNS 记录，无需改 DNS；但上线前必须到 Cloudflare
  Zero Trust → Access 为它添加自托管应用和策略（只允许自己的邮箱 / GitHub 登录）。
  Portainer 挂载 `/var/run/docker.sock` 等于宿主机 root 权限，**未加 Access 前不要启用该路由**。
- 首次打开 `https://docker.0x81.uk` 完成 Portainer 管理员设置；若要求 setup token，看
  `docker compose -f docker-compose.prod.yml logs portainer`。
- 默认镜像 `portainer/portainer-ce:lts`；VPS 拉 Docker Hub 不稳定时在 `.env` 设置
  `PORTAINER_IMAGE=<可达镜像>`（部署脚本的 `docker compose pull` 会拉它）。
- 路由、保留原始 Host 和 `Cache-Control: no-store` 都在 `edge-gateway/Caddyfile` /
  `routes.caddy` 里：改完后要重新构建并推送 `edge-gateway` 镜像、部署新 tag 才生效。
- Caddy 反代支持 WebSocket：Portainer 的镜像/容器列表、启停、镜像删除以及容器终端、实时日志
  等 REST/WebSocket 功能都可用。管理面板响应在本路由下固定 `Cache-Control: no-store`，不参与缓存。

### 监控与接口耗时（Prometheus UI）

- 只运行 `prometheus`（`prom/prometheus:v3.15.1`），**不部署 Grafana**，不发布宿主机端口。
  Prometheus 只从 Compose 内网抓 `edge-gateway:9100/metrics`；自带查询 UI 经 `edge-gateway` 的
  `prometheus.0x81.uk` 暴露，同时校验原始 Host 并禁用缓存。
- `prometheus.0x81.uk` 需要 Cloudflare DNS 记录（一层子域，现有 `*.0x81.uk` 证书可直接覆盖），
  并且**必须像 `docker.0x81.uk` 一样配置 Cloudflare Access**：Prometheus UI 自身没有登录鉴权，
  这是唯一访问控制层。本地 HTTP 调试用 `.env` 的 `PROMETHEUS_EXTERNAL_URL=http://prometheus.0x81.uk`。
- `edge-gateway` 为每个请求输出一行 JSON access log，包含 `request.host` / `request.method` /
  `request.uri` / `status` / `duration`（秒）：

  ```text
  {"request":{"host":"moyan.0x81.uk","method":"GET","uri":"/api/..."},"status":200,"duration":0.0123}
  ```

  查看：

  ```bash
  docker compose -f docker-compose.prod.yml logs -f --tail=200 edge-gateway
  ```

  日志过滤器会去掉 query string（避免登录回调 code / token 入日志），Caddy 默认把
  `Authorization` / `Cookie` 记为 `REDACTED`。
- Prometheus 抓取间隔 15 秒，保留 `15d` 且硬上限 `512MB`（`prometheus-data` 卷）。
- Caddy 内置指标名为 `caddy_http_requests_total{handler,host,server}`、
  `caddy_http_request_duration_seconds{code,handler,host,method,server}`（直方图）、
  `caddy_http_requests_in_flight` 等；站点请求用 `handler="subroute"` 过滤（`metrics` 站点自身是
  `handler="metrics"`）。不再有旧 `website_rs_*` 的 `route` 归一化 label。打开
  `https://prometheus.0x81.uk` 的 Query 页面执行：

  ```promql
  # 按域名 P95
  histogram_quantile(0.95, sum by (le, host) (rate(caddy_http_request_duration_seconds_bucket{handler="subroute"}[5m])))

  # Top 10 慢域名/方法 P95
  topk(10, histogram_quantile(0.95, sum by (le, host, method) (rate(caddy_http_request_duration_seconds_bucket{handler="subroute"}[5m]))))

  # 按域名 + 状态码的请求速率
  sum by (host, code) (rate(caddy_http_request_duration_seconds_count{handler="subroute"}[1m]))
  ```

  Prometheus UI 没有可保存的多面板 Dashboard，但支持查询历史、URL 收藏、Graph/Table 与
  Targets/Rules/TSDB 状态等页面；对当前单个 `edge-gateway` 指标场景足够。
- `monitoring/` 是 Compose 的 bind mount 依赖：Deploy Production workflow 会同步到 VPS；
  手工部署时也要把 `monitoring/` 放到部署目录。改 `prometheus.yml` 后重启 Prometheus：
  `docker compose -f docker-compose.prod.yml restart prometheus`。

### micro-gateway / Agent API（api.0x81.uk、agent.0x81.uk）

- `agent-api`（Tact agent，rust-micro gRPC transport）与 `micro-gateway`（HTTP → gRPC 协议网关）
  都在 `docker-compose.yml` / `docker-compose.prod.yml` 里，**不发布宿主机端口**；
  `edge-gateway` 用 `PROXY_UPSTREAM_HOST_API` / `PROXY_UPSTREAM_HOST_AGENT=micro-gateway`
  反代，端口 8080 写在 `edge-gateway/Caddyfile`，响应固定 `Cache-Control: no-store`。
- 公网入口统一为 `api.0x81.uk`（通用：admin / rehearse / agent 等按 `Micro-Service` 路由）；
  `agent.0x81.uk` 保留为 Agent API 的专用别名。两者都经 `edge-gateway` 反向代理到同一个
  `micro-gateway:8080`。
- `edge-gateway` 对请求和响应都做流式反代；`EDGE_GATEWAY_MAX_BODY_BYTES` 控制请求体上限（默认 32 MiB），响应流不设缓冲上限。
- 对外只有 `micro-gateway` 的 `ANY /api/v1`（加 `GET /health`）：服务名放 `Micro-Service`
  header，方法名放 `Micro-Method` header；网关只接收 `Content-Type: application/json`，
  body 与 JSON 响应原样转发。`agent-api` 的契约见 `agent-api/proto/agent/v1/agent.proto`
  （方法名 `AgentService.Health` / `AgentService.CreateSession` / `AgentService.GetSession` /
  `AgentService.Run` / `AgentService.StreamRun` / `AgentService.CancelRun` /
  `AgentService.CompactSession`）。领域错误通过 200 JSON 的 `common.v1.Result result` 返回；
  传输、编解码等框架错误映射为 `Micro-Error` JSON 与对应 HTTP 状态码。
- 网关鉴权采用**默认拒绝（fail closed）**：目标服务必须显式列入
  `GATEWAY_AUTH_SERVICES`（管理端 `X-Admin-Token`）、`GATEWAY_USER_AUTH_SERVICES`
  （用户 Bearer JWT，经 `micro-auth-backend` 校验后注入 `X-User-*`）或
  `GATEWAY_PUBLIC_SERVICES`（匿名放行）；未列入任何名单返回 `403`，鉴权名单优先于公开名单。
  compose 默认只放行 `micro-admin-backend`、`micro-rehearse-backend`、
  `micro-inkspeak-backend` 与 `agent-api`（均需对应凭据）；`micro-auth-backend`、
  `micro-gateway` 等内部服务未列入，不能经公网入口访问。`GATEWAY_PUBLIC_SERVICES` 默认空。
- 网关限流统一走 Redis（`GATEWAY_REDIS_URL` → compose `micro-redis`），规则格式 `service:method:limit:window_secs[:user_id]`，支持 `*` 通配，原子脚本按 `(Micro-Service, Micro-Method, userId)` 计数，超限返回 HTTP 429 + `Retry-After`，Redis 不可用时命中规则的请求返回 503。`GATEWAY_RATE_LIMITS` 管 `/api/v1` RPC；`GATEWAY_HTTP_RATE_LIMITS` 管 Caddy 直连 HTTP 端点，Caddy 在 `reverse_proxy` 前通过 `forward_auth` 调用 gateway 内部 `:8081/internal/rate-limit/{service}`，method 合成规则为 `http.<方法>.<路径>`。不使用 Caddy 第三方 `rate_limit` 插件：官方 `caddy:2-alpine` 不内置，且需 `xcaddy` 自定义构建，无法复用现有 Redis 原子计数与 JWT userId 识别。
- 当前 `micro-gateway` 只支持 unary 转发；`AgentService.StreamRun` 是服务端流，暂不能通过
  `/api/v1` 调用（需直连 rust-micro gRPC）。`StreamRun` 的领域错误在终止 `RunEvent` 的
  `RunResponse.result` 中。
- 两者都在同一 compose bridge 网络上用 `MICRO_REGISTRY=mdns` 互相发现（可用 `.env` 的
  `MICRO_REGISTRY` 覆盖；已在本机 compose bridge 验证互通）。镜像构建固定
  `rust:1.99-bookworm`；`agent-api` healthcheck 检查容器内 `4325` TCP，`micro-gateway`
  healthcheck 检查 `http://localhost:8080/health`。具体 JSON/curl 调用与模型配置见
  `agent-api/README.md` 与 `micro-gateway/README.md`。
- 上线前需要给 `api.0x81.uk` 与 `agent.0x81.uk` 各加一条 Cloudflare DNS 记录（与其它
  `*.0x81.uk` 一样指向本机，**Proxied**），SSL/TLS 使用 **Full (strict)** 并开启
  **Always Use HTTPS**。API 路径必须绕过缓存（或严格遵循源站 `Cache-Control: no-store`）；
  不要在 Cloudflare 规则中剥离 `Micro-Service`、`Micro-Method`、`X-Admin-Token`、
  `Authorization`、`Accept-Language`、`Content-Type`。同时在 `.env` 配好
  `AGENT_PROVIDER` / `AGENT_MODEL` / `AGENT_API_KEY`（或 `AGENT_BASE_URL`）。

## 构建与部署门禁

生产与本地开发都走 Dockerfile + GHCR 镜像流程，服务器不编译任何东西：

- Rust 服务（`agent-api` / `micro-gateway` / `micro-auth-backend` / `micro-admin-backend` /
  `micro-rehearse-backend` / `micro-inkspeak-backend`）各自用多阶段 Dockerfile 构建，
  `cargo-chef` 缓存依赖层；镜像由 `.github/workflows/docker-build.yml` 或本地
  `scripts/release-images.sh` 推送到私有 GHCR。
- 入口网关 `edge-gateway` 的镜像是 `caddy:2-alpine` + `edge-gateway/{Caddyfile,Caddyfile.http,routes.caddy}`，
  同样走 GHCR；改路由、缓存头、请求体上限等配置后重建镜像并部署新 tag 即可，不再需要 Rust 编译或
  GitHub Release 二进制资产。
- 本地开发 `docker compose up -d --build` 构建 `0x81/edge-gateway:local`，Compose 覆盖命令使用
  `Caddyfile.http`（无证书，仅 HTTP `:80`）。

### 入口网关门禁（`.github/workflows/edge-gateway-checks.yml`）

- 运行 `scripts/check-edge-gateway.sh`：检查 Caddyfile 格式、生产 `Caddyfile` 与开发
  `Caddyfile.http` 的 Host 列表一致，并用临时自签证书校验两个配置语法。
- 本地改动 `edge-gateway/` 后先跑同一条命令再提交。

### Rust 门禁（`.github/workflows/rust-checks.yml`）

`fmt → clippy -D warnings → test → release build`，与 tact 上的本地推送门禁同一顺序。

目前覆盖 `agent-api`、`micro-gateway`、`micro-auth-backend`、`micro-admin-backend`、`micro-rehearse-backend`、`micro-inkspeak-backend`，改动任一目录都会触发：

- `agent-api`：14 个 JSON/protobuf/`common.v1.Result`/流式/真实 gRPC transport 测试。
- `micro-gateway`：含默认拒绝、策略优先级、路由、鉴权、身份注入与限流测试。
- `micro-gateway` 的 Redis 共享计数测试可通过 `GATEWAY_TEST_REDIS_URL=redis://127.0.0.1:56379/0` 启用（未设置时跳过）。
- `micro-inkspeak-backend`：RPC 端到端测试（词库/学习、设置、教练、YouTube/课程播客、墨言 `TypeService`）与内部 `/internal/users/ensure`。

### 服务器上的落盘与容器拓扑

```text
 /root/Projects/0x81-website/   ← 服务器上的部署目录（compose + 部署脚本 + 手工密钥/证书）
 ├── docker-compose.prod.yml
 ├── scripts/{deploy-images.sh, rollback-images.sh, prune-images.sh, check-tls.sh, backup-moyan-db.py}
 ├── scripts/systemd/{moyan-db-backup.service, moyan-db-backup.timer}
 ├── monitoring/prometheus/prometheus.yml
 ├── .env                       ← 手工放的密钥文件（不进 git），chmod 600
 │      AUTH_ADMIN_TOKEN=…          → 网关管理令牌 / micro-admin / 内部 users.ensure 共享令牌（留空则 compose 直接报错退出）
 │      AUTH_JWT_SECRET=…           → micro-auth-backend 独占的 JWT 签发/校验密钥（`:?` 强制，必须 ASCII）
 │      REHEARSE_DATABASE_URL=…     → 留空 = compose 自动拼 moyan-postgres:5432/rehearse
 │      REHEARSE_LLM_*              → 职演 LLM 的 env 兜底（权威在 DB 的 rehearse_settings）
 └── certs/{origin.pem, origin-key.pem}

 docker compose -f docker-compose.prod.yml up -d 之后的容器：

   edge-gateway       :80 :443 :9100  ghcr.io/rust-infra/0x81-website-edge-gateway（caddy:2-alpine）
                       ├ /etc/caddy/{Caddyfile,Caddyfile.http,routes.caddy}（镜像内）
                       ├ /certs                  ← ./certs（origin.pem / origin-key.pem）
                       ├ :9100 /metrics          仅 compose 内网，Prometheus 抓取
                       └ healthcheck GET http://localhost:80/health

   micro-auth-backend :4326/:4331 Rust + rust-micro；公开登录 :4326 + 内部 verify :4331；复用 moyan 库的 users 表，唯一持有 AUTH_JWT_SECRET
   micro-admin-backend :4325  Rust + rust-micro；管理 RPC + 音频附件；同时连 moyan / rehearse 库
   micro-rehearse-backend :4324 Rust + rust-micro；连 moyan-postgres 的 rehearse 库，启动时 sqlx 迁移
   micro-inkspeak-backend :4330 Rust + rust-micro；InkSpeak + 墨言打字 RPC + 媒体兼容端点；连 moyan 库并共享 /data/podcast
   micro-redis     :6379       Redis 7；仅 compose 内网供 micro-gateway 限流（本地映射 127.0.0.1:56379）

   前端 9 个      0xindex:4320 · website:4321 · crab-web:4322 · micro-web:4326 · memory-web:4327 · inkspeak-web:4328 · moyan-web:5000 · moyan-admin:5001 · rehearse-web:4324
                     └ 常规多阶段构建（node 构建 → Caddy 托管 dist）

 流量：Cloudflare → edge-gateway:80/443 →（按 Host 反代，规则见上面「架构」）→ 9 个前端
                                                            ├ moyan-web /api/v1 → micro-gateway:8080
                                                            └ auth.0x81.uk / rehearse.0x81.uk 直连对应后端
```

### 常用运维路径

| 场景 | 命令 | 说明 |
|------|------|------|
| **首次部署** | 准备 `.env` 与 `certs/` → `scripts/deploy-images.sh <image_tag>` | 脚本会 `pull` 全部 GHCR 镜像 → `up -d --remove-orphans --wait` → `scripts/check-tls.sh`；失败自动回滚。`rehearse-db-init` 幂等建库，`micro-rehearse-backend` 启动时自动迁移 |
| **日常更新** | 推新 commit 到 `main`（或本地 `scripts/release-images.sh`）→ `scripts/deploy-images.sh <tag>` | 只拉镜像并重建容器；`edge-gateway` 改 Caddyfile 也走同一条镜像发布流程 |
| **换证书** | `scp` 新证书到 `<server>:/root/Projects/0x81-website/certs/`（两个文件都换）→ `chmod 600 origin-key.pem` → `docker compose -f docker-compose.prod.yml restart edge-gateway` → `scripts/check-tls.sh` | 证书是纯手工部署件；Cloudflare Origin 证书最长 15 年。Caddy 证书错误会直接启动失败，自检会指出错位/不配对 |
| **回滚** | `scripts/rollback-images.sh`（默认回到 `.deploy/previous`，可显式传 tag） | 版本锚点是镜像 tag，不改 git 历史 |

### 生产库备份（Postgres 每日备份，本地保留 7 天）

> 当前生产数据库是 `moyan-postgres` 容器里的 `moyan` 与 `rehearse` 两个 Postgres 库。
> `/data/storage-backup` 默认和数据库一样在 `/data` 数据盘上，整盘故障会一起丢；
> 需要异地/异盘冗余时，请额外把备份目录同步到外部存储。

宿主脚本 `scripts/backup-moyan-db.py` 每天执行一次：

- 通过 compose service label 自动找 `moyan-postgres` 容器；默认备份容器内 `POSTGRES_DB`
  （通常是 `moyan`）和固定的 `rehearse` 库；
- 在容器内执行 `pg_dump -Fc -Z 6`，每份写完立刻用 `pg_restore --list` 校验；
- 默认写到 `/data/storage-backup/{moyan,rehearse}-YYYYmmdd-HHMMSS.dump`，权限 `0600`，保留 7 天；
- 旧 SQLite 的 `moyan-*.db.gz` 不再生成，确认不再需要后可手动删除。

| 组件 | 位置 |
|------|------|
| 备份脚本 | `scripts/backup-moyan-db.py`（软链到 `/usr/local/bin/moyan-db-backup`） |
| 配置 | `/etc/moyan-db-backup.conf`（目录 / 保留天数 / 可选容器与库名） |
| 定时器 | `moyan-db-backup.timer`（本机时区 UTC → 每天 03:30 UTC = 北京 11:30，`Persistent=true`） |
| 本地备份 | `/data/storage-backup/{moyan,rehearse}-YYYYmmdd-HHMMSS.dump`（默认留 7 天，0600） |
| 数据库容器 | compose service `moyan-postgres`（Postgres 17） |
| 日志 | `journalctl -u moyan-db-backup` |

`/etc/moyan-db-backup.conf` 可配置：

```bash
MOYAN_BACKUP_LOCAL_DIR=/data/storage-backup
MOYAN_BACKUP_LOCAL_KEEP_DAYS=7
# 可选；默认自动发现 moyan-postgres 容器与主库名 + rehearse
# MOYAN_BACKUP_CONTAINER=<容器 ID 或名称>
# MOYAN_BACKUP_DATABASES=moyan,rehearse
```

首次安装/更新宿主机备份任务：

```bash
sudo ln -sf "$PWD/scripts/backup-moyan-db.py" /usr/local/bin/moyan-db-backup
sudo install -m 644 scripts/systemd/moyan-db-backup.service /etc/systemd/system/
sudo install -m 644 scripts/systemd/moyan-db-backup.timer /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now moyan-db-backup.timer
```

常用命令：

```bash
systemctl start moyan-db-backup.service
journalctl -u moyan-db-backup -n 50 --no-pager
moyan-db-backup --local-keep-days 3       # 手工执行并覆盖保留天数
```

恢复前先停掉写库服务（`micro-auth-backend`、`micro-inkspeak-backend`、
`micro-rehearse-backend`、`micro-admin-backend`），并先保存当前库：

```bash
cid=$(docker ps -q --filter label=com.docker.compose.service=moyan-postgres)
docker exec -i "$cid" pg_restore -U moyan -d moyan --clean --if-exists \
  < /data/storage-backup/moyan-YYYYmmdd-HHMMSS.dump
docker exec -i "$cid" pg_restore -U moyan -d rehearse --clean --if-exists \
  < /data/storage-backup/rehearse-YYYYmmdd-HHMMSS.dump
```

备份不包含 `.env`、`certs/` 等手工部署件；库内可能有用户邮箱/昵称，备份文件只应保存在受控目录。

### 细节与约束

- `0x81/edge-gateway:local` 是本地构建镜像（`pull_policy: build`）：`docker compose pull` 会跳过它，
  `docker compose up -d --build` 会按 `edge-gateway/Dockerfile` 构建；生产从 GHCR 拉不可变 tag。
- `edge-gateway` 的 Caddyfile 已打进镜像，所以改路由、缓存头、CORS 或请求体上限后要重建镜像、推新
  tag 并部署；本地可用 `scripts/check-edge-gateway.sh` 校验格式/Host 列表/生产与开发配置语法。
- TLS 证书必须挂载到 `./certs:/certs:ro,Z`（`:Z` 与其它挂载一致；SELinux enforcing 的机器上不加会
  读不到）。生产 Caddyfile 在证书缺失或内容错误时直接启动失败（fail closed），部署后用
  `scripts/check-tls.sh` 断言 443 真的在服务。
- **Caddy 原生处理 HTTP/1.1 `Host` 与 HTTP/2 `:authority`**，不需要像旧 `website-rs` 那样手写解析。
  未匹配域名的 HTTPS 请求：`/health` 返回 200，其余返回 404；HTTP `:80` 除 `/health` 外统一 308 跳
  HTTPS。新增域名时同步更新 Cloudflare DNS/Access、`edge-gateway/Caddyfile` 与 `Caddyfile.http`
  （`scripts/check-edge-gateway.sh` 会校验两份 Host 列表一致），重建并部署镜像。
- **判断某个新域名是否配好不要只看 `/health`**：`/health` 是本地健康检查，不能证明上游已接通；
  要打一个真实上游路径（例如 `/api/auth/me`），404 说明 Host 路由没生效，401/200 才是到达服务。
- 管理后台的域名现状见下面「管理后台的域名与 TLS」——**走 `https://admin-moyan.0x81.uk`，
  https 已通**。

### 管理后台的域名与 TLS（2026-09-18 更新）

网关（`edge-gateway/Caddyfile`）两个名字都收，差别全在 Cloudflare 那一侧：

| 名字 | DNS 记录 | HTTP | HTTPS |
|---|---|---|---|
| `admin-moyan.0x81.uk` | ✓ Cloudflare（172.67.222.124 / 104.21.70.97） | ↳ 308 跳 HTTPS（edge-gateway :80） | ✓ **200，证书校验通过** |
| `admin.moyan.0x81.uk`（旧名） | ✗ **NXDOMAIN**（记录已不存在） | — | — |

（查 DNS 用 Cloudflare DoH：`curl -sS -H 'accept: application/dns-json'
"https://cloudflare-dns.com/dns-query?name=<name>&type=A"`，NXDOMAIN 回 `"Status":3`。）

- `admin-moyan.0x81.uk` **只有一层子域**，正好被 Cloudflare Universal SSL 的 `*.0x81.uk`
  覆盖（实测证书 `CN=0x81.uk`，SAN 只有 `0x81.uk` / `*.0x81.uk`，Google Trust Services 签发），
  所以补一条 DNS 记录就够了，**不需要任何自有证书**——`https://…/login` 直接 200、校验通过。
- ⚠️ **仍应开启 Cloudflare 区域级 Always Use HTTPS**：`edge-gateway` 的 `:80` 现在会把非 `/health`
  路径 308 跳到 HTTPS，但浏览器到 Cloudflare 的首跳若仍是 `http://`，`X-Admin-Token` 仍会在
  公网明文中发送；Always Use HTTPS 是 CF 控制台设置，不在仓库里。
- 旧名 `admin.moyan.0x81.uk` 是**两级子域**：`*.0x81.uk` 覆盖不到，边缘直接握手失败，
  即便放行也会在 Full (strict) 下 526。它现在连 DNS 记录都没有（NXDOMAIN）；网关里的路由
  仍然保留（零成本兼容），要恢复可用必须重新加记录 **并且** 配一张自有证书。
- 名字没解析/记录没生效的表现是 `Name or service not known`（走本地代理时是 502），
  **不是**网关或容器故障。

### 环境变量（仓库根 `.env`）

```bash
cd /root/Projects/0x81-website
cp .env.example .env          # 模板在仓库根，列了 compose 会插值的全部键
$EDITOR .env                  # 至少填 AUTH_ADMIN_TOKEN / AUTH_JWT_SECRET
chmod 600 .env
docker compose config | grep -i admin_token   # 能打出非空值 = 插值读到了
docker compose up -d                          # 改完 .env 要重建，只 restart 不够
```

- **位置只有一个**：与 `docker-compose.yml` 同级的 `.env`（compose 的"项目目录"）。服务器上是
  `/root/Projects/0x81-website/.env`。`moyan-web/.env` 等**子目录** `.env` 只服务手动宿主机
  `dev-run.sh` / `vite dev`，compose 完全不看它们（本地 Docker 后端也读根 `.env`）。
- **前缀按归属分**：`AUTH_*` 是跨产品认证件：`AUTH_JWT_SECRET` 只由 `micro-auth-backend` 读取
  （签发/校验 JWT），`AUTH_ADMIN_TOKEN` 供网关管理鉴权、`micro-admin-backend` 与内部
  `/internal/users/ensure` 共享；compose 用 `:?` 强制，缺了直接启动失败。`MOYAN_*` 只喂墨言；
  `REHEARSE_*` 只喂职演。换 `AUTH_JWT_SECRET` 会让所有已发出的 token 立即失效。
  旧键名 `MOYAN_JWT_SECRET` / `MOYAN_ADMIN_TOKEN` 已在 2026-11-02 改名：服务器 `.env` 里的键
  要跟着改，**值原样搬**。
- **`MOYAN_DATA_DIR` = 共享 `/data` 卷的宿主目录（播客缓存在 `/data/podcast`）**：不设 =
  `./micro-inkspeak-backend/data`（仓库内，dev 默认）；生产建议指到独立数据盘。改这个键等于换挂载源，
  需要 `docker compose up -d` 重建容器生效。`podcast/` 子目录由 `micro-inkspeak-backend` 按
  `PODCAST_CACHE_*` 策略定时清理，避免 VPS 磁盘被音视频缓存占满。
- **`REHEARSE_DATABASE_URL` 留空 = compose 自动拼 `moyan-postgres:5432/rehearse`**（复用
  `MOYAN_POSTGRES_USER` / `MOYAN_POSTGRES_PASSWORD`）。需要外部库时可显式覆盖；首次部署由
  `rehearse-db-init` 建库，`micro-rehearse-backend` 启动时迁移。
- **`REHEARSE_LLM_*` 只是兜底**：权威配置在 DB 的 `rehearse_settings`，由管理端「职演」卡片写入。
  DB 里写过 base_url / model 之后，env 的那两项不再生效；`REHEARSE_LLM_API_KEY` 同理。
- **`REHEARSE_ALLOWED_ORIGINS`**：仅旧兼容层使用；新管理后台通过网关调用，不再跨源直连职演。
- **`AUTH_ADMIN_TOKEN` 不能空**：它是管理后台登录页要填的 `X-Admin-Token`，也作为内部
  `AUTH_MOYAN_INTERNAL_TOKEN` / `MOYAN_INTERNAL_TOKEN` 的默认值；空值下 compose
  直接报错退出（`:?`）。旧版是「空值放行时后端对 `/api/admin/*` 回 503」，2026-11-02 起改成
  启动即失败，避免「后台登录一直 503」这种难查的表现。
- **后台登不上，先按状态码分流**（不用登服务器，`micro-gateway` 的鉴权层）：
  `POST /api/v1`（`Micro-Service: micro-admin-backend`）返回 **503** = 网关未配置管理令牌；返回 **401** =
  请求头的值与 `AUTH_ADMIN_TOKEN` 不相等。拿到 401 时按顺序怀疑：改完 `.env` 只 `restart` 而没重建容器（值不会
  生效，要 `up -d`）；`.env` 的值带 `\r`（CRLF 文件）/引号/尾随空格——登录页会对**你输入的值**
  `trim()`，带杂质的服务端值永远匹配不上（用 `sed -n 's/^AUTH_ADMIN_TOKEN=//p' .env | od -c` 看）；
  记的串和服务器上的不是同一个；**值含非 ASCII 字符**（如 `£`、中文）——这种最阴：服务端配了、
  你输的也一字不差，仍然恒 401，因为 `admin_auth.rs:26` 用 `HeaderValue::to_str()`，
  而它只接受可见 ASCII（0x20-0x7E），值里有 `£` 时 `to_str()` 直接 `Err`，中间件把请求当成
  "没带 token"；更糟的是浏览器 `fetch` 会按 ByteString 把它编成单字节，与 `.env` 里的 UTF-8
  永远不等。**token 只用 ASCII**（`openssl rand -hex 20`），要换就得连登录页一起换。
- 它**不进 git**（`.gitignore` 里有 `.env`，历史里也从未提交过）、**不进 release 资产**，
  所以换服务器必须手工重建，`git clone` 拿不到——这是继 `certs/` 之后第二个纯手工部署件。
- ⚠️ **别把 `.env` 放进前端目录**：`moyan-web/` / `moyan-admin/` 的 Dockerfile 是 `COPY . .`
  后 `npm run build`，Vite 会在构建期把 `VITE_*` 固化进镜像——本地调试用的
  `VITE_API_URL=http://localhost:4323` 会被原样打进线上产物。两个 `.dockerignore` 已加 `.env*`
  兜底；要给镜像注入 `VITE_*` 请走构建参数。
- ⚠️ 模板里代理那几行（`HTTP_PROXY` 等）**故意注释着**：compose 会把 `.env` 的键也注入自己的
  进程环境，而 docker CLI 读 `HTTP(S)_PROXY` 去拉镜像——激活后宿主的 `docker pull` 会去连
  `host.docker.internal:17890`（宿主上通常解析不到）而失败。

## 本地运行

```bash
docker compose up -d --build
```

- 入口网关 `edge-gateway` 在本地用 `Caddyfile.http`（仅 HTTP `:80`，无证书）；`docker compose` 会
  按 `edge-gateway/Dockerfile` 构建本地镜像。改 Caddy 配置后跑 `scripts/check-edge-gateway.sh`，
  再 `docker compose up -d --build edge-gateway`。
- 原 `moyan-backend` 已删除；墨言打字与 InkSpeak 共用
  `micro-inkspeak-backend`，启动时会连接 `moyan-postgres` 并沿用现有 `moyan` 数据。
- 本地起打字后端：`docker compose up -d --build moyan-postgres micro-inkspeak-backend micro-auth-backend micro-gateway`。

服务：

| 服务 | 端口 | 说明 |
|------|------|------|
| `edge-gateway` | `80` / `443`（metrics 内部 `9100`） | 入口网关（Caddy；本地仅 HTTP `80`） |
| `0xindex` | `4320` | 主站（也可直接访问） |
| `website` | `4321` | tact（也可直接访问） |
| `crab-web` | `4322` | CrabBridge（也可直接访问） |
| `micro-web` | `4326` | rust-micro（也可直接访问） |
| `memory-web` | `4327` | auto-memory-rs（也可直接访问） |
| `inkspeak-web` | `4328` | InkSpeak（也可直接访问） |
| `micro-auth-backend` | `4326` 公开 / `4331` 内部（容器内；本地映射 `4329`） | 统一登录 / JWT 服务（`auth.0x81.uk` 上游） |
| `micro-rehearse-backend` | `4324`（本地；生产仅 Caddy 反代） | 职演用户侧新后端（RPC + 兼容 HTTP） |
| `micro-inkspeak-backend` | `4330`（本地；生产仅 Caddy/gateway 反代） | InkSpeak + 墨言打字 RPC + 媒体兼容 HTTP |
| `micro-gateway` | `8080`（容器内；本地发布） | HTTP `/api/v1` → rust-micro gRPC 网关 |
| `moyan-web` | `5000` | 墨言打字前端（Caddy；`/api/v1` → micro-gateway，`/api/auth/*` → micro-auth-backend） |
| `moyan-admin` | `5001` | 墨言管理后台（Caddy；`/api` → gateway，`/api/admin/files/*` → micro-admin） |
| `micro-admin-backend` | `4325`（本地；生产仅 Caddy 反代） | 管理端 RPC + 音频下载 HTTP |
| `prometheus` | 无（经网关） | 监控查询 UI；经 `prometheus.0x81.uk` → `edge-gateway` → `prometheus:9090`；抓 `edge-gateway:9100/metrics` |

本地按 Host 访问时，需把 `0x81.uk` / `tact.0x81.uk` / `crab.0x81.uk` / `rust-micro.0x81.uk` / `memory.0x81.uk` / `inkspeak.0x81.uk` / `moyan.0x81.uk` / `admin-moyan.0x81.uk` / `auth.0x81.uk` / `rehearse.0x81.uk` / `prometheus.0x81.uk` / `api.0x81.uk` / `agent.0x81.uk` 指到本机（`/etc/hosts` 或本地 DNS）。本地若经 HTTP 访问 Prometheus，在 `.env` 设 `PROMETHEUS_EXTERNAL_URL=http://prometheus.0x81.uk`。

单独开发前端：

```bash
cd 0xindex && bun install && bun run dev
# 或
cd website && bun install && bun run dev
# 或
cd crab-web && bun install && bun run dev
# 或
cd micro-web && npm install && npm run dev
# 或
cd memory-web && npm install && npm run dev
# 或
cd inkspeak-web && npm install && npm run dev
# 墨言打字前端（本地 .env.local：VITE_SERVER_MODE=1；Vite 代理
# /api/v1 → 127.0.0.1:8080，/api/auth → 127.0.0.1:4329）
cd moyan-web && npm install && npm run dev
# 墨言管理后台（Vite 代理 /api → localhost:8080，/api/admin/files → localhost:4325）
cd moyan-admin && npm install && npm run dev
```

职演 App（Expo dev client；iOS 模拟器 / 真机）：

```bash
cd rehearse-app && npm install
npx expo start --dev-client --port 8083   # 8081 常被墨言的 Metro 占用
# 另开：npm test（tsc + node --test，只覆盖 src/lib）
```

## 相关文档

- 主站设计：`docs/superpowers/specs/2026-07-14-0xindex-main-site-design.md`
- 主站实现计划：`docs/superpowers/plans/2026-07-14-0xindex-main-site.md`
- CrabBridge 站设计：`docs/superpowers/specs/2026-07-14-crab-web-design.md`
- rust-micro 站设计：`docs/superpowers/specs/2026-12-27-micro-web-design.md`
- auto-memory-rs 站设计：`docs/superpowers/specs/2026-12-27-memory-web-design.md`
- InkSpeak 站设计：`docs/superpowers/specs/2026-12-29-inkspeak-web-design.md`
- 职演设计：`docs/superpowers/specs/2026-10-02-rehearse-design.md`（PRD 同名 `-prd.md`）
- 统一登录入口设计：`docs/superpowers/specs/2026-10-02-gateway-auth-design.md`
- 职演 App 验收记录：`docs/superpowers/verification/2026-10-18-rehearse-app-simulator-qa.md`
