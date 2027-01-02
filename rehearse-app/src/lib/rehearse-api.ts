import type { ApiRequest, MicroRequest } from './api-client';
import type { Lang } from './translations';
import type {
  CoachLanguage,
  CoachQuotaStatus,
  CoachScenario,
  CoachSummaryRequest,
  CoachSummaryResponse,
  CoachTurnRequest,
  CoachTurnResponse,
  InterpretTranslateResponse,
  PodcastTranslationsRequest,
  PodcastTranslationsResponse,
  InterviewProfileRequest,
  InterviewProfileResponse,
  InterviewTextResult,
  SyncedUserSettings,
} from './rehearse-types';
import {
  fromWirePodcastTranslationsResponse,
  fromWireQuota,
  fromWireScenario,
  fromWireSummaryResponse,
  fromWireTurnResponse,
  parseSettingsJson,
  profileFromWire,
  toWirePodcastTranslationsRequest,
  toWireSummaryRequest,
  toWireTurnRequest,
  type WirePodcastTranslationsResponse,
  type WireQuotaResponse,
  type WireScenario,
  type WireSummaryResponse,
  type WireTurnResponse,
} from './rehearse-wire';

const SERVICE = 'micro-rehearse-backend';

/**
 * 界面语言不是演练语言。界面上只有中文和英文两档，而场景接口只认
 * `zh-CN / en-US / en-GB / en-IN / en-AU`，把 `'en'` 原样发过去会
 * 400「language must be one of …」。界面是英文时取美式英语作为列表语言，
 * 单条场景自己的 `language` 仍然决定这一轮怎么练（口音与界面解耦）。
 */
export function rehearsalListLanguage(lang: Lang): CoachLanguage {
  return lang === 'zh-CN' ? 'zh-CN' : 'en-US';
}

export interface CoachApi {
  getQuota: () => Promise<CoachQuotaStatus>;
  listScenarios: (language: Lang) => Promise<CoachScenario[]>;
  draftScenario: (description: string, language: Lang) => Promise<CoachScenario>;
  turn: (body: CoachTurnRequest, signal?: AbortSignal) => Promise<CoachTurnResponse>;
  summary: (body: CoachSummaryRequest) => Promise<CoachSummaryResponse>;
  translateInterpret: (text: string, signal?: AbortSignal) => Promise<InterpretTranslateResponse>;
  /** 只读已存的整集译文，绝不生成。播放器走这条。 */
  getPodcastTranslations: (
    body: PodcastTranslationsRequest,
    signal?: AbortSignal
  ) => Promise<PodcastTranslationsResponse>;
  /** 生成整集译文（幂等：已缓存时服务端直接返回，不重复调 LLM）。 */
  generatePodcastTranslations: (
    body: PodcastTranslationsRequest,
    signal?: AbortSignal
  ) => Promise<PodcastTranslationsResponse>;
  extractInterviewText: (body: FormData) => Promise<InterviewTextResult>;
  profile: (body: InterviewProfileRequest) => Promise<InterviewProfileResponse>;
  getSettings: () => Promise<SyncedUserSettings>;
  putSettings: (doc: SyncedUserSettings) => Promise<SyncedUserSettings>;
}

export function createCoachApi(
  micro: MicroRequest,
  upload: ApiRequest
): CoachApi {
  return {
    getQuota: async () =>
      fromWireQuota(
        await micro<WireQuotaResponse>(SERVICE, 'CoachService.GetQuota', {})
      ),
    listScenarios: async (language) => {
      const response = await micro<{ scenarios?: WireScenario[] }>(
        SERVICE,
        'ScenarioService.ListScenarios',
        { language: rehearsalListLanguage(language) }
      );
      return (response.scenarios ?? []).map(fromWireScenario);
    },
    draftScenario: async (description, language) => {
      const response = await micro<{ scenario?: WireScenario }>(
        SERVICE,
        'CoachService.DraftScenario',
        { description, language: rehearsalListLanguage(language) }
      );
      return fromWireScenario(response.scenario ?? {});
    },
    turn: async (body, signal) =>
      fromWireTurnResponse(
        await micro<WireTurnResponse>(
          SERVICE,
          'CoachService.Turn',
          toWireTurnRequest(body),
          { signal }
        )
      ),
    summary: async (body) =>
      fromWireSummaryResponse(
        await micro<WireSummaryResponse>(
          SERVICE,
          'CoachService.Summary',
          toWireSummaryRequest(body)
        )
      ),
    translateInterpret: async (text, signal) => {
      const response = await micro<{ translation?: string }>(
        SERVICE,
        'CoachService.Translate',
        { text },
        { signal }
      );
      return { translation: response.translation ?? '' };
    },
    getPodcastTranslations: async (body, signal) =>
      fromWirePodcastTranslationsResponse(
        await micro<WirePodcastTranslationsResponse>(
          SERVICE,
          'PodcastService.GetTranslations',
          toWirePodcastTranslationsRequest(body),
          { signal }
        )
      ),
    generatePodcastTranslations: async (body, signal) =>
      fromWirePodcastTranslationsResponse(
        await micro<WirePodcastTranslationsResponse>(
          SERVICE,
          'PodcastService.GenerateTranslations',
          toWirePodcastTranslationsRequest(body),
          { signal }
        )
      ),
    extractInterviewText: (body) =>
      upload<InterviewTextResult>('/api/rehearse/material/text', {
        method: 'POST',
        body,
      }),
    profile: async (body) =>
      profileFromWire(
        body.kind,
        await micro<{ kind?: string; profile?: string }>(
          SERVICE,
          'MaterialService.Profile',
          { kind: body.kind, text: body.text }
        )
      ),
    getSettings: async () => {
      const response = await micro<{ settingsJson?: string }>(
        SERVICE,
        'UserSettingsService.GetSettings',
        {}
      );
      return parseSettingsJson(response.settingsJson);
    },
    putSettings: async (doc) => {
      const response = await micro<{ settingsJson?: string }>(
        SERVICE,
        'UserSettingsService.UpdateSettings',
        { settingsJson: JSON.stringify(doc ?? {}) }
      );
      return parseSettingsJson(response.settingsJson);
    },
  };
}
