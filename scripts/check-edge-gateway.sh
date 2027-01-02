#!/usr/bin/env bash
# 校验 edge-gateway 的 Caddy 配置：格式、生产/开发 Host 列表一致、语法（带临时证书）。
#
# 用法：scripts/check-edge-gateway.sh
# 环境变量：CADDY_IMAGE（默认 caddy:2-alpine）
set -euo pipefail

cd "$(dirname "$0")/.."

caddy_image=${CADDY_IMAGE:-caddy:2-alpine}
service_dir="$PWD/edge-gateway"

if ! command -v docker >/dev/null 2>&1; then
    echo "缺少 docker，无法运行 Caddy 校验" >&2
    exit 1
fi
if ! command -v openssl >/dev/null 2>&1; then
    echo "缺少 openssl，无法生成校验用临时证书" >&2
    exit 1
fi

echo "==> 检查 Caddyfile 格式"
for file in Caddyfile Caddyfile.http routes.caddy; do
    if ! docker run --rm -v "$service_dir:/etc/caddy:ro" "$caddy_image" \
        sh -c "caddy fmt /etc/caddy/$file | diff -u /etc/caddy/$file -"; then
        echo "$file 未格式化：docker run --rm -v \"$service_dir:/etc/caddy\" $caddy_image caddy fmt --overwrite /etc/caddy/$file" >&2
        exit 1
    fi
done

echo "==> 检查生产/开发 Host 路由一致"
expected=$(sort <<'EOF'
0x81.uk
admin-moyan.0x81.uk
admin.moyan.0x81.uk
agent.0x81.uk
api.0x81.uk
auth.0x81.uk
crab.0x81.uk
docker.0x81.uk
inkspeak.0x81.uk
memory.0x81.uk
moyan.0x81.uk
prometheus.0x81.uk
rehearse.0x81.uk
rust-micro.0x81.uk
tact.0x81.uk
www.0x81.uk
EOF
)
for file in Caddyfile Caddyfile.http; do
    actual=$(sed -n -E 's/^[[:space:]]*import (https|http)_[a-z_]+ ([^ ]+) .*/\2/p' "$service_dir/$file" | sort)
    if ! diff -u <(printf '%s\n' "$expected") <(printf '%s\n' "$actual"); then
        echo "$file 的 Host 列表与预期不一致" >&2
        exit 1
    fi
done

echo "==> 校验 Caddyfile 语法（生产 TLS + 开发 HTTP）"
tmp=$(mktemp -d "$PWD/.edge-gateway-check.XXXXXX")
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT
mkdir -p "$tmp/certs"
openssl req -x509 -newkey rsa:2048 -nodes \
    -keyout "$tmp/certs/origin-key.pem" -out "$tmp/certs/origin.pem" \
    -days 1 -subj '/CN=*.0x81.uk' >/dev/null 2>&1

docker run --rm \
    -v "$service_dir:/etc/caddy:ro" \
    -v "$tmp/certs:/certs:ro" \
    "$caddy_image" \
    caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
docker run --rm \
    -v "$service_dir:/etc/caddy:ro" \
    "$caddy_image" \
    caddy validate --config /etc/caddy/Caddyfile.http --adapter caddyfile

echo "OK：edge-gateway Caddy 配置校验通过"
