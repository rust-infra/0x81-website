ARG RUST_IMAGE=rust:1.99-bookworm
ARG DEBIAN_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim
ARG CARGO_CHEF_VERSION=0.1.79

FROM ${RUST_IMAGE} AS chef

ARG CARGO_CHEF_VERSION

WORKDIR /app

RUN sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources \
    && apt-get update && apt-get install -y --no-install-recommends git ca-certificates pkg-config libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-chef --version ${CARGO_CHEF_VERSION} --locked

FROM chef AS planner
COPY micro-inkspeak-backend /app/micro-inkspeak-backend
COPY moyan-backend /app/moyan-backend
RUN cd /app/micro-inkspeak-backend && cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/micro-inkspeak-backend/recipe.json /app/micro-inkspeak-backend/recipe.json
COPY moyan-backend /app/moyan-backend
RUN cd /app/micro-inkspeak-backend \
    && CARGO_HTTP_TIMEOUT=600 \
       CARGO_HTTP_LOW_SPEED_LIMIT=1 \
       CARGO_HTTP_MULTIPLEXING=false \
       CARGO_NET_RETRY=10 \
       cargo chef cook --release --locked --recipe-path recipe.json

COPY micro-inkspeak-backend /app/micro-inkspeak-backend
COPY moyan-backend /app/moyan-backend
RUN cd /app/micro-inkspeak-backend \
    && CARGO_HTTP_TIMEOUT=600 \
       CARGO_HTTP_LOW_SPEED_LIMIT=1 \
       CARGO_HTTP_MULTIPLEXING=false \
       CARGO_NET_RETRY=10 \
       cargo build --release --locked

FROM ${DEBIAN_IMAGE} AS runtime

ARG TARGETARCH
ARG YT_DLP_VERSION=2026.12.12
ARG YT_DLP_BASE_URL=https://github.com/yt-dlp/yt-dlp/releases/download

WORKDIR /app

RUN set -eux; \
    sed -i 's|deb.debian.org|mirrors.tuna.tsinghua.edu.cn|g; s|security.debian.org|mirrors.tuna.tsinghua.edu.cn|g' /etc/apt/sources.list.d/debian.sources; \
    apt-get update; \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        libsqlite3-0; \
    rm -rf /var/lib/apt/lists/*; \
    case "$TARGETARCH" in \
        amd64) \
            ytdlp_asset=yt-dlp_linux; \
            ytdlp_sha=57fb976d662123be366065e364f0f4a8924007c2988c7b1ca3b309201333cc7a ;; \
        arm64) \
            ytdlp_asset=yt-dlp_linux_aarch64; \
            ytdlp_sha=13bfe554bc33a4c476a57f95484ddc3003a67d57381002ce2193005b84cbb81a ;; \
        *) echo "unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    curl -fsSL -o /tmp/yt-dlp "${YT_DLP_BASE_URL}/${YT_DLP_VERSION}/${ytdlp_asset}"; \
    echo "${ytdlp_sha}  /tmp/yt-dlp" | sha256sum -c -; \
    install -m 0755 /tmp/yt-dlp /usr/local/bin/yt-dlp; \
    rm -f /tmp/yt-dlp; \
    yt-dlp --version; \
    mkdir -p /data/podcast

COPY --from=builder /app/micro-inkspeak-backend/target/release/micro-inkspeak-backend /app/micro-inkspeak-backend

EXPOSE 4330

ENV INKSPEAK_SERVICE_NAME=micro-inkspeak-backend \
    INKSPEAK_SERVICE_VERSION=1.0.0 \
    INKSPEAK_HTTP_ADDR=0.0.0.0:4330 \
    PODCAST_CACHE_DIR=/data/podcast \
    MICRO_TRANSPORT=grpc \
    MICRO_REGISTRY=mdns \
    RUST_LOG=info

ENTRYPOINT ["/app/micro-inkspeak-backend"]
