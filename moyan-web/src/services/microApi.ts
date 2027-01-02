import { MICRO_BASE } from "./backendMode";

type JsonRecord = Record<string, unknown>;

function asRecord(value: unknown): JsonRecord | undefined {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as JsonRecord)
    : undefined;
}

function snakeToCamel(key: string): string {
  return key.replace(/_([a-z0-9])/g, (_, char: string) => char.toUpperCase());
}

function camelToSnake(key: string): string {
  return key.replace(/[A-Z]/g, char => `_${char.toLowerCase()}`);
}

function mapKeys(value: unknown, mapKey: (key: string) => string): unknown {
  if (Array.isArray(value)) {
    return value.map(item => mapKeys(item, mapKey));
  }
  const record = asRecord(value);
  if (!record) return value;
  const result: JsonRecord = {};
  for (const [key, item] of Object.entries(record)) {
    if (item === null || item === undefined) continue;
    result[mapKey(key)] = mapKeys(item, mapKey);
  }
  return result;
}

/** Convert an existing snake_case API payload into proto3 JSON (camelCase). */
export function toWire<T>(value: T): unknown {
  return mapKeys(value, snakeToCamel);
}

/** Convert a proto3 JSON response into the UI's snake_case shape. */
export function fromWire<T = unknown>(value: unknown): T {
  return mapKeys(value, camelToSnake) as T;
}

function acceptLanguage(): string {
  try {
    return localStorage.getItem("moyan_lang") === "en" ? "en" : "zh-CN";
  } catch {
    return "zh-CN";
  }
}

export async function microRequest<T>(
  service: string,
  method: string,
  body: unknown = {}
): Promise<T> {
  const token = localStorage.getItem("moyan_token");
  if (!token) {
    throw new Error("未登录");
  }
  const response = await fetch(`${MICRO_BASE}/api/v1`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "Micro-Service": service,
      "Micro-Method": method,
      "Accept-Language": acceptLanguage(),
      Authorization: `Bearer ${token}`,
    },
    body: JSON.stringify(body ?? {}),
  });
  const payload = await response.json().catch(() => ({}));
  const record = asRecord(payload) ?? {};
  if (!response.ok) {
    const message =
      (typeof record.detail === "string" && record.detail) ||
      (typeof record.message === "string" && record.message) ||
      `请求失败 (${response.status})`;
    throw new Error(message);
  }
  const result = asRecord(record.result);
  const errCode = result?.errCode;
  if (typeof errCode === "number" && errCode !== 0) {
    const message =
      (typeof result?.message === "string" && result.message) ||
      `请求失败 (${Math.trunc(errCode / 100)})`;
    throw new Error(message);
  }
  return payload as T;
}
