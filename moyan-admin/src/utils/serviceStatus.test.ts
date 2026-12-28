import { describe, expect, it } from "vitest";
import { collectServiceIssues, type ServiceSnapshot } from "./serviceStatus";

const READY: ServiceSnapshot = {
  llm: {
    base_url: "https://api.example.com/v1",
    model: "model-a",
    temperature: 0.3,
    api_key_set: true,
    api_key_masked: "sk-***test",
  },
  stt: {
    provider: "aliyun",
    enabled: true,
    model: "qwen3-asr-flash",
    base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1",
    api_key_set: true,
    api_key_masked: "sk-***test",
    configured: true,
  },
  tts: {
    provider: "aliyun",
    enabled: true,
    model: "qwen3-tts-flash",
    base_url: "https://dashscope.aliyuncs.com/api/v1",
    voice: "Cherry",
    api_key_set: true,
    api_key_masked: "sk-***test",
    configured: true,
  },
  podcast: {
    app_enabled: true,
    web_enabled: false,
    youtube_api_key: "yt-key",
  },
  rehearse: {
    daily_turn_limit: 100,
    enabled: true,
    base_url: "https://api.example.com/v1",
    model: "model-a",
    temperature: 0.3,
    api_key_set: true,
    api_key_masked: "sk-***test",
  },
};

describe("collectServiceIssues", () => {
  it("returns no issues when all services are ready", () => {
    expect(collectServiceIssues(READY)).toEqual([]);
  });

  it("surfaces configured-but-disabled voice services", () => {
    const issues = collectServiceIssues({
      ...READY,
      stt: { ...READY.stt!, enabled: false },
      tts: { ...READY.tts!, enabled: false },
    });

    expect(issues.map((issue) => issue.id)).toEqual([
      "stt-enabled",
      "tts-enabled",
    ]);
    expect(issues[0].actionLabel).toBe("启用语音识别");
  });

  it("prioritises missing model and podcast credentials", () => {
    const issues = collectServiceIssues({
      ...READY,
      llm: { ...READY.llm!, api_key_set: false, api_key_masked: null },
      podcast: { ...READY.podcast!, youtube_api_key: "" },
    });

    expect(issues.map((issue) => issue.id)).toEqual(["llm", "podcast"]);
    expect(issues[0].detail).toContain("Base URL");
  });
});
