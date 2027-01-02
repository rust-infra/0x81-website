# InkSpeak 微服务迁移模拟器自测（2027-01-02）

对象：`inkspeak-app`（`uk.x81.inkspeak`，iPhone 18 Pro 模拟器 iOS 27.2，
UDID `5F4BBA85-A0C7-4C4D-96CE-082B01A0109A`）。

本地联调链路：

- `micro-redis`（`127.0.0.1:56379`，compose 服务 `micro-redis`）
- `micro-auth-backend`（`127.0.0.1:4329`，容器内默认 `4326`）
- `micro-inkspeak-backend`（RPC 经 mDNS，HTTP 兼容端点 `127.0.0.1:4330`）
- `micro-gateway`（`127.0.0.1:8080`）
- Postgres `moyan-postgres`（`127.0.0.1:55432`，`moyan` 库）

## 1. 启动与登录态

使用本地 debug 二进制启动 auth、InkSpeak 后端和网关，均设置
`MICRO_TRANSPORT=grpc`、`MICRO_REGISTRY=mdns`、`MICRO_SERVER_ADDRESS=0.0.0.0:0`；
网关连接 `redis://127.0.0.1:56379/0` 并加载默认限流规则。

向模拟器 App 沙箱偏好注入开发环境、`usr_6ced500dca4749e5b569c12f513abe50`
（`dev@test.com`）的有效 HS256 JWT 后启动 `uk.x81.inkspeak`，确认 App 走本地
`http://localhost:8080` / `http://localhost:4330`。

## 2. 网关与 Redis 限流实测

- 用户 JWT 经 `micro-auth-backend` 校验后注入身份头；无 token 请求返回
  HTTP `401`，`Accept-Language: zh-CN` 返回“用户令牌无效”。
- `VocabularyService.ListDecks`、`GetStudyQueue`、`UserSettingsService.GetSettings`、
  `CoachService.GetQuota`、`ScenarioService.ListScenarios`、
  `AppConfigService.GetAppConfig` 均返回真实 Postgres 数据。
- `VocabularyService.CreateDeck` → `ListDecks` → `DeleteDeck` 经网关完成一次真实
  Postgres 写入、读取和清理，说明 `micro-inkspeak-backend` 直接操作共享 `moyan` 库。
- `PodcastService.GenerateCourseTranslations` 连续调用：前 6 次执行业务校验并返回
  `errCode=40000`，第 7 次在网关被拦截，返回 HTTP `429` 和中文
  `{"code":429,"detail":"请求过于频繁，请稍后再试"}`；Redis 中存在带 TTL 的
  `micro-gateway:rate-limit:*` 键。
- `GATEWAY_TEST_REDIS_URL=redis://127.0.0.1:56379/0 cargo test --all-targets
  -- --nocapture redis_limiter_shares_counters_across_instances` 通过，验证两个独立
  `RateLimiter` 实例共享 Redis 计数。

## 3. 模拟器页面

通过 `idb ui tap` 点按导航并截图核验：

| 页面 | 结果 | 观察 |
| --- | --- | --- |
| 首页 | 通过 | 中文界面，显示本地数据“新词 9027 / 今日复习 0”，无错误横幅 |
| AI 陪练 | 通过 | 显示配额 `100000 / 100000`、11 个场景与分组 |
| 播客 | 通过 | 课程播客库正常渲染，可进入 `Dialogue 2` 播放器（Line 6 / 9） |
| 统计 | 通过 | 显示总词汇 9027、新词 9027、本周趋势 |
| 词库 | 通过 | 经网关加载真实 system decks（AI Jason Podcast 等） |
| 设置 | 通过 | 页面正常渲染并读取远端用户设置；服务端 `language=en` 会按设计切换界面语言 |
| YouTube 搜索 | 通过 | `AppConfigService.GetAppConfig` 路径正常，最近播放列表渲染 |

自测截图（临时文件）：`/tmp/inkspeak-dev-home.png`、`/tmp/inkspeak-coach.png`、
`/tmp/inkspeak-podcast.png`、`/tmp/inkspeak-podcast-player.png`、
`/tmp/inkspeak-stats.png`、`/tmp/inkspeak-settings.png`、
`/tmp/inkspeak-decks-local.png`、`/tmp/inkspeak-youtube.png`。

## 4. 自动化测试

- `micro-gateway`：`cargo fmt --all -- --check`、`cargo clippy --all-targets --
  --deny warnings`、`cargo test --all-targets` 通过（14 单元 + 23 集成；含真实 Redis 测试）。
- `micro-inkspeak-backend`：fmt、clippy（仅有 `moyan-backend` 路径依赖既有告警）、
  `cargo test --all-targets` 通过（3 个测试）。
- `micro-rehearse-backend`：fmt、clippy、12 个测试全部通过。
- `moyan-backend`：`cargo test --lib` 161 passed / 1 ignored。
- `inkspeak-app`：`flutter analyze` 无问题，`flutter test` 89 个测试全部通过。
- `docker compose config --quiet`、带占位 env 的 `docker-compose.prod.yml config --quiet`、
  `bash -n scripts/release-images.sh`、`git diff --check` 均通过。

## 5. 边界

- 本轮本地模拟器验证使用 debug 二进制；`micro-inkspeak-backend` 的本地 arm64 Docker
  镜像构建仍受 SWR 基础镜像架构不匹配影响，生产/CI 固定 `linux/amd64`。
- 课程播客播放器已进入播放态；数字人上游未配置（`DIGITAL_HUMAN_URL` 为空），未验证真实
  数字人视频生成。
