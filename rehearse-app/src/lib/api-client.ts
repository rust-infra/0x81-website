import { ApiError } from './api-error';
import { translate } from './i18n';

export type ApiRequest = <T>(
  path: string,
  options?: RequestInit
) => Promise<T>;

export interface MicroRequestOptions {
  signal?: AbortSignal;
}

export type MicroRequest = <T>(
  service: string,
  method: string,
  body?: unknown,
  options?: MicroRequestOptions
) => Promise<T>;

export interface ApiClientDeps {
  baseUrl: string;
  getToken: () => Promise<string | null>;
  fetchImpl?: typeof fetch;
  getLanguage?: () => string;
  /**
   * 服务端回了 401 时通知上层清掉凭证。
   *
   * 没有这条时，token 过期或被吊销的用户会停在一个「已登录」的空壳里：
   * 每个请求都失败，页面不会退回登录页，只能自己去设置里退出。
   */
  onUnauthorized?: () => void;
}

export async function apiRequestWithDeps<T>(
  path: string,
  options: RequestInit,
  deps: ApiClientDeps
): Promise<T> {
  const token = await deps.getToken();
  if (!token) {
    throw new ApiError(401, translate('notLoggedIn'));
  }

  const headers: Record<string, string> = {
    ...((options.headers as Record<string, string>) || {}),
  };
  headers.Authorization = `Bearer ${token}`;
  if (typeof options.body === 'string' && !headers['Content-Type']) {
    headers['Content-Type'] = 'application/json';
  }
  if (deps.getLanguage) {
    headers['Accept-Language'] = deps.getLanguage();
  }

  const fetchImpl = deps.fetchImpl ?? fetch;
  const res = await fetchImpl(`${deps.baseUrl}${path}`, {
    ...options,
    headers,
  });

  if (!res.ok) {
    if (res.status === 401) deps.onUnauthorized?.();
    const body = await res.json().catch(() => ({}));
    const error = body?.error ?? {};
    throw new ApiError(
      res.status,
      error.message || translate('requestFailed', { status: res.status }),
      error.reason,
      error
    );
  }

  const result = await res.json();
  return result.data as T;
}

function asRecord(value: unknown): Record<string, unknown> | undefined {
  return typeof value === 'object' && value !== null
    ? (value as Record<string, unknown>)
    : undefined;
}

function asString(value: unknown): string | undefined {
  return typeof value === 'string' && value.length > 0 ? value : undefined;
}

export async function microRequestWithDeps<T>(
  service: string,
  method: string,
  body: unknown,
  deps: ApiClientDeps,
  options: MicroRequestOptions = {}
): Promise<T> {
  const token = await deps.getToken();
  if (!token) {
    throw new ApiError(401, translate('notLoggedIn'));
  }

  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    'Micro-Service': service,
    'Micro-Method': method,
    'Accept-Language': deps.getLanguage?.() ?? 'zh-CN',
    Authorization: `Bearer ${token}`,
  };

  const fetchImpl = deps.fetchImpl ?? fetch;
  const res = await fetchImpl(`${deps.baseUrl}/api/v1`, {
    method: 'POST',
    headers,
    body: JSON.stringify(body ?? {}),
    signal: options.signal,
  });
  const parsed = await res.json().catch(() => ({}));
  const payload = asRecord(parsed) ?? {};

  if (!res.ok) {
    if (res.status === 401) deps.onUnauthorized?.();
    const errorObject = asRecord(payload.error);
    const fields = asRecord(errorObject?.fields ?? payload.fields);
    const message =
      asString(payload.detail) ??
      asString(payload.message) ??
      asString(errorObject?.message) ??
      translate('requestFailed', { status: res.status });
    throw new ApiError(
      res.status,
      message,
      asString(errorObject?.reason ?? fields?.reason),
      fields ?? errorObject,
      typeof payload.errCode === 'number' ? payload.errCode : undefined
    );
  }

  const result = asRecord(payload.result);
  const errCode =
    result && typeof result.errCode === 'number' ? result.errCode : 0;
  if (errCode !== 0) {
    const status = Math.trunc(errCode / 100);
    const fields = asRecord(result?.fields);
    const message =
      asString(result?.message) ??
      translate('requestFailed', { status });
    throw new ApiError(
      status,
      message,
      asString(fields?.reason),
      fields,
      errCode
    );
  }

  return payload as T;
}
