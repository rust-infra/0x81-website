import { afterEach, describe, expect, it, vi } from "vitest";
import { deleteConfig, getConfig, listConfigs, upsertConfig } from "./admin";
import { setAdminToken } from "./client";

function rpcResponse(payload: unknown) {
  return new Response(JSON.stringify(payload), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

const WIRE_ENTRY = {
  key: "feature.rollout",
  valueJson: JSON.stringify({ enabled: true, ratio: 0.25 }),
  updatedAt: "2026-12-27T00:00:00Z",
};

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

  it("lists configs and decodes JSON values", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValue(rpcResponse({ items: [WIRE_ENTRY], total: "1" }));
    vi.stubGlobal("fetch", fetchMock);

    const result = await listConfigs();

    expect(result).toEqual({ items: [SAMPLE], total: 1 });
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/v1");
    expect(new Headers(init.headers).get("Micro-Method")).toBe(
      "ConfigService.ListConfigs",
    );
  });

  it("gets and upserts a config through ConfigService", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(rpcResponse({ entry: WIRE_ENTRY }))
      .mockResolvedValueOnce(rpcResponse({ entry: WIRE_ENTRY }));
    vi.stubGlobal("fetch", fetchMock);

    await expect(getConfig("feature.rollout")).resolves.toEqual(SAMPLE);
    await expect(
      upsertConfig("feature.rollout", SAMPLE.value),
    ).resolves.toEqual(SAMPLE);

    const [, getInit] = fetchMock.mock.calls[0];
    expect(new Headers(getInit.headers).get("Micro-Method")).toBe(
      "ConfigService.GetConfig",
    );
    expect(JSON.parse(getInit.body as string)).toEqual({
      key: "feature.rollout",
    });
    const [, upsertInit] = fetchMock.mock.calls[1];
    expect(new Headers(upsertInit.headers).get("Micro-Method")).toBe(
      "ConfigService.UpsertConfig",
    );
    expect(JSON.parse(upsertInit.body as string)).toEqual({
      key: "feature.rollout",
      valueJson: JSON.stringify(SAMPLE.value),
    });
  });

  it("deletes a config through ConfigService", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(rpcResponse({}));
    vi.stubGlobal("fetch", fetchMock);

    await deleteConfig("feature.rollout");

    const [, init] = fetchMock.mock.calls[0];
    expect(new Headers(init.headers).get("Micro-Method")).toBe(
      "ConfigService.DeleteConfig",
    );
    expect(JSON.parse(init.body as string)).toEqual({
      key: "feature.rollout",
    });
  });
});
