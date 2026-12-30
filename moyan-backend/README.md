# 墨言单词 Rust 后端

高性能 Rust 后端 API，为墨言单词应用提供用户认证和数据同步服务。

系统分层、模块边界和存储一致性设计见 [ARCHITECTURE.md](./ARCHITECTURE.md)。

## 技术栈

- **Axum** - Rust Web 框架
- **MVC + Repository** - 简洁的控制器、模型与可替换存储实现
- **SQLx / MongoDB** - SQLite、Postgres 与 MongoDB 存储适配器
- **JWT** - JSON Web Token 认证
- **Google OAuth 2.0** - Google 登录
- **Kimi OAuth (Device Flow)** - Kimi 设备授权登录

## 快速开始

### 前置要求

- Rust 1.85+ (2024 Edition)
- Postgres（本地 compose 默认）或 SQLite / MongoDB

### 安装 & 运行

```bash
# 1. 克隆或复制项目
cd moyan-backend

# 2. 启动本地 Postgres（仓库根目录；映射到 127.0.0.1:55432）
docker compose up -d moyan-postgres

# 3. 复制环境变量文件
cp .env.example .env
# 编辑 .env 填入你的 Google OAuth 凭据

# 4. 编译并运行（Postgres 会自动迁移）
cargo run

# 5. 或编译发布版本
cargo build --release
./target/release/moyan-backend
```

服务器将在 `http://0.0.0.0:8080` 启动。

### Docker 部署

```bash
# 构建镜像
docker build -t moyan-backend .

# 运行容器
docker run -d \
  -p 8080:8080 \
  -v $(pwd)/data:/data \
  -e DATABASE_URL=sqlite:/data/moyan.db \
  -e JWT_SECRET=your-secret-key \
  -e GOOGLE_CLIENT_ID=xxx \
  -e GOOGLE_CLIENT_SECRET=xxx \
  -e GOOGLE_REDIRECT_URL=https://your-domain.com/api/auth/google/callback \
  --name moyan-backend \
  moyan-backend
```

## API 端点

### 认证

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | `/api/auth/google/callback?code=xxx` | Google OAuth 回调 |
| POST | `/api/auth/kimi/device` | Kimi Device Flow 获取设备码（后端代理） |
| POST | `/api/auth/kimi/token` | Kimi Device Flow 轮询：授权完成后**服务端**用 Kimi 的 userinfo 复核并签发本服务的 JWT（userinfo 拒收 ES256 token 时自动改用 Kimi 的 refresh_token 复核，见下） |
| POST | `/api/auth/kimi` | ⚠️ **已废弃（410）**：原先客户端提交 access_token 换 JWT，而那里本地解 JWT 不验签，可被自签 `sub` 冒充他人（详见 `controllers/auth.rs`） |
| GET | `/api/auth/me` | 获取当前用户信息 (需 JWT) |
| GET | `/api/auth/stats` | 获取用户统计 (需 JWT) |

### Kimi 登录的身份复核（2026-09-18）

Kimi 的 access token 从不经过客户端：后端在 device flow 里直接向 Kimi 换取，然后**由
Kimi 自己**复核这份 token（我们本地不验签——Kimi 不暴露 JWKS，无法验签，见
`controllers/auth.rs`）。复核分两条路：

1. **首选** `/api/oauth/userinfo`：拿到 `sub` + 昵称/邮箱/头像。
2. **兜底** 当 userinfo 回 401 时（当前上游故障：Kimi 用 **ES256** 签 token，但它的
   userinfo 算法白名单里没有 ES256，于是连它**自己刚签发**的 token 也拒：
   `signing method ES256 is invalid`），改用 `/api/oauth/token` 的
   `grant_type=refresh_token` 复核——该端点的 ES256 验签正常（篡改会被 `invalid_grant`
   拒），refresh 成功即证明这组 token 确由 Kimi 签发，之后再从 access_token 取 `sub`
   （`iss` 必须是 `kimi-auth`、`type` 必须是 `access`）。

   ⚠️ 兜底路径拿不到昵称/邮箱/头像，所以**只有新账号**会用占位值 `Kimi User` /
   `{sub 前 8 字符}@kimi.user` 建号；已有账号不会被占位值覆盖——本次上游没给的字段一律
   沿用库里的旧值（2026-09-19 修：此前 `find_or_create` 是 upsert，兜底期间每次登录都会
   把已有账号的显示名/邮箱写回占位值，手工改名改不牢）。Kimi 修好 userinfo 后自动恢复
   首选路径；上游重新带回真资料时照旧覆盖，占位值能被改回。

### 打字练习与错题本

| 方法 | 路径 | 描述 |
|------|------|------|
| POST | `/api/type/sync` | 上传会话汇总 + 单词记录（幂等，单批上限 2000） |
| GET | `/api/type/stats` | 近期会话 / 每日趋势 / 每卡掌握度（含 `front`）/ 每词库准确率 `deck_accuracy` |
| PUT/GET/DELETE | `/api/type/resume` | 断点续训（按 `deck_id`；`?deck_id=` 空 = 全部词汇） |
| GET | `/api/type/mistakes` | 错题本：打错过的词（卡片 + SRS 进度 + 每词累计准确率/错字次数） |
| POST | `/api/type/mistakes` | 错题本增量同步：`{"add":[{card_id,deck_id,entry_id}],"remove":[card_id]}` |

错题本（`type_mistakes` 表，迁移 009）的收录口径与打字统计一致（**逐键计数**）：

- 一个词这次练习 `wrong_chars > 0` → 进错题本（打错后退格改对也算，与 `accuracy` 同口径）；
- `wrong_chars = 0` 且确实敲过字 → 100% 准确率 → 移出错题本；
- 按 Enter 跳过的词不参与：既不算打错、也不算练到 100%；
- 同一个词在一批里出现多次时以最后一次为准；`entry_id` 用于让客户端重试同一批时
  `wrong_count` 不重复累加；卡片被删除时靠 `cards` 的外键级联自动清掉。

前端的「错题本」是**虚拟词库**（`deck_id = mistakes`，不是 `decks` 表里的真词库），
入口在打字页词库选择器、`/decks` 列表与 `/mistakes` 页，可像普通词库一样单独练习；
练习时的记录仍记在该词**原属词库**的 `deck_id` 上（所以词库准确率徽章不受影响）。

### 数据同步

| 方法 | 路径 | 描述 |
|------|------|------|
| POST | `/api/sync/upload` | 上传学习数据 (需 JWT) |
| GET | `/api/sync/download` | 下载学习数据 (需 JWT) |
| GET | `/api/sync/status` | 获取同步状态 (需 JWT) |

### 健康检查

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | `/api/health` | 服务健康状态 |

### 通用配置中心（Admin）

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | `/api/admin/configs` | 列出全部 key/value 配置（需 `X-Admin-Token`） |
| GET | `/api/admin/configs/{key}` | 读取单个配置 |
| PUT | `/api/admin/configs/{key}` | 新增或覆盖配置，请求体 `{"value": <JSON>}` |
| DELETE | `/api/admin/configs/{key}` | 删除配置 |

配置独立存放在 `app_configs` 表（MongoDB 为 `app_configs` 集合），不会暴露
`admin_settings` 中的 LLM/STT/TTS 密钥。`value` 默认是 JSON 对象 `{}`，
可以保存任意合法 JSON 值，序列化后上限 64 KB；管理后台「配置管理」页面支持
搜索、查看、新增、修改与删除。

## 配置说明

| 变量 | 必填 | 说明 |
|------|------|------|
| `PORT` | 否 | 服务端口，默认 8080 |
| `DATABASE_BACKEND` | 否 | `sqlite` (默认)、`postgres` 或 `mongodb` |
| `DATABASE_URL` | 否 | SQLite 路径、Postgres DSN 或 MongoDB URI |
| `MOYAN_SQLITE_PATH` | 否 | 切 Postgres 时用于启动迁移的旧 SQLite 文件路径 |
| `MONGODB_DATABASE` | 否 | MongoDB 库名，默认 `moyan` |
| `JWT_SECRET` | 是 | JWT 签名密钥 |
| `GOOGLE_CLIENT_ID` | 是 | Google OAuth Client ID |
| `GOOGLE_CLIENT_SECRET` | 是 | Google OAuth Client Secret |
| `GOOGLE_REDIRECT_URL` | 否 | OAuth 回调地址 |

### 使用 Postgres

`postgres://` / `postgresql://` 形式的 `DATABASE_URL` 会自动选择 Postgres；也可显式设置
`DATABASE_BACKEND=postgres`。启动时会自动执行 `migrations/postgres/` 中的迁移。

```bash
DATABASE_BACKEND=postgres \
DATABASE_URL='postgres://user:password@host:6543/postgres?sslmode=require' \
cargo run
```

Postgres 适配器已覆盖完整仓库契约：登录与系统词库初始化、词库 / 卡片、学习队列、卡片进度、
复习记录、每日趋势、用户设置、教练额度、通用配置、admin 用户 / 系统词库 / 卡片管理、
词库导入、视频采集任务、旧 `/api/sync`、打字练习与健康检查。

compose 已内置 `moyan-postgres` 容器，`moyan-backend` 默认连接它：

```bash
# 生产 .env 必须设置 MOYAN_POSTGRES_PASSWORD
docker compose -f docker-compose.prod.yml up -d moyan-postgres moyan-backend
```

- 默认连接串由 compose 拼为 `postgres://moyan:<PASSWORD>@moyan-postgres:5432/moyan?sslmode=disable`。
- 本地 compose 把 Postgres 映射到 `127.0.0.1:${MOYAN_POSTGRES_PORT:-55432}:5432`；生产 compose 不发布端口。
- 生产 compose 把 Postgres 数据目录绑定到宿主机 `/data/postgres_db`（`MOYAN_POSTGRES_DATA_DIR` 可覆盖），首次启动前先 `mkdir -p /data/postgres_db`。
- 使用外部 Postgres（如 Supabase）时设置 `MOYAN_DATABASE_URL` 覆盖默认值；`MOYAN_POSTGRES_PASSWORD` 仍用于启动内置容器。

迁移现有 SQLite 数据在同一个进程启动时自动完成：设置 `MOYAN_SQLITE_PATH` 指向旧库，
先跑 Postgres 迁移，再检查目标表是否为空；为空则在一个事务里复制数据，非空则跳过。
目标库为空但源库打不开时启动失败，避免静默用空库上线。

```bash
DATABASE_BACKEND=postgres \
DATABASE_URL='postgres://user:password@host:6543/postgres?sslmode=require' \
MOYAN_SQLITE_PATH=/data/moyan.db \
cargo run
```

容器里 `MOYAN_SQLITE_PATH` 用容器内路径；旧 SQLite 目录仍通过 `MOYAN_DATA_DIR` 挂到 `/data`。
迁移完成后可以移除 `MOYAN_SQLITE_PATH`，保留也无害（目标库非空会自动跳过）。

迁移表：`users`、`user_settings`、`decks`、`cards`、`card_progress`、`review_logs_v2`、
`admin_settings`、`app_configs`、`coach_usage`、`sync_history`、`collect_jobs`、`user_decks`、
`user_cards`、`review_logs`、`type_sessions`、`type_entries`、`type_resume`、`type_mistakes`、
`type_mistake_entries`。

### 使用 MongoDB

```bash
DATABASE_BACKEND=mongodb \
DATABASE_URL=mongodb://mongodb:27017 \
docker compose --profile mongodb up -d --build
```

## 前端集成

在前端 `.env` 文件中设置：

```
VITE_API_URL=https://your-backend-domain.com
VITE_GOOGLE_CLIENT_ID=your-google-client-id
```

前端会自动使用后端 API 进行登录和数据同步。

## 性能优势

- **内存占用**: 启动约 5-10MB (vs Node.js 100MB+)
- **响应延迟**: P99 < 5ms (本地 SQLite)
- **并发处理**: 支持 10K+ 并发连接
- **二进制体积**: Release 构建约 8-12MB
- **启动速度**: 亚秒级冷启动
