#!/usr/bin/env bash
# 清理 VPS 上本仓库的旧 GHCR 镜像，释放磁盘。
#
# 只处理 reference 匹配 ghcr.io/rust-infra/0x81-website-* 的本地镜像：
#   - 保留当前部署 tag（参数或 .deploy/current）；
#   - KEEP_PREVIOUS_IMAGES=1 时额外保留 .deploy/previous（可离线回滚，但仍占一份空间）；
#   - 其他旧 tag 删除；最后 docker image prune -f 只清理悬空层。
# 不碰其它镜像、容器、卷；不会删当前版本。
#
# 用法：
#   scripts/prune-images.sh                 # 保留 .deploy/current，删除其余旧 tag
#   scripts/prune-images.sh <tag>           # 显式指定要保留的 tag
#   DRY_RUN=1 scripts/prune-images.sh       # 只列出将删除的镜像
# 环境变量：
#   KEEP_PREVIOUS_IMAGES=1   额外保留 .deploy/previous
#   DEPLOY_STATE_DIR=.deploy 部署状态目录
#   IMAGE_PREFIX=ghcr.io/rust-infra/0x81-website
set -euo pipefail

cd "$(dirname "$0")/.."

prefix=${IMAGE_PREFIX:-ghcr.io/rust-infra/0x81-website}
state_dir=${DEPLOY_STATE_DIR:-.deploy}
keep=${1:-}

if [ -z "$keep" ]; then
    keep=$(cat "$state_dir/current" 2>/dev/null || true)
fi
if [ -z "$keep" ]; then
    echo "找不到要保留的 tag：请显式传入 tag，或先完成一次部署（$state_dir/current）" >&2
    exit 2
fi
case "$keep" in
    [!A-Za-z0-9]*|*[!A-Za-z0-9._-]*)
        echo "非法 tag：$keep" >&2
        exit 2
        ;;
esac

previous=""
if [ "${KEEP_PREVIOUS_IMAGES:-0}" = "1" ]; then
    previous=$(cat "$state_dir/previous" 2>/dev/null || true)
fi

command -v docker >/dev/null 2>&1 || { echo "缺少 docker" >&2; exit 1; }

echo "==> 旧镜像清理：保留 tag=${keep}${previous:+（以及 previous=${previous}）}"
refs=$(docker image ls --filter "reference=${prefix}-*" --format '{{.Repository}}:{{.Tag}}')

removed=0
kept=0
failed=0
while IFS= read -r ref; do
    [ -n "$ref" ] || continue
    tag=${ref##*:}
    if [ "$tag" = "$keep" ] || { [ -n "$previous" ] && [ "$tag" = "$previous" ]; }; then
        echo "    keep $ref"
        kept=$((kept + 1))
        continue
    fi
    if [ "${DRY_RUN:-0}" = "1" ]; then
        echo "    would remove $ref"
        continue
    fi
    if docker image rm "$ref" >/dev/null 2>&1; then
        echo "    removed $ref"
        removed=$((removed + 1))
    else
        echo "    skip $ref（可能仍被容器使用）" >&2
        failed=$((failed + 1))
    fi
done <<EOF
${refs}
EOF

if [ "${DRY_RUN:-0}" != "1" ]; then
    # 只移除悬空镜像（untagged layers）；不会删除其它有 tag 的镜像/容器/卷。
    docker image prune -f >/dev/null 2>&1 || true
    echo "==> 清理完成：删除 ${removed} 个旧 tag，保留 ${kept} 个当前/上一版 tag"
else
    echo "==> dry-run 完成（未删除任何镜像）"
fi
if [ "$failed" -gt 0 ]; then
    echo "注意：${failed} 个旧镜像未删除（仍被容器引用）" >&2
fi
