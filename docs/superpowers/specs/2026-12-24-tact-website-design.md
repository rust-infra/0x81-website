# tact 官网设计（2026-12-24）

## 目标

把 `website/` 从旧版「琥珀 CRT / v0.19」落地页升级为 tact v2 的产品官网，并明确以 **TUI 为主角、ACP 为差异化能力**，桌面端后置：

- `/` 英文，`/zh` 中文，两侧文案 key 一一对应
- 先讲清楚 tact 是什么：Rust 写的**终端优先**编程智能体，一套 `tact_host` 运行时同时提供完整 TUI、ACP v2 服务端与原生桌面应用
- 首屏默认展示 TUI（不再是 Desktop），导航与内容顺序都把 TUI / ACP 放在最前
- 用真实产品细节建立可信度：40 个原生工具、三层上下文压缩、并行工具波次、持久 Goals、工作树子代理、TUI 交互与无头模式、ACP 协议能力
- 视觉上从社区常见的「暗色 AI 渐变」里跳出来，同时与 Tact Desktop 的原生应用图标和蓝色主色保持一致

## 视觉方向

**暖纸 + Tact 蓝 + 控制室式的信息编排。**

- 画布用暖纸色（`#f3f1ea`），正文墨色（`#0e1014`），Tact 蓝（`#007aff` / `#0064d6`）做唯一强强调色
- 品牌图标直接用 tact 仓库的 `crates/desktop/assets/app-icon.svg` → `public/favicon.svg`，`app-icon.png` 用作导航、mock 窗口与页脚标识
- 字体沿用 Tact Desktop 的设计资产：IBM Plex Sans（400/600）+ Lilex Mono（400），放在 `public/fonts/`，不依赖 Google Fonts；许可证随字体一起入库
- 大标题紧字距、无衬线；技术标签、章节编号、终端、架构图用等宽字体；细分隔线、网格底纹、坐标式编号（01–08）构成「控制室」语气
- 明暗节奏：暖纸 Hero → 暖纸 TUI（深色终端窗口）→ 深色 ACP 协议区 → 暖纸 Runtime / Why / Features → Tact 蓝 Local-first → 深色 Desktop → 暖纸 Install → 深色 Footer

## 页面结构（TUI / ACP 前置，Desktop 后置）

| 顺序 | 区块 | 作用 |
|---|---|---|
| — | `Nav` | 粘性导航：`ai.0x81 / tact`、TUI / ACP / Capabilities / Desktop / Install、GitHub、语言切换；移动端折叠菜单 |
| — | `Hero` | 主张 + 安装命令 + GitHub CTA；右侧 `HeroConsole` 默认展示 **Terminal**，可切 **ACP** / Desktop |
| 01 | `Terminal`（TUI） | **Screenshot**（默认，真实 TUI 截图，Claude Dark 主题，2000×1299，配图注与「查看大图」）、**Feature tour**（交互 mock：PLAN、工具组、diff、行内权限门、后台 / 子代理 / 压缩行、输入框、状态栏）、**Headless**（无头模式输出）；14 套主题标签与 4 个 TUI 特性卡 |
| 02 | `Acp` | 深色 ACP v2 区：**Client view**（T3 Code 浅色聊天 mock：消息、计划、diff、压缩、权限、输入框）/ **Wire log**（JSON-RPC over stdio 事件流）双视图；4 个 ACP 特性、构建命令、文档链接 |
| 03 | `Runtime` | 三个前端（Terminal → ACP → Desktop）→ `tact_host` → `tact` → `tact_agent_core` → providers / store / extensions 的架构图与前端卡片 |
| 04 | `Why` | 「活得比上下文窗口更久的 agent loop 是分布式系统」：四个运行时问题与后端解法对照表 |
| 05 | `Features` | Bento 能力网格：上下文压缩、并行波次、持久 Goals、工作树子代理、权限门、Extensions |
| 06 | `Principles` | Local-first 蓝底宣言：0 账号 / 1 个 SQLite / 3 种权限模式 / 40 个工具，以及状态落盘位置 |
| 07 | `Desktop` | 后置的 Tact Desktop 展示：可切浅 / 深色主题与五个检查器标签（Run / Goals / Subagents / Context / Background）；六条桌面特性 |
| 08 | `Install` | OS tab 安装命令、配置示例、交互 / 桌面 / 无头运行方式、源码构建、资源链接 |
| — | `Footer` | 品牌、导航列（TUI / ACP / Capabilities / Desktop / Install）、`ai.0x81` 外链、MIT 与版权 |

### 交互

- `HeroConsole`：`role=tablist`，顺序 Terminal → ACP → Desktop，默认 Terminal；支持点击与方向键 / Home / End；切换时不影响页面高度
- `Terminal`：顶部 `Screenshot` / `Feature tour` / `Headless` 三标签，默认 `Screenshot`；截图支持响应式 `srcset`（1000 / 1600 / 2000）并链接到完整大图；支持键盘方向键；主题行展示 14 套 TUI 主题
- `Acp`：顶部 `Client view` / `Wire log` 标签切换，分别展示 T3 Code 客户端界面与 ACP v2 JSON-RPC 日志；支持键盘方向键
- `Desktop`：预览主题按钮切换 mock 的 `data-theme`；检查器标签切换内容面板，同样支持方向键
- `Install`：Unix / Windows 用原生 radio + `:has()` 切换命令，不依赖 JS
- 所有复制按钮（Hero 安装命令、Install 命令 / 配置、ACP 构建命令）由 `BaseLayout` 统一处理，带 `navigator.clipboard` 失败回退与 1.8 秒状态恢复
- 滚动进入动画只在 JS 可用且未开启 `prefers-reduced-motion` 时生效；关闭 JS 内容仍完整可见
- 移动端菜单可点击外部 / Esc / 链接关闭

## 内容口径

产品事实以 `/Users/rg/Projects/tact` 的 `README.md`、`ARCHITECTURE.md`、`crates/desktop/assets/app-icon.svg`、`crates/tact-acp/README.md` 与桌面原型设计稿为准：

- 定位：terminal-first AI coding agent，Rust，MIT，无账号，无托管服务，默认无遥测
- 首屏标题仍保留 `Long-running agents, under your control.`，副标题与 meta 明确「终端优先 TUI + ACP v2 stdio」
- 版本：官网主视觉写 `v2.0`，终端 mock 写 `v2.0.10`（工作区 `Cargo.toml` 当前版本）
- 工具数：40 个原生工具（不是旧站的 40+）
- 权限模式：`default` / `plan` / `auto`
- TUI 事实：全屏键盘优先、流式输出、inline diff、行内权限门、prompt queue、`/` 命令与技能、无头模式、`resume --last`、14 套主题（`ink` / `claude` / `retro` / `brutal` / …）
- TUI 实拍图：用户提供的 tact TUI 截图（Claude Dark 主题，2000×1299），存为 `public/tui.png`，并生成 `public/tui-1000.png`、`public/tui-1600.png` 供响应式加载；TUI 区的 Screenshot 标签默认展示
- ACP 事实：`tact-acp` 是 ACP v2 stdio 前端，不是 TUI 的一种模式；每个 session 拥有独立 `HostSession`，共享同一套配置、持久化、Goals、子代理、MCP、技能与钩子；T3 Code 是首个消费方；`/compact-context`、`/model-select`、`/permission-mode` 等映射
- 安装命令：沿用 tact README 的 `install.sh` / `install.ps1`；Rust 1.99+
- 链接：只保留仓库中真实存在的路径（Releases、ARCHITECTURE.md、LICENSE、book/index_zh.html、crates/tact-acp/README.md、Issues、Ko-fi、agentclientprotocol.com）；旧站死链 `CONTRIBUTING.md` 已移除

文案统一放在 `website/src/i18n/{en,zh}.json`。改一侧必须同步另一侧，key 和数组长度都保持一致。

## 实现约束

- Astro 5 静态输出，`trailingSlash: "never"`，继续由容器内 Bun `server.ts` 与 Caddy 托管；不引入前端框架或构建时外部字体请求
- 组件拆分：`Nav` · `Hero` · `HeroConsole` · `Terminal` · `Acp` · `Runtime` · `Why` · `Features` · `DesktopMock` · `Desktop` · `Principles` · `Install` · `Footer`；页面只负责组合与传 `t`
- 顺序调整只需改两个页面的组合；当前两页均为 `Hero → Terminal → Acp → Runtime → Why → Features → Principles → Desktop → Install`
- 页面宽度验证：320 / 390 / 768 / 1024 / 1440，全部无横向溢出（`scrollWidth === clientWidth`）；移动端 TUI / ACP 窗口内可见子元素不越界
- 无障碍：跳转链接、可见焦点环、tab 语义与键盘操作、装饰元素 `aria-hidden`、`prefers-reduced-motion` 降级
- 状态同步：`website/package.json` 版本为 `2.0.0`；`astro.config.mjs` 的 `site` 为 `https://tact.0x81.uk`

## 验证

- `cd website && npm run build` 通过，输出 `/` 与 `/zh` 两个静态页
- Headless Chrome 检查 320 / 390 / 768 / 1024 / 1440 均无横向溢出
- 截图检查：Hero 默认 TUI、TUI Screenshot / Feature tour / Headless、ACP Client view / Wire log、ZH 文案、Desktop 后置展示、移动端 TUI / ACP 窗口与截图加载
- 交互脚本验证：Hero 三标签默认 Terminal；TUI 三标签默认 Screenshot；ACP 两标签；复制按钮状态；Desktop 主题 / 检查器；移动菜单；本地字体与截图加载
- 英文 / 中文 i18n key 与数组长度对比无差异

## 后续可选项

- 生成 `public/og-image.png`（1200×630）并把 `BaseLayout` 的 `og:image` 从图标换成整图
- 等 `tact` 发布带签名安装产物的正式版后，把 mock 的版本号从 `v2.0.10` 改成实际 release tag
