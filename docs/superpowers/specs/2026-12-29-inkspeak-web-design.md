# InkSpeak 官网设计（2026-12-29）

## 目标

为 `inkspeak-app/` 的 Flutter 英语练习 App 新建独立产品官网 `inkspeak-web/`，域名 **`inkspeak.0x81.uk`**，挂在 `website-rs` 网关后：

- `/` 英文，`/zh` 中文，两侧文案 key 与数组长度一一对应
- 讲清楚 InkSpeak 是什么：把**间隔重复词汇、语音优先的 AI 陪练、课程播客跟读**放在同一张书桌里，按一条小小的每日路线练习
- 在 App 尚未公开发布的前提下，不伪造 App Store / Google Play 下载入口；主 CTA 指向站内**真实可交互的三轮口语样本**
- 视觉延续 App 的 **Focus Walk · Cozy Diorama**，与已有产品站区分：tact 暖纸蓝、crab 琥珀 CRT、rust-micro 蓝图纸橙、memory 冷紫索引卡、InkSpeak 暖纸 / 暮色 + 珊瑚橙

## 视觉方向

**暖纸书桌 + 暮色自习室。**

- 画布：暖纸 `#f7f3ea`，卡片 `#fffdf8`，正文墨色 `#1f1b17`，次要文字 `#5f574d` / `#6b6053`
- 主色：珊瑚橙 `#d9573f` / `#b9412c`；辅色：琥珀 `#e29a42`、天空蓝 `#6fa9d6`、鼠尾草绿 `#7fa88b`、紫罗兰 `#9a8bcb`
- 暮色主题：纸面 `#171411`、卡片 `#231f1a`、墨色 `#f2eadd`、珊瑚 `#ee7a61`，对应 App 的 dark 主题
- 字体：Bricolage Grotesque（标题 700/800）+ Atkinson Hyperlegible Next（正文 400/700）+ Azeret Mono（状态、代码与数据），全部本地托管在 `inkspeak-web/public/fonts/`，许可证一并入库；中文回退 PingFang SC / Hiragino Sans GB / Microsoft YaHei
- 图形语言：真实播客封面、狐狸头像与舞台图 + 纸张、便签、书桌、窗框等 CSS 几何；不使用通用 SaaS 卡片阵列
- 明暗节奏：暖纸 Hero → 纸面 Practice → 浅纸 Demo → 纸面 Interview → 纸面 Principles → 深色 Closing / Footer；整页可通过主题按钮切到暮色版本

## 页面结构

| 顺序 | 区块 | 作用 |
|---|---|---|
| — | `Nav` | 粘性导航：`ai.0x81 / InkSpeak`、Practice / Coach demo / Podcast / Interviewer、暖纸 / 暮色切换、语言切换；移动端折叠菜单 |
| — | `Hero` | 主张「A quieter way to learn English. / 把英语，练成日常。」+ 两个 CTA；右侧 Focus Walk 三站（Vocabulary / AI Coach / Podcast）与手机样机联动，切换展示词汇首页、陪练反馈、播客跟读；漂浮真实播客封面 |
| 01 | `Practice` | 一张书桌三种练习：词汇（间隔重复 + 7 天趋势 + 词库）、AI 陪练（场景 + 逐轮反馈 + 沉浸模式）、课程播客（逐句字幕 + 单句循环 + 跟读）；三段交错图文 |
| 01a | `Screenshots` | 真实 App 截图画廊：首页、AI 陪练（Daily Standup）、课程播客、统计四张模拟器实拍，桌面四列错落 / 移动端横向吸附滚动 |
| 02 | `CoachDemo` | 可交互三轮口语样本：Daily Standup，两个选项 / 轮；选择后展示「更自然的说法」与原因，三轮后给出可带走表达和 App 内下一步 |
| 03 | `Interview` | AI 面试官：材料 → 面试档案 → 面试后统一复盘；强调面试中不逐轮纠错 |
| 04 | `Principles` | 四条产品原则：路线不是连胜、语音是选项、反馈为了下一轮、随光线变化的书桌；深色 Closing CTA |
| — | `Footer` | 品牌、练习 / 产品 / 更多三列、`ai.0x81` 外链、Flutter / iOS / Android |
| — | `ShareFab` | 右下角悬浮分享：复制链接、系统分享、X / Telegram / 微博；Esc / 外部点击关闭 |

### 交互

- Hero：`role=tablist`，默认 Vocabulary；点击与方向键切换，手机样机、底部导航高亮与说明文字同步
- Coach demo：每一步选择后禁用选项、显示用户气泡与反馈；Next 进入下一轮；最后一轮切换为全宽复盘；Start over 重置
- 主题：Nav 的日 / 月按钮切换 `data-theme="light|dusk"`，写入 `localStorage`；`BaseLayout` 在首屏渲染前恢复，避免闪烁
- 移动菜单：点击外部 / Esc / 链接关闭；`aria-expanded` 与菜单按钮标签同步
- 分享面板：打开后聚焦复制按钮，关闭后焦点回到触发按钮；`navigator.share` 可用时显示系统分享
- 所有动画遵守 `prefers-reduced-motion`；页面无横向溢出（320 / 390 / 1440 验证）

## 内容口径

产品事实以 `inkspeak-app/README.md`、`lib/core/translations.dart` 与真实 App 截图为依据：

- 定位：英语单词与口语练习；词汇 / 陪练 / 播客 / 统计 / 设置五个主入口
- 词汇：间隔重复、词库、学习卡片、7 天趋势
- AI 陪练：预置场景、自定义场景、逐轮纠错 / 沉浸模式、键盘与语音等价、可重听、带走表达
- AI 面试官：简历 / 职位材料、生成并编辑面试档案、敏感信息删除、面试中不逐轮纠错、结束后复盘
- 播客：课程对话、逐句字幕、中文翻译、语速、单句循环、跟读、全屏播放器
- 主题：暖纸 / 暮色；支持语速、音色、自动播放与云端同步设置
- **不宣称** InkSpeak 已上架 App Store / Google Play；站点明确标注 App 仍在开发中
- 三轮口语样本是**脚本化演示**，不是实时模型；页面已明确标注

文案统一放在 `inkspeak-web/src/i18n/{en,zh}.json`。改一侧必须同步另一侧，key 和数组长度保持一致。

## 实现约束

- Astro 5 静态输出，`trailingSlash: "never"`，`astro.config.mjs` 的 `site` 为 `https://inkspeak.0x81.uk`
- 容器内 Caddy 直接托管 `dist/`（端口 `4328`），Dockerfile 多阶段 = `npm ci` → `astro build` → `caddy:2-alpine`；`server.ts` 仅为本地 `bun run start` 保留
- 组件拆分：`Nav` · `Hero` · `Practice` · `Screenshots` · `CoachDemo` · `Interview` · `Principles` · `Footer` · `ShareFab`；页面只负责组合与传 `t`
- 资源：复用 `inkspeak-app` 的 `podcast-cover.png`、`fox-head.png`、`fox-stage.png` 与 App 图标，放在 `inkspeak-web/public/images/` 与 `public/`；真实 App 截图取自 iOS 模拟器（暖纸主题），放在 `inkspeak-web/public/images/screens/`
- 无障碍：跳转链接、可见焦点环、tab 语义与键盘操作、`aria-live` 反馈、装饰元素 `aria-hidden`、`prefers-reduced-motion` 降级
- 颜色对比：正文、次要文字、标签与深色面板均按 4.5:1 检查
- 页面宽度验证：320 / 390 / 1440 无页面横向溢出

## 网关与部署接入

- `website-rs/src/main.rs`：`resolve_upstream` 新增 `inkspeak.0x81.uk → ("PROXY_UPSTREAM_HOST_INKSPEAK", 4328)`，并在 `routing_table_maps_every_configured_host` 测试中钉住
- `docker-compose.yml` / `docker-compose.prod.yml`：新增 `inkspeak-web` 服务（端口 `4328`，生产镜像 `ghcr.io/rust-infra/0x81-website-inkspeak-web`）；`website-rs` 增加 `PROXY_UPSTREAM_HOST_INKSPEAK=inkspeak-web` 与 `depends_on: inkspeak-web`
- `.github/workflows/docker-build.yml`：matrix 新增 `inkspeak-web`（context `./inkspeak-web`）
- `scripts/release-images.sh`：`ALL_SERVICES` 增加 `inkspeak-web`，前端分支加入构建参数，服务总数更新为 14
- 本次不修改 `0xindex`：InkSpeak 是语言学习 App，暂不纳入现有 AI 产品索引；待 App 公开发布后再决定是否加入
- 上线前需要在 Cloudflare 给 `inkspeak.0x81.uk` 加 DNS 记录（与其它 `*.0x81.uk` 一样指向本机）；一层子域，被 Universal SSL 的 `*.0x81.uk` 覆盖

## 验证

- `cd inkspeak-web && npm run build` 通过，输出 `/` 与 `/zh` 两个静态页
- 英文 / 中文 i18n key 与数组长度对比无差异
- Headless Chrome 检查 320 / 390 / 1440 均无页面横向溢出
- 交互脚本验证：Hero 三站切换与说明更新；Coach demo 选项 / 反馈 / 下一轮 / 复盘 / 重开；主题切换与 localStorage；移动菜单开合；分享面板开合与社交链接生成；所有站内锚点存在
- 图片检查：首屏与懒加载图片在滚动后均成功加载；真实封面与狐狸素材使用原图
- 截图检查：英文 / 中文桌面与移动端、暮色主题、教练选项、复盘、移动分享面板均已逐区查看
- `cd website-rs && cargo fmt --all -- --check && cargo test --all-targets` 通过（含 `inkspeak.0x81.uk` 路由）
- `bash -n scripts/release-images.sh` 与 `docker compose config -q`（本地 / 生产）通过
- `docker build ./inkspeak-web` 通过（多阶段构建产出 Caddy 静态站镜像）
- 容器内 Caddy 验证：`/`、`/zh`、`/zh/` 与静态图片均返回 200，未知路径返回 404
