import { afterEach, describe, expect, it, vi } from "vitest";
import {
  ApiError,
  clearAdminToken,
  getAdminToken,
  microCall,
  setAdminToken,
} from "./client";

describe("admin token storage", () => {
  afterEach(() => {
    sessionStorage.clear();
    vi.restoreAllMocks();
  });

  it("returns null when no token is stored", () => {
    expect(getAdminToken()).toBeNull();
  });

  it("stores and retrieves the admin token", () => {
    setAdminToken("secret-token");
    expect(getAdminToken()).toBe("secret-token");
  });

  it("clears the stored admin token", () => {
    setAdminToken("secret-token");
    clearAdminToken();
    expect(getAdminToken()).toBeNull();
  });
});

describe("microCall", () => {
  afterEach(() => {
    sessionStorage.clear();
    vi.restoreAllMocks();
    document.documentElement.lang = "zh-CN";
  });

  it("posts the micro protocol headers and returns the RPC payload", async () => {
    setAdminToken("token-1");
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(JSON.stringify({ ok: true }), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      }),
    );
    vi.stubGlobal("fetch", fetchMock);

    const response = await microCall("AdminService", "Ping", {});

    expect(response).toEqual({ ok: true });
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/v1");
    expect(init.method).toBe("POST");
    const headers = new Headers(init.headers);
    expect(headers.get("Micro-Service")).toBe("micro-admin-backend");
    expect(headers.get("Micro-Method")).toBe("AdminService.Ping");
    expect(headers.get("X-Admin-Token")).toBe("token-1");
    expect(headers.get("Accept-Language")).toBe("zh-CN");
    expect(init.body).toBe("{}");
  });

  it("turns a non-zero result.errCode into ApiError without a local message table", async () => {
    setAdminToken("token-1");
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({
            result: {
              errCode: 40400,
              message: "词库不存在",
              fields: { deckId: "缺失" },
            },
          }),
          { status: 200, headers: { "Content-Type": "application/json" } },
        ),
      ),
    );

    await expect(
      microCall("VocabularyService", "DeleteDeck", { deckId: "missing" }),
    ).rejects.toMatchObject({
      name: "ApiError",
      errCode: 40400,
      message: "词库不存在",
      fields: { deckId: "缺失" },
    } satisfies Partial<ApiError>);
  });

  it("clears the token and surfaces the gateway detail on 401", async () => {
    setAdminToken("token-1");
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({
            id: "micro-gateway:auth",
            code: 401,
            detail: "管理员令牌无效",
            status: 401,
          }),
          { status: 401, headers: { "Content-Type": "application/json" } },
        ),
      ),
    );

    await expect(
      microCall(
        "AdminService",
        "Ping",
        {},
        { redirectOnUnauthorized: false },
      ),
    ).rejects.toThrow("管理员令牌无效");
    expect(getAdminToken()).toBeNull();
  });
});
