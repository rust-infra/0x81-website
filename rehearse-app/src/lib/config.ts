import Constants from 'expo-constants';

/**
 * 旧 REST / 文件端点（micro-rehearse-backend）的端口。
 *
 * ⚠️ 与墨言**不是同一个**：墨言是 4323，职演是 4324（§6.5）。两个服务各自
 * 一个进程、一个容器。
 */
const API_PORT = 4324;

/**
 * rust-micro 协议网关（micro-gateway）的端口。
 *
 * 开发环境没有 Caddy 把 `/api/v1` 与旧 `/api/rehearse/*` 合并到同一 origin，
 * 所以 RPC 直接走网关的 8080。正式构建配置了 API_URL 时会与 `getApiBase()`
 * 指向同一个 `rehearse.0x81.uk`，由 Caddy 按路径分流。
 */
const GATEWAY_PORT = 8080;

/**
 * 认证服务（micro-auth-backend）在本地宿主机上的端口。
 *
 * 容器内仍监听 4326；因为 4326 已被本机 `micro-web` 占用，本地 compose 把它
 * 映射到 4329。正式构建用 AUTH_URL / 同源 Caddy，不读取这个常量。
 */
const AUTH_PORT = 4329;

/**
 * 开发时从 Expo dev server 的 hostUri 推断宿主 IP（形如 "192.168.1.5:8081"）。
 * 真机与电脑同一个局域网时，不用手改任何配置就能连上后端。
 */
function lanHost(): string | undefined {
  return Constants.expoConfig?.hostUri?.split(':')[0] || undefined;
}

export function getApiBase(): string {
  const extra = Constants.expoConfig?.extra as { apiUrl?: string } | undefined;

  // 显式配置优先（正式构建走 eas.json 的 env 注入）。
  if (extra?.apiUrl) {
    return extra.apiUrl;
  }

  const host = lanHost();
  if (host) {
    return `http://${host}:${API_PORT}`;
  }

  return `http://127.0.0.1:${API_PORT}`;
}

/**
 * RPC 网关 base URL。
 *
 * 显式配置 API_URL 时，生产/预发同源：`/api/v1` 与 `/api/rehearse/*` 都由
 * `rehearse.0x81.uk` 的 Caddy 分流。未配置时按开发机的网关端口 8080 推断。
 */
export function getMicroBase(): string {
  const extra = Constants.expoConfig?.extra as { apiUrl?: string } | undefined;
  if (extra?.apiUrl) {
    return extra.apiUrl;
  }

  const host = lanHost();
  if (host) {
    return `http://${host}:${GATEWAY_PORT}`;
  }

  return `http://127.0.0.1:${GATEWAY_PORT}`;
}

/**
 * 登录/用户信息的 base URL。
 *
 * **为什么和 `getApiBase()` 分开**：登录是跨产品的能力，业务是产品自己的事。
 * 生产上前者是 `https://auth.0x81.uk`，后者是 `https://rehearse.0x81.uk`。
 * 分开之后，将来 auth 抽成独立服务时只改网关一条路由，客户端不用发版。
 * 设计：docs/superpowers/specs/2026-10-02-gateway-auth-design.md
 *
 * ⚠️ 未配置 `AUTH_URL` 时的回落**不是** `getApiBase()`：职演的业务、RPC 网关
 * 与认证是三个不同进程（4324 / 8080 / 4326）。照抄墨言那种「回落到业务地址」
 * 的写法，开发环境下登录会打到 4324 拿到 404，而症状只是「登录没反应」。
 */
export function getAuthBase(): string {
  const extra = Constants.expoConfig?.extra as { authUrl?: string } | undefined;
  if (extra?.authUrl) {
    return extra.authUrl;
  }

  const host = lanHost();
  if (host) {
    return `http://${host}:${AUTH_PORT}`;
  }

  return `http://127.0.0.1:${AUTH_PORT}`;
}

export function getGoogleClientId(): string {
  const extra = Constants.expoConfig?.extra as {
    googleClientId?: string;
  } | undefined;
  return extra?.googleClientId || '';
}

export function getGoogleRedirectUri(): string {
  const extra = Constants.expoConfig?.extra as {
    googleRedirectUri?: string;
  } | undefined;
  return extra?.googleRedirectUri || 'rehearse://auth/google';
}
