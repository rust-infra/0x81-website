import { afterEach, describe, expect, it, vi } from "vitest";
import { deleteConfig, getConfig, listConfigs, upsertConfig } from "./admin";
import { setAdminToken } from "./client";

function jsonResponse(data: unknown) {
  return new Response(JSON.stringify({ success: true, data }), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

const SAMPLE = {
  key: "feature.rollout",
  value: { enabled: true, ratio: 0.25 },
  updated_at: "2026-12-27T00:00:00Z",
};

describe("admin configs api", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("lists key/value configs", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValue(jsonResponse({ items: [SAMPLE], total: 1 }));
    vi.stubGlobal("fetch", fetchMock);

    const result = await listConfigs();

    expect(result).toEqual({ items: [SAMPLE], total: 1 });
    expect(fetchMock.mock.calls[0][0]).toBe("/api/admin/configs");
    expect(new Headers(fetchMock.mock.calls[0][1].headers).get("X-Admin-Token")).toBe("t");
  });

  it("gets a config using an encoded key", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(jsonResponse(SAMPLE));
    vi.stubGlobal("fetch", fetchMock);

    const result = await getConfig("feature.rollout");

    expect(result).toEqual(SAMPLE);
    expect(fetchMock.mock.calls[0][0]).toBe(
      "/api/admin/configs/feature.rollout",
    );
  });

  it("PUTs a JSON value wrapped as { value }", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(jsonResponse(SAMPLE));
    vi.stubGlobal("fetch", fetchMock);

    const result = await upsertConfig("feature.rollout", SAMPLE.value);

    expect(result).toEqual(SAMPLE);
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/admin/configs/feature.rollout");
    expect(init.method).toBe("PUT");
    expect(JSON.parse(init.body as string)).toEqual({ value: SAMPLE.value });
    expect(new Headers(init.headers).get("X-Admin-Token")).toBe("t");
  });

  it("DELETEs a config", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(jsonResponse(null));
    vi.stubGlobal("fetch", fetchMock);

    await deleteConfig("feature.rollout");

    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/admin/configs/feature.rollout");
    expect(init.method).toBe("DELETE");
  });
});
