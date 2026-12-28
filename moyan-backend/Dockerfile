# Build stage
ARG RUST_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/rust:latest
# Runtime image must ship glibc >= what the rust:latest builder links against.
# rust:latest produces binaries requiring GLIBC_2.39; Debian bookworm only
# ships glibc 2.36, which caused "GLIBC_2.39 not found" crash loops at startup.
# Debian trixie ships glibc 2.41 and keeps the same package layout.
ARG DEBIAN_IMAGE=swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim
FROM ${RUST_IMAGE} AS builder

WORKDIR /app

# Install build dependencies
RUN sed -i 's/deb.debian.org/mirrors.aliyun.com/g; s/security.debian.org/mirrors.aliyun.com/g' \
        /etc/apt/sources.list.d/debian.sources \
    && apt-get update && apt-get install -y \
    pkg-config \
    libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests. Cargo.lock 必须一起拷：否则 cargo 会重新解析依赖，
# zip 会选到 2.6.1，而 calamine 0.26.1 的 ZipFile API 不兼容（E0107）。
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo

# Copy source code and compile-time assets
COPY src ./src
COPY migrations ./migrations
COPY data ./data

# Build release binary. --locked 让构建严格使用提交的 Cargo.lock。
RUN cargo build --release --locked

# Runtime stage — 只装运行时依赖（yt-dlp 独立二进制 + libsqlite3-0），
# 不含源码、不含 Rust 工具链，也不装 Python/pip、ffmpeg。
#
# yt-dlp 用官方独立二进制，避免 python3-pip 默认推荐 build-essential /
# python3-dev 而带回整套 GCC 工具链；下载 URL 的版本与 sha256 写死在下面，
# 升级时一起改。
# 部署时由 scripts/build-rust.sh 在本地编译出二进制，
# compose 把它挂载到 /app/moyan-backend，服务器不跑 cargo：
#   docker build --target runtime ./moyan-backend
FROM ${DEBIAN_IMAGE} AS runtime

ARG TARGETARCH
ARG YT_DLP_VERSION=2026.12.12
# 默认从 GitHub Releases 下载；网络受限时可覆盖为镜像前缀（保留同样的路径结构）。
ARG YT_DLP_BASE_URL=https://github.com/yt-dlp/yt-dlp/releases/download

WORKDIR /app

# Install runtime dependencies
RUN set -eux; \
    sed -i 's/deb.debian.org/mirrors.aliyun.com/g; s/security.debian.org/mirrors.aliyun.com/g' \
        /etc/apt/sources.list.d/debian.sources; \
    apt-get update; \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        libsqlite3-0 \
        wget; \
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
    wget -q -O /tmp/yt-dlp "${YT_DLP_BASE_URL}/${YT_DLP_VERSION}/${ytdlp_asset}"; \
    echo "${ytdlp_sha}  /tmp/yt-dlp" | sha256sum -c -; \
    install -m 0755 /tmp/yt-dlp /usr/local/bin/yt-dlp; \
    rm -rf /tmp/yt-dlp; \
    yt-dlp --version

# Create data directory
RUN mkdir -p /data

# Environment defaults
ENV PORT=4323
ENV DATABASE_URL=sqlite:/data/moyan.db
ENV RUST_LOG=info

# Expose port
EXPOSE 4323

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget --no-verbose --tries=1 --spider http://localhost:4323/api/health || exit 1

# Run
CMD ["/app/moyan-backend"]

# 一体化镜像（二进制 COPY 进镜像），保留给不使用挂载的场景。
# 默认 stage 仍是它，因此 `docker build ./moyan-backend` 行为不变。
FROM runtime AS full

COPY --from=builder /app/target/release/moyan-backend /app/moyan-backend

# Copy migrations（运行时并不需要：sqlx::migrate! 已在编译期内嵌进二进制，保留以兼容旧路径）
COPY --from=builder /app/migrations /app/migrations
