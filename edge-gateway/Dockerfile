ARG CADDY_IMAGE=caddy:2-alpine
FROM ${CADDY_IMAGE}

COPY Caddyfile Caddyfile.http routes.caddy /etc/caddy/

# 构建期先校验 HTTP 配置；生产 TLS 配置由 scripts/check-edge-gateway.sh 带证书校验。
RUN caddy validate --config /etc/caddy/Caddyfile.http --adapter caddyfile

EXPOSE 80 443 9100
