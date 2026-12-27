# micro-gateway

基于 rust-micro 的 HTTP (JSON) → gRPC 协议网关：对外只提供 `Content-Type: application/json`，对内通过 rust-micro 的 gRPC transport 把 JSON 原样转发给注册中心里的服务，并把服务的 JSON 响应原样返回。JSON 的编码与解码由内部服务完成。

## 路由契约

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `ANY` | `/api/v1` | 唯一协议入口。从 `Micro-Service`（或 `X-Micro-Service`）读取目标服务名，从 `Micro-Method`（或 `Micro-Endpoint`、`X-Micro-*`）读取目标方法名，请求与响应均为 JSON。 |
| `GET` | `/health` | 存活探针，返回 `{"status":"ok"}`。 |

- 请求必须带 `Content-Type: application/json`（允许 `; charset=...` 参数），否则返回 `415` JSON 错误。
- 请求 body 原样转发给内部服务（`Content-Type: application/json`），网关不做 JSON 解析或改写。
- 响应（包括错误）一律为 `Content-Type: application/json`；内部服务的响应 body 原样返回，错误体沿用 rust-micro 的 `{id, code, detail, status}` JSON。
- 缺少 `Micro-Service` / `Micro-Method` 时返回结构化 `400`。
- 后端返回 `Micro-Error` 时，网关把错误码映射为 HTTP 状态码并返回同样的 JSON 错误。
- 请求体默认上限 16 MiB，可通过 `GATEWAY_MAX_BODY_BYTES` 调整。
- 当前只支持 unary RPC（`Client::call_raw`）；`StreamRun` 等服务端流方法暂不能通过
  `/api/v1` 调用，需要直连 rust-micro gRPC。
- 内部服务的领域错误（例如 `common.v1.Result`）由服务放在 200 JSON 响应体中，网关原样返回；
  只有 `Micro-Error` 会被映射为 HTTP 非 2xx。

内部服务需要支持 JSON 编码/解码（例如 rust-micro 的 `#[handler]` serde 服务，或
`micro-build` 生成的 proto handler——它按请求 `Content-Type` 选择 protobuf 或 proto3
JSON）。网关始终以 `application/json` 转发。

## 快速开始

```bash
# 终端 1：启动一个支持 JSON 编解码的内部服务
# 终端 2：启动网关
cargo run
```

默认监听 `0.0.0.0:8080`。注册中心与传输配置沿用 rust-micro 的 `MICRO_*` 约定：`MICRO_REGISTRY` 默认 mDNS，`MICRO_TRANSPORT` 默认 `grpc`。

```bash
curl -sS http://127.0.0.1:8080/health

# 服务名、方法名放 header，body 原样转发
curl -sS -X POST http://127.0.0.1:8080/api/v1 \
  -H 'Micro-Service: greeter' \
  -H 'Micro-Method: Greeter.Hello' \
  -H 'Content-Type: application/json' \
  -d '{"name":"rust"}'
```

返回示例：

```json
{"greeting":"hello rust"}
```

## 配置

| 变量 | 默认值 | 说明 |
| --- | --- | --- |
| `GATEWAY_SERVICE_NAME` | `micro-gateway` | 网关注册到 registry 的服务名 |
| `GATEWAY_SERVICE_VERSION` | `1.0.0` | 网关注册版本 |
| `GATEWAY_LISTEN_ADDR` | `0.0.0.0:8080` | HTTP 监听地址 |
| `GATEWAY_MAX_BODY_BYTES` | `16777216` | 请求体上限（字节） |
| `MICRO_TRANSPORT` | `grpc` | 网关对内的 rust-micro transport |
| `MICRO_REGISTRY` | 由 rust-micro 决定（mDNS） | 服务发现，如 `mdns` / `etcd` / `consul` |

其余 `MICRO_*` 环境变量与命令行参数（如 `--server_address`、`--transport`）由 `rust_micro::cmd::Config` 解析。

## 本地开发

按 `Cargo.toml` 中固定的 `rust-micro` git 分支构建（具体 commit 见 `Cargo.lock`），不再使用本地
`.cargo` 路径覆盖。Docker 镜像默认固定 `rust:1.99-bookworm`；本机 arm64 构建如遇 SWR 的
`debian:trixie-slim` 仅 amd64 层，可加
`--build-arg DEBIAN_IMAGE=debian:trixie-slim`。

## 测试

```bash
cargo test
```

`tests/gateway.rs` 使用真实 `GrpcTransport`、内存 registry 和后端 `Server` 覆盖 JSON 原样转发、响应原样返回、header 路由、别名、错误映射、body 上限与 `/health`。
