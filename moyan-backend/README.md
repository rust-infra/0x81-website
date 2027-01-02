# 墨言单词 Rust 后端

高性能 Rust 后端 API，为墨言单词应用提供词库、学习、设置、播客与同步等业务接口。
用户登录与 JWT 签发/校验已迁至 `micro-auth-backend`，管理端 RPC 与采集 worker 已迁至
`micro-admin-backend`；本服务不再提供 `/api/auth/*`、`/api/admin/*` 路由。

系统分层、模块边界和存储一致性设计见 [ARCHITECTURE.md](./ARCHITECTURE.md)。

## 技术栈

- **Axum** - Rust Web 框架
- **MVC + Repository** - 简洁的控制器、模型与可替换存储实现
- **SQLx / MongoDB** - SQLite、Postgres 与 MongoDB 存储适配器
- **远程验权** - 受保护路由调用 `micro-auth-backend` 的 `/internal/auth/verify`

## 快速开始

### 前置要求

- Rust 1.85+ (2024 Edition)
- Postgres（本地 compose 默认）或 SQLite / MongoDB

### 安装 & 运行

```bash
# 1. 克隆或复制项目
cd moyan-backend

# 2. 启动本地 Postgres（仓库根目录；映射到 127.0.0.1:55432）
docker compose up -d moyan-postgres micro-auth-backend

# 3. 复制环境变量文件
cp .env.example .env
# 编辑 .env，设置 AUTH_SERVICE_URL / MOYAN_INTERNAL_TOKEN（详见根目录 .env.example）

# 4. 编译并运行（Postgres 会自动迁移）
cargo run

# 5. 或编译发布版本
cargo build --release
./target/release/moyan-backend
```

服务器默认在 `http://0.0.0.0:4323` 启动。

### Docker 部署

```bash
# 构建镜像
docker build -t moyan-backend .

# 运行容器
docker run -d \
  -p 4323:4323 \
  -v $(pwd)/data:/data \
  -e DATABASE_URL=sqlite:/data/moyan.db \
  -e AUTH_SERVICE_URL=http://micro-auth-backend:4326 \
  -e MOYAN_INTERNAL_TOKEN=your-internal-token \
  --name moyan-backend \
  moyan-backend
```

## API 端点

### 认证与管理（已迁出）

登录、`/api/auth/*`、JWT 签发与校验由 `micro-auth-backend` 提供；管理后台的
词库/用户/设置/配置/采集 RPC 与音频下载由 `micro-admin-backend` 提供。本服务不再
挂载 `/api/auth` 或 `/api/admin`。

| 方法 | 路径 | 描述 |
|------|------|------|
| POST | `/internal/users/ensure` | 供 `micro-auth-backend` 登录后初始化系统词库；需 `Authorization: Bearer <MOYAN_INTERNAL_TOKEN>`，仅内网调用 |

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

## 配置说明

| 变量 | 必填 | 说明 |
|------|------|------|
| `PORT` | 否 | 服务端口，默认 4323 |
| `DATABASE_BACKEND` | 否 | `sqlite` (默认)、`postgres` 或 `mongodb` |
| `DATABASE_URL` | 否 | SQLite 路径、Postgres DSN 或 MongoDB URI |
| `MOYAN_SQLITE_PATH` | 否 | 切 Postgres 时用于启动迁移的旧 SQLite 文件路径 |
| `MONGODB_DATABASE` | 否 | MongoDB 库名，默认 `moyan` |
| `AUTH_SERVICE_URL` | 是 | `micro-auth-backend` 内部 HTTP 地址（compose 默认 `http://micro-auth-backend:4326`） |
| `MOYAN_INTERNAL_TOKEN` | 是 | `/internal/users/ensure` 共享令牌（compose 默认复用 `AUTH_ADMIN_TOKEN`） |
| `ALLOW_LEGACY_TOKEN_AUTH` | 否 | 仅本地开发：允许无法通过 auth 校验的 Bearer 走 legacy 自动建号；线上必须关闭 |
| `PODCAST_CACHE_DIR` | 否 | 共享播客音频缓存目录（compose 为 `/data/podcast`） |

### 使用 Postgres

`postgres://` / `postgresql://` 形式的 `DATABASE_URL` 会自动选择 Postgres；也可显式设置
`DATABASE_BACKEND=postgres`。启动时会自动执行 `migrations/postgres/` 中的迁移。

```bash
DATABASE_BACKEND=postgres \
DATABASE_URL='postgres://user:password@host:6543/postgres?sslmode=require' \
cargo run
```

Postgres 适配器覆盖仓库业务契约：系统词库初始化、词库 / 卡片、学习队列、卡片进度、
复习记录、每日趋势、用户设置、教练额度、通用配置读取、旧 `/api/sync`、打字练习与健康检查。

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
VITE_AUTH_URL=https://auth.0x81.uk
```

前端业务请求走 `VITE_API_URL`，登录/用户信息请求走 `VITE_AUTH_URL`（线上同源部署时可留空，
由 Caddy 把 `/api/auth/*` 反代到 `micro-auth-backend`）。

## 性能优势

- **内存占用**: 启动约 5-10MB (vs Node.js 100MB+)
- **响应延迟**: P99 < 5ms (本地 SQLite)
- **并发处理**: 支持 10K+ 并发连接
- **二进制体积**: Release 构建约 8-12MB
- **启动速度**: 亚秒级冷启动
