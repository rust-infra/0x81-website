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
| `moyan.0x81.uk` | `moyan-web` | 墨言（词汇 / 打字训练） |
| `admin-moyan.0x81.uk` | `moyan-admin` | 墨言 / 职演管理后台（`:5001`；`/api/admin/files/*` → `micro-admin-backend:4325`，其余 `/api/*` → `micro-gateway:8080`）。旧名 `admin.moyan.0x81.uk` 也路由到 5001 |
| `auth.0x81.uk` | `micro-auth-backend` | **统一登录 / JWT 入口**。独立 auth 服务直接监听内部 HTTP `:4326`（不经前端）；Google / Kimi / Telegram 登录、`/api/auth/*` 与 `AuthService.VerifyToken` 都在这里。设计见 `docs/superpowers/specs/2027-01-02-micro-auth-backend-design.md` |
| `rehearse.0x81.uk` | `rehearse-web` | **职演 Web / API**。域名指向 Caddy（`rehearse-web`，容器内部监听 `:4324`）：`/api/v1` → `micro-gateway:8080`，`/api/rehearse/*` → `micro-rehearse-backend:4324`，`/api/auth/*` → `micro-auth-backend:4326`，其余路径是 Expo Web 产物（Telegram Mini App）。设计见 `docs/superpowers/specs/2027-01-02-micro-rehearse-backend-design.md` |
| `docker.0x81.uk` | `portainer` | Docker 管理面板（Portainer，容器内 HTTP `:9000`，不对外发布宿主机端口）。经 `website-rs` 反代；**必须套 Cloudflare Access**（挂 `docker.sock` = 宿主机 root 等价） |
| `prometheus.0x81.uk` | `prometheus` | 监控查询 UI（Prometheus 自带页面，容器内 HTTP `:9090`，不对外发布宿主机端口）。抓取 `website-rs:9100`；UI 经 `website-rs` 反代，**必须套 Cloudflare Access** |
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
website-rs :80/:443（Axum：Host 路由 / TLS / CORS / 压缩）
  ├─ 0x81.uk / www.0x81.uk        → 0xindex :4320（Astro/Bun）
  ├─ tact.0x81.uk                 → website :4321（Astro/Bun）
  ├─ crab.0x81.uk                 → crab-web :4322（Astro/Bun）
  ├─ rust-micro.0x81.uk           → micro-web :4326（Caddy）
  ├─ memory.0x81.uk               → memory-web :4327（Caddy）
  ├─ inkspeak.0x81.uk             → inkspeak-web :4328（Caddy；/api/* → micro-inkspeak-backend :4330）
  ├─ moyan.0x81.uk                → moyan-web :5000（Caddy）
  ├─ auth.0x81.uk                 → micro-auth-backend :4326（统一登录 / JWT）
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
        └──► micro-gateway :8080（按 Micro-Service / Micro-Method 路由）
               ├─ 未列入任何策略名单 → 403（默认拒绝）
               ├─ 管理端 X-Admin-Token 校验 → micro-admin-backend（RPC + :4325 音频下载）
               ├─ 用户 JWT：调 micro-auth-backend VerifyToken → 注入 X-User-* → micro-rehearse-backend（RPC + :4324 兼容 HTTP）
               ├─ 用户 JWT：调 micro-auth-backend VerifyToken → 注入 X-User-* → micro-inkspeak-backend（RPC + :4330 兼容 HTTP）
               ├─ 用户 JWT：调 micro-auth-backend VerifyToken → 注入 X-User-* → agent-api :4325（Tact agent，gRPC transport）
               ├─ 限流：Redis 固定窗口，按 (Micro-Service, Micro-Method, userId) 计数
               └─ 显式 GATEWAY_PUBLIC_SERVICES → 匿名转发（默认空）

持久层
  ├─ Postgres moyan-postgres
  │    ├─ database `moyan`    ← moyan-backend / micro-auth-backend / micro-admin-backend / micro-inkspeak-backend
  │    └─ database `rehearse` ← micro-rehearse-backend / micro-admin-backend（rehearse_settings）
  ├─ Redis micro-redis        ← micro-gateway 限流计数（共享固定窗口，TTL 到期自动清理）
  └─ 共享缓存卷 `/data/podcast` ← moyan-backend / micro-admin-backend / micro-inkspeak-backend
```

Caddy 内部分流：

- `moyan-admin`：`/api/admin/files/*` → `micro-admin-backend:4325`；其余 `/api/*` → `micro-gateway:8080`。
- `rehearse-web`：`/api/v1` → `micro-gateway:8080`；`/api/rehearse/*` → `micro-rehearse-backend:4324`；`/api/auth/*` → `micro-auth-backend:4326`。
- `inkspeak-web`：`/api/*` → `micro-inkspeak-backend:4330`；其余是静态站页面。
- `moyan-web`：`/api/auth/*` → `micro-auth-backend:4326`；其余 `/api/*` → `moyan-backend:4323`。

旧名 `admin.moyan.0x81.uk` 网关仍收、同样路由到 `moyan-admin:5001`，但它已无 DNS 记录
（现状见「管理后台的域名与 TLS」）。

基础镜像默认走华为云 SWR 转发的 Docker Hub（`swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/...`），避免直连 docker.io / DaoCloud 超时或 401。

### 仓库结构

```
0x81-website/
├── website-rs/       # 入口网关（Rust / Axum :80）
├── 0xindex/          # 主站 ai.0x81（Astro → Bun :4320）
├── website/          # tact 站（Astro → Bun :4321）
├── crab-web/         # CrabBridge 站（Astro → Bun :4322）
├── micro-web/        # rust-micro 站（Astro → Caddy :4326）
├── memory-web/       # auto-memory-rs 站（Astro → Caddy :4327）
├── inkspeak-web/     # InkSpeak 站（Astro → Caddy :4328）
├── moyan-web/        # 墨言前端（Vite → Caddy :5000）
├── moyan-admin/      # 墨言管理后台（Vite → Caddy :5001）
├── moyan-backend/    # 墨言 API（Axum :4323）
├── inkspeak-app/     # InkSpeak App（Flutter；iOS / Android）
├── micro-auth-backend/     # 统一登录 / JWT 服务（rust-micro；内部 HTTP :4326）
├── micro-admin-backend/    # 墨言 / 职演管理端 RPC + 音频附件（rust-micro；内部 HTTP :4325）
├── micro-rehearse-backend/ # 职演新后端（rust-micro RPC + 内部 HTTP :4324）
├── micro-inkspeak-backend/ # InkSpeak API（rust-micro RPC + 内部 HTTP :4330）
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

1. 流量进入 `website-rs:80`
2. `proxy_or_next` 按 `Host` 反代到对应上游
3. 转发时默认将 `Host` 改写为 `localhost:<port>`；Portainer / Prometheus 保留原始 `Host`
4. 最外层 `log_request` 记录每个请求的 `host`、`method`、`path`、`status`、`duration_ms`
5. 回写响应时注入 `Cache-Control`，并经 gzip（`CompressionLayer`）与 CORS（`CorsLayer`）

Compose 环境变量：

- `PROXY_UPSTREAM_HOST_INDEX=0xindex`
- `PROXY_UPSTREAM_HOST_TACT=website`
- `PROXY_UPSTREAM_HOST_CRAB=crab-web`
- `PROXY_UPSTREAM_HOST_MOYAN=moyan-web`
- `PROXY_UPSTREAM_HOST_MOYAN_ADMIN=moyan-admin`
- `PROXY_UPSTREAM_AUTH=micro-auth-backend`（统一登录入口，内部 HTTP 4326）
- `PROXY_UPSTREAM_HOST_REHEARSE=rehearse-web`（职演 Web/API 入口；容器内部监听 4324，`/api/v1` 再反代到 gateway）
- `PROXY_UPSTREAM_HOST_DOCKER=portainer`（Docker 管理面板；端口写死 9000，不发布宿主机端口）
- `PROXY_UPSTREAM_HOST_PROMETHEUS=prometheus`（Prometheus UI/API；端口写死 9090，不发布宿主机端口）
- `METRICS_PORT=9100`（website-rs 的内网 `/metrics` 端口，仅供 Prometheus 抓取）
- `PROXY_UPSTREAM_HOST_API=micro-gateway`（通用 micro-gateway 公网入口；HTTP `/api/v1` 按服务路由，响应固定 `no-store`）
- `PROXY_UPSTREAM_HOST_AGENT=micro-gateway`（Agent API 专用别名；HTTP `/api/v1` 由 micro-gateway 转成 gRPC 再打给 agent-api）
- `PROXY_UPSTREAM_HOST_MICRO=micro-web`（rust-micro 产品站；端口写死 4326）
- `PROXY_UPSTREAM_HOST_MEMORY=memory-web`（auto-memory-rs 产品站；端口写死 4327）
- `PROXY_UPSTREAM_HOST_INKSPEAK=inkspeak-web`（InkSpeak 产品站；端口写死 4328）

### 网关横切能力

| 能力 | 说明 |
|------|------|
| Host 路由 | `0x81.uk` → 4320，`tact` → 4321，`crab` → 4322，`rust-micro` → 4326，`memory` → 4327，`inkspeak` → 4328，`moyan` → 5000，`admin-moyan` → 5001，**`auth` → 4326（micro-auth-backend）**，**`rehearse` → 4324（rehearse-web；内部再分流 gateway / rehearse / auth）**，**`docker` → 9000（portainer，内部 HTTP）**，**`prometheus` → 9090（监控查询 UI）**，**`api` → 8080（micro-gateway 通用入口）**，**`agent` → 8080（micro-gateway → agent-api 专用别名）**。**HTTP/1.1 看 `Host` 头、HTTP/2 看 URI authority（h2 没有 `Host` 头）**——只读其一会让整条 HTTPS 流量静默落到本地占位路由（见「细节与约束」） |
| TLS | rustls 监听 443（`TLS_CERT_PATH` / `TLS_KEY_PATH`，Cloudflare Origin Certificate）；未配置则仅 HTTP |
| 压缩 | `CompressionLayer` |
| CORS | `CorsLayer::permissive()` |
| 缓存头 | `/_astro/*` 一年 `immutable`；HTML `max-age=60, must-revalidate`；图片/字体一天；错误 `no-store` |
| 耗时日志 | 所有反代与本地请求都经最外层 `log_request`，输出 `host` / `method` / `path` / `status` / `duration_ms` |
| 指标 | `website-rs:9100/metrics`（仅 Compose 内网）暴露请求计数与耗时直方图，由 Prometheus 抓取 |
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
   ssh <server> 'cd /root/Projects/0x81-website && docker compose restart website-rs'
   ```
   ⚠️ 路径写错**不会**报错：docker 会把不存在的宿主目录新建出来，证书静静躺在没人挂载的地方。
   只重启 `docker compose up -d` 也不够——挂载内容变化不触发重建，要 `restart website-rs`。
4. `docker compose up -d` 后网关同时监听 80/443，然后**跑一次自检**：`scripts/check-tls.sh`
   （本地开发不需要证书，用 `--allow-http` 让它只告警）
5. Cloudflare SSL/TLS 加密模式切到 **Full (strict)**，并开启 **Always Use HTTPS**

Cloudflare Origin Certificate 有效期最长 15 年，**不需要续期自动化**，只有换证书时才走上面第 3 步。

⚠️ 缺证书时网关**只 warn 不报错**，静默退回仅 HTTP（443 直接连不上）；更阴的是 compose 挂载
一个不存在的宿主目录时 docker 会自己建一个 root 所有的空目录，所以"`certs/` 目录存在"**不代表**
"证书在里面"。第三种是"两个文件都在、内容却不对"——例如把 `origin.pem` 复制成了
`origin-key.pem`（换证书时极易发生），或只换了配对中的一个：内容是坏/错的情况下网关直接
panic 重启，而不是退回 HTTP。`scripts/check-tls.sh` 把这三件事分开指出（宿主侧文件是否存在 →
`openssl` 校验确实是私钥且与证书配对 → 容器状态 → 启动日志 → 容器内 https 探针），并给出对应修法。

## 前端应用

构建模式相同：**Docker 多阶段 = `npm install` → `astro build` → Caddy 直接托管 `dist/`**。

Dockerfile 默认使用官方镜像名（前端 `node:20-alpine` / `caddy:2-alpine`；Rust 服务：`website-rs` / `agent-api` / `micro-gateway` 固定 `rust:1.99-bookworm`，`x402-gateway` 固定 `rust:1.85`，`moyan-backend` 仍使用 `rust:latest` + `debian:trixie-slim`；`website-rs` runtime 是 `debian:bookworm-slim`）。如果本机 Docker 已配置阿里云等镜像加速器，会自动生效；如需指定自定义镜像源，也可通过 build args 覆盖。

⚠️ `DEBIAN_IMAGE` 不要跨服务统一覆盖：`moyan-backend` 用 `rust:latest` 编出的二进制要求 **GLIBC ≥ 2.39**，而 `bookworm` 只有 2.36 —— 镜像能构建成功，一启动就 `version 'GLIBC_2.39' not found`。`.github/workflows/docker-build.yml` 因此是按服务分别传这个参数的。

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
- RPC 覆盖词库/卡片/学习队列、用户设置、App 配置、AI 教练、YouTube 播客解析/翻译、课程播客字幕与数字人片段；课程播客由本服务独立实现，**不复用 `micro-rehearse-backend`**（其播客能力后续下线）
- 复用 `moyan-backend` 的库层直接读写共享 `moyan` Postgres 库；课程播客字幕缓存落在 `inkspeak_podcast_translations`；YouTube 音频缓存与 `moyan-backend` / `micro-admin-backend` 共享 `/data/podcast`
- 二进制与 multipart 端点由 `inkspeak-web` Caddy 的 `/api/*` 反代到 `micro-inkspeak-backend:4330`：`/api/coach/transcribe`、`/api/coach/tts`、`/api/podcast/audio/{video_id}`、`/api/inkspeak/podcast/clips/{key}/video`、`/api/inkspeak/podcast/poster`
- 限流集中在 `micro-gateway`：`GATEWAY_RATE_LIMITS` 规则在 Redis（`micro-redis`）中按 `Micro-Service` / `Micro-Method` / `userId` 分桶（如课程播客字幕生成 6 次/分钟）
- 设计说明：`docs/superpowers/specs/2027-01-02-micro-inkspeak-backend-design.md`

### `moyan-web` / `moyan-admin` / `moyan-backend` / `micro-admin-backend`（墨言）

- 前端：Vite 构建 + Caddy，主机映射 `5000:5000`，域名 `moyan.0x81.uk`
- 前端是**服务端为权威**模式：`docker-compose.yml` 给 `moyan-web` 传构建参数 `VITE_SERVER_MODE=1`（判断逻辑集中在 `moyan-web/src/services/backendMode.ts`）。线上是**同源部署**——`VITE_API_URL` 故意留空、请求走相对路径 `/api` 由 Caddy 反代，所以**不能**再用「`VITE_API_URL` 是否为空」判断后端是否可用：那样前端会静默退回 IndexedDB 本地模式，表现是「管理后台导入的词库在 `/decks` 永远看不到」（2026-09-18 踩过）。开关只影响构建产物，改完必须 `docker compose build moyan-web && docker compose up -d moyan-web`（`up -d` 不会重建镜像）。副作用：服务端模式下 `/decks` 等页面要求登录，浏览器里旧的本地牌组/进度不再显示
- 管理后台：Vite 构建 + Caddy，主机映射 `5001:5001`，域名 **`https://admin-moyan.0x81.uk`**；登录页输入 `X-Admin-Token`（Compose 环境变量 **`AUTH_ADMIN_TOKEN`**）。管理 RPC 走 `micro-gateway` 的 `POST /api/v1`，前端按 `common.v1.Result.errCode` 判断失败并直接展示后端按 `Accept-Language` 返回的 `message`，不再维护错误码文案表
- 管理后端：`micro-admin-backend`（Rust + rust-micro，proto-first），同时连接同一 Postgres 实例上的 `moyan` 与 `rehearse` 两个库；提供词库/卡片、用户、设置、配置、YouTube 采集 worker、职演设置与音频下载端点。音频下载为 `GET /api/admin/files/collect-jobs/{id}/audio`，由 `moyan-admin` Caddy 直连内部 HTTP `:4325` 并校验 `X-Admin-Token`
- 墨言后端：Axum API `:4323`；承载用户侧业务 `/api/*`（词库、同步、设置、播客、教练等）。旧 `/api/admin/*` 与 `/api/auth/*` 已删除：管理走 `micro-admin-backend`，登录走 `micro-auth-backend`。`moyan-backend` 通过 `AUTH_SERVICE_URL` 调 `/internal/auth/verify` 校验用户 token，并暴露内部 `POST /internal/users/ensure`（`MOYAN_INTERNAL_TOKEN` 保护，auth 登录后初始化系统词库）
- 存储：compose 默认起内置 `moyan-postgres`（`postgres:17-alpine`），`moyan-backend` 默认连它并自动跑 `migrations/postgres/`。生产数据目录绑定宿主机 `/data/postgres_db`（`MOYAN_POSTGRES_DATA_DIR` 可覆盖）；本地 compose 用命名卷 `moyan-postgres-data`。生产必须设置 `MOYAN_POSTGRES_PASSWORD`；外部 Postgres 用 `MOYAN_DATABASE_URL` 覆盖。Postgres 适配器覆盖完整仓库契约：登录、词库/卡片、学习队列、进度、复习、设置、教练额度、通用配置、admin 用户/词库/卡片管理、词库导入、采集任务、旧 `/api/sync` 与打字练习
- 数据迁移：首次切 Postgres 时设置 `MOYAN_SQLITE_PATH=/data/moyan.db`，进程启动时先跑 Postgres 迁移，再在目标库为空时自动复制旧 SQLite 数据；目标库非空则跳过，迁移失败不会启动服务
- 本地开发 compose 把 `MOYAN_SQLITE_PATH` 置空，不执行 SQLite→Postgres 启动迁移；迁移逻辑只供生产首次切换时按需启用
- 后端鉴权：用户 Bearer **JWT（HS256）由 `micro-auth-backend` 唯一签发与校验**，`AUTH_JWT_SECRET` 只注入 auth 服务（`openssl rand -hex 32`；compose 用 `:?`，漏配直接报错退出）。`moyan-backend` 不持有 JWT 密钥与 `jsonwebtoken` 依赖，每个受保护请求调用 `{AUTH_SERVICE_URL}/internal/auth/verify`；`micro-gateway` 对用户 RPC 调 `AuthService.VerifyToken` 后注入 `X-User-*`。另有非 JWT 的 legacy 兜底认证（`ALLOW_LEGACY_TOKEN_AUTH`）：**默认关闭**；本地 Docker 开发可在根 `.env` 设 `MOYAN_ALLOW_LEGACY_TOKEN_AUTH=1`（compose 映射到容器），手动宿主机 `moyan-backend/dev-run.sh` 也会自动打开——它会把无法通过 auth 校验的任意 Bearer 值按哈希自动建号放行，线上开着就是无鉴权入口
- JWT claims 是 `{sub,email,name,status,exp,iat}`。`status` 不是 `active` 的 token 一律 401（auth 校验、网关、职演兼容层、墨言后端统一生效）；**升级后没有 `status` 的旧 token 全部失效，已登录用户需要重新登录一次**
- Google OAuth 生产回调设为 `https://auth.0x81.uk/api/auth/google/callback`（`MOYAN_GOOGLE_REDIRECT_URL`；本地默认 `http://localhost:4329/api/auth/google/callback`），由 `micro-auth-backend` 处理
- CORS 允许来源：`MOYAN_ALLOWED_ORIGINS`（默认含 `https://moyan.0x81.uk` 与 `https://admin-moyan.0x81.uk`，另保留了旧名 `https://admin.moyan.0x81.uk`——旧名已无 DNS，这条留着只是无害的兼容）

### `micro-rehearse-backend` / `rehearse-app`（职演）

- 定位：职场演练（面试 / 汇报答辩 / 高压对话 / 日常协作）；原生 App + Telegram Mini App（Expo Web），共用一个后端
- Web / Telegram Mini App：`rehearse-web`（`rehearse-app/Dockerfile.web`，Expo Web 产物 + Caddy）。容器内部监听 **4324**，`/api/v1` 反代到 `micro-gateway:8080`，`/api/rehearse/*` 反代到 `micro-rehearse-backend:4324`，`/api/auth/*` 反代到 `micro-auth-backend:4326`。构建注入的 `API_URL` / `AUTH_URL` 都是 `https://rehearse.0x81.uk`，浏览器侧因此同源
- Telegram 登录：客户端在 `rehearse-app/src/lib/auth.tsx` 检测到 `initData` 后自动调 `POST /api/auth/telegram`，服务端用 `TELEGRAM_BOT_TOKEN` 验 HMAC-SHA256（24h 防重放）。**服务器根 `.env` 必须设 `TELEGRAM_BOT_TOKEN`**（@BotFather → `/newbot`），否则该接口返回 503，Mini App 会退回普通登录页。入口在 @BotFather 的 `/setmenubutton` 或 `/newapp` 填 `https://rehearse.0x81.uk`
- 用户后端：`micro-rehearse-backend`（Rust + rust-micro，`/api/v1` RPC + 内部 HTTP `:4324` 兼容层）。列表/配额/回合/复盘/翻译/设置/播客字幕/数字人代理都在这里；错误信息按 `Accept-Language` 返回中文或英文，`common.v1.Result.errCode` 与语言无关
- 认证：`micro-auth-backend` 是 JWT 唯一归属；网关对 `GATEWAY_USER_AUTH_SERVICES` 调 `AuthService.VerifyToken`，成功后剥离客户端伪造的 `X-User-*` 并注入身份头。旧兼容 HTTP 端点（multipart 上传、视频/海报）在过渡期调用 `AUTH_SERVICE_URL` 的 `/internal/auth/verify`
- 数据库：统一 Postgres，库名隔离在 `moyan-postgres` 的 `rehearse` 库；`micro-rehearse-backend` 启动时自动跑 sqlx 迁移（`rehearse_usage` / `rehearse_settings` / `rehearse_user_settings` / `rehearse_podcast_translations`）。首次启动由 `rehearse-db-init` 幂等建库
- Go `rehearse-backend` 已退役，不再由 compose / CI 构建或部署；管理端职演设置由 `micro-admin-backend` 直接读写 `rehearse_settings`
- LLM 配置：DB 里的 `rehearse_settings` 是权威，`REHEARSE_LLM_BASE_URL` / `_API_KEY` / `_MODEL` 只在 DB 没配时兜底。管理端在 `moyan-admin` 的「职演」卡片里改（LLM 表单保存时**双写**墨言与职演，一边失败不回滚另一边）
- 用户设置同步：`UserSettingsService.GetSettings` / `UpdateSettings`（旧客户端仍可走 `GET|PUT /api/rehearse/settings`），按 JWT 的 `sub` 隔离；主题 / 界面语言 / 语音偏好跨设备同步，**凭据永不上传**
- 管理端分流：`moyan-admin` 的 Caddyfile 把 `/api/admin/files/*` 反代到 `micro-admin-backend:4325`，其余 `/api/*` 全部反代到 `micro-gateway:8080`。改了 Caddyfile 必须**重建** `moyan-admin` 镜像
- App：`rehearse-app/`，Expo + expo-router，dev client。`createCoachApi` 走 `microRequest`（`POST /api/v1`，`Accept-Language` 取当前 UI 语言），UI 内部模型仍是 snake_case，由 `lib/rehearse-wire.ts` 与 proto3 JSON camelCase 互转；multipart 上传与视频/海报继续打到 `/api/rehearse/*`
- 本地启动：`docker compose up -d micro-auth-backend micro-rehearse-backend micro-gateway micro-admin-backend` 后跑 `npx expo start --dev-client --port 8083`；本地映射端口为业务 `4324`、网关 `8080`、认证 `4329`（容器内 `4326`，避开 `micro-web` 的 4326）、管理端 HTTP `4325`
- 设计稿与 PRD：`docs/superpowers/specs/2026-10-02-rehearse-design.md`、`2026-10-02-rehearse-prd.md`；UI 稿 `rehearse-app/design/index.html`

## 生产部署（私有 GHCR 镜像）

生产 VPS **不构建任何镜像**：镜像在 GitHub Actions 或本地强机构建后推送到私有 GHCR，VPS
只拉镜像并按 `docker-compose.prod.yml` 运行。`docker-compose.yml` 保留给本地开发（`build`；
`website-rs` 仍挂载 `./bin`，`moyan-backend` 直接构建 `full` stage），不再用于生产发布。

### 镜像与 tag

- 17 个服务各一个 GHCR package：`ghcr.io/rust-infra/0x81-website-<service>`（`website`、`0xindex`、
  `crab-web`、`micro-web`、`memory-web`、`inkspeak-web`、`moyan-backend`、`moyan-web`、`moyan-admin`、`micro-admin-backend`、`rehearse-web`、`website-rs`、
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
  docker image inspect ghcr.io/rust-infra/0x81-website-website-rs:v0.2.1 \
    --format '{{json .Config.Labels}}'
  # 运行中的容器直接继承镜像 labels：
  docker inspect "$(docker compose -f docker-compose.prod.yml ps -q website-rs)" \
    --format '{{index .Config.Labels "org.opencontainers.image.revision"}} {{index .Config.Labels "org.opencontainers.image.created"}}'
  ```
- 平台固定 `linux/amd64`。`website-rs/Dockerfile` 的 builder 只编 `x86_64-unknown-linux-musl`；
  服务器若为 arm64，必须先把该 Dockerfile 改成对应 target，并同步 `docker-build.yml` 与
  `scripts/release-images.sh` 的平台设置。
- 仓库是私有的，GHCR package 也应为 Private。GitHub 官方当前文档注明 Container registry 的
  镜像存储与带宽免费；VPS 拉取用只读 `read:packages` token。

### 谁来构建

| 方式 | 命令 / 触发 | 说明 |
|------|-------------|------|
| GitHub Actions（CI） | 推 `main`：构建并推全部 17 个镜像；推 `develop`：只验证构建；推 `v*` tag：构建并推送（另加同名 tag）；Actions 手动 Run workflow：勾选 `push_images` 才推送 | `.github/workflows/docker-build.yml`。Rust 重编译在私有仓库会消耗免费分钟数，见下方本地构建 |
| 本地强机构建 | `scripts/release-images.sh` | 走与 CI 相同的 Dockerfile / build-arg / tag，推同一套 GHCR。适合 Rust 编译重、或不想烧 Actions 分钟时 |

本地发布：

```bash
echo "$GHCR_WRITE_TOKEN" | docker login ghcr.io -u <github-user> --password-stdin
scripts/release-images.sh --dry-run                  # 先看会执行哪些 docker buildx 命令
scripts/release-images.sh                            # 全部 17 个服务，tag=sha-<完整 HEAD>
scripts/release-images.sh website-rs moyan-backend   # 只构建指定服务
scripts/release-images.sh --tag v0.2.0               # 指定 tag
```

`release-images.sh` 要求工作区干净（镜像必须对应一个已提交 commit），默认 `linux/amd64`。
Mac arm64 上构建 amd64 的 Rust 会走 QEMU、很慢；优先用 x86 构建机（或在 Actions 里构建）。
只传部分服务适合补推同一 tag 下遗漏/失败的镜像；部署前该 tag 的 17 个镜像必须齐全
（`docker-compose.prod.yml` 统一用同一个 `IMAGE_TAG`，缺任何一个都会在 `pull` 阶段失败）。
首次推送后在 GitHub → Packages 确认各 package 的 Visibility 为 Private。

Rust 镜像（`website-rs` / `agent-api` / `micro-gateway` / `moyan-backend` / `x402-gateway`）的 Dockerfile 都使用 `cargo-chef`：依赖编译在稳定的 recipe/cook 层，源码变更只重编各自 crate，不再每次冷编译整棵依赖图。`website-rs` / `agent-api` / `micro-gateway` 固定 `rust:1.99-bookworm`，`x402-gateway` 固定 `rust:1.85`（因此使用兼容 1.85 的 `cargo-chef 0.1.71`）；`moyan-backend` 因现有 GLIBC 约束保留 `rust:latest`。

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
3. 部署目录需有 `docker-compose.prod.yml`、`monitoring/` 与 `scripts/{deploy-images.sh,rollback-images.sh,prune-images.sh,check-tls.sh}`；
   可用下面的 Deploy Production workflow 自动同步，也可手动 `git pull` / scp。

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
- 本地/特殊场景要跳过 TLS 自检：`SKIP_TLS_CHECK=1 scripts/deploy-images.sh <tag>`。
- 旧镜像自动清理：默认只保留当前 tag 的 17 个镜像；`KEEP_PREVIOUS_IMAGES=1` 同时保留
  `.deploy/previous`（离线回滚更快，但多占一份空间）；`PRUNE_OLD_IMAGES=0` 关闭自动清理。
  只匹配 `ghcr.io/rust-infra/0x81-website-*`，不会动其它镜像/容器/卷。
- 手动清理（立即释放旧空间或 dry-run 查看）：

  ```bash
  DRY_RUN=1 scripts/prune-images.sh "$(cat .deploy/current)"   # 只看将删除哪些
  scripts/prune-images.sh                                      # 保留 .deploy/current，删旧 tag
  ```

- `micro-rehearse-backend` 启动时会自动应用 sqlx 迁移（迁移失败会直接退出，避免旧 schema 接流量）；
  `rehearse-db-init` 负责在 `moyan-postgres` 上幂等创建 `rehearse` 库；`micro-admin-backend` 通过独立连接池直接读写该库。

- 从旧的本地构建部署切换过来：`docker-compose.prod.yml` 与 `docker-compose.yml` 服务名相同
  （Compose 项目名同为目录名），`up -d --remove-orphans` 会替换同名容器；`rehearse-data` 卷、
  `MOYAN_DATA_DIR` 数据目录、`.env` 与 `certs/` 全部保留。生产不再使用 `./bin/*` 与 `fetch-rust.sh`。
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
  内网监听 `:9000`（HTTP），**不向宿主机 publish 任何端口**；`website-rs` 用
  `PROXY_UPSTREAM_HOST_DOCKER=portainer` 反代，端口 9000 写死在 `website-rs/src/main.rs`。
- `docker.0x81.uk` 已有 Cloudflare 代理 DNS 记录，无需改 DNS；但上线前必须到 Cloudflare
  Zero Trust → Access 为它添加自托管应用和策略（只允许自己的邮箱 / GitHub 登录）。
  Portainer 挂载 `/var/run/docker.sock` 等于宿主机 root 权限，**未加 Access 前不要启用该路由**。
- 首次打开 `https://docker.0x81.uk` 完成 Portainer 管理员设置；若要求 setup token，看
  `docker compose -f docker-compose.prod.yml logs portainer`。
- 默认镜像 `portainer/portainer-ce:lts`；VPS 拉 Docker Hub 不稳定时在 `.env` 设置
  `PORTAINER_IMAGE=<可达镜像>`（部署脚本的 `docker compose pull` 会拉它）。
- 路由、保留原始 Host 和 `Cache-Control: no-store` 都在 `website-rs` 里：改完要重新构建并推送
  `website-rs` 镜像、部署新 tag 才生效。
- `website-rs` 只做普通 HTTP 反代：Portainer 的镜像/容器列表、启停、**镜像删除**等 REST 功能
  正常；容器终端、实时日志等 WebSocket 功能可能不可用，需要时改走 Cloudflare Tunnel 直连
  `localhost:9443`。管理面板响应在本路由下固定 `Cache-Control: no-store`，不参与缓存。

### 监控与接口耗时（Prometheus UI）

- 只运行 `prometheus`（`prom/prometheus:v3.15.1`），**不部署 Grafana**，不发布宿主机端口。
  Prometheus 只从 Compose 内网抓 `website-rs:9100/metrics`；自带查询 UI 经 `website-rs` 的
  `prometheus.0x81.uk` 暴露，同时校验原始 Host 并禁用缓存。
- `prometheus.0x81.uk` 需要 Cloudflare DNS 记录（一层子域，现有 `*.0x81.uk` 证书可直接覆盖），
  并且**必须像 `docker.0x81.uk` 一样配置 Cloudflare Access**：Prometheus UI 自身没有登录鉴权，
  这是唯一访问控制层。本地 HTTP 调试用 `.env` 的 `PROMETHEUS_EXTERNAL_URL=http://prometheus.0x81.uk`。
- `website-rs` 会把每个请求的单次耗时写进日志（不再只记录 `/health`）：

  ```text
  request host=moyan.0x81.uk method=GET path=/api/... status=200 duration_ms=12.345
  ```

  查看：

  ```bash
  docker compose -f docker-compose.prod.yml logs -f --tail=200 website-rs | grep 'duration_ms='
  ```

  日志只记 URL path，不记 query string，避免把登录回调 code / token 打进日志。
  `path` 是单请求的精确路径；指标里的 `route` 会把纯数字、UUID、长十六进制段
  归一化成 `:id`，并最多保留 6 段，避免高基数拖垮 Prometheus。
- Prometheus 抓取间隔 15 秒，保留 `15d` 且硬上限 `512MB`（`prometheus-data` 卷）。
- 指标名：`website_rs_http_requests_total{host,method,route,status}` 与
  `website_rs_http_request_duration_seconds{host,method,route}`。打开 `https://prometheus.0x81.uk`
  的 Query 页面执行：

  ```promql
  # 按域名 P95
  histogram_quantile(0.95, sum by (le, host) (rate(website_rs_http_request_duration_seconds_bucket[5m])))

  # Top 10 慢接口 P95
  topk(10, histogram_quantile(0.95, sum by (le, host, route) (rate(website_rs_http_request_duration_seconds_bucket[5m]))))

  # 按域名 + 状态码的请求速率
  sum by (host, status) (rate(website_rs_http_requests_total[1m]))
  ```

  Prometheus UI 没有可保存的多面板 Dashboard，但支持查询历史、URL 收藏、Graph/Table 与
  Targets/Rules/TSDB 状态等页面；对当前单个 `website-rs` 指标场景足够。
- `monitoring/` 是 Compose 的 bind mount 依赖：Deploy Production workflow 会同步到 VPS；
  手工部署时也要把 `monitoring/` 放到部署目录。改 `prometheus.yml` 后重启 Prometheus：
  `docker compose -f docker-compose.prod.yml restart prometheus`。

### micro-gateway / Agent API（api.0x81.uk、agent.0x81.uk）

- `agent-api`（Tact agent，rust-micro gRPC transport）与 `micro-gateway`（HTTP → gRPC 协议网关）
  都在 `docker-compose.yml` / `docker-compose.prod.yml` 里，**不发布宿主机端口**；
  `website-rs` 用 `PROXY_UPSTREAM_HOST_API` / `PROXY_UPSTREAM_HOST_AGENT=micro-gateway`
  反代，端口 8080 写死在 `website-rs/src/main.rs`，响应固定 `Cache-Control: no-store`。
- 公网入口统一为 `api.0x81.uk`（通用：admin / rehearse / agent 等按 `Micro-Service` 路由）；
  `agent.0x81.uk` 保留为 Agent API 的专用别名。两者都经 `website-rs` 反向代理到同一个
  `micro-gateway:8080`。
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
- 网关限流：`GATEWAY_RATE_LIMITS` 使用 `service:method:limit:window_secs[:user_id]` 规则，支持 `*` 通配；Redis（`GATEWAY_REDIS_URL` → compose `micro-redis`）用原子脚本按 `(Micro-Service, Micro-Method, userId)` 计数，超限返回 HTTP 429 + `Retry-After`，Redis 不可用时命中规则的请求返回 503。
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

## Rust 服务的构建与部署（CI 编译，服务器只运行）

> 生产部署已切换为上一节的 **私有 GHCR 镜像**流程：`docker-compose.prod.yml` 使用 Dockerfile
> 默认的 full stage（二进制在镜像内），服务器只 `pull` / `up`。本地 `docker-compose.yml` 里
> `moyan-backend` 也改为直接构建 `full` stage（容器内自带 yt-dlp，不依赖宿主机或 `./bin`）；
> 本节描述的 GitHub Release 二进制 + `fetch-rust.sh` + runtime 镜像挂载保留给 `website-rs`
> 与应急后备，以及 `release-rust-binaries.yml` 的既有行为。

`website-rs` 与 `moyan-backend` 的镜像**只含运行时依赖**：二进制在 CI 里编译成 GitHub Release
资产，服务器按 tag 下载后挂载进容器。服务器上没有 cargo / Rust 工具链，`git pull` 也不再搬运
二进制（历史提交里还有旧的，git 不会回收，也不会自动删除）。

> 职演、InkSpeak 与管理端服务（`micro-auth-backend` / `micro-admin-backend` / `micro-rehearse-backend` / `micro-inkspeak-backend`）
> 都是 Rust 服务，走 GHCR 矩阵；Go `rehearse-backend` 已退役。
> 网关的新路由（`auth.0x81.uk` / `rehearse.0x81.uk`）只存在于**合并后重新编译**的 `website-rs`
> 里——服务器上那份 `bin/website-rs` 来自旧 tag 的话，两个域名都会落到本地占位路由
> （`/` 返回 200 的 `{"status":"ok"}`）。发新 tag 或本地 `PLATFORM=linux/amd64 scripts/build-rust.sh website-rs`
> 后替换 `bin/`，再 `docker compose restart website-rs`。

### Rust 门禁（`.github/workflows/rust-checks.yml`）

`fmt → clippy -D warnings → test → release build`，与 tact 上的本地推送门禁同一顺序。

目前覆盖 `website-rs`、`agent-api`、`micro-gateway`、`micro-auth-backend`、`micro-admin-backend`、`micro-rehearse-backend`、`micro-inkspeak-backend`，改动任一目录都会触发：

- `website-rs`：8 个路由/缓存/请求 Host 测试；它是全部流量的入口，`resolve_upstream`
  出错**不会报错**，只会静默把请求丢到占位路由。
- `agent-api`：14 个 JSON/protobuf/`common.v1.Result`/流式/真实 gRPC transport 测试。
- `micro-gateway`：含默认拒绝、策略优先级、路由、鉴权、身份注入与限流测试。
- `micro-gateway` 的 Redis 共享计数测试可通过 `GATEWAY_TEST_REDIS_URL=redis://127.0.0.1:56379/0` 启用（未设置时跳过）。
- `micro-inkspeak-backend`：RPC 端到端测试（词库/学习、设置、教练、YouTube/课程播客）。

⚠️ **`moyan-backend` 暂未纳入**，因为它现在过不了：`cargo fmt --check` 有 **213 处**差异
（整个 crate 没跑过 rustfmt），`cargo clippy -- -D warnings` 有 **23 个**错误。这些全是卫生
问题、没有正确性 bug（`&PathBuf` 该用 `&Path`、多余 `return`、无谓 `clone`、死字段、未用变量、
`too_many_arguments` 等）。清理是独立的一块活：先 `cargo fmt`，再逐个改 lint，做完把它加进
workflow 的 matrix。

### 一次发布 + 一次部署

```text
[开发机]  git tag v0.1.0 && git push origin v0.1.0
      │
      ▼
[GitHub Actions]  Release Rust Binaries（ubuntu-latest，tag 触发）
      ├─ PLATFORM=linux/amd64 scripts/build-rust.sh
      │    ├ 两个服务各自 Dockerfile 的 builder 段编译（工具链/glibc 与本地一致）
      │    ├ docker cp 提取 ELF → elf-arch.py 校验架构 → 写 bin/<service>.rev
      │    └ cd bin && sha256sum website-rs moyan-backend > SHA256SUMS
      └─ 发布 release 资产：website-rs · moyan-backend · *.rev · SHA256SUMS
      │
      ▼
[服务器]  git pull                        ← 只更新源码 + compose + scripts，不含二进制
      ├─ scripts/fetch-rust.sh v0.1.0      ← 匿名即可（仓库 public），走 api.github.com
      │    └ 下到临时目录 → 校验 sha256 + ELF 架构 → bin/x.new → rename 覆盖
      └─ docker compose up -d              ← 只建 runtime 层（apt/pip，之后走缓存）
           └ 全部容器起来：Rust 服务走 GHCR / 挂载 bin/，前端按静态站镜像启动
```

### 服务器上的落盘与容器拓扑

```text
 /root/Projects/0x81-website/   ← 服务器上的部署目录（既是开发 checkout 也是 compose 目录；
                                    git pull 只更新到这里）
 ├── docker-compose.yml
 ├── scripts/{build-rust.sh, fetch-rust.sh, lib/elf-arch.py}
 ├── .env                       ← 手工放的密钥文件（不进 git、也不进 release），chmod 600
 │      AUTH_ADMIN_TOKEN=…          → 网关管理令牌 / micro-admin / 内部 users.ensure 共享令牌（留空则 compose 直接报错退出）
 │      AUTH_JWT_SECRET=…           → micro-auth-backend 独占的 JWT 签发/校验密钥（`:?` 强制，必须 ASCII）
 │      REHEARSE_DATABASE_URL=…     → 留空 = 容器内 SQLite；生产建议 Postgres pooler
 │      REHEARSE_LLM_*              → 职演 LLM 的 env 兜底（权威在 DB 的 rehearse_settings）
 │      GH_TOKEN=（可选）            → 仅 REPO 指向私有仓库时需要（fetch-rust.sh）
 ├── certs/{origin.pem, origin-key.pem}
 └── bin/                       ← 唯一由 fetch-rust.sh 填充，不在版本控制里
      ├── website-rs        10.3 MB / 0755   →  挂进 /app/website-rs（:ro,Z）
      ├── website-rs.rev    git 50adf90 · built 2026-09-17T… · linux/amd64
      ├── moyan-backend     18.2 MB / 0755   →  挂进 /app/moyan-backend（:ro,Z）
      └── moyan-backend.rev

 docker compose up -d 之后的容器：

   website-rs      :80 :443   0x81/website-rs-runtime:local（只装 ca-certificates, curl）
                     ├ /app/website-rs  ← bin/website-rs
                     ├ /certs           ← ./certs
                     └ healthcheck GET /health

   moyan-backend   :4323      本地 docker-compose.yml：0x81/moyan-backend:local（Dockerfile full stage，
                     镜像内自带二进制、yt-dlp 独立二进制、libsqlite3-0）
                     ├ /data              ← ${MOYAN_DATA_DIR:-./moyan-backend/data}（SQLite）
                     │                       dev 默认在仓库里；生产在 .env 里指向数据盘
                     │                       （本机 MOYAN_DATA_DIR=/data/moyan-data，/data 是 /dev/vdb1）
                     └ healthcheck GET /api/health

   micro-auth-backend :4326   Rust + rust-micro；复用 moyan 库的 users 表，唯一持有 AUTH_JWT_SECRET
   micro-admin-backend :4325  Rust + rust-micro；管理 RPC + 音频附件；同时连 moyan / rehearse 库
   micro-rehearse-backend :4324 Rust + rust-micro；连 moyan-postgres 的 rehearse 库，启动时 sqlx 迁移
   micro-inkspeak-backend :4330 Rust + rust-micro；InkSpeak RPC + 媒体兼容端点；连 moyan 库并共享 /data/podcast
   micro-redis     :6379       Redis 7；仅 compose 内网供 micro-gateway 限流（本地映射 127.0.0.1:56379）

   前端 9 个      0xindex:4320 · website:4321 · crab-web:4322 · micro-web:4326 · memory-web:4327 · inkspeak-web:4328 · moyan-web:5000 · moyan-admin:5001 · rehearse-web:4324
                     └ 常规多阶段构建（node 构建 → Caddy 托管 dist），与 Rust 二进制无关

 流量：Cloudflare → website-rs:80/443 →（按 Host 反代，规则见上面「架构」）→ 9 个前端
                                                            ├ /api → moyan-backend:4323
                                                            └ auth.0x81.uk / rehearse.0x81.uk 直连对应后端
```

### 三条常用路径

| 场景 | 命令 | 说明 |
|------|------|------|
| **首次部署** | `git clone` → `cp .env.example .env` 后填 `AUTH_ADMIN_TOKEN` / `AUTH_JWT_SECRET` / `MOYAN_POSTGRES_PASSWORD`（`chmod 600 .env`）→ `scripts/fetch-rust.sh <tag>` → scp 两个证书文件（见「HTTPS」）→ `docker compose up -d --build` → `scripts/check-tls.sh` | 必须先 fetch：否则 compose 会把不存在的 `./bin/<service>` 建成空目录。`rehearse-db-init` 会幂等创建 `rehearse` 库，`micro-rehearse-backend` 启动时自动迁移；自检不通过就是证书没就位或没生效。漏写 `AUTH_ADMIN_TOKEN` 的表现是 compose 直接报错退出 |
| **日常更新** | `git pull` → `scripts/fetch-rust.sh <tag>` → `docker compose up -d` | 只重启容器、只建 runtime 层；只有改过 Dockerfile 的依赖列表才加 `--build`。证书没换就不用动 |
| **换证书** | `scp` 新证书到 `<server>:/root/Projects/0x81-website/certs/`（两个文件都换，别只换一个）→ `chmod 600 origin-key.pem` → `docker compose restart website-rs` → `scripts/check-tls.sh` | 证书是纯手工部署件之一（另一个是根 `.env`），不进 git / 不进 release；Cloudflare Origin 证书最长 15 年，无需续期自动化。自检会校验"确实是私钥且与证书配对"，配错文件当场报错 |
| **回滚** | `scripts/fetch-rust.sh <旧 tag> && docker compose up -d` | 版本锚点是 tag，不用碰 git 历史 |

后备手段（CI 挂了 / 服务器连不上 GitHub）：在开发机 `scripts/build-rust.sh` 编出**同样的两个
文件**，`scp` 到服务器 `bin/`，再 `docker compose up -d`。compose 只关心 `bin/<service>` 里
是什么，不关心它怎么来的。

> **从"二进制随仓库提交"切到本流程时的第一次部署**：`bin/*` 之前是被跟踪的，删除它们的那个
> `git pull` 会**连带删掉服务器工作区里的旧二进制**。所以这次必须
> `git pull` → `scripts/fetch-rust.sh <tag>`（或先从开发机 scp）→ 才能 `docker compose up -d`，
> 不能只 `git pull`。缺失时 compose 会把 `./bin/<service>` 建成的空目录挂进容器，表现为
> 容器起不来、日志里全是 exec 失败。

### 生产库备份（每日热备，本地；云上传可选但当前未启用）

> **当前状态（2026-09-26）**：只做**本地**每日热备（`/data/storage-backup/`，留 7 天），
> 云上传**未启用**——用户暂时不接云。脚本里的 Google Drive 上传路径（OAuth 设备码 + `drive.file`）
> 已实现且离线自测通过，想上云时按下面「首次配置」走一遍授权即可，**不需要重新改代码**。
> 注意：Google Cloud 的 **API 密钥（`?key=…`）无法用于备份**——它标识项目而非身份，
> Drive/Cloud Storage 的写操作一律要求 OAuth 2.0；上传/列目录/删除带 API 密钥只会得到
> `401 Invalid Credentials`（实测：`key=` 的错误 domain 是 `usageLimits/keyInvalid`，
> 而 OAuth 头的错误才是 `authError`）。

墨言的 SQLite 生产库（`/data/moyan-data/moyan.db`，见 `MOYAN_DATA_DIR`）由宿主脚本每天热备一次；
若配置了 Drive 凭据，还会把 gzip 快照上传到 Google Drive。**不下载服务账号密钥**（Google 明确不推荐：长期、可移植、泄露后可在 GCP 里
横向使用），也不自建 OIDC 签发者——用你自己的 Google 账号做一次**设备码授权**，本机只保存一枚
**refresh token**：作用域是 `drive.file`（只能看/管本应用创建的文件）、可在 Google 账号里随时撤销、
不做任何 GCP 资源级授权。

| 组件 | 位置 |
|------|------|
| 备份脚本 | `scripts/backup-moyan-db.py`（软链到 `/usr/local/bin/moyan-db-backup`） |
| 配置 | `/etc/moyan-db-backup.conf`（文件夹名 / 保留天数；**不含**密钥） |
| OAuth 凭据 | `/etc/moyan-backup/google-oauth.json`（`client_id`/`client_secret`/`refresh_token`，0600） |
| Drive 目录 | 你的网盘里名为 `moyan-backups` 的文件夹（首次上传自动创建） |
| 定时器 | `moyan-db-backup.timer`（本机时区 UTC → 每天 03:30 UTC = 北京 11:30，`Persistent=true`） |
| 本地暂存 | `/data/storage-backup/moyan-YYYYmmdd-HHMMSS.db.gz`（默认留 7 天，0600） |
| 说明 | 备份放在**数据盘**（`/data` = `/dev/vdb1`）上，与库同盘：整盘故障会一起丢。要异地/异盘冗余就得上云（见下）或再加一份到系统盘 |
| 日志 | `journalctl -u moyan-db-backup` |

常用命令：

```bash
moyan-db-backup --authorize      # 仅在要上云时：一次性授权，打印 URL + 用户码

moyan-db-backup --check          # 自检：刷新令牌 + 打印 Drive 账号与配额
systemctl start moyan-db-backup.service          # 立刻备份一次（含上传与校验）
journalctl -u moyan-db-backup -n 20 --no-pager
moyan-db-backup --no-upload      # 只做本地热备（演练）
moyan-db-backup --force          # 即使数据没变化也生成一份新备份
```

首次配置（**可选**，只在要上云时做；Google Cloud 控制台，约 3 分钟）：

1. 建项目（如 `moyan-backup`）→ **API 和服务 → 库** → 启用 **Google Drive API**。
2. **OAuth 同意屏幕**：User type 选 External；填应用名与支持邮箱；**Scopes 只需加
   `https://www.googleapis.com/auth/drive.file`**；测试用户里加上你自己的 Google 账号。
3. **凭据 → 创建凭据 → OAuth 客户端 ID**：应用类型必须选
   **「电视和受限输入设备」（TVs and Limited Input devices）**——只有这种类型支持设备码流程。
   拿到 **client_id / client_secret**。
4. 在服务器写凭据骨架并授权（服务端不会把密钥回显到日志）：

   ```bash
   install -d -m 700 /etc/moyan-backup
   install -m 600 /dev/null /etc/moyan-backup/google-oauth.json
   cat > /etc/moyan-backup/google-oauth.json <<'JSON'
   { "client_id": "<你的 client_id>", "client_secret": "<你的 client_secret>" }
   JSON
   moyan-db-backup --authorize      # 按提示在浏览器里输入用户码
   moyan-db-backup --check          # 打印出你的邮箱 = 授权生效
   ```

5. 授权成功后把 `/etc/moyan-db-backup.conf` 里的 `MOYAN_BACKUP_REQUIRE_UPLOAD=1` 打开
   （此后"缺凭据/刷新失败"会让 systemd 单元变成 failed，能第一时间发现云备份断了）。
   手动跑一次 `systemctl start moyan-db-backup.service`，日志里出现
   "已上传 Drive：moyan-backups/…（md5 与字节数校验通过）" 即完成。

⚠️ **最容易踩的坑：OAuth 同意屏幕停留在「测试」状态时，refresh token 只有 7 天有效期**，
一周后备份会开始报 `invalid_grant`。把发布状态改成**「生产」**即可长期有效（`drive.file` 不是
敏感/受限作用域，无需提交审核；只是首次授权会多一个"未验证应用"提示，走"高级 → 继续访问"）。
脚本遇到 `invalid_grant` 会直接提示这两点并给出重授权命令。

设计取舍（都不改容器、不需要停后端）：

- **热备而非冷备**：用 python3 内置 `sqlite3` 的 backup API 从**正在被后端写入**的库取一致性
  快照，随后对快照跑 `PRAGMA integrity_check`，不 ok 就拒绝上传。
- **上传即校验**：比对本地 gzip 的 md5 与 Drive 返回的 `md5Checksum` 及字节数，不一致当失败。
- **失败不丢**：上传失败保留本地文件并返回非 0，下次运行补传（对象名带时间戳，不互相覆盖）。
- **数据没变化就不重复备份**：每次先取快照并算内容指纹（md5），与状态文件
  `/data/storage-backup/.state.json` 里上一份的指纹一致时**直接跳过**（只打一行日志、
  不生成新文件、也不重复上传），`--force` 可强制生成。指纹是**快照字节**的 md5，所以
  任何真实写入（含增删后留下的空闲页变化）都会触发新备份——只会多备，不会漏备。
  状态文件里还记着 `uploaded` 标记：数据没变但上一份没传成功时，会在下次运行补传。
- **当前那份永不删除**：保留策略会跳过状态文件指向的那一份，避免"数据长期不变 → 唯一一份
  备份被清理 → 反而没有备份"。
- **只备份数据库**：`system_vocabulary.json` 在 git 里、`.env` 是密钥，都不上云；库内有用户
  邮箱/昵称，所以本地文件 0600、Drive 里也只放这一个文件夹。
- 未授权阶段（`MOYAN_BACKUP_REQUIRE_UPLOAD` 未开）只警告不报错，本地备份照常每天跑。

恢复：Drive 里下载 `moyan-*.db.gz` → `gunzip` → 停后端 → 替换 `MOYAN_DATA_DIR` 指向目录里的
`moyan.db` → `docker compose up -d`。回滚旧库前先备份当前文件。

撤销授权：Google 账号 → 安全 → 「第三方应用和您授予的访问权限」里移除该应用即可（
`drive.file` 作用域只能看到它自己上传的文件）。

### 细节与约束

- `GH_TOKEN` **可选**。仓库是 public，`scripts/fetch-rust.sh` 匿名就能读 release 资产，
  默认不用填。只有把 `REPO` 指向私有仓库时才需要 fine-grained PAT、权限 `Contents: Read`；
  它和其它密钥一样写在**仓库根** `.env` 里（脚本就从那里读，见下一节），不会写进任何产物。
  注意别填过期 token：GitHub 对无效凭证连公开资源也回 401，脚本会先验一次并自动丢弃。
- 两个 Dockerfile 都拆成 `runtime`（仅运行时依赖）与 `full`（把二进制 COPY 进镜像）两段。
  本地 `docker-compose.yml` 里 `website-rs` 用 `build.target: runtime` + 挂载
  `./bin/website-rs`；`moyan-backend` 直接 `build.target: full`，不再挂载 `./bin/moyan-backend`
  （本地容器内自带 yt-dlp，不依赖宿主机）。`docker build ./website-rs` 的默认行为仍是 `full`，不受影响。
- `0x81/website-rs-runtime:local` 这个镜像**只存在于本机**（本机构建产物，不在任何 registry）。
  compose 里给了 `pull_policy: build`，所以它不会去 registry 找它们：`docker compose pull` 会把
  这些服务报成 `Skipped` / `No image to be pulled`（这是正常的），`up` 则在镜像缺失时自动补建。
  如果看到 `pull access denied for 0x81/website-rs-runtime, repository does not exist or may
  require 'docker login'`，说明 compose 版本较旧或镜像还没构建过 —— 别把 `docker compose pull`
  放进部署流程，用 `docker compose up -d`（需要时加 `--build`）即可。
- 编译复用各项目 Dockerfile 的 `builder` 段，以保证工具链与 glibc 匹配
  （`moyan-backend` 的二进制要求 GLIBC ≥ 2.39，只能跑在 trixie runtime 上）；CI 与本地
  跑的是同一条命令，所以产物一致。
- 产出的都是 **Linux 二进制**，发布 workflow 固定 `linux/amd64`；`scripts/fetch-rust.sh`
  下载后会校验 sha256 与 ELF 架构，不符直接失败（避免部署时才 `Exec format error`）。
  服务器是 arm64 时，改 workflow 的 `PLATFORM` 与服务器侧 `PLATFORM=linux/arm64`，并保证
  runtime 层也是同架构。
- 落盘是"先下到临时目录 → 校验 sha256 与 ELF 架构 → 在 `bin/` 内写 `.new` 再 rename 覆盖"，
  所以下载中断、校验失败或磁盘写满都不会让 compose 挂上半个二进制，旧版本仍可跑。
- `bin/<service>.rev` 记录该二进制的来源提交、编译时间与架构，是判断"它是哪版源码编的"
  的依据；`cat bin/*.rev` 可查。
- 与二进制无关但同样要就位的是 TLS 证书：`./certs:/certs:ro,Z`（`:Z` 与其它挂载一致；SELinux
  enforcing 的机器上不加会读不到，而网关只 warn 并退回仅 HTTP）。部署后用
  `scripts/check-tls.sh` 断言 443 真的在服务，别只看容器"起来了"。
- **网关取主机名要同时看 `Host` 头与 URI authority**：HTTP/2 **没有 `Host` 头**（authority 在
  `:authority`，hyper 把它放进 URI，URI 成绝对形式 `https://host/path`），而 Cloudflare 回源默认
  走 h2；HTTP/1.1 则反过来只有 `Host` 头、URI 是 origin-form。只读其一的后果很阴：h2 请求匹配
  不到任何上游，直接落到网关自己的占位路由（`/`、`/health` 返回 200 的 `{"status":"ok"}`），
  表现成"整站变成一段 JSON 但处处 200"。`website-rs` 的 `request_host()` 同时处理两种形式，
  没匹配上上游时还会打 `no upstream configured for host ...` 告警——看到这条就说明有请求打到了
  没配置的 Host 名。
  ⚠️ **判断某个新域名「配好了没有」不要只看 `/`**：占位路由本身就有 `/` 和 `/health`，两者在
  路由缺失时也返回 200 的 `{"status":"ok"}`。要打一个只有真实上游才有的路径（例如
  `/api/auth/me`），它在路由缺失时返回 **404**、路由生效后返回 **401**——状态码的变化才是信号。
- 管理后台的域名现状见下面「管理后台的域名与 TLS」——**走 `https://admin-moyan.0x81.uk`，
  https 已通**。

### 管理后台的域名与 TLS（2026-09-18 更新）

网关（`website-rs/src/main.rs:170`）两个名字都收，差别全在 Cloudflare 那一侧：

| 名字 | DNS 记录 | HTTP | HTTPS |
|---|---|---|---|
| `admin-moyan.0x81.uk` | ✓ Cloudflare（172.67.222.124 / 104.21.70.97） | ✓ 200（**不跳转**，见下） | ✓ **200，证书校验通过** |
| `admin.moyan.0x81.uk`（旧名） | ✗ **NXDOMAIN**（记录已不存在） | — | — |

（查 DNS 用 Cloudflare DoH：`curl -sS -H 'accept: application/dns-json'
"https://cloudflare-dns.com/dns-query?name=<name>&type=A"`，NXDOMAIN 回 `"Status":3`。）

- `admin-moyan.0x81.uk` **只有一层子域**，正好被 Cloudflare Universal SSL 的 `*.0x81.uk`
  覆盖（实测证书 `CN=0x81.uk`，SAN 只有 `0x81.uk` / `*.0x81.uk`，Google Trust Services 签发），
  所以补一条 DNS 记录就够了，**不需要任何自有证书**——`https://…/login` 直接 200、校验通过。
- ⚠️ **Always Use HTTPS 仍未生效**：`http://admin-moyan.0x81.uk/login` 返回 200 而不是 301，
  即用 `http://` 书签时 `X-Admin-Token` 仍会明文过网。要去 Cloudflare 打开**区域级**的
  Always Use HTTPS（这是 CF 控制台设置，不在仓库里）。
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
  `/root/Projects/0x81-website/.env`；`scripts/fetch-rust.sh` 先 `cd` 到仓库根再读同一个文件，
  两处一致。`moyan-backend/.env`、`moyan-web/.env` 等**子目录** `.env` 只服务手动宿主机
  `dev-run.sh` / `vite dev`，compose 完全不看它们（本地 Docker 后端也读根 `.env`）。
- **前缀按归属分**：`AUTH_*` 是跨产品认证件：`AUTH_JWT_SECRET` 只由 `micro-auth-backend` 读取
  （签发/校验 JWT），`AUTH_ADMIN_TOKEN` 供网关管理鉴权、`micro-admin-backend` 与内部
  `/internal/users/ensure` 共享；compose 用 `:?` 强制，缺了直接启动失败。`MOYAN_*` 只喂墨言；
  `REHEARSE_*` 只喂职演。换 `AUTH_JWT_SECRET` 会让所有已发出的 token 立即失效。
  旧键名 `MOYAN_JWT_SECRET` / `MOYAN_ADMIN_TOKEN` 已在 2026-11-02 改名：服务器 `.env` 里的键
  要跟着改，**值原样搬**。
- **`MOYAN_DATA_DIR` = SQLite 数据目录（宿主侧，挂到容器 `/data`）**：不设 = `./moyan-backend/data`
  （仓库内，dev 默认）；生产建议指到独立数据盘，本机填 `/data/moyan-data`（`/data` 是 `/dev/vdb1`，
  与系统盘 `/dev/vda1` 分开）。⚠️ 改这个键**等于换挂载源**：只有
  `docker compose up -d`（重建容器）才生效，`restart` 只会重新解析**同一个**源路径；
  且必须先把旧的 `moyan.db` 拷进新目录，否则新目录是空库看起来像"数据丢了"。
  校验：`docker exec 0x81-website-moyan-backend-1 stat -c %i /data` 与宿主目标目录 inode 相同。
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
scripts/build-rust.sh website-rs   # 首次需要：website-rs 仍挂载 ./bin/website-rs
docker compose up -d --build
```

- `moyan-backend` 在本地 `docker-compose.yml` 里直接构建 Dockerfile 的 `full` stage
  （多阶段编译，容器内自带 `yt-dlp` / `libsqlite3` / 匹配的 glibc），**不需要**宿主机
  安装 yt-dlp，也不需要先编译 `bin/moyan-backend`。
- 墨言本地前后端一键启停用 `scripts/moyan-dev.sh start`：后端走
  `docker compose up -d --build moyan-backend`，前端（5000）与管理后台（5001）仍是本机
  `vite dev`；`moyan-backend` 会通过 compose 依赖自动拉起 `moyan-postgres`。详见脚本头部注释。
- 宿主机直接跑 `moyan-backend/dev-run.sh` 时默认连 `postgres://moyan:moyan@127.0.0.1:55432/moyan`；
  可先用 `docker compose up -d moyan-postgres` 启动本地库，或通过 `moyan-backend/.env` 覆盖。
- 本地 Docker 是 arm64（Apple Silicon 上的 Colima）时，`moyan-dev.sh` 会优先使用本机原生
  镜像 `rust:1.99-bookworm` / `debian:trixie-slim` 构建，避免把 Rust 编译放进 QEMU；可用
  `MOYAN_RUST_IMAGE` / `MOYAN_DEBIAN_IMAGE` 覆盖，未设时回退 Dockerfile 默认镜像。

服务：

| 服务 | 端口 | 说明 |
|------|------|------|
| `website-rs` | `80` / `443` | 网关入口 |
| `0xindex` | `4320` | 主站（也可直接访问） |
| `website` | `4321` | tact（也可直接访问） |
| `crab-web` | `4322` | CrabBridge（也可直接访问） |
| `micro-web` | `4326` | rust-micro（也可直接访问） |
| `memory-web` | `4327` | auto-memory-rs（也可直接访问） |
| `inkspeak-web` | `4328` | InkSpeak（也可直接访问） |
| `moyan-backend` | `4323` | 墨言 API |
| `micro-auth-backend` | `4326`（容器内；本地映射 `4329`） | 统一登录 / JWT 服务（`auth.0x81.uk` 上游） |
| `micro-rehearse-backend` | `4324`（本地；生产仅 Caddy 反代） | 职演用户侧新后端（RPC + 兼容 HTTP） |
| `micro-inkspeak-backend` | `4330`（本地；生产仅 Caddy/gateway 反代） | InkSpeak RPC + 媒体兼容 HTTP |
| `micro-gateway` | `8080`（容器内；本地发布） | HTTP `/api/v1` → rust-micro gRPC 网关 |
| `moyan-web` | `5000` | 墨言前端（Caddy；`/api` → moyan-backend，`/api/auth/*` → micro-auth-backend） |
| `moyan-admin` | `5001` | 墨言管理后台（Caddy；`/api` → gateway，`/api/admin/files/*` → micro-admin） |
| `micro-admin-backend` | `4325`（本地；生产仅 Caddy 反代） | 管理端 RPC + 音频下载 HTTP |
| `prometheus` | 无（经网关） | 监控查询 UI；经 `prometheus.0x81.uk` → `website-rs` → `prometheus:9090`；抓 `website-rs:9100/metrics` |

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
# 墨言前端（本地 .env.local：VITE_API_URL=http://127.0.0.1:4323，
# VITE_AUTH_URL=http://127.0.0.1:4329，分别指向 moyan-backend 与 micro-auth-backend）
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
