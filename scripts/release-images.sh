#!/usr/bin/env bash
# 本地/强机构建并推送生产镜像到私有 GHCR。
#
# 为什么需要本地脚本：仓库是私有的，Rust（website-rs / moyan-backend）编译吃 CPU；
# 在本地强机上按与 GitHub Actions 相同的 Dockerfile / build-arg 构建，再推同一套
# tag，不占 VPS、不消耗 GitHub 托管分钟。GitHub Actions 侧由 docker-build.yml
# 在 main 分支 push、v* tag（或手动勾选 push_images）时按完全相同的命名规则推送。
#
# 前提：
#   - 工作区干净（镜像 tag 对应已提交的 commit；建议该 commit 已推送到远端）；
#   - 已 docker login ghcr.io（需要 write:packages 权限的 token）；
#   - docker buildx 可用。
#
# 用法：
#   scripts/release-images.sh                        # 全部 17 个服务，tag=sha-<HEAD 完整 commit>
#   scripts/release-images.sh --tag v0.2.0           # 指定 tag
#   scripts/release-images.sh --tag sha-abc... website-rs moyan-backend  # 只构建指定服务
#   scripts/release-images.sh --platform linux/arm64 ...  # 仅当 Dockerfile 已支持该架构
#   scripts/release-images.sh --dry-run              # 只打印命令，不构建/推送
#
# 只指定部分服务适合「补推同一 tag 下遗漏/失败的镜像」；部署前该 tag 的 17 个镜像必须
# 全部存在于 GHCR（docker-compose.prod.yml 统一用同一个 IMAGE_TAG，pull 会校验）。
#
# 镜像命名：ghcr.io/rust-infra/0x81-website-<service>:<tag>
# 镜像内写入 OCI labels：org.opencontainers.image.revision=<完整 commit>、
# org.opencontainers.image.created=<UTC 构建时间>、org.opencontainers.image.source=<仓库地址>、
# org.opencontainers.image.version=<tag>（CI 由 docker/metadata-action 写入同一组标准字段）。
# 可用环境变量覆盖：IMAGE_PREFIX / IMAGE_TAG / PLATFORM / NODE_IMAGE / CADDY_IMAGE /
# RUST_IMAGE / WEBSITE_RUST_IMAGE / AGENT_RUST_IMAGE / DEBIAN_IMAGE / MOYAN_DEBIAN_IMAGE /
# GOPROXY / API_URL / AUTH_URL / SOURCE_URL。
set -euo pipefail

cd "$(dirname "$0")/.."

ALL_SERVICES="website 0xindex crab-web micro-web memory-web inkspeak-web moyan-backend moyan-web moyan-admin micro-admin-backend rehearse-web website-rs agent-api micro-gateway micro-auth-backend micro-rehearse-backend micro-inkspeak-backend"

usage() {
    cat <<'EOF'
用法: scripts/release-images.sh [--tag TAG] [--prefix PREFIX] [--platform PLATFORM] [--dry-run] [service ...]

默认构建全部 17 个服务并推送到 ghcr.io/rust-infra/0x81-website-<service>:sha-<HEAD>。
service 可选项：website 0xindex crab-web micro-web memory-web inkspeak-web moyan-backend moyan-web moyan-admin
                micro-admin-backend rehearse-web website-rs agent-api micro-gateway
                micro-auth-backend micro-rehearse-backend micro-inkspeak-backend
只指定部分服务适合补推同一 tag 下遗漏的镜像；部署前该 tag 的 17 个镜像必须齐全。
EOF
}

tag=${IMAGE_TAG:-}
prefix=${IMAGE_PREFIX:-ghcr.io/rust-infra/0x81-website}
platform=${PLATFORM:-linux/amd64}
selected=""
dry_run=0

while [ $# -gt 0 ]; do
    case "$1" in
        --tag)
            [ $# -ge 2 ] || { echo "--tag 需要一个值" >&2; exit 2; }
            tag=$2
            shift 2
            ;;
        --tag=*) tag=${1#*=}; shift ;;
        --prefix)
            [ $# -ge 2 ] || { echo "--prefix 需要一个值" >&2; exit 2; }
            prefix=$2
            shift 2
            ;;
        --prefix=*) prefix=${1#*=}; shift ;;
        --platform)
            [ $# -ge 2 ] || { echo "--platform 需要一个值" >&2; exit 2; }
            platform=$2
            shift 2
            ;;
        --platform=*) platform=${1#*=}; shift ;;
        --dry-run) dry_run=1; shift ;;
        -h|--help) usage; exit 0 ;;
        -*) echo "未知参数：$1" >&2; usage >&2; exit 2 ;;
        *) selected="${selected} $1"; shift ;;
    esac
done

if [ -n "$selected" ]; then
    services=${selected# }
else
    services=$ALL_SERVICES
fi

head=$(git rev-parse --verify HEAD 2>/dev/null) || {
    echo "当前目录不是 git 仓库，无法确定版本" >&2
    exit 1
}
if [ -z "$tag" ]; then
    tag="sha-${head}"
fi

case "$tag" in
    ''|[!A-Za-z0-9]*|*[!A-Za-z0-9._-]*)
        echo "非法镜像 tag：${tag}（只允许字母、数字、点、下划线、连字符，且以字母或数字开头）" >&2
        exit 2
        ;;
esac
prefix=${prefix%/}

for svc in $services; do
    case " $ALL_SERVICES " in
        *" $svc "*) ;;
        *) echo "未知服务：${svc}（可选：${ALL_SERVICES}）" >&2; exit 2 ;;
    esac
done

# 发布镜像必须能追溯到一个干净 commit；避免把未提交改动悄悄打进 sha-<HEAD>。
dirty=$(git status --porcelain)
if [ -n "$dirty" ]; then
    echo "工作区不干净，拒绝发布镜像。请先提交（并推送）所有改动：" >&2
    printf '%s\n' "$dirty" >&2
    exit 1
fi

# 同一次发布的所有镜像共用一个构建时间；写进 OCI label，不参与 tag。
created=$(date -u +%Y-%m-%dT%H:%M:%SZ)
source_url=${SOURCE_URL:-https://github.com/rust-infra/0x81-website}

if [ "$dry_run" != 1 ]; then
    command -v docker >/dev/null 2>&1 || { echo "缺少 docker" >&2; exit 1; }
    docker buildx version >/dev/null 2>&1 || {
        echo "缺少 docker buildx（Docker Desktop 自带；Linux 需安装 docker-buildx-plugin）" >&2
        exit 1
    }
fi

if [ "$platform" != "linux/amd64" ]; then
    echo "注意：website-rs 的 Dockerfile 目前固定 x86_64-unknown-linux-musl，只构建 linux/amd64；" >&2
    echo "      $platform 需要先改该 Dockerfile 的 target，否则会构建失败或产出错误架构。" >&2
fi

NODE_IMAGE=${NODE_IMAGE:-node:20-alpine}
CADDY_IMAGE=${CADDY_IMAGE:-caddy:2-alpine}
RUST_IMAGE=${RUST_IMAGE:-rust:latest}
WEBSITE_RUST_IMAGE=${WEBSITE_RUST_IMAGE:-rust:1.99-bookworm}
AGENT_RUST_IMAGE=${AGENT_RUST_IMAGE:-rust:1.99-bookworm}
DEBIAN_IMAGE=${DEBIAN_IMAGE:-debian:bookworm-slim}
MOYAN_DEBIAN_IMAGE=${MOYAN_DEBIAN_IMAGE:-debian:trixie-slim}
GOPROXY=${GOPROXY:-https://proxy.golang.org,direct}
API_URL=${API_URL:-https://rehearse.0x81.uk}
AUTH_URL=${AUTH_URL:-https://rehearse.0x81.uk}

build_one() {
    local svc=$1 context dockerfile image
    local -a args
    args=()

    case "$svc" in
        website|0xindex|crab-web|micro-web|memory-web|inkspeak-web|moyan-admin)
            context="./$svc"
            dockerfile=Dockerfile
            args+=(--build-arg "NODE_IMAGE=$NODE_IMAGE" --build-arg "CADDY_IMAGE=$CADDY_IMAGE")
            ;;
        moyan-web)
            context=./moyan-web
            dockerfile=Dockerfile
            args+=(
                --build-arg "NODE_IMAGE=$NODE_IMAGE"
                --build-arg "CADDY_IMAGE=$CADDY_IMAGE"
                --build-arg "VITE_SERVER_MODE=1"
            )
            ;;
        rehearse-web)
            context=./rehearse-app
            dockerfile=Dockerfile.web
            args+=(
                --build-arg "NODE_IMAGE=$NODE_IMAGE"
                --build-arg "CADDY_IMAGE=$CADDY_IMAGE"
                --build-arg "API_URL=$API_URL"
                --build-arg "AUTH_URL=$AUTH_URL"
            )
            ;;
        moyan-backend)
            context=./moyan-backend
            dockerfile=Dockerfile
            args+=(
                --build-arg "RUST_IMAGE=$RUST_IMAGE"
                --build-arg "DEBIAN_IMAGE=$MOYAN_DEBIAN_IMAGE"
            )
            ;;
        website-rs)
            context=./website-rs
            dockerfile=Dockerfile
            args+=(
                --build-arg "RUST_IMAGE=$WEBSITE_RUST_IMAGE"
                --build-arg "DEBIAN_IMAGE=$DEBIAN_IMAGE"
            )
            ;;
        agent-api|micro-gateway|micro-auth-backend|micro-admin-backend|micro-rehearse-backend)
            context="./$svc"
            dockerfile=Dockerfile
            args+=(
                --build-arg "RUST_IMAGE=$AGENT_RUST_IMAGE"
                --build-arg "DEBIAN_IMAGE=debian:trixie-slim"
            )
            ;;
        micro-inkspeak-backend)
            context=.
            dockerfile=micro-inkspeak-backend/Dockerfile
            args+=(
                --build-arg "RUST_IMAGE=$AGENT_RUST_IMAGE"
                --build-arg "DEBIAN_IMAGE=debian:trixie-slim"
            )
            ;;
        *)
            echo "内部错误：未覆盖的服务 $svc" >&2
            exit 2
            ;;
    esac

    image="$prefix-$svc:$tag"
    local -a cmd
    cmd=(
        docker buildx build
        --platform "$platform"
        --file "$context/$dockerfile"
        --tag "$image"
        --push
        --label "org.opencontainers.image.revision=$head"
        --label "org.opencontainers.image.created=$created"
        --label "org.opencontainers.image.source=$source_url"
        --label "org.opencontainers.image.version=$tag"
        "${args[@]}"
        "$context"
    )

    echo "==> $svc -> $image"
    if [ "$dry_run" = 1 ]; then
        printf '    '
        printf '%q ' "${cmd[@]}"
        printf '\n'
    else
        "${cmd[@]}"
    fi
}

if [ "$dry_run" != 1 ]; then
    echo "提示：推送前需已执行 docker login ghcr.io（write:packages 权限）。"
fi
echo "commit: ${head}"
echo "created: ${created}"

for svc in $services; do
    build_one "$svc"
done

echo
if [ "$dry_run" = 1 ]; then
    echo "dry-run 完成：未实际构建或推送（tag=${tag}，platform=${platform}）"
else
    echo "完成：已推送 $tag 的镜像到 $prefix-*"
fi
cat <<EOF

下一步（二选一）：
  1) VPS 上执行：./scripts/deploy-images.sh            # 先 pull 本地 main，再部署最新 commit
     或指定本次 tag：./scripts/deploy-images.sh $tag
  2) GitHub Actions → Deploy Production → image_tag=$tag
回滚：scripts/rollback-images.sh
EOF
