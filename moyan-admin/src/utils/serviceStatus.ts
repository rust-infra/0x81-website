import type {
  LlmSettings,
  PodcastConfig,
  RehearseSettings,
  SttSettings,
  TtsSettings,
} from "@/api/admin";

export type ServiceIssueTab = "llm" | "voice" | "products";

export interface ServiceIssue {
  id: string;
  tone: "error" | "warning";
  title: string;
  detail: string;
  actionLabel: string;
  tab: ServiceIssueTab;
}

export interface ServiceSnapshot {
  llm?: LlmSettings | null;
  stt?: SttSettings | null;
  tts?: TtsSettings | null;
  podcast?: PodcastConfig | null;
  rehearse?: RehearseSettings | null;
}

export function collectServiceIssues(
  snapshot: ServiceSnapshot,
): ServiceIssue[] {
  const issues: ServiceIssue[] = [];
  const { llm, stt, tts, podcast, rehearse } = snapshot;

  const llmReady = Boolean(
    llm?.api_key_set && llm.base_url.trim() && llm.model.trim(),
  );
  if (llm && !llmReady) {
    issues.push({
      id: "llm",
      tone: "error",
      title: "模型接口还没配好",
      detail: "AI 陪练与职演都依赖它；请补齐 Base URL、模型名和 API Key。",
      actionLabel: "配置模型",
      tab: "llm",
    });
  }

  if (stt) {
    if (!stt.configured) {
      issues.push({
        id: "stt-config",
        tone: "warning",
        title: "语音识别还没配好",
        detail: "缺少 API Key；App 会退回系统识别。",
        actionLabel: "配置语音识别",
        tab: "voice",
      });
    } else if (!stt.enabled) {
      issues.push({
        id: "stt-enabled",
        tone: "warning",
        title: "语音识别已停用",
        detail: "配置已保存，但启用开关没打开；App 不会使用服务端识别。",
        actionLabel: "启用语音识别",
        tab: "voice",
      });
    }
  }

  if (tts) {
    if (!tts.configured) {
      issues.push({
        id: "tts-config",
        tone: "warning",
        title: "语音合成还没配好",
        detail: "缺少可用配置；App 会退回系统朗读。",
        actionLabel: "配置语音合成",
        tab: "voice",
      });
    } else if (!tts.enabled) {
      issues.push({
        id: "tts-enabled",
        tone: "warning",
        title: "语音合成已停用",
        detail: "配置已保存，但启用开关没打开；App 不会使用服务端朗读。",
        actionLabel: "启用语音合成",
        tab: "voice",
      });
    }
  }

  if (rehearse && !rehearse.api_key_set && llmReady) {
    issues.push({
      id: "rehearse",
      tone: "warning",
      title: "职演的模型还没同步",
      detail: "到模型设置重新保存一次，会同时写入墨言和职演。",
      actionLabel: "同步模型配置",
      tab: "llm",
    });
  }

  if (
    podcast &&
    (podcast.app_enabled || podcast.web_enabled) &&
    !podcast.youtube_api_key
  ) {
    issues.push({
      id: "podcast",
      tone: "warning",
      title: "播客搜索不可用",
      detail: "播客入口已开启，但缺少 YouTube Data API Key。",
      actionLabel: "处理播客 Key",
      tab: "products",
    });
  }

  return issues;
}
