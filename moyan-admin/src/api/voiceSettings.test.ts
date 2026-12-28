import { afterEach, describe, expect, it, vi } from "vitest";
import {
  getSttSettings,
  getTtsSettings,
  updateSttSettings,
  updateTtsSettings,
} from "./admin";
import { setAdminToken } from "./client";

function jsonResponse(data: unknown) {
  return new Response(JSON.stringify({ success: true, data }), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

const STT = {
  provider: "aliyun",
  enabled: false,
  model: "qwen3-asr-flash",
  base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1",
  api_key_set: true,
  api_key_masked: "sk-***test",
  configured: true,
};

const TTS = {
  provider: "aliyun",
  enabled: false,
  model: "qwen3-tts-flash",
  base_url: "https://dashscope.aliyuncs.com/api/v1",
  voice: "Cherry",
  api_key_set: true,
  api_key_masked: "sk-***test",
  configured: true,
};

describe("admin voice settings api", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("GETs STT and TTS settings including enabled", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(jsonResponse(STT))
      .mockResolvedValueOnce(jsonResponse(TTS));
    vi.stubGlobal("fetch", fetchMock);

    await expect(getSttSettings()).resolves.toEqual(STT);
    await expect(getTtsSettings()).resolves.toEqual(TTS);

    expect(fetchMock.mock.calls[0][0]).toBe("/api/admin/settings/stt");
    expect(fetchMock.mock.calls[1][0]).toBe("/api/admin/settings/tts");
  });

  it("PUTs enabled as a partial update", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(jsonResponse({ ...STT, enabled: true }))
      .mockResolvedValueOnce(jsonResponse({ ...TTS, enabled: true }));
    vi.stubGlobal("fetch", fetchMock);

    await updateSttSettings({ enabled: true });
    await updateTtsSettings({ enabled: true });

    for (const [index, path] of [
      [0, "/api/admin/settings/stt"],
      [1, "/api/admin/settings/tts"],
    ] as const) {
      const [url, init] = fetchMock.mock.calls[index];
      expect(url).toBe(path);
      expect(init.method).toBe("PUT");
      expect(JSON.parse(init.body as string)).toEqual({ enabled: true });
      expect(new Headers(init.headers).get("X-Admin-Token")).toBe("t");
    }
  });
});
