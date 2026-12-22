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

# Runtime stage — 只装运行时依赖（静态 ffmpeg/ffprobe + yt-dlp 独立二进制 +
# libsqlite3-0），不含源码、不含 Rust 工具链，也不装 Python/pip。
#
# 不用 Debian 的 ffmpeg 包：它会把 LLVM、Mesa/Vulkan、pocketsphinx、z3 等
# 约 900MB 的依赖一并装进来。这里用 FFmpeg-Builds 的 8.1 GPL 共享构建，只保留
# ffmpeg/ffprobe 与 7 个 libav*/libsw* 运行库（约 210MB 未压缩）。
# yt-dlp 用官方独立二进制，避免 python3-pip 默认推荐 build-essential /
# python3-dev 而带回整套 GCC 工具链。
# 下载 URL 的版本与 sha256 写死在下面；升级时一起改。
# 部署时由 scripts/build-rust.sh 在本地编译出二进制，
# compose 把它挂载到 /app/moyan-backend，服务器不跑 cargo：
#   docker build --target runtime ./moyan-backend
FROM ${DEBIAN_IMAGE} AS runtime

ARG TARGETARCH
ARG YT_DLP_VERSION=2026.12.12
ARG FFMPEG_BUILD=autobuild-2026-12-21-12-44
ARG FFMPEG_VERSION=n8.1.4-43-gfc652537fd
ARG FFMPEG_SERIES=8.1
# 默认从 GitHub Releases 下载；网络受限时可覆盖为镜像前缀（保留同样的路径结构）。
ARG YT_DLP_BASE_URL=https://github.com/yt-dlp/yt-dlp/releases/download
ARG FFMPEG_BASE_URL=https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download

WORKDIR /app

# Install runtime dependencies
RUN set -eux; \
    sed -i 's/deb.debian.org/mirrors.aliyun.com/g; s/security.debian.org/mirrors.aliyun.com/g' \
        /etc/apt/sources.list.d/debian.sources; \
    apt-get update; \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        libsqlite3-0 \
        wget \
        xz-utils; \
    rm -rf /var/lib/apt/lists/*; \
    case "$TARGETARCH" in \
        amd64) \
            ffmpeg_arch=linux64; \
            ytdlp_asset=yt-dlp_linux; \
            ytdlp_sha=57fb976d662123be366065e364f0f4a8924007c2988c7b1ca3b309201333cc7a; \
            ffmpeg_sha=abc5f0b0e7799ba6cabd5d999429cff665993b4fe1118d5410769f49eb10f604 ;; \
        arm64) \
            ffmpeg_arch=linuxarm64; \
            ytdlp_asset=yt-dlp_linux_aarch64; \
            ytdlp_sha=13bfe554bc33a4c476a57f95484ddc3003a67d57381002ce2193005b84cbb81a; \
            ffmpeg_sha=00377e2a43bb46dde12557e4d89b796986f789a761938cfa6ffa837e4e726595 ;; \
        *) echo "unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    ffmpeg_asset="ffmpeg-${FFMPEG_VERSION}-${ffmpeg_arch}-gpl-shared-${FFMPEG_SERIES}.tar.xz"; \
    wget -q -O /tmp/yt-dlp "${YT_DLP_BASE_URL}/${YT_DLP_VERSION}/${ytdlp_asset}"; \
    echo "${ytdlp_sha}  /tmp/yt-dlp" | sha256sum -c -; \
    install -m 0755 /tmp/yt-dlp /usr/local/bin/yt-dlp; \
    wget -q -O /tmp/ffmpeg.tar.xz "${FFMPEG_BASE_URL}/${FFMPEG_BUILD}/${ffmpeg_asset}"; \
    echo "${ffmpeg_sha}  /tmp/ffmpeg.tar.xz" | sha256sum -c -; \
    mkdir -p /tmp/ffmpeg; \
    tar -xJf /tmp/ffmpeg.tar.xz -C /tmp/ffmpeg --strip-components=1; \
    install -m 0755 /tmp/ffmpeg/bin/ffmpeg /usr/local/bin/ffmpeg; \
    install -m 0755 /tmp/ffmpeg/bin/ffprobe /usr/local/bin/ffprobe; \
    cp -a /tmp/ffmpeg/lib/*.so* /usr/local/lib/; \
    rm -rf /tmp/yt-dlp /tmp/ffmpeg /tmp/ffmpeg.tar.xz; \
    ffmpeg -version | head -n 1; \
    ffprobe -version | head -n 1; \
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
