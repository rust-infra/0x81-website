# Defaults use Huawei SWR Docker Hub mirror (avoids docker.io / daocloud timeouts).
ARG RUST_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/rust:latest
ARG DEBIAN_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim

# Build stage. rust-micro 依赖通过 GitHub 拉取（见 Cargo.lock）。
FROM ${RUST_IMAGE} AS builder

WORKDIR /app

RUN sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources \
    && apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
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
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/micro-gateway /app/micro-gateway

EXPOSE 8080

ENV GATEWAY_SERVICE_NAME=micro-gateway \
    GATEWAY_SERVICE_VERSION=1.0.0 \
    GATEWAY_LISTEN_ADDR=0.0.0.0:8080 \
    MICRO_TRANSPORT=grpc \
    MICRO_REGISTRY=mdns \
    RUST_LOG=info

ENTRYPOINT ["/app/micro-gateway"]
