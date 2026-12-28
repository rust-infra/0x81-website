#!/usr/bin/env bash
# 服务器侧：按 GHCR 镜像 tag 拉取并重建生产 Compose（不构建）。
#
# 行为：
#   1) 未显式指定 tag 时，切到本地 main 并 `git pull --ff-only origin main`，用 HEAD 生成 sha-<commit>；
#   2) docker compose -f docker-compose.prod.yml config -q（校验插值）；
#   2.5) 部署前先清理除当前版本外的旧 GHCR tag（腾出拉取新镜像的空间）；
#   3) pull 全部镜像（任一失败则不动现有容器）；
#   4) up -d --remove-orphans --wait（失败则自动回滚到上一次成功 tag）；
#   5) scripts/check-tls.sh（失败同样回滚）；
#   6) 成功后记录 .deploy/current 与 .deploy/previous（gitignored）；
#   7) 再调用 scripts/prune-images.sh 清理旧 GHCR tag（默认只留新版本；
#      KEEP_PREVIOUS_IMAGES=1 保留 previous；PRUNE_OLD_IMAGES=0 关闭自动清理）。
#
# 前提：
#   - 当前用户已 docker login ghcr.io（私有包需要 read:packages 只读 token）；
#   - 仓库根 .env 与 certs/ 已就位；
#   - 脚本在部署目录内运行（detect 自身所在仓库根）。
#
# 用法：
#   scripts/deploy-images.sh                  # 先拉取本地 main 最新代码，再部署其 commit
#   scripts/deploy-images.sh sha-<commit>
#   scripts/deploy-images.sh v0.2.0
# 环境变量：
#   IMAGE_TAG=...      显式指定镜像 tag（位置参数优先）
#   SKIP_TLS_CHECK=1   跳过 scripts/check-tls.sh（仅本地/特殊场景）
#   PRUNE_OLD_IMAGES=0 关闭部署后的旧镜像自动清理
#   KEEP_PREVIOUS_IMAGES=1 自动清理时保留 .deploy/previous（回滚无需重新 pull，但占磁盘）
#   COMPOSE_FILE=...   默认 docker-compose.prod.yml
#   DEPLOY_STATE_DIR   默认 .deploy
set -euo pipefail

cd "$(dirname "$0")/.."

compose_file=${COMPOSE_FILE:-docker-compose.prod.yml}
state_dir=${DEPLOY_STATE_DIR:-.deploy}
tag=${1:-${IMAGE_TAG:-}}

if [ -z "$tag" ]; then
    command -v git >/dev/null 2>&1 || { echo "缺少 git，无法默认拉取 main（可显式传入 tag）" >&2; exit 1; }
    if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
        echo "!! 当前部署目录不是 git 仓库，无法默认拉取 main" >&2
        echo "   请显式传入 tag：scripts/deploy-images.sh sha-<commit>" >&2
        exit 1
    fi

    current_branch=$(git symbolic-ref --short -q HEAD || true)
    if [ "$current_branch" != "main" ]; then
        echo "==> 切换到 main"
        if ! git checkout main; then
            echo "!! 无法切换到 main，未部署任何变更" >&2
            exit 1
        fi
    fi
    echo "==> 拉取 origin/main 最新代码"
    if ! git pull --ff-only origin main; then
        echo "!! 拉取 origin/main 失败，未部署任何变更" >&2
        exit 1
    fi
    main_sha=$(git rev-parse --verify HEAD)
    tag="sha-${main_sha}"
    echo "==> 本地 main 最新 commit：${main_sha} → ${tag}"
fi

case "$tag" in
    [!A-Za-z0-9]*|*[!A-Za-z0-9._-]*)
        echo "非法镜像 tag：$tag" >&2
        exit 2
        ;;
esac
if [ ! -f "$compose_file" ]; then
    echo "找不到 ${compose_file}（请在仓库根目录运行）" >&2
    exit 1
fi
command -v docker >/dev/null 2>&1 || { echo "缺少 docker" >&2; exit 1; }

export COMPOSE_FILE="$compose_file"
export IMAGE_TAG="$tag"
mkdir -p "$state_dir"

current=$(cat "$state_dir/current" 2>/dev/null || true)
if [ -n "$current" ]; then
    echo "==> 部署 ${tag}（当前成功版本：${current}）"
else
    echo "==> 部署 ${tag}（尚无已记录的当前版本）"
fi

echo "==> 校验 compose 插值"
docker compose -f "$compose_file" config -q

if [ "${PRUNE_OLD_IMAGES:-1}" = "1" ] && [ -n "$current" ] && [ -x scripts/prune-images.sh ]; then
    echo "==> 部署前清理旧镜像（保留当前 ${current}）"
    scripts/prune-images.sh "$current" || echo "!! 部署前旧镜像清理失败（继续部署）" >&2
fi

echo "==> 拉取 GHCR 镜像"
if ! docker compose -f "$compose_file" pull; then
    echo "!! 拉取镜像失败；现有容器未改动。" >&2
    echo "   私有 GHCR 需要当前用户先执行 docker login ghcr.io（read:packages 只读 token）。" >&2
    echo "   若刚推送 main，请确认 GitHub Actions 已完成构建并推送 ${tag}。" >&2
    exit 1
fi

rollback_to() {
    local target=$1
    if [ -z "$target" ]; then
        echo "!! 没有可回滚的上一次成功 tag；请人工处理" >&2
        return 0
    fi
    echo "!! 回滚到 $target" >&2
    IMAGE_TAG="$target" docker compose -f "$compose_file" pull || true
    IMAGE_TAG="$target" docker compose -f "$compose_file" up -d --remove-orphans --wait || true
}

echo "==> 重建并等待 healthy"
if ! docker compose -f "$compose_file" up -d --remove-orphans --wait; then
    echo "!! 启动或 healthcheck 失败" >&2
    rollback_to "$current"
    exit 1
fi

if [ "${SKIP_TLS_CHECK:-0}" = "1" ]; then
    echo "==> 按 SKIP_TLS_CHECK=1 跳过 TLS 自检"
elif [ -x scripts/check-tls.sh ]; then
    echo "==> TLS/网关自检"
    if ! scripts/check-tls.sh; then
        echo "!! TLS/网关自检失败" >&2
        rollback_to "$current"
        exit 1
    fi
else
    echo "==> scripts/check-tls.sh 不存在或不可执行，跳过 TLS 自检" >&2
fi

# 只有整套成功才推进状态；失败时 current/previous 保持原值（供人工复盘）。
if [ -n "$current" ] && [ "$current" != "$tag" ]; then
    printf '%s\n' "$current" > "$state_dir/previous"
fi
printf '%s\n' "$tag" > "$state_dir/current"

if [ "${PRUNE_OLD_IMAGES:-1}" = "1" ]; then
    if [ -x scripts/prune-images.sh ]; then
        echo "==> 清理旧镜像"
        # 清理失败不应让已经成功的部署失败；旧镜像可以稍后再清理。
        scripts/prune-images.sh "$tag" || echo "!! 旧镜像清理失败（不影响本次部署，可稍后手动运行 scripts/prune-images.sh）" >&2
    else
        echo "注意：scripts/prune-images.sh 不存在或不可执行，跳过旧镜像清理" >&2
    fi
else
    echo "==> PRUNE_OLD_IMAGES=${PRUNE_OLD_IMAGES}，跳过旧镜像清理"
fi

echo
echo "部署成功：$tag"
echo "回滚上一步：scripts/rollback-images.sh"
