#!/usr/bin/env bash
# 本地开发启动脚本（不进 Docker）。
# - 自动加载 .env（PORT/DATABASE_URL/AUTH_SERVICE_URL 等）
# - 不导出代理环境变量：出站默认直连；需要代理时用 MOYAN_YTDLP_PROXY / MOYAN_LLM_PROXY / 管理端 job.proxy
# - 用法: ./dev-run.sh [cargo 参数...]，如 ./dev-run.sh（默认 release 构建）
set -euo pipefail
cd "$(dirname "$0")"

# 先加载仓库根 .env（compose 用的 AUTH_ADMIN_TOKEN 等），再用本目录 .env 覆盖
# （set -a 让变量同时被 export）。
if [ -f ../.env ]; then
  set -a
  # shellcheck disable=SC1091
  source ../.env
  set +a
fi
if [ -f .env ]; then
  set -a
  # shellcheck disable=SC1091
  source .env
  set +a
fi

# 非 JWT 的 legacy token 兜底认证：**只在本地开发打开**。
# 它会让任何 Bearer 值（如 moyan-app「粘贴 token」开发登录）自动建号通过，
# 线上/容器里一律默认关闭，见 middleware/auth.rs 的 legacy_token_auth_allowed。
export ALLOW_LEGACY_TOKEN_AUTH="${ALLOW_LEGACY_TOKEN_AUTH:-1}"

# 本地宿主机开发默认连 compose 的 moyan-postgres（127.0.0.1:55432）。
# 如果 .env 显式设置了 DATABASE_BACKEND / DATABASE_URL，则以 .env 为准。
export DATABASE_BACKEND="${DATABASE_BACKEND:-postgres}"
export DATABASE_URL="${DATABASE_URL:-postgres://moyan:moyan@127.0.0.1:55432/moyan?sslmode=disable}"

# 用户 JWT 校验改由 micro-auth-backend 负责（本地 compose 映射到 4329）。
# 若在宿主机手动起本服务，请保持 compose 的 micro-auth-backend 运行。
export AUTH_SERVICE_URL="${AUTH_SERVICE_URL:-http://127.0.0.1:4329}"
# 内部接口 /internal/users/ensure 的共享令牌（与 micro-auth 侧一致）。
export MOYAN_INTERNAL_TOKEN="${MOYAN_INTERNAL_TOKEN:-${AUTH_ADMIN_TOKEN:-}}"

# 不在进程级导出 http(s)_proxy：reqwest 默认读取 env 代理，代理没开时会
# 把所有出站请求（DashScope STT、LLM 等）直接搞挂。采集/LLM 需要代理时走
# 显式配置：MOYAN_YTDLP_PROXY / MOYAN_LLM_PROXY / 管理端 job.proxy。
# 本地回环始终直连；Kimi auth 必须直连。
_DEV_NO_PROXY="auth.kimi.com,${no_proxy:-localhost,127.0.0.1,::1}"
export no_proxy="$_DEV_NO_PROXY"
export NO_PROXY="$_DEV_NO_PROXY"

echo ">>> moyan-backend dev: PORT=${PORT:-4323} DATABASE_BACKEND=${DATABASE_BACKEND} DATABASE_URL=${DATABASE_URL}"
echo ">>> auth: ${AUTH_SERVICE_URL}"
echo ">>> proxy: ${MOYAN_YTDLP_PROXY:-（直连，未设 MOYAN_YTDLP_PROXY）}"

exec cargo run --release "$@"
