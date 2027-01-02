# 微服务迁移模拟器自测报告（2027-01-02）

对象：`rehearse-app`（Expo dev client，`uk.x81.rehearse`，iPhone 18 Pro 模拟器 iOS 27.2）。

后端联调链路：

- `micro-auth-backend`（本地 `:4329`）
- `micro-rehearse-backend`（本地 `:4324`）
- `micro-admin-backend`（本地 `:4325`，RPC 通过 mDNS 注册）
- `micro-gateway`（本地 `:8080`）
- Postgres `moyan-postgres`（本地 `127.0.0.1:55432`，`moyan` / `rehearse` 两库）
- 本地 stub LLM `127.0.0.1:18080`

## 1. 启动方式

三种 Rust 服务以本地二进制启动，均设置 `MICRO_REGISTRY=mdns`、`MICRO_TRANSPORT=grpc`、
`MICRO_SERVER_ADDRESS=0.0.0.0:0`。`micro-admin-backend` 使用 `moyan` 与 `rehearse`
两个数据库 URL，HTTP 附件端口监听 `127.0.0.1:4325`。

模拟器未重新安装 App，直接复用已安装的 dev client；向
`Library/Application Support/uk.x81.rehearse/RCTAsyncLocalStorage_V1/manifest.json`
注入有效 HS256 用户 JWT 和用户信息后，通过
`exp+rehearse-app://expo-development-client/?url=http://127.0.0.1:8083` 启动，
随后用 `simctl openurl rehearse://...` 深链切换页面并截图核验。

## 2. 页面验证

| 页面/路由 | 结果 | 观察 |
| --- | --- | --- |
| 首页 `/(tabs)/rehearse` | 通过 | 中文界面正常渲染；拿到配额 `100`、场景库 `11` 个、3 个练习入口，无错误横幅 |
| 设置 `/settings` | 通过 | 主题、语言、语音识别/合成、演练默认模式等区块正常渲染 |
| 历史 `/history` | 通过 | 4 个 Tab、空态正常，无旧数据残留 |
| 语音与密钥 `/speech-settings` | 通过 | 系统识别/发音提示正确显示“无需密钥” |
| 演练会话 `/rehearse/session?scenarioId=interview_screening&source=preset` | 通过 | 场景标题、Rachel/Recruiter 人设、开场白、推荐表达和 `0/12` 轮次正常；配额显示 `今日 99`（API 演练已消耗一轮） |

模拟器验证截图（临时文件）：`/tmp/rehearse-launch.png`、`/tmp/rehearse-settings.png`、
`/tmp/rehearse-history.png`、`/tmp/rehearse-speech.png`、`/tmp/rehearse-session.png`。

## 3. 网关与 RPC 实测

### 管理端链路

使用 `X-Admin-Token` 通过 `micro-gateway` 调用 `micro-admin-backend`：

- `AdminService.Ping` → `{"ok":true}`
- `VocabularyService.ListDecks` → 返回真实 Postgres 词库，`cardCount` 为 proto3 JSON 字符串
- `UserService.ListUsers` → 返回真实用户分页，`total` 为字符串
- `RehearseSettingsService.GetSettings` → 返回 `dailyTurnLimit: 100`，`apiKeySet` 缺省按 false 处理
- 无 token 调用 → HTTP 401 + `{"code":401,"detail":"管理员令牌无效"}`
- `Accept-Language: zh-CN` 的空词库名校验 → `errCode: 40000`, `"name 不能为空"`
- `Accept-Language: en-US` 的同一请求 → `"name must not be empty"`

### 用户端链路

使用 HS256 用户 JWT 通过 `micro-gateway` 调用 `micro-rehearse-backend`：

- `CoachService.WhoAmI` → 返回网关注入的 `sub` / `email` / `name` / `status`
- `CoachService.GetQuota` → 返回配额及 `llmConfigured: true`
- `ScenarioService.ListScenarios` → 返回 `en-US` 场景
- `CoachService.Turn` / `CoachService.Summary`（stub LLM）→ `errCode: 0`，返回回复与复盘
- `UserSettingsService.UpdateSettings` / `GetSettings` → 成功读写设置文档
- 无 Authorization 调用 → HTTP 401 + `{"code":401,"detail":"用户令牌无效"}`

## 4. 结论与边界

- 迁移后的网关鉴权、身份头注入、两队微服务 RPC、`common.v1.Result` 错误码与
  `Accept-Language` 本地化、移动端 micro 协议适配均已通过真实进程联调。
- `moyan-admin` 前端已切换到 `/api/v1`，管理端错误 toast 直接使用后端 `message`；
  `moyan-admin` 测试、构建与 lint 均通过。
- 模拟器没有点击通道（`simctl` 不支持 tap），会话内输入与录音按钮的点击交互、
  麦克风权限、滚动与手势未做自动点击复验；对应逻辑由单元测试与会话页加载态覆盖。

## 5. 收尾复验（moyan-backend 旧路由清理与内部初始化）

在完成 `moyan-backend` 收尾后再次验证：

- **旧路由删除**：`GET /api/auth/me`、`POST /api/auth/kimi`、`GET /api/admin/ping`
  在 `moyan-backend` 均返回 `404`；`moyan-backend` 不再读取 `JWT_SECRET` /
  `ADMIN_TOKEN`，`Cargo.toml` 已移除 `jsonwebtoken`、`oauth2`、`hmac`、`sha2`、`hex`。
- **远程验权**：`moyan-backend` 通过 `AUTH_SERVICE_URL=http://127.0.0.1:4329`
  调用 `micro-auth-backend` 的 `/internal/auth/verify`；带有效 JWT 请求
  `GET /api/coach/quota` 返回 `200`，伪造 token 返回 `401`。
- **内部初始化**：`POST /internal/users/ensure` 无令牌返回 `401`，带
  `Authorization: Bearer <AUTH_ADMIN_TOKEN>` 返回 `200`；
  `micro-auth-backend` 的 Telegram 登录流程自动调用该端点，登录后数据库
  `users.system_decks_initialized_at` 已写入。
- **自动化测试**：`moyan-backend` 187 passed（3 ignored：需真实网络/LLM 凭据）；
  `micro-auth-backend` 12 passed（含新增 login→ensure 调用测试）；
  `micro-admin-backend` 15、`micro-gateway` 31、`micro-rehearse-backend` 12；
  `moyan-web` 64、`moyan-admin` 25、`rehearse-app` 163 全部通过。
  构建：`moyan-web`、`moyan-admin` 构建成功，`rehearse-app` `tsc --noEmit` 通过；
  `moyan-backend` Dockerfile（cargo-chef + `--locked`，本地 arm64 基础镜像）构建成功；
  shell 脚本 `bash -n`、dev/prod `docker compose config --quiet` 通过。
- **模拟器复验**：重新启动 iPhone 18 Pro 模拟器中的 `uk.x81.rehearse`，首页
  （配额 99、11 个场景）、设置、历史、语音与密钥、会话页
  `interview_screening` 均正常渲染，无错误横幅。复验截图：
  `/tmp/rehearse-final-main.png`、`/tmp/rehearse-final-settings.png`、
  `/tmp/rehearse-final-history.png`、`/tmp/rehearse-final-speech.png`、
  `/tmp/rehearse-final-session.png`。
- **既有问题（与本次迁移无关）**：`moyan-web` 的 `npm run check` 在
  `src/pages/PodcastPlayer.tsx:19` 有未使用变量 `title` 的既有 TypeScript 报错，
  `npm run lint` 也有既有 `no-explicit-any` 报错；本次改动的
  `backendMode.ts` / `authService.ts` 未新增类型或 lint 问题。
