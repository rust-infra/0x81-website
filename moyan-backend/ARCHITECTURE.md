# 系统架构

本文档描述墨言单词后端的当前架构、模块边界、数据持久化策略以及后续演进约束。以代码实现为准，不将尚未实现的能力表述为现有架构。

## 1. 系统上下文

系统由 React 前端、Rust API、`micro-auth-backend` 和可替换的数据存储组成。本后端负责词库 / 学习 / 设置 / 播客 / 同步等业务接口与健康检查；登录、JWT 签发与校验由 `micro-auth-backend` 负责，管理后台与采集 worker 由 `micro-admin-backend` 负责。

```mermaid
flowchart LR
    Client["React / Android 客户端"] -->|"HTTPS + JSON"| API["Axum API"]
    API -->|"POST /internal/auth/verify"| Auth["micro-auth-backend"]
    Auth -->|"POST /internal/users/ensure"| API
    API --> Repositories["仓库契约"]
    Repositories --> SQLite["SQLite + SQLx"]
    Repositories --> Postgres["Postgres + SQLx"]
    Repositories --> MongoDB["MongoDB"]
```

SQLite 是默认存储。启动时通过 `DATABASE_BACKEND` 选择 SQLite、Postgres 或 MongoDB，一个进程只使用一种存储实现。

## 2. 架构原则

当前采用面向 REST API 的 MVC + Service + Repository 结构。服务层承载具体业务编排，仓库层支持 SQLite、Postgres 与 MongoDB 的切换。

- Controller 不能直接执行 SQL、BSON 查询或持有数据库连接。
- Service 负责业务流程、同步时间戳和业务标识生成，不包含 HTTP 协议细节。
- Model 不依赖 SQLx 行映射；SQLite 行类型仅存在于 SQLite 仓库内。
- 跨多表或多集合的数据操作通过 `LearningRepository` 暴露，避免上层理解存储结构。
- 存储错误统一映射为 `RepositoryError`，HTTP 层再转换为 `AppError`。

## 3. 模块边界

```text
src/
├── main.rs                 配置、仓库初始化、Router 和服务器
├── routes/                 HTTP 路由声明和中间件组装
├── controllers/            HTTP 控制器：业务接口、内部初始化和健康检查
├── services/               业务服务：词库、学习、设置、播客与同步
├── middleware/             远程 token 校验、内部令牌、共享状态和 HTTP 错误映射
├── models/                 用户、学习数据和 HTTP DTO
└── repositories/           仓库接口、SQLite/Postgres/MongoDB 实现和后端选择
```

请求路径固定为 `route -> controller -> service -> repository -> database`。控制器处理请求校验、认证上下文和响应转换；服务处理业务编排；仓库处理持久化细节。

## 4. 仓库契约

| 契约 | 聚合/职责 | 主要操作 |
|---|---|---|
| `UserRepository` | 用户聚合 | 按第三方身份原子查找或创建用户、按 ID 查询 |
| `LearningRepository` | 用户学习数据 | 上传、下载、同步状态和统计 |
| `ConfigRepository` | 通用 JSON 配置 | 按 key 列出、读取、覆盖保存和删除配置 |
| `HealthRepository` | 运行状态 | 数据库连通检查、返回当前后端名称 |

启动时创建 `Arc<dyn Repository>` 并注入 `AppState`。`SqliteRepositories`、`PostgresRepositories` 与 `MongoRepositories` 实现同一接口；运行时后端选择只发生在 `repositories::repository_from_env`。

## 5. 关键请求链路

### 5.1 JWT 鉴权请求

```mermaid
sequenceDiagram
    participant C as 客户端
    participant M as JWT Middleware
    participant H as Controller
    participant S as Service
    participant R as Repository
    participant D as Database
    C->>M: Authorization: Bearer token
M->>Auth: POST /internal/auth/verify
Auth-->>M: userId / status
    M->>H: Claims(user_id)
    H->>S: 业务操作(user_id)
    S->>R: 读取或写入(user_id)
    R->>D: SQL 或 MongoDB 查询
    D-->>R: 持久化结果
    R-->>S: 数据模型
    S-->>H: 业务结果
    H-->>C: JSON 响应
```

### 5.2 学习数据上传

1. JWT middleware 调用 `micro-auth-backend` 的 `/internal/auth/verify`，校验通过后将用户 claims 放入 request extensions。
2. Sync controller 解析 `UploadRequest`，并调用 `SyncService::upload`。
3. Sync service 生成同步 ID 和时间戳，再调用 `LearningRepository::upload`。
4. 仓库按 `user_id` 隔离卡组、卡片和复习记录，更新用户的 `last_sync_at`。

## 6. 持久化设计

### 6.1 SQLite

- 连接时自动执行 `migrations/` 中的迁移。
- 学习数据上传使用单个数据库事务，卡组、卡片、复习记录和同步时间要么全部成功，要么全部回滚。
- 用户登录通过 `(provider, provider_id)` 唯一索引和 `ON CONFLICT` 实现原子 upsert。
- SQLite 行类型与模型的转换仅存在于 `repositories/sqlite.rs`。

### 6.2 MongoDB

- 启动时创建用户身份、用户卡组、用户卡片和复习记录的唯一索引。
- 所有学习数据文档都包含 `user_id`，查询和 upsert 必须同时按 `user_id` 与业务 ID 限定。
- 用户登录使用 `findOneAndUpdate + upsert`，保证并发请求只得到一个用户记录。
- 当前 MongoDB Compose 使用单节点。学习数据上传是多集合 upsert，不具备 SQLite 的整体事务原子性。如需强一致性，应将 MongoDB 部署为 replica set，再在仓库内加入 session transaction。

### 6.3 Postgres

- 连接时自动执行 `migrations/postgres/` 中的迁移。
- 实现业务仓库契约：系统词库、词库 / 卡片、学习队列、进度、复习日志、每日趋势、设置、教练额度、配置读取、旧版学习数据同步、打字练习和健康检查（管理端读写与采集任务由 `micro-admin-backend` 直接操作同一库）。
- `micro-inkspeak-backend` 的新链路只保留现有 Postgres 数据并执行 schema 迁移，不再在启动时执行 SQLite → Postgres 数据复制。
- 连接池禁用 prepared statement 缓存，兼容 Supabase / PgBouncer transaction pooler。
- 用户登录、系统词库、卡片进度和复习记录使用与 SQLite 相同的唯一约束与 `ON CONFLICT` 语义。

## 7. 配置与部署

| 变量 | 默认值 | 用途 |
|---|---|---|
| `DATABASE_BACKEND` | `sqlite` | 选择 `sqlite`、`postgres` 或 `mongodb` |
| `DATABASE_URL` | `sqlite:data/moyan.db` | SQLite 路径、Postgres DSN 或 MongoDB URI |
| `MOYAN_SQLITE_PATH` | 空 | 历史迁移开关；新链路已停用，不参与 `micro-inkspeak-backend` 启动 |
| `MONGODB_DATABASE` | `moyan` | MongoDB 数据库名 |
| `AUTH_SERVICE_URL` | `http://127.0.0.1:4329` | `micro-auth-backend` 内部 HTTP 地址（compose 默认 `http://micro-auth-backend:4326`） |
| `MOYAN_INTERNAL_TOKEN` | 空（拒绝内部调用） | `/internal/users/ensure` 共享令牌 |
| `ALLOW_LEGACY_TOKEN_AUTH` | 关闭 | 仅本地开发允许非 JWT legacy 兜底 |
| `ALLOWED_ORIGINS` | localhost 地址 | 允许的 CORS origins，逗号分隔 |

SQLite 模式：

```bash
docker compose up -d --build
```

Postgres 模式：

```bash
DATABASE_BACKEND=postgres \
DATABASE_URL='postgres://user:password@host:6543/postgres?sslmode=require' \
docker compose up -d --build
```

MongoDB 模式：

```bash
DATABASE_BACKEND=mongodb \
DATABASE_URL=mongodb://mongodb:27017 \
docker compose --profile mongodb up -d --build
```

## 8. 测试与可观测性

- `cargo test` 覆盖 SQLite 仓库的用户 upsert、学习数据上传、下载、状态和统计。
- 设置 `MOYAN_TEST_DATABASE_URL` 后，`cargo test` 还会运行 Postgres 的 InkSpeak 路径往返测试。
- MongoDB 适配器会通过编译检查；需要真实 MongoDB 的集成测试尚未加入自动化测试套件。
- `TraceLayer` 记录 HTTP 请求跟踪，仓库错误在 HTTP 错误边界统一记录。
- `/api/health` 检查当前数据库连通性，并返回 `database_backend`。

## 9. 演进约束

增加新的存储实现时：

1. 实现现有仓库契约，不得在 controller 中增加特定数据库分支。
2. 在 `repositories::repository_from_env` 中增加后端选择。
3. 保持用户数据隔离、登录 upsert 唯一性和同步返回语义一致。
4. 增加契约测试，并在文档中说明事务和一致性差异。

新增业务时先新增或扩展对应 service；仅当多个服务共享复杂规则时，再拆分独立的领域模块，避免过早引入额外层级。
