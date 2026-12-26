# Defaults use Huawei SWR Docker Hub mirror (avoids docker.io / daocloud timeouts).
ARG RUST_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/rust:latest
ARG DEBIAN_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim

# Build stage. 依赖通过 GitHub 拉取：rust-micro main、tact v2.0.10（见 Cargo.lock）。
FROM ${RUST_IMAGE} AS builder

WORKDIR /app

RUN sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources \
    && apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY proto ./proto
COPY src ./src

RUN CARGO_HTTP_TIMEOUT=600 \
    CARGO_HTTP_LOW_SPEED_LIMIT=1 \
    CARGO_HTTP_MULTIPLEXING=false \
    CARGO_NET_RETRY=10 \
    cargo build --release --locked

FROM ${DEBIAN_IMAGE} AS runtime

WORKDIR /app

RUN sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources \
    && apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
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
