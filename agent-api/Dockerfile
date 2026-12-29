# Pin to the workspace rust-version (1.99); the SWR rust:latest mirror lags at 1.91.
ARG RUST_IMAGE=rust:1.99-bookworm
ARG DEBIAN_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim
ARG CARGO_CHEF_VERSION=0.1.79

# cargo-chef keeps dependency compilation in its own cacheable layer. Source
# edits then only recompile the agent-api crate instead of the whole graph.
FROM ${RUST_IMAGE} AS chef

ARG CARGO_CHEF_VERSION

WORKDIR /app

RUN sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources \
    && apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-chef --version ${CARGO_CHEF_VERSION} --locked

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN CARGO_HTTP_TIMEOUT=600 \
    CARGO_HTTP_LOW_SPEED_LIMIT=1 \
    CARGO_HTTP_MULTIPLEXING=false \
    CARGO_NET_RETRY=10 \
    cargo chef cook --release --locked --recipe-path recipe.json

COPY . .
RUN CARGO_HTTP_TIMEOUT=600 \
    CARGO_HTTP_LOW_SPEED_LIMIT=1 \
    CARGO_HTTP_MULTIPLEXING=false \
    CARGO_NET_RETRY=10 \
    cargo build --release --locked

FROM ${DEBIAN_IMAGE} AS runtime

WORKDIR /app

RUN sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources \
    && apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates bash \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/agent-api /app/agent-api

EXPOSE 4325

ENV AGENT_SERVICE_NAME=agent-api \
    AGENT_SERVICE_VERSION=1.0.0 \
    MICRO_TRANSPORT=grpc \
    MICRO_REGISTRY=mdns \
    MICRO_SERVER_ADDRESS=0.0.0.0:4325 \
    RUST_LOG=info

ENTRYPOINT ["/app/agent-api"]
