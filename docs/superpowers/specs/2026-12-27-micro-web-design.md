# rust-micro 官网设计（2026-12-27）

## 目标

为 `rust-micro`（[rust-infra/rust-micro](https://github.com/rust-infra/rust-micro)）新建独立产品官网 `micro-web/`，域名 **`rust-micro.0x81.uk`**，与 tact（`tact.0x81.uk`）、CrabBridge（`crab.0x81.uk`）并列挂在 `website-rs` 网关后：

- `/` 英文，`/zh` 中文，两侧文案 key 一一对应
- 讲清楚 rust-micro 是什么：**go-micro v5 的地道 Rust 移植**（不含 agent 模块），Go 兼容的 `Micro-*` 头、codecs、错误信封、registry 记录与外部驱动；**v0.1 Alpha，Apache-2.0**
- 用可验证的产品事实建立可信度：24 个 Go ↔ Rust 互通叶子用例、6 个 workspace crate、8 个按 feature 启用的外部驱动、11 篇任务配方
- 视觉上与前两个站区分开：tact 是暖纸 + Tact 蓝，crab 是琥珀 CRT；rust-micro 用**蓝图纸底 + Rust 橙强调 + 深色协议面板**

## 视觉方向

**蓝图纸 + Rust 橙 + 线级协议。**

- 画布：浅冷蓝纸 `#edf2f7`，正文墨色 `#0c1a29`，Rust 橙 `#c25a22` / `#a24412` 作唯一强强调色，协议蓝 `#1a6cb5` 作辅助色
- 深色面板：`#071522` / `#0b1f32`，用于 Hero 终端、Wire 区、Interop 区与 Footer；蓝格底纹、坐标式编号（01–08）构成「协议控制室」语气
- 字体沿用仓库里已有的设计资产：IBM Plex Sans（400/600）+ Lilex Mono（400），放在 `public/fonts/`（从 `website/public/fonts/` 复制，许可证一并入库），不依赖 Google Fonts
- 图标 `public/favicon.svg`：深蓝方底 + 两个浅橙 L 形层块 + 右上协议蓝亮点
- 明暗节奏：蓝图纸 Hero（右侧深色终端）→ 蓝图纸 Define → 深色 Wire → 蓝图纸 Architecture / Drivers → 深色 Interop → 蓝图纸 CLI → Rust 橙 Principles → 蓝图纸 Install → 深色 Footer

## 页面结构

| 顺序 | 区块 | 作用 |
|---|---|---|
| — | `Nav` | 粘性导航：`ai.0x81 / rust-micro`、Define / Wire / Architecture / Drivers / Interop / Install、GitHub、语言切换；移动端折叠菜单 |
| — | `Hero` + `HeroWire` | 主张 + `cargo add rust-micro --features mdns` + GitHub / Architecture CTA；右侧 `HeroWire` 三标签：**Service**（`#[rust_micro::service]` 示例）/ **Proto**（`.proto` + micro-build）/ **Wire log**（mucp HTTP/1.1 请求、响应、结构化错误） |
| 01 | `Define` | 两种服务定义方式：`#[rust_micro::service]` 过程宏 vs `micro-build`（prost + 内嵌 protoc）；下方 codec 卡讲 protobuf / proto3 JSON 按 `Content-Type` 分派与内嵌描述符 |
| 02 | `Wire` | 深色协议面板四标签：**RPC exchange** / **Error envelope** / **Registry record** / **mDNS TXT**；5 张协议事实卡（Micro-* 头、Context metadata、Content-Type 映射、Streams、TLS / mTLS） |
| 03 | `Architecture` | 分层图：Tooling（micro CLI / micro-build / micro-macros）→ 门面 `rust-micro` → 内核 `micro-core` 模块 → feature-gated drivers → 对端与基础设施；下方工作区地图与 `register_plugins` 示例 |
| 04 | `Drivers` | 内置（无需 feature）与按 feature 启用驱动对照表；facade feature 开关；重连/恢复能力列表 |
| 05 | `Interop` | 深色证据区：4 个数字（24 / 6 / 11 / 8）、互通路径表（核心矩阵、Debug 端点、mDNS、流与 gRPC、JWT RS256、错误与 broker、插件矩阵、Proto 与 SQL）、兼容性基线与 `docs/STATUS.md` 链接 |
| 06 | `CLI` | `micro` 命令一览（new / generate / call / stream / describe / services / health / plugins / skill install）、端到端 shell 流程、Agent Skill 与库复用两张卡 |
| 07 | `Principles` | Rust 橙底宣言：0 unsafe / 0 panic / 1:1 模块路径 / 24 互通用例，以及 workspace lint 清单 |
| 08 | `Install` | 从源码构建 CLI、Cargo.toml 依赖、Greeter 服务示例、启动与调用；6 张资源卡（GitHub、Architecture、Status、Recipes、Agent Skill、docs.rs） |
| — | `Footer` | 品牌、站点 / 文档 / 更多三列、`ai.0x81` 外链、Apache-2.0 与版权 |

### 交互

- `HeroWire`：`role=tablist`，顺序 Service → Proto → Wire log，默认 Service；支持点击与左右方向键 / Home / End
- `Wire`：四标签（RPC / Error / Registry / mDNS），默认 RPC；同样支持键盘
- 所有复制按钮（Hero 安装命令、Define 代码、CLI 流程、Install 命令 / 配置）由 `BaseLayout` 统一处理，带 `navigator.clipboard` 失败回退与 1.8 秒状态恢复
- 滚动进入动画只在 JS 可用且未开启 `prefers-reduced-motion` 时生效；关闭 JS 内容仍完整可见
- 移动端菜单可点击外部 / Esc / 链接关闭

## 内容口径

产品事实以 `/Users/rg/Projects/rust-micro` 的 `README.md`、`docs/STATUS.md`、`docs/ARCHITECTURE.md`、`docs/IMPLEMENTATION_PLAN.md`、`docs/recipes/*.md`、`skills/rust-micro/SKILL.md` 与 `Cargo.toml` 为准：

- 定位：go-micro v5 的惯用 Rust 移植（不含 agent 模块），Go 兼容 `mucp` 头、codecs、JSON 错误信封、registry 记录、外部驱动协议；**不宣称全量 go-micro 兼容**
- 版本口径：`v0.1 Alpha`；Edition 2024 · `rust-version = 1.90`；Apache-2.0
- 模块：`service` / `server` / `client` / `web::Service` / `api::Gateway` / `registry` / `selector` / `transport` / `codec` / `broker` / `store` / `cache` / `config` / `events` / `auth` / `debug`
- 驱动：内置 `mdns`（`mdns` feature）/ `memory` registry，`http` / `memory` transport（HTTP/1.1 + H2C，可选 `h2c-framed`），`http` / `memory` broker，`memory` / `file` store & cache，`noop` / HS256 & Go-compatible RS256 JWT；feature-gated `grpc`、`etcd`、`consul`、`nats`（registry / broker / transport）、`redis`、`rabbitmq`、`kafka`、`sql`（Postgres / MySQL / SQLite）
- 互通：`tests/go-interop` 24 个叶子用例、核心矩阵 go-micro v5.30.1、插件矩阵 v5.2.0 + 插件模块 v1.0.2；不覆盖 Go `net/rpc` jsonrpc/protorpc；HTTP/1.1 流仅 Rust-Rust
- CLI：`micro new` / `generate` / `call` / `stream` / `describe` / `services` / `health` / `plugins` / `skill install`
- 链接只保留仓库中真实存在的路径：GitHub、README、ARCHITECTURE.md、STATUS.md、docs/recipes、skills/rust-micro/SKILL.md、LICENSE、Issues、docs.rs/rust-micro

文案统一放在 `micro-web/src/i18n/{en,zh}.json`。改一侧必须同步另一侧，key 和数组长度都保持一致。

## 实现约束

- Astro 5 静态输出，`trailingSlash: "never"`，`astro.config.mjs` 的 `site` 为 `https://rust-micro.0x81.uk`
- 容器内 Caddy 直接托管 `dist/`（端口 `4326`），Dockerfile 多阶段 = `npm ci` → `astro build` → `caddy:2-alpine`；`server.ts` 仅为本地 `bun run start` 保留
- 组件拆分：`Nav` · `Hero` · `HeroWire` · `Define` · `Wire` · `Architecture` · `Drivers` · `Interop` · `Cli` · `Principles` · `Install` · `Footer`；页面只负责组合与传 `t`
- 无障碍：跳转链接、可见焦点环、tab 语义与键盘操作、装饰元素 `aria-hidden`、`prefers-reduced-motion` 降级
- 页面宽度验证：320 / 390 / 768 / 1024 / 1440 无横向溢出（`scrollWidth === clientWidth`）；代码块内部允许横向滚动

## 网关与部署接入

- `website-rs/src/main.rs`：`resolve_upstream` 新增 `rust-micro.0x81.uk → ("PROXY_UPSTREAM_HOST_MICRO", 4326)`，并在 `routing_table_maps_every_configured_host` 测试中钉住
- `docker-compose.yml` / `docker-compose.prod.yml`：新增 `micro-web` 服务（端口 `4326`，生产镜像 `ghcr.io/rust-infra/0x81-website-micro-web`）；`website-rs` 增加 `PROXY_UPSTREAM_HOST_MICRO=micro-web` 与 `depends_on: micro-web`
- `.github/workflows/docker-build.yml`：matrix 新增 `micro-web`（context `./micro-web`）
- `scripts/release-images.sh`：`ALL_SERVICES` 增加 `micro-web`，前端分支加入构建参数
- `0xindex/src/data/products.ts`：`rust-micro` 产品的 `url` 从 GitHub 改为 `https://rust-micro.0x81.uk`
- 上线前需要在 Cloudflare 给 `rust-micro.0x81.uk` 加 DNS 记录（与其它 `*.0x81.uk` 一样指向本机）；一层子域，被 Universal SSL 的 `*.0x81.uk` 覆盖

## 验证

- `cd micro-web && npm run build` 通过，输出 `/` 与 `/zh` 两个静态页
- Headless Chrome 检查 320 / 390 / 768 / 1440 均无横向溢出（`scrollWidth === clientWidth`）
- 交互脚本验证：Hero 三标签默认 Service 且可切换；Wire 四标签默认 RPC 且可切换；复制按钮绑定；移动菜单开合
- 英文 / 中文 i18n key 与数组长度对比无差异
- `cd website-rs && cargo fmt --all -- --check && cargo test --all-targets` 通过（含新增路由测试）
