import { afterEach, describe, expect, it, vi } from "vitest";
import {
  getSttSettings,
  getTtsSettings,
  updateSttSettings,
  updateTtsSettings,
} from "./admin";
import { setAdminToken } from "./client";

function rpcResponse(payload: unknown) {
  return new Response(JSON.stringify(payload), {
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

function sttWire(value = STT) {
  return {
    settings: {
      provider: value.provider,
      enabled: value.enabled,
      model: value.model,
      baseUrl: value.base_url,
      apiKeySet: value.api_key_set,
      apiKeyMasked: value.api_key_masked,
      configured: value.configured,
    },
  };
}

function ttsWire(value = TTS) {
  return {
    settings: {
      provider: value.provider,
      enabled: value.enabled,
      model: value.model,
      baseUrl: value.base_url,
      voice: value.voice,
      apiKeySet: value.api_key_set,
      apiKeyMasked: value.api_key_masked,
      configured: value.configured,
    },
  };
}

describe("admin voice settings api", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("gets STT and TTS settings over SettingsService", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(rpcResponse(sttWire()))
      .mockResolvedValueOnce(rpcResponse(ttsWire()));
    vi.stubGlobal("fetch", fetchMock);

    await expect(getSttSettings()).resolves.toEqual(STT);
    await expect(getTtsSettings()).resolves.toEqual(TTS);

    expect(
      new Headers(fetchMock.mock.calls[0][1].headers).get("Micro-Method"),
    ).toBe("SettingsService.GetSttSettings");
    expect(
      new Headers(fetchMock.mock.calls[1][1].headers).get("Micro-Method"),
    ).toBe("SettingsService.GetTtsSettings");
  });

  it("sends camelCase partial updates for enabled", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(rpcResponse(sttWire({ ...STT, enabled: true })))
      .mockResolvedValueOnce(rpcResponse(ttsWire({ ...TTS, enabled: true })));
    vi.stubGlobal("fetch", fetchMock);

    await updateSttSettings({ enabled: true });
    await updateTtsSettings({ enabled: true });

    for (const [index, method] of [
      [0, "SettingsService.UpdateSttSettings"],
      [1, "SettingsService.UpdateTtsSettings"],
    ] as const) {
      const [, init] = fetchMock.mock.calls[index];
      expect(new Headers(init.headers).get("Micro-Method")).toBe(method);
      expect(JSON.parse(init.body as string)).toEqual({ enabled: true });
    }
  });
});
