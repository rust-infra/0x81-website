# agent-api

基于 **rust-micro**（gRPC transport + `micro-build` protobuf 代码生成）与 **Tact**
（`tact_agent_sdk` / `tact_agent_api` / `tact_llm`）的 Agent API 服务。

## 架构

```text
AgentClient（rust-micro 生成的 proto 客户端）
        │  gRPC transport（tonic 承载 go-micro Transport.Stream）
        ▼
rust-micro Service ("agent-api")
  └─ agent.v1.Agent（micro-build 生成的 handler）
        ▼
AgentApi ──► SessionManager（会话表 + broadcast 事件扇出 + 取消）
                    ▼
              tact_agent_sdk::Agent（AgentKernel）
                    ▼
              tact_llm::Provider（ModelPort）
```

- 契约：`proto/agent/v1/agent.proto`，由 `build.rs` 调用 `micro-build` 生成
  `AgentService` / `AgentClient` / prost 消息类型。
- 传输：默认 `MICRO_TRANSPORT=grpc`；`rust-micro` 的 `grpc` feature（go-micro 兼容
  gRPC transport；tonic 上的 `go.micro.transport.grpc.Transport/Stream`）。
- 模型：`tact_llm` 的 stable provider builder，支持 OpenAI Chat/Responses、Anthropic、
  DeepSeek、Kimi 与自定义 OpenAI 兼容端点。
- 会话：`SessionManager` 持有 `AgentSession`，同一会话的 run 串行、不同会话并发；
  取消通过 `SessionControl`，不阻塞会话锁。

## RPC 接口

| RPC | 说明 |
| --- | --- |
| `Agent.Health` | 健康检查，返回服务/版本/提供方/模型/默认轮数 |
| `Agent.CreateSession` | 创建或复用会话；空 `session_id` 自动生成 `sess_<uuid>` |
| `Agent.GetSession` | 返回轮数、消息数与 JSON 序列化的 `AgentState`（含 transcript） |
| `Agent.Run` | 单次对话；返回 `reply`、`stop`、`RunOutcome` JSON |
| `Agent.StreamRun` | 服务端流：依次推送 `AgentEvent`（`kind` = 事件标签），最后 `kind=result` 带 `RunResponse` |
| `Agent.CancelRun` | 取消该会话当前正在执行的 run；空闲会话返回 `cancelled=false` |
| `Agent.CompactSession` | 手动触发上下文压缩，返回 `CompactionOutcome` JSON |

约定：

- `Run` / `StreamRun` 的 `session_id` 为空会自动建会话；`run_id` 为空会生成
  `run_<uuid>`。
- 同一会话的并发 run 排队执行（`AgentSession` 需要 `&mut self`）。
- 会话状态目前在进程内存中，进程重启后丢失；需要持久化时注入
  `TranscriptStore`。
- 工具默认关闭（`EmptyTools` + `DenyAllGate`）。
- 事件 fan-out 是 `broadcast`（容量 1024）；消费过慢时丢弃中间进度事件并记录
  warn，最终 `result` 不会丢。

## 配置

| 环境变量 | 默认值 | 说明 |
| --- | --- | --- |
| `AGENT_SERVICE_NAME` | `agent-api` | 注册的微服务名 |
| `AGENT_SERVICE_VERSION` | `1.0.0` | 注册的服务版本 |
| `AGENT_PROVIDER` | `openai-chat` | `openai-chat` / `openai-responses` / `anthropic` / `deepseek-chat` / `deepseek-responses` / `kimi-chat` / `kimi-responses` / `custom-chat` / `custom-responses` |
| `AGENT_MODEL` | `gpt-4o-mini` | 模型 id |
| `AGENT_API_KEY` | 无 | 留空时回退 `OPENAI_API_KEY`（`anthropic` 回退 `ANTHROPIC_API_KEY`）；`custom-*` 可匿名 |
| `AGENT_BASE_URL` | 无 | 自定义 endpoint；`custom-*` 必填 |
| `AGENT_SYSTEM_PROMPT` | `You are a helpful assistant.` | 全局 system prompt |
| `AGENT_MAX_TURNS` | `32` | 每会话默认最大轮数 |
| `MICRO_TRANSPORT` | `grpc` | rust-micro transport |
| `MICRO_REGISTRY` | `mdns`（feature 启用时） | `mdns` / `memory` / 其它已启用驱动 |
| `MICRO_SERVER_ADDRESS` | `:0` | 监听地址，如 `0.0.0.0:4325` |

## 运行

```bash
export AGENT_PROVIDER=openai-chat
export AGENT_MODEL=gpt-4o-mini
export AGENT_API_KEY=sk-...
export MICRO_TRANSPORT=grpc
export MICRO_REGISTRY=mdns
export MICRO_SERVER_ADDRESS=0.0.0.0:4325

cargo run --release
```

依赖直接引用 GitHub：`rust-micro` 的 `main` 与 `tact` 的 `v2.0.10` tag，
由 `Cargo.lock` 固定到具体提交。首次构建需要访问 GitHub。

## 调用

仓库自带最小客户端示例：

```bash
cargo run --example agent_client -- health
cargo run --example agent_client -- create demo
cargo run --example agent_client -- run demo "hello"
cargo run --example agent_client -- stream demo "hello"
cargo run --example agent_client -- session demo
```

其它 Rust 调用方直接使用生成的 `AgentClient`：

```rust
use std::sync::Arc;

use agent_api::generated::agent::v1::{HealthRequest, RunRequest};
use agent_api::generated::services::AgentClient;
use rust_micro::{
    client::Client, cmd::Config, prelude::*, selector::RandomSelector,
};

# async fn demo() -> rust_micro::Result<()> {
rust_micro::register_plugins();
let config = Config::from_env_and_args()?;
let client = Client::new(
    config.build_registry()?,
    Arc::new(RandomSelector),
    config.build_transport()?,
);
let agent = AgentClient::new(client, "agent-api");
let ctx = Context::default();

let health = agent.health(&ctx, &HealthRequest {}).await?;
println!("{} {} {}", health.status, health.provider, health.model);

let response = agent
    .run(
        &ctx,
        &RunRequest {
            session_id: "demo".into(),
            message: "hello".into(),
            run_id: String::new(),
            max_total_turns: None,
        },
    )
    .await?;
println!("{}", response.reply);
# Ok(())
# }
```

## 边界说明

- **不是标准 unary gRPC 服务**：这里用的是 rust-micro 的 gRPC transport，即 go-micro
  的 `go.micro.transport.grpc.Transport/Stream` 协议；需要 rust-micro 生成的
  `AgentClient`（或 go-micro 客户端）调用，`grpcurl` 直连不适用。
- 服务默认 `MICRO_REGISTRY=mdns`（rust-micro 启用 `mdns` feature 时）；容器/CI
  等无多播环境请显式设置 `MICRO_REGISTRY=memory`（仅进程内）或接入 etcd/NATS。
- `GetSession` / `CompactSession` 中的 `state_json` / `outcome_json` 是 Tact 类型
  （`AgentState` / `CompactionOutcome`）的 JSON，字段随 Tact 版本演进；proto
  只固定外层形状。
