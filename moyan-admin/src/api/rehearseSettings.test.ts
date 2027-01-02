import { afterEach, describe, expect, it, vi } from "vitest";
import { getRehearseSettings, updateRehearseSettings } from "./admin";
import { setAdminToken } from "./client";

function rpcResponse(payload: unknown) {
  return new Response(JSON.stringify(payload), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

const WIRE = {
  settings: {
    dailyTurnLimit: 100,
    enabled: true,
    baseUrl: "https://api.openai.com/v1",
    model: "gpt-4o-mini",
    temperature: 0.3,
    apiKeySet: false,
    apiKeyMasked: null,
  },
};

const SAMPLE = {
  daily_turn_limit: 100,
  enabled: true,
  base_url: "https://api.openai.com/v1",
  model: "gpt-4o-mini",
  temperature: 0.3,
  api_key_set: false,
  api_key_masked: null,
};

describe("rehearse settings api", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("calls RehearseSettingsService.GetSettings", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(rpcResponse(WIRE));
    vi.stubGlobal("fetch", fetchMock);

    await expect(getRehearseSettings()).resolves.toEqual(SAMPLE);
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/v1");
    expect(new Headers(init.headers).get("Micro-Method")).toBe(
      "RehearseSettingsService.GetSettings",
    );
  });

  it("sends only provided fields as a partial update", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(rpcResponse(WIRE));
    vi.stubGlobal("fetch", fetchMock);

    await updateRehearseSettings({ api_key: "sk-test" });

    const [, init] = fetchMock.mock.calls[0];
    expect(new Headers(init.headers).get("Micro-Method")).toBe(
      "RehearseSettingsService.UpdateSettings",
    );
    expect(JSON.parse(init.body as string)).toEqual({ apiKey: "sk-test" });
  });
});
