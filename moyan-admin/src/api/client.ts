const TOKEN_KEY = "moyan_admin_token";
const MICRO_SERVICE = "micro-admin-backend";

export interface MicroResult {
  errCode?: number;
  message?: string;
  fields?: Record<string, string>;
}

export interface MicroEnvelope {
  result?: MicroResult;
}

export class ApiError extends Error {
  errCode: number;
  fields: Record<string, string>;
  payload?: unknown;

  constructor(message: string, errCode: number, fields: Record<string, string> = {}) {
    super(message);
    this.name = "ApiError";
    this.errCode = errCode;
    this.fields = fields;
  }
}

export interface MicroCallOptions {
  token?: string;
  redirectOnUnauthorized?: boolean;
}

export function getAdminToken(): string | null {
  return sessionStorage.getItem(TOKEN_KEY);
}

export function setAdminToken(token: string): void {
  sessionStorage.setItem(TOKEN_KEY, token);
}

export function clearAdminToken(): void {
  sessionStorage.removeItem(TOKEN_KEY);
}

export function getAdminLocale(): string {
  return document.documentElement.lang || "zh-CN";
}

function apiUrl(path: string): string {
  const base = (import.meta.env.VITE_API_URL ?? "").replace(/\/$/, "");
  return `${base}${path}`;
}

async function readBody(res: Response): Promise<unknown> {
  const text = await res.text();
  if (!text) {
    return null;
  }
  try {
    return JSON.parse(text);
  } catch {
    return text;
  }
}

function gatewayErrorMessage(body: unknown, status: number): string {
  if (body && typeof body === "object") {
    const record = body as Record<string, unknown>;
    if (typeof record.detail === "string" && record.detail) {
      return record.detail;
    }
    const error = record.error as Record<string, unknown> | undefined;
    if (error && typeof error.message === "string" && error.message) {
      return error.message;
    }
  }
  return `请求失败 (${status})`;
}

export async function microCall<T extends MicroEnvelope = MicroEnvelope>(
  service: string,
  method: string,
  body: Record<string, unknown>,
  options: MicroCallOptions = {},
): Promise<T> {
  const token = options.token ?? getAdminToken();
  const headers = new Headers({
    "Content-Type": "application/json",
    "Accept-Language": getAdminLocale(),
    "Micro-Service": MICRO_SERVICE,
    "Micro-Method": `${service}.${method}`,
  });
  if (token) {
    headers.set("X-Admin-Token", token);
  }

  const res = await fetch(apiUrl("/api/v1"), {
    method: "POST",
    headers,
    body: JSON.stringify(body),
  });
  const parsed = await readBody(res);

  if (res.status === 401) {
    clearAdminToken();
    if (options.redirectOnUnauthorized !== false) {
      window.location.href = "/login";
    }
    throw new Error(gatewayErrorMessage(parsed, 401));
  }
  if (!res.ok) {
    throw new Error(gatewayErrorMessage(parsed, res.status));
  }

  const envelope = (parsed ?? {}) as T;
  const result = envelope.result;
  if (result && typeof result.errCode === "number" && result.errCode !== 0) {
    const error = new ApiError(
      result.message || `请求失败 (${result.errCode})`,
      result.errCode,
      result.fields ?? {},
    );
    error.payload = envelope;
    throw error;
  }
  return envelope;
}

export async function downloadAdminFile(
  path: string,
  fallbackName: string,
): Promise<{ blob: Blob; filename: string }> {
  const token = getAdminToken();
  const headers = new Headers({ "Accept-Language": getAdminLocale() });
  if (token) {
    headers.set("X-Admin-Token", token);
  }
  const res = await fetch(apiUrl(path), { headers });
  if (res.status === 401) {
    clearAdminToken();
    window.location.href = "/login";
    const body = await readBody(res);
    throw new Error(gatewayErrorMessage(body, 401));
  }
  if (!res.ok) {
    const body = await readBody(res);
    throw new Error(gatewayErrorMessage(body, res.status));
  }
  return {
    blob: await res.blob(),
    filename:
      filenameFromContentDisposition(res.headers.get("content-disposition")) ??
      fallbackName,
  };
}

export function filenameFromContentDisposition(
  header: string | null,
): string | null {
  if (!header) {
    return null;
  }
  const utf8 = /filename\*\s*=\s*UTF-8''([^;]+)/i.exec(header);
  if (utf8) {
    try {
      return decodeURIComponent(utf8[1].trim());
    } catch {
      // fall through to plain filename
    }
  }
  const plain =
    /filename\s*=\s*"([^"]+)"/i.exec(header) ??
    /filename\s*=\s*([^;]+)/i.exec(header);
  return plain ? plain[1].trim() : null;
}
