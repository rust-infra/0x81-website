/**
 * 「服务端为权威」模式的唯一判断来源。
 *
 * 线上是**同源部署**：Caddy 把 `/api/v1` 反代到 `micro-gateway`，把
 * `/api/auth/*` 反代到 `micro-auth-backend`，因此两个 URL 前缀都故意留空。
 * 不能再用 URL 是否为空判断后端可用性，否则生产构建会静默退回 IndexedDB 本地模式。
 *
 * 判断顺序：
 *   1. `VITE_SERVER_MODE=1/true` → 开；`=0/false` → 关（构建期注入，显式优先级最高）
 *   2. `VITE_MICRO_URL` 非空 → 开（本地前端直连独立 micro-gateway）
 *   3. 生产构建 → 默认开（线上同源）
 *   4. 开发（vite dev）→ 默认关，保留离线调试体验
 */

const MICRO_URL = import.meta.env.VITE_MICRO_URL || "";
const AUTH_URL = import.meta.env.VITE_AUTH_URL || "";
const SERVER_MODE_FLAG = String(import.meta.env.VITE_SERVER_MODE ?? "").toLowerCase();

/** rust-micro 网关前缀。同源部署为空串，请求走 `/api/v1`。 */
export const MICRO_BASE = MICRO_URL;

/** 认证 API 前缀。同源部署为空串（Caddy 反代 `/api/auth/*`）；本地可直连 micro-auth。 */
export const AUTH_BASE = AUTH_URL;

/** 是否启用服务端权威模式（词库/打字/续训/错题本均以服务端为准）。 */
export function hasBackend(): boolean {
  if (SERVER_MODE_FLAG === "0" || SERVER_MODE_FLAG === "false") return false;
  if (SERVER_MODE_FLAG === "1" || SERVER_MODE_FLAG === "true") return true;
  if (MICRO_URL.length > 0) return true;
  return import.meta.env.PROD;
}
