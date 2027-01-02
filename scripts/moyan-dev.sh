#!/usr/bin/env bash
#
# moyan-dev.sh — 墨言本地开发一键启停（后端 Docker / 前端 / 管理后台）
#
# 用法：
#   ./scripts/moyan-dev.sh start                  启动后端容器/前端/后台
#   ./scripts/moyan-dev.sh stop                   停止所有服务
#   ./scripts/moyan-dev.sh status                 查看各服务状态
#   ./scripts/moyan-dev.sh logs <backend|web|admin>
#
# 说明：旧 Expo App（moyan-app）已归档到 archive/，InkSpeak App 现为 inkspeak-app（Flutter）。
# 后端与认证/管理微服务由 docker compose 运行（moyan-backend / micro-auth-backend /
# micro-gateway / micro-admin-backend），容器内自带 yt-dlp / libsqlite3 / glibc；
# 前端与后台仍是本机 vite dev。
#
# 设计要点（都是踩过坑换来的，改之前先看一眼）：
#   1. 健康检查一律 `curl --noproxy '*'`：本机开着系统代理，代理会把 localhost 目标
#      判成 502，不加这个参数会把「服务正常」误报成启动失败。
#   2. vite dev（5000/5001）只监听 IPv6 回环 [::1]，所以探测要用 localhost，
#      写成 127.0.0.1:5000 会 connection refused。
#   3. 后端镜像首次构建要编 Rust（lto + codegen-units=1，可能数分钟），超时给到 900s；
#      后续未改源码时复用 Docker 层缓存。
#   4. 后台启动一律 `</dev/null`：vite 会读 stdin 做交互快捷键（"press h + enter"），
#      父 shell 的 stdin 是终端时，后台进程一读就被 SIGTTIN 停住（ps 显示 state=T），
#      端口还在 listen 但永不响应 —— 表现为 curl 超时 / HTTP 000 的"假死"。
#   5. 判断输出里有没有某个字符串一律用 `case`/`contains`，不要 `... | grep -q`：
#      grep -q 命中即退出会让上游吃 SIGPIPE，在 `set -o pipefail` 下整条管道被判失败，
#      于是"已安装"被误判成"未安装"（rc=141）。
#   6. 变量引用后紧跟中文/全角字符时必须写 `${var}`：macOS 自带 bash 3.2 会按字节把
#      `$p）` 里的全角括号并进变量名（=> unbound variable: p\xef\xbc\x88）。
#   7. 后端 Docker 构建在 arm64 Docker（Colima）上默认用本机已有的原生镜像
#      `rust:1.99-bookworm` / `debian:trixie-slim`；可用 MOYAN_RUST_IMAGE /
#      MOYAN_DEBIAN_IMAGE 覆盖（amd64 默认走 Dockerfile 的华为云镜像）。
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd -P)"

DEV_DIR="$ROOT/.dev"
LOG_DIR="$DEV_DIR/logs"
PID_DIR="$DEV_DIR/pids"
ALL_SERVICES="backend web admin"

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  C_RESET=$'\033[0m'; C_BOLD=$'\033[1m'; C_DIM=$'\033[2m'
  C_OK=$'\033[32m'; C_ERR=$'\033[31m'; C_WARN=$'\033[33m'
else
  C_RESET=; C_BOLD=; C_DIM=; C_OK=; C_ERR=; C_WARN=
fi

info() { printf '%s %s\n' "${C_BOLD}▶${C_RESET}" "$*"; }
ok()   { printf '%s %s\n' "${C_OK}✓${C_RESET}" "$*"; }
warn() { printf '%s %s\n' "${C_WARN}!${C_RESET}" "$*"; }
err()  { printf '%s %s\n' "${C_ERR}✗${C_RESET}" "$*" >&2; }
dim()  { printf '%s\n' "${C_DIM}$*${C_RESET}"; }
die()  { err "$*"; exit 1; }

FAILED=""
mark_fail() { FAILED="$FAILED $1"; }

# ── 服务元数据 ────────────────────────────────────────────────────────────────
svc_port() {
  case "$1" in
    backend) echo 4323 ;;
    web)     echo 5000 ;;
    admin)   echo 5001 ;;
  esac
}
svc_dir() {
  case "$1" in
    backend) echo "$ROOT/moyan-backend" ;;
    web)     echo "$ROOT/moyan-web" ;;
    admin)   echo "$ROOT/moyan-admin" ;;
  esac
}
svc_cmd() {
  case "$1" in
    backend) echo "docker compose up -d --build moyan-backend micro-auth-backend micro-gateway micro-admin-backend" ;;
    web|admin) echo "npm run dev" ;;
  esac
}
svc_path() {
  case "$1" in
    backend) echo "/api/health" ;;
    *)       echo "/" ;;
  esac
}
svc_desc() {
  case "$1" in
    backend) echo "moyan-backend  :4323" ;;
    web)     echo "moyan-web      :5000" ;;
    admin)   echo "moyan-admin    :5001" ;;
  esac
}
svc_timeout() {
  case "$1" in
    backend) echo 900 ;;  # Docker 内 Rust release 构建，首跑可能数分钟
    *)       echo 120 ;;
  esac
}

# ── 基础工具 ──────────────────────────────────────────────────────────────────
port_pid()       { lsof -nP -iTCP:"$1" -sTCP:LISTEN -t 2>/dev/null | head -1; }
port_listening() { [ -n "$(port_pid "$1")" ]; }
pid_alive()      { [ -n "${1:-}" ] && kill -0 "$1" 2>/dev/null; }

proc_name() {
  [ -n "${1:-}" ] && ps -o comm= -p "$1" 2>/dev/null | sed 's|.*/||' || echo "?"
}

# 进程状态。T = stopped：后台启动的 vite 会去读 stdin（交互快捷键），
# 父 shell 的 stdin 是终端时会被 SIGTTIN 停住 —— 端口还在 listen 但永不响应。
pid_state() {
  [ -n "${1:-}" ] && ps -o stat= -p "$1" 2>/dev/null | tr -d ' \n' || echo ""
}

is_stopped() {
  case "$(pid_state "$1")" in *T*) return 0 ;; *) return 1 ;; esac
}

contains() { case "$1" in *"$2"*) return 0 ;; *) return 1 ;; esac; }

# 依次尝试 localhost / 127.0.0.1，返回 HTTP 状态码（000 = 连不上）
# --noproxy 必须有：本机系统代理会把 localhost 目标判成 502（见文件头第 1 条）
http_code() {
  path="$1"; port="$2"; host=""; code=""
  for host in localhost 127.0.0.1; do
    code="$(curl --noproxy '*' -s -o /dev/null -m 3 -w '%{http_code}' "http://$host:$port$path" 2>/dev/null)"
    if [ -n "$code" ] && [ "$code" != "000" ]; then
      printf '%s' "$code"; return 0
    fi
  done
  printf '000'
}

tail_n() {
  if [ -f "$1" ]; then
    dim "  ── $1 最后 ${2} 行 ──"
    tail -n "$2" "$1" | sed 's/^/  /'
  fi
}

kill_tree() {
  p="$1"
  for c in $(pgrep -P "$p" 2>/dev/null); do kill_tree "$c"; done
  kill "$p" 2>/dev/null
}

# ── 后端 Docker ───────────────────────────────────────────────────────────────
# 后端不再在宿主机 `cargo run`：统一走仓库根 docker-compose.yml 的 moyan-backend
# （Dockerfile full stage，镜像里自带 yt-dlp/libsqlite3/glibc）。容器名由 compose
# 的项目名推导，但这里只通过 `compose ps -q` 拿 id，避免硬编码项目名前缀。

docker_available() {
  command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1
}

docker_arch() {
  docker info --format '{{.Architecture}}' 2>/dev/null || true
}

# 本地 Docker 如果是 arm64（Colima on Apple Silicon），优先用本机已有镜像；
# 默认 Dockerfile 里的华为云镜像只有 amd64，arm64 上走 QEMU 编 Rust 会极慢。
# 可用 MOYAN_RUST_IMAGE / MOYAN_DEBIAN_IMAGE 覆盖；未命中已知本地镜像时回退
# Dockerfile 默认值。
compose_build_args() {
  arch="$(docker_arch)"
  case "$arch" in
    aarch64|arm64)
      rust_img="${MOYAN_RUST_IMAGE:-}"
      debian_img="${MOYAN_DEBIAN_IMAGE:-}"
      [ -n "$rust_img" ] || rust_img="rust:1.99-bookworm"
      [ -n "$debian_img" ] || debian_img="debian:trixie-slim"
      printf '%s\n%s\n' "$rust_img" "$debian_img"
      ;;
    *)
      printf '%s\n%s\n' \
        "${MOYAN_RUST_IMAGE:-swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/rust:latest}" \
        "${MOYAN_DEBIAN_IMAGE:-swr.cn-north-4.myhuaweicloud.com/ddn-k8s/docker.io/library/debian:trixie-slim}"
      ;;
  esac
}

compose_backend() {
  args="$(compose_build_args)"
  rust_img="$(printf '%s\n' "$args" | sed -n '1p')"
  debian_img="$(printf '%s\n' "$args" | sed -n '2p')"
  MOYAN_RUST_IMAGE="$rust_img" MOYAN_DEBIAN_IMAGE="$debian_img" \
    docker compose -f "$ROOT/docker-compose.yml" \
      --env-file "$ROOT/.env" \
      --project-directory "$ROOT" \
      "$@"
}

backend_container_id() {
  docker compose -f "$ROOT/docker-compose.yml" --env-file "$ROOT/.env" \
    --project-directory "$ROOT" ps -q moyan-backend 2>/dev/null | head -1
}

backend_in_docker() {
  cid="$(backend_container_id)"
  [ -n "$cid" ] || return 1
  state="$(docker inspect -f '{{.State.Running}}' "$cid" 2>/dev/null || true)"
  [ "$state" = "true" ]
}

print_backend_failure() {
  cid="$(backend_container_id)"
  if [ -n "$cid" ]; then
    dim "  ── docker logs moyan-backend 最后 ${1:-40} 行 ──"
    docker logs --tail "${1:-40}" "$cid" 2>&1 | sed 's/^/  /'
  fi
}

# ── 服务启动 / 等待就绪 ───────────────────────────────────────────────────────
wait_ready() {
  name="$1"; limit="$(svc_timeout "$name")"; port="$(svc_port "$name")"; path="$(svc_path "$name")"
  i=0
  while [ "$i" -lt "$limit" ]; do
    code="$(http_code "$path" "$port")"
    if [ "$code" = "200" ]; then
      ok "$(svc_desc "$name") 就绪（$path → HTTP 200）"
      return 0
    fi

    if [ "$name" = "backend" ]; then
      # Docker 容器停止/退出时别干等
      cid="$(backend_container_id)"
      state=""
      [ -n "$cid" ] && state="$(docker inspect -f '{{.State.Status}}' "$cid" 2>/dev/null || true)"
      if [ -n "$cid" ] && [ "$state" = "exited" -o "$state" = "dead" -o "$state" = "created" ]; then
        # created 可能是刚起来，前 2 秒放过；之后持续非 running 判失败
        if [ "$i" -ge 3 ]; then
          err "$(svc_desc "$name") 容器状态异常：$state"
          print_backend_failure 40
          return 1
        fi
      fi
    else
      # 进程已死或被挂起就别干等了，直接把日志尾巴打出来
      pidfile="$PID_DIR/$name.pid"
      if [ -f "$pidfile" ]; then
        p="$(cat "$pidfile")"
        if ! pid_alive "$p" && ! port_listening "$port"; then
          err "$(svc_desc "$name") 启动失败：进程已退出"
          tail_n "$LOG_DIR/$name.log" 30
          return 1
        fi
        # 端口 listen 但 HTTP 不通 + 进程 state=T → SIGTTIN 挂起（见文件头第 4 条）
        if [ "$i" -ge 3 ] && pid_alive "$p" && is_stopped "$p"; then
          err "$(svc_desc "$name") 进程被挂起（state=$(pid_state "$p")）：后台进程读了终端 stdin"
          dim "  典型原因是启动时没有把 stdin 接到 /dev/null；前台手动跑一次可恢复（fg）。"
          tail_n "$LOG_DIR/$name.log" 20
          return 1
        fi
      fi
    fi

    if [ "$name" = "backend" ] && [ $((i % 30)) -eq 0 ] && [ "$i" -gt 0 ]; then
      dim "  … 后端 Docker 构建（Rust release）通常 2-5 分钟，已等 ${i}s"
    fi
    i=$((i + 1))
    sleep 1
  done
  err "$(svc_desc "$name") 启动超时（${limit}s，最后 HTTP ${code}）"
  if [ "$name" = "backend" ]; then
    print_backend_failure 40
  else
    tail_n "$LOG_DIR/$name.log" 30
  fi
  return 1
}

start_backend() {
  command -v docker >/dev/null 2>&1 || { err "缺少 docker，无法启动 moyan-backend"; return 1; }
  docker info >/dev/null 2>&1 || { err "Docker 未运行，请先启动 Docker/Colima"; return 1; }
  [ -f "$ROOT/.env" ] || { err "缺少仓库根 .env（需 AUTH_JWT_SECRET / AUTH_ADMIN_TOKEN）"; return 1; }

  if backend_in_docker; then
    info "backend 已在 Docker 运行；确保 micro 服务与最新配置已启动（必要时重建）"
    if ! compose_backend up -d --build moyan-backend micro-auth-backend micro-gateway micro-admin-backend; then
      err "micro 服务启动/重建失败"
      return 1
    fi
    ok "$(svc_desc backend) 已在 Docker 运行（容器 $(backend_container_id | cut -c1-12)）"
    wait_ready backend
    return $?
  fi

  # 端口若被宿主机上的旧后端（launchd/dev-run.sh）占着，compose 会绑定失败，
  # 与其报一串难读的错误，不如直接指出它是谁。
  if port_listening 4323; then
    p="$(port_pid 4323)"
    err "端口 4323 被非 Docker 进程占用（pid $p = $(proc_name "$p")）"
    dim "  这是旧的宿主机后端（如 launchd dev.0x81.moyan-backend / dev-run.sh）。"
    dim "  请先停掉它再重试：$0 stop 或 launchctl bootout gui/$(id -u)/dev.0x81.moyan-backend"
    return 1
  fi

  info "$(svc_desc backend) 启动中（docker compose up -d --build moyan-backend micro-auth-backend micro-gateway micro-admin-backend）"
  if ! compose_backend up -d --build moyan-backend micro-auth-backend micro-gateway micro-admin-backend; then
    err "$(svc_desc backend) Docker 构建/启动失败"
    return 1
  fi
  wait_ready backend
}

start_service() {
  name="$1"; port="$(svc_port "$name")"
  mkdir -p "$PID_DIR" "$LOG_DIR"

  if [ "$name" = "backend" ]; then
    start_backend
    return $?
  fi

  if port_listening "$port"; then
    p="$(port_pid "$port")"
    ok "$(svc_desc "$name") 已在运行（pid $p = $(proc_name "$p")）"
    return 0
  fi

  dir="$(svc_dir "$name")"; cmd="$(svc_cmd "$name")"
  [ -d "$dir" ] || { err "目录不存在：$dir"; return 1; }

  log="$LOG_DIR/$name.log"
  : > "$log"
  # 说明：
  #   </dev/null  防止 vite 读终端 stdin 被 SIGTTIN 停住（文件头第 4 条）
  #   nohup       让服务扛住启动它的终端/shell 退出（SIGHUP），不然关掉终端就一起死
  (
    cd "$dir" || exit 1
    nohup sh -c "exec $cmd" >>"$log" 2>&1 </dev/null &
    echo $! > "$PID_DIR/$name.pid"
  )
  p="$(cat "$PID_DIR/$name.pid")"
  info "$(svc_desc "$name") 启动中（pid ${p}）→ $log"
  wait_ready "$name"
}

# ── 命令 ──────────────────────────────────────────────────────────────────────
summary() {
  printf '\n%s\n' "${C_BOLD}── 汇总 ──────────────────────────────${C_RESET}"
  for s in $ALL_SERVICES; do
    port="$(svc_port "$s")"; code="$(http_code "$(svc_path "$s")" "$port")"
    if [ "$code" = "200" ]; then
      printf '  %s %-24s %s\n' "${C_OK}✓${C_RESET}" "$(svc_desc "$s")" "HTTP 200  http://localhost:$port"
    elif port_listening "$port"; then
      printf '  %s %-24s %s\n' "${C_WARN}~${C_RESET}" "$(svc_desc "$s")" "端口占用但 HTTP $code"
    else
      printf '  %s %-24s %s\n' "${C_ERR}✗${C_RESET}" "$(svc_desc "$s")" "未运行"
    fi
  done
  if [ -n "${FAILED// /}" ]; then
    printf '\n'
    err "以下步骤失败：$FAILED"
    return 1
  fi
  printf '\n'
  ok "全部就绪"
  dim "  前端 http://localhost:5000 · 管理后台 http://localhost:5001 · API http://localhost:4323"
  dim "  注意：5000/5001 只监听 IPv6 回环，请用 localhost 而非 127.0.0.1 访问"
  return 0
}

cmd_start() {
  [ $# -eq 0 ] || die "未知参数：$1"

  for s in backend web admin; do
    start_service "$s" || mark_fail "$s"
  done
  summary
}

cmd_status() {
  printf '%-28s %-6s %-8s %-8s %s\n' "SERVICE" "PORT" "PID" "HTTP" "PROC"
  for s in $ALL_SERVICES; do
    port="$(svc_port "$s")"; p="$(port_pid "$port")"
    if [ -n "$p" ]; then
      printf '%-28s %-6s %-8s %-8s %s\n' "$(svc_desc "$s")" "$port" "$p" "$(http_code "$(svc_path "$s")" "$port")" "$(proc_name "$p")"
    else
      printf '%-28s %-6s %-8s %-8s %s\n' "$(svc_desc "$s")" "$port" "-" "000" "-"
    fi
  done
  if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
    cid="$(backend_container_id)"
    if [ -n "$cid" ]; then
      state="$(docker inspect -f '{{.State.Status}}{{if .State.Health}} / {{.State.Health.Status}}{{end}}' "$cid" 2>/dev/null || echo '?')"
      printf '\n  backend 容器: %s  (status: %s)\n' "$(printf '%s' "$cid" | cut -c1-12)" "$state"
    else
      printf '\n  backend 容器: 未创建\n'
    fi
  fi
  return 0
}

stop_backend() {
  rm -f "$PID_DIR/backend.pid"
  if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
    compose_backend stop moyan-backend micro-auth-backend micro-gateway micro-admin-backend >/dev/null 2>&1 || true
    ok "backend 与 micro 服务已停止（Docker 容器已停）"
  else
    dim "  Docker 未运行，跳过 backend 容器停止"
  fi

  # 兼容旧的宿主机后端（launchd 或被 dev-run.sh 托管的进程）：如果 4323 还在监听，
  # 说明有非 Docker 进程占着端口，清掉它。
  if port_listening 4323; then
    hp="$(port_pid 4323)"
    kill_tree "$hp"
    sleep 1
    port_listening 4323 && kill -9 "$(port_pid 4323)" 2>/dev/null
    if port_listening 4323; then
      warn "4323 仍有残留宿主进程（pid ${hp:-?}）；若是 launchd，请执行 launchctl bootout gui/$(id -u)/dev.0x81.moyan-backend"
    else
      ok "已清理监听 4323 的旧宿主后端（pid ${hp:-?}）"
    fi
  fi
}

cmd_stop() {
  [ $# -eq 0 ] || die "未知参数：$1"

  for s in backend web admin; do
    if [ "$s" = "backend" ]; then
      stop_backend
      continue
    fi
    port="$(svc_port "$s")"; pidfile="$PID_DIR/$s.pid"; p=""
    [ -f "$pidfile" ] && p="$(cat "$pidfile")"
    [ -z "$p" ] && p="$(port_pid "$port")"
    if [ -n "$p" ] && pid_alive "$p"; then
      kill_tree "$p"
      sleep 1
      pid_alive "$p" && kill -9 "$p" 2>/dev/null
    fi
    if port_listening "$port"; then
      hp="$(port_pid "$port")"
      kill -9 "$hp" 2>/dev/null
      warn "$s 有残留监听进程，已强杀（pid ${hp}）"
    fi
    rm -f "$pidfile"
    ok "$s 已停止"
  done

  return 0
}

cmd_logs() {
  s="${1:-}"
  [ -n "$s" ] || die "用法：$0 logs <backend|web|admin>"
  if [ "$s" = "backend" ]; then
    # 后端跑在 Docker 里，日志在容器 stdout（compose json-file，10m×3 轮转）
    command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1 \
      || die "Docker 未运行，无法查看后端日志"
    [ -n "$(backend_container_id)" ] || die "backend 容器未创建，先执行 $0 start"
    exec docker logs -f --tail 200 "$(backend_container_id)"
  fi
  f="$LOG_DIR/$s.log"
  [ -f "$f" ] || die "没有日志：$f"
  tail -f "$f"
}

usage() {
  sed -n '3,12p' "$0" | sed 's/^# \{0,1\}//'
}

mkdir -p "$PID_DIR" "$LOG_DIR"

cmd="${1:-}"; shift 2>/dev/null || true
case "$cmd" in
  start)  cmd_start "$@" ;;
  stop)   cmd_stop "$@" ;;
  status) cmd_status "$@" ;;
  logs)   cmd_logs "$@" ;;
  ""|-h|--help|help) usage ;;
  *) die "未知命令：${cmd}（用 --help 看用法）" ;;
esac
