#!/usr/bin/env bash
# 服务器侧：回滚到上一次成功的 GHCR 镜像 tag（或显式指定 tag）。
#
# 用法：
#   scripts/rollback-images.sh            # 回到 .deploy/previous
#   scripts/rollback-images.sh sha-...    # 显式指定目标
#
# 新版本失败时，deploy-images.sh 自身已自动回滚当前容器；本脚本用于「部署成功后
# 发现业务问题」的人工回滚。成功回滚后 previous 会变成回滚前的版本，可再次切回。
set -euo pipefail

cd "$(dirname "$0")/.."

state_dir=${DEPLOY_STATE_DIR:-.deploy}
target=${1:-}
if [ -z "$target" ]; then
    target=$(cat "$state_dir/previous" 2>/dev/null || true)
fi
if [ -z "$target" ]; then
    echo "没有可回滚的 previous tag；请检查 $state_dir/previous 或显式指定 tag" >&2
    exit 1
fi

echo "==> 回滚目标：$target"
exec ./scripts/deploy-images.sh "$target"
