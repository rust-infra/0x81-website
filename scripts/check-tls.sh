#!/usr/bin/env bash
# 部署后自检：确认 edge-gateway（Caddy）真的在 443 上提供 HTTPS。
#
# 为什么需要它：Caddy 生产配置引用 /certs/origin.pem 与 /certs/origin-key.pem，
# 证书缺失或内容错误会让容器直接启动失败（fail closed，不再像旧 website-rs 那样
# 退回仅 HTTP）。compose 挂载一个不存在的宿主目录时 docker 会自己建一个空目录，
# 所以"certs/ 存在"不代表"证书在里面"；把 origin.pem 复制成 origin-key.pem 这类
# 错位也要靠内容校验提前发现。这个脚本把这几条都查一遍：文件是否存在 → 是否是
# 配对证书/私钥 → 容器状态 → 容器内 https 探针。
#
# 用法：
#   scripts/check-tls.sh                 # 证书没就位即失败（exit 1）——部署后用这个
#   scripts/check-tls.sh --allow-http    # 本地开发：只告警，退出码仍为 0
#
# 需要在仓库目录（compose 所在处）运行，且服务已 docker compose up -d。
set -euo pipefail

cd "$(dirname "$0")/.."

service=edge-gateway
cert=certs/origin.pem
key=certs/origin-key.pem
allow_http=0
case "${1:-}" in
    --allow-http) allow_http=1 ;;
    "") ;;
    *)
        echo "未知参数：$1（可用 --allow-http）" >&2
        exit 2
        ;;
esac

ok() { echo "✓ $*"; }
warn() { echo "! $*" >&2; }
bad() {
    echo "✗ $*" >&2
    exit 1
}

# 1) 宿主侧证书文件：空目录是最常见的假象（docker 自动创建）
missing=""
[ -s "$cert" ] || missing="$cert"
if [ ! -s "$key" ]; then
    missing="${missing:+$missing }$key"
fi
if [ -n "$missing" ]; then
    if [ "$allow_http" = 1 ]; then
        warn "证书文件缺失或为空：${missing}（--allow-http，按仅 HTTP 处理）"
        exit 0
    fi
    cat >&2 <<EOF
✗ 证书文件缺失或为空：$missing

  Caddy 生产配置会因读不到证书而启动失败。证书必须放进**本机当前这套 compose 目录的 certs/**，
  也就是：$(pwd)/certs/  （compose 只挂 ./certs，放到别处容器根本看不到）

  从开发机传（<server> 换成目标机，路径用上面那一行）：
    scp certs/origin.pem certs/origin-key.pem <server>:$(pwd)/certs/
    ssh <server> 'chmod 600 $(pwd)/certs/origin-key.pem'
    ssh <server> 'cd $(pwd) && docker compose restart edge-gateway'

  注意：certs/ 是 gitignore 的，docker 自动建的空目录也算"目录存在"，
  所以别只看目录，要看里面有没有文件。
EOF
    exit 1
fi
ok "宿主侧证书文件存在（$cert, $key）"

# 2) 内容校验：非空 ≠ 能用。换证书时最容易把 origin.pem 顺手复制成 origin-key.pem，
#    这种"文件都在、内容错位"宿主侧只有 openssl 看得出来，否则要到容器 panic 才发现。
if command -v openssl >/dev/null 2>&1; then
    if ! openssl pkey -in "$key" -noout >/dev/null 2>&1; then
        if openssl x509 -in "$key" -noout >/dev/null 2>&1; then
            bad "$key 里装的是**证书**，不是私钥（多半是把 origin.pem 复制/改名成了它）。
  Cloudflare 下载包里两个文件是一起给的：certificate 存成 $cert，private key 存成 $key。
  私钥以 -----BEGIN PRIVATE KEY----- 开头；放好后 docker compose restart edge-gateway。"
        fi
        bad "$key 不是能解析的 PEM 私钥（内容坏了、被截断，或根本不是 PEM）。
  重新从 Cloudflare → SSL/TLS → Origin Server 下载一次私钥，不要手工拼改内容。"
    fi
    if ! openssl x509 -in "$cert" -noout >/dev/null 2>&1; then
        bad "$cert 不是能解析的 PEM 证书（内容坏了、被截断，或根本不是 PEM）。
  重新从 Cloudflare → SSL/TLS → Origin Server 下载一次证书。"
    fi
    if [ "$(openssl x509 -in "$cert" -noout -pubkey 2>/dev/null)" \
        != "$(openssl pkey -in "$key" -pubout 2>/dev/null)" ]; then
        bad "证书与私钥不是一对（公钥不匹配）：$cert ↔ $key。
  常见于换证书时只换了其中一个文件；两者必须来自同一次签发（同一张下载页）。"
    fi
    ok "证书与私钥可解析且配对（openssl 校验通过）"
else
    warn "宿主没有 openssl，跳过内容/配对校验（容器起来后由日志分支兜底）"
fi

# 3) 容器在跑吗
cid=$(docker compose ps -q "$service" 2>/dev/null || true)
if [ -z "$cid" ]; then
    bad "找不到 $service 容器——先在仓库目录里 docker compose up -d"
fi
state=$(docker inspect --format '{{.State.Status}} (restarts {{.RestartCount}})' "$cid")
echo "  容器状态：$state"
case "$state" in
    running*) ;;
    *)
        if docker logs "$cid" 2>&1 | grep -qiE "loading certificates|no such file|failed to find any PEM"; then
            bad "容器起不来：Caddy 加载证书失败（日志里有 loading certificates / PEM 错误）。
  多半是证书没挂进容器、scp 传坏了或不是 PEM：检查 ./certs 并重新从 Cloudflare 下载 origin.pem/origin-key.pem"
        fi
        bad "容器状态不是 running：$state
  最近日志：
$(docker logs --tail 20 "$cid" 2>&1 || true)"
        ;;
esac

# 4) 容器内探针（caddy:2-alpine 自带 curl）
if docker exec "$cid" sh -c 'command -v curl >/dev/null 2>&1'; then
    code=$(docker exec "$cid" sh -c \
        'curl -sk -o /dev/null -w "%{http_code}" --max-time 5 https://localhost/health' || true)
    if [ "$code" = "200" ]; then
        ok "容器内 https://localhost/health → 200"
    elif [ "$allow_http" = 1 ]; then
        warn "容器内 https 探针失败（http_code=${code:-无响应}；--allow-http，按仅 HTTP 处理）"
        exit 0
    else
        bad "容器内 https 探针失败（http_code=${code:-无响应}）
  最近日志：
$(docker logs --tail 20 "$cid" 2>&1 || true)"
    fi
else
    warn "容器内没有 curl，跳过 https 探针"
fi

echo
echo "全部通过：网关正在 443 上提供 HTTPS。"
echo "外网再确认一次：curl -sI https://0x81.uk/health"
echo "Cloudflare 侧需是 Full (strict)，且已开 Always Use HTTPS。"
