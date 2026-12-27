# auto-memory-rs 官网设计（2026-12-27）

## 目标

为 `auto-memory-rs`（[rust-infra/auto-memory-rs](https://github.com/rust-infra/auto-memory-rs)）新建独立产品官网 `memory-web/`，域名 **`memory.0x81.uk`**，与 tact、CrabBridge、rust-micro 并列挂在 `website-rs` 网关后：

- `/` 英文，`/zh` 中文，两侧文案 key 一一对应
- 讲清楚 auto-memory-rs 是什么：**本地优先的 Rust 知识库**，Obsidian Markdown 是唯一真源，SQLite 索引是可重建的派生状态，MCP 把知识图谱交给 AI Agent
- 用可验证的产品事实建立可信度：26 个 MCP 工具、stdio / Streamable HTTP / SSE 三种传输、FTS5 / 向量 / 混合检索、7 个宿主插件包、单 crate 四层架构
- 视觉上与已有产品站区分：tact 是暖纸 + Tact 蓝，crab 是琥珀 CRT，rust-micro 是蓝图纸 + Rust 橙；auto-memory-rs 用**冷紫索引卡片纸 + 电光鸢尾 + 荧光笔黄 + 深紫控制台**

## 视觉方向

**索引卡片 + 活记忆图谱。**

- 画布：冷紫纸面 `#f3f0fa`，正文墨色 `#181321`，次要文字 `#645b72` / `#6d6379`
- 主色：电光鸢尾 `#5b35e8` / `#3f20b7`，作为链接、按钮、Agent 区整块色场
- 强调色：荧光笔黄 `#dcff6f`，只用于高亮、选中态与深色底上的关键信息；深色文字保证对比度
- 深色面板：`#1a1225` / `#241932`，用于 Memory Lens、检索控制台、MCP 传输面板与 Footer
- 字体：Bricolage Grotesque（标题 700/800）+ Atkinson Hyperlegible Next（正文 400/700）+ Azeret Mono（代码与数据），全部本地托管在 `memory-web/public/fonts/`，许可证一并入库；中文回退到 PingFang SC / Hiragino Sans GB / Microsoft YaHei
- 图形语言：顶部突出的「索引卡片标签」、纸张卡片、图谱画布的点阵底纹、细线表格与真实代码/数据面板；不使用通用 SaaS 圆角卡片阵列
- 明暗节奏：冷紫纸 Hero → 纸面 Source → 深紫 Search → 纸面 Graph → 鸢尾色 Agents → 纸面 Local → 纸面 Install → 深色 Footer

## 页面结构

| 顺序 | 区块 | 作用 |
|---|---|---|
| — | `Nav` | 粘性导航：`ai.0x81 / auto-memory-rs`、Source / Search / Graph / Agents / Install、GitHub、语言切换；移动端折叠菜单 |
| — | `Hero` + `MemoryLens` | 主张「Your notes stay Markdown. Your agents get memory.」+ 安装命令 + 两个 CTA；右侧 Memory Lens 三标签：**Markdown**（原始笔记）/ **SQLite index**（派生实体、观察、关系、FTS5、vec0）/ **MCP recall**（Agent 调用与 permalink 返回） |
| 01 | `Source` | 三段投影流：Obsidian vault → memory.db → MCP + CLI；下方契约表说明真源、派生状态、写入路径、恢复、同步与无锁定 |
| 02 | `Search` | 深色检索控制台三标签：Keyword（FTS5 + BM25）/ Semantic（sqlite-vec · 384d）/ Hybrid（max + 0.3 × min）；使用 fixture vault 真实查询 `rust` 与真实分数；右侧列出过滤项与可选 reranker |
| 03 | `Graph` | 可点击的 fixture 知识图谱：6 个节点、9 条有向关系；选择节点更新右侧 permalink、出边、入边与 `auto-memory context` 命令 |
| 04 | `Agents` | 鸢尾色整块区域：会话生命周期（开始 → 工作 → 压缩 → 恢复）+ MCP 传输切换（stdio / Streamable HTTP / 容器）+ 安全选项 + 7 个宿主插件 |
| 05 | `Local` | 大字号不变量「Markdown is the only durable state. memory.db is a projection.」+ 四层架构 + 能力清单 |
| 06 | `Install` | 三步安装（安装二进制 / 注册 vault / 接入 Agent）、MCP 客户端配置示例、资源入口与最终 CTA |
| — | `Footer` | 品牌、站点 / 文档 / 更多三列、`ai.0x81` 外链、AGPL-3.0-or-later |
| 分享 | `/share` / `/zh/share` | 独立分享页：可截图分享卡片（1200×630 视觉比例）、二维码、复制链接、系统分享与 X / Telegram / 微博入口；`/share-card` 与 `/zh/share-card` 为 OG 图源（noindex） |

### 交互

- `MemoryLens`：`role=tablist`，默认 Markdown；支持点击与方向键 / Home / End；首次加载只在 Markdown 高亮行做一次高亮扫过
- `Search`：三标签，默认 Keyword；键盘可切换；分数保留各通道原生尺度
- `Graph`：节点按钮 `aria-pressed`，选择后更新右侧详情与连线状态；移动端显示短路径，桌面显示完整路径
- `Agents`：传输标签默认 stdio，支持键盘切换
- 分享页：复制链接状态恢复；支持 `navigator.share` 时显示系统分享按钮；X / Telegram / 微博分享 URL 带当前语言站点链接
- 所有复制按钮由 `BaseLayout` 统一处理，带剪贴板回退与 1.8 秒状态恢复
- 移动端菜单支持点击外部 / Esc / 链接关闭；`prefers-reduced-motion` 关闭动画与平滑滚动
- 移动端安装区把步骤放在资源列表之前，保证先看到可执行内容

## 内容口径

产品事实以 `/Users/rg/Projects/auto-memory-rs` 的 `README.md`、`docs/usage.md`、`docs/architecture-guide.md`、`docs/search-pipeline-tutorial.md`、`docs/knowledge-graph.md`、`docs/hooks.md`、`specs/mcp-spec.md`、`Cargo.toml` 与 `plugins/` 为准：

- 定位：Markdown 为唯一真源，SQLite 索引为派生状态；无 Web UI、无云同步依赖
- 检索：FTS5 BM25、bge-small-en-v1.5 384 维向量、`max + 0.3 × min` 混合融合、可选交叉编码器重排
- 检索区数字来自 `docs/search-pipeline-tutorial.md` 的 fixture vault 实跑结果，查询词为 `rust`
- 图谱区节点与关系来自 `docs/knowledge-graph.md` 的 fixture vault
- MCP：26 个工具；stdio、Streamable HTTP、legacy SSE；`--read-only` 隐藏并拒绝 6 个写工具；支持 bearer token、TLS、反向代理 allowlist
- 宿主：Codex、Claude Code、Tact、DeepSeek Harness、Antigravity、Pi、omp，共 7 个插件包
- 能力：PDF 导入、OKF v0.2 导出、Wiki 导航页、Picoschema validate / infer / diff、增量 reindex、watch
- 许可证：AGPL-3.0-or-later
- 不宣称 auto-memory-rs 提供 Web 管理界面、云同步或未实现的云端 workspace 功能

文案统一放在 `memory-web/src/i18n/{en,zh}.json`。改一侧必须同步另一侧，key 和数组长度保持一致。

## 实现约束

- Astro 5 静态输出，`trailingSlash: "never"`，`astro.config.mjs` 的 `site` 为 `https://memory.0x81.uk`
- 容器内 Caddy 直接托管 `dist/`（端口 `4327`），Dockerfile 多阶段 = `npm ci` → `astro build` → `caddy:2-alpine`；`server.ts` 仅为本地 `bun run start` 保留
- 组件拆分：`Nav` · `Hero` · `MemoryLens` · `Source` · `Search` · `Graph` · `Agents` · `Local` · `Install` · `Footer`；页面只负责组合与传 `t`
- 分享页组件：`SharePage` · `SharePoster`；分享图 `public/og-image.png` / `public/og-image-zh.png` 由生产构建的 `/share-card` / `/zh/share-card` 截图生成（1200×630），二维码 `public/share-qr.svg` 指向 `https://memory.0x81.uk/`
- 无障碍：跳转链接、可见焦点环、tab 语义与键盘操作、图表节点可聚焦、装饰元素 `aria-hidden`、`prefers-reduced-motion` 降级
- 颜色对比：正文与次要文字均满足 4.5:1；深色面板、鸢尾色场与荧光笔黄底使用配套前景色
- 页面宽度验证：320 / 390 / 768 / 1024 / 1440 无页面横向溢出（`scrollWidth === clientWidth`）；代码块内部允许横向滚动

## 网关与部署接入

- `website-rs/src/main.rs`：`resolve_upstream` 新增 `memory.0x81.uk → ("PROXY_UPSTREAM_HOST_MEMORY", 4327)`，并在 `routing_table_maps_every_configured_host` 测试中钉住
- `docker-compose.yml` / `docker-compose.prod.yml`：新增 `memory-web` 服务（端口 `4327`，生产镜像 `ghcr.io/rust-infra/0x81-website-memory-web`）；`website-rs` 增加 `PROXY_UPSTREAM_HOST_MEMORY=memory-web` 与 `depends_on: memory-web`
- `.github/workflows/docker-build.yml`：matrix 新增 `memory-web`（context `./memory-web`）
- `scripts/release-images.sh`：`ALL_SERVICES` 增加 `memory-web`，前端分支加入构建参数，服务总数更新为 13
- `0xindex/src/data/products.ts`：`auto-memory` 产品的 `url` 从 GitHub 改为 `https://memory.0x81.uk`
- 上线前需要在 Cloudflare 给 `memory.0x81.uk` 加 DNS 记录（与其它 `*.0x81.uk` 一样指向本机）；一层子域，被 Universal SSL 的 `*.0x81.uk` 覆盖

## 验证

- `cd memory-web && npm run build` 通过，输出 `/` 与 `/zh` 两个静态页
- 英文 / 中文 i18n key 与数组长度对比无差异
- Headless Chrome 检查 320 / 390 / 768 / 1024 / 1440 均无页面横向溢出（`scrollWidth === clientWidth`）
- 交互脚本验证：Memory Lens 三标签与键盘 Home 切换；Search 三标签；Graph 选择 `projects/alpha` 后详情与出边更新；Agents 三传输切换；移动菜单开合；复制按钮数量
- 分享页验证：`/share` / `/zh/share` 在 1440 / 390 无横向溢出；复制按钮、系统分享、X / Telegram / 微博链接、语言切换与返回链接正常；`/share-card` / `/zh/share-card` 为 1200×630、noindex；主站中英文 `og:image` 分别指向对应分享图，`twitter:card` 为 `summary_large_image`
- 截图检查：桌面与移动端 Hero、Source、Search、Graph、Agents、Local、Install、Footer 均已逐区查看并修正
- `cd website-rs && cargo fmt --all -- --check && cargo test --all-targets` 通过（含新增 `memory.0x81.uk` 路由测试）
