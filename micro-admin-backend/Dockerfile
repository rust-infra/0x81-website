ARG RUST_IMAGE=rust:1.99-bookworm
ARG DEBIAN_IMAGE=debian:trixie-slim

FROM ${RUST_IMAGE} AS builder
WORKDIR /build

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock* build.rs ./
COPY proto ./proto
COPY src ./src

RUN cargo build --release

FROM ${DEBIAN_IMAGE}
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl ffmpeg python3 python3-pip \
    && pip3 install --no-cache-dir --break-system-packages yt-dlp \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /build/target/release/micro-admin-backend /usr/local/bin/micro-admin-backend

ENV RUST_LOG=info \
    ADMIN_HTTP_ADDR=0.0.0.0:4325 \
    ADMIN_CACHE_DIR=/data/podcast

EXPOSE 4325
HEALTHCHECK --interval=30s --timeout=3s --retries=3 \
    CMD curl -fsS http://localhost:4325/health || exit 1

CMD ["micro-admin-backend"]
