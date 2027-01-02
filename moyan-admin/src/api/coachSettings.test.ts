import { afterEach, describe, expect, it, vi } from "vitest";
import { getCoachSettings, updateCoachSettings } from "./admin";
import { setAdminToken } from "./client";

function rpcResponse(payload: unknown) {
  return new Response(JSON.stringify(payload), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

describe("coach settings api", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("calls SettingsService.GetCoachSettings over micro protocol", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValue(rpcResponse({ dailyTurnLimit: 100, enabled: true }));
    vi.stubGlobal("fetch", fetchMock);

    const result = await getCoachSettings();

    expect(result).toEqual({ daily_turn_limit: 100, enabled: true });
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/v1");
    expect(init.method).toBe("POST");
    const headers = new Headers(init.headers);
    expect(headers.get("Micro-Service")).toBe("micro-admin-backend");
    expect(headers.get("Micro-Method")).toBe("SettingsService.GetCoachSettings");
    expect(headers.get("X-Admin-Token")).toBe("t");
    expect(JSON.parse(init.body as string)).toEqual({});
  });

  it("calls SettingsService.UpdateCoachSettings with camelCase fields", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValue(rpcResponse({ dailyTurnLimit: 250, enabled: true }));
    vi.stubGlobal("fetch", fetchMock);

    const result = await updateCoachSettings({
      daily_turn_limit: 250,
      enabled: true,
    });

    expect(result).toEqual({ daily_turn_limit: 250, enabled: true });
    const [, init] = fetchMock.mock.calls[0];
    expect(new Headers(init.headers).get("Micro-Method")).toBe(
      "SettingsService.UpdateCoachSettings",
    );
    expect(JSON.parse(init.body as string)).toEqual({
      dailyTurnLimit: 250,
      enabled: true,
    });
  });
});
