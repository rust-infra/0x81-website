# Pin to the workspace rust-version (1.99); the SWR rust:latest mirror lags at 1.91.
ARG RUST_IMAGE=rust:1.99-bookworm
ARG DEBIAN_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim
ARG CARGO_CHEF_VERSION=0.1.79

# cargo-chef keeps dependency compilation in its own cacheable layer. Source
# edits then only recompile the micro-gateway crate instead of the whole graph.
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
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/micro-gateway /app/micro-gateway

EXPOSE 8080 8081

ENV GATEWAY_SERVICE_NAME=micro-gateway \
    GATEWAY_SERVICE_VERSION=1.0.0 \
    GATEWAY_LISTEN_ADDR=0.0.0.0:8080 \
    GATEWAY_INTERNAL_ADDR=0.0.0.0:8081 \
    MICRO_TRANSPORT=grpc \
    MICRO_REGISTRY=mdns \
    RUST_LOG=info

ENTRYPOINT ["/app/micro-gateway"]
