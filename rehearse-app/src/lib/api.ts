// 后端 API 客户端（由 moyan-web/src/services/vocabularyApi.ts 移植，
// localStorage 换成 AsyncStorage；不包含打字相关接口）
import AsyncStorage from '@react-native-async-storage/async-storage';
import {
  apiRequestWithDeps,
  microRequestWithDeps,
  type MicroRequestOptions,
} from './api-client';
import { getApiBase, getAuthBase, getMicroBase } from './config';
import { getCurrentLang, translate } from './i18n';
import type {
  CardProgress,
  AppConfig,
  Card,
  CreateReviewLogRequest,
  CreateCardRequest,
  CreateDeckRequest,
  DailyTrendPoint,
  Deck,
  PodcastResolved,
  PodcastTranslate,
  ReviewLog,
  StudyCard,
  StudyQueue,
  UpdateCardRequest,
  UpdateDeckRequest,
  User,
  UpsertCardProgressRequest,
} from './types';

const API_BASE = getApiBase();
const MICRO_BASE = getMicroBase();
/**
 * 登录走**能力域名**（`auth.0x81.uk`），业务走**产品域名**（`rehearse.0x81.uk`）。
 * 两者现在指向同一个后端，但分开之后 auth 抽成独立服务时客户端不用发版。
 * 未配置 `AUTH_URL` 时 `getAuthBase()` 回落到 `API_BASE`，所以开发环境行为不变。
 * 设计：docs/superpowers/specs/2026-10-02-gateway-auth-design.md
 */
const AUTH_BASE = getAuthBase();
export const TOKEN_KEY = 'rehearse_token';

/**
 * 401 的全局出口。`AuthProvider` 在挂载时注册，收到 401 就清凭证、
 * 让根路由把人送回登录页。放在模块级是因为请求层不是 React 组件。
 */
let unauthorizedHandler: (() => void) | null = null;

export function setUnauthorizedHandler(handler: (() => void) | null) {
  unauthorizedHandler = handler;
}

async function getToken(): Promise<string | null> {
  return AsyncStorage.getItem(TOKEN_KEY);
}

export async function apiRequest<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  return apiRequestWithDeps<T>(path, options, {
    baseUrl: API_BASE,
    getToken,
    getLanguage: getCurrentLang,
    onUnauthorized: () => unauthorizedHandler?.(),
  });
}

export async function microRequest<T>(
  service: string,
  method: string,
  body?: unknown,
  options?: MicroRequestOptions
): Promise<T> {
  return microRequestWithDeps<T>(
    service,
    method,
    body,
    {
      baseUrl: MICRO_BASE,
      getToken,
      getLanguage: getCurrentLang,
      onUnauthorized: () => unauthorizedHandler?.(),
    },
    options
  );
}

async function publicGet<T>(path: string): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    headers: { 'Accept-Language': getCurrentLang() },
  });
  const body = await res.json().catch(() => ({}));
  if (!res.ok || !body?.success) {
    throw new Error(body?.error?.message || translate('requestFailed', { status: res.status }));
  }
  return body.data as T;
}

async function publicPost<T>(path: string, body: unknown): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept-Language': getCurrentLang(),
    },
    body: JSON.stringify(body),
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok || !data?.success) {
    throw new Error(data?.error?.message || translate('requestFailed', { status: res.status }));
  }
  return data.data as T;
}

export async function listDecks(): Promise<Deck[]> {
  return apiRequest<Deck[]>('/api/decks');
}

export async function createDeck(body: CreateDeckRequest): Promise<Deck> {
  return apiRequest<Deck>('/api/decks', {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

export async function updateDeck(
  deckId: string,
  body: UpdateDeckRequest
): Promise<Deck> {
  return apiRequest<Deck>(`/api/decks/${encodeURIComponent(deckId)}`, {
    method: 'PUT',
    body: JSON.stringify(body),
  });
}

export async function deleteDeck(deckId: string): Promise<void> {
  await apiRequest<null>(`/api/decks/${encodeURIComponent(deckId)}`, {
    method: 'DELETE',
  });
}

export async function listCards(deckId: string): Promise<Card[]> {
  return apiRequest<Card[]>(
    `/api/decks/${encodeURIComponent(deckId)}/cards`
  );
}

export async function createCard(
  deckId: string,
  body: CreateCardRequest
): Promise<Card> {
  return apiRequest<Card>(
    `/api/decks/${encodeURIComponent(deckId)}/cards`,
    {
      method: 'POST',
      body: JSON.stringify(body),
    }
  );
}

export async function updateCard(
  cardId: string,
  body: UpdateCardRequest
): Promise<Card> {
  return apiRequest<Card>(`/api/cards/${encodeURIComponent(cardId)}`, {
    method: 'PUT',
    body: JSON.stringify(body),
  });
}

export async function deleteCard(cardId: string): Promise<void> {
  await apiRequest<null>(`/api/cards/${encodeURIComponent(cardId)}`, {
    method: 'DELETE',
  });
}

export async function listStudyCards(deckId: string): Promise<StudyCard[]> {
  return apiRequest<StudyCard[]>(
    `/api/decks/${encodeURIComponent(deckId)}/study-cards`
  );
}

export async function getStudyQueue(): Promise<StudyQueue> {
  return apiRequest<StudyQueue>('/api/study/queue');
}

export async function upsertCardProgress(
  cardId: string,
  body: UpsertCardProgressRequest
): Promise<CardProgress> {
  return apiRequest<CardProgress>(
    `/api/card-progress/${encodeURIComponent(cardId)}`,
    {
      method: 'PUT',
      body: JSON.stringify(body),
    }
  );
}

export async function createReviewLog(
  body: CreateReviewLogRequest
): Promise<ReviewLog> {
  return apiRequest<ReviewLog>('/api/review-logs', {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

export async function getDailyTrend(days = 7): Promise<DailyTrendPoint[]> {
  return apiRequest<DailyTrendPoint[]>(`/api/study/daily-trend?days=${days}`);
}

// ==================== Podcast ====================

export async function getAppConfig(): Promise<AppConfig> {
  return publicGet<AppConfig>('/api/config');
}

export async function resolvePodcast(url: string): Promise<PodcastResolved> {
  return publicPost<PodcastResolved>('/api/podcast/resolve', { url });
}

export async function translatePodcast(
  videoId: string
): Promise<PodcastTranslate> {
  return publicGet<PodcastTranslate>(
    `/api/podcast/translate/${encodeURIComponent(videoId)}`
  );
}

// ==================== Kimi Device Flow 登录 ====================

export interface KimiDeviceInfo {
  device_code: string;
  user_code: string;
  verification_uri: string;
  verification_uri_complete: string;
  expires_in: number;
  interval: number;
}

export async function kimiDevice(deviceId: string): Promise<KimiDeviceInfo> {
  const res = await fetch(`${AUTH_BASE}/api/auth/kimi/device`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept-Language': getCurrentLang(),
    },
    body: JSON.stringify({ device_id: deviceId }),
  });
  const body = await res.json().catch(() => ({}));
  if (!res.ok || !body?.success) {
    throw new Error(body?.error?.message || translate('deviceAuthFailed', { status: res.status }));
  }
  return body.data as KimiDeviceInfo;
}

/**
 * 轮询登录。后端拿到 Kimi 的 access_token 后**立刻**用 userinfo 复核并建号，
 * 成功时返回的是我们自己的 JWT —— Kimi 的 access_token 不会到达客户端
 * （2026-09-18 之前客户端要再调一次 /api/auth/kimi 提交它，而那个接口不验签）。
 */
export async function kimiTokenPoll(
  deviceCode: string,
  deviceId: string
): Promise<
  { status: 'ok'; token: string; user: User } | { status: 'pending' }
> {
  const res = await fetch(`${AUTH_BASE}/api/auth/kimi/token`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept-Language': getCurrentLang(),
    },
    body: JSON.stringify({ device_code: deviceCode, device_id: deviceId }),
  });
  const body = await res.json().catch(() => ({}));
  if (res.ok && body?.success && body?.data?.token) {
    return {
      status: 'ok',
      token: body.data.token as string,
      user: body.data.user as User,
    };
  }
  const message: string = body?.error?.message || '';
  if (/authorization_pending|slow_down|pending/i.test(message)) {
    return { status: 'pending' };
  }
  throw new Error(message || translate('loginPollFailed', { status: res.status }));
}

export async function googleMobileLogin(
  code: string
): Promise<{ token: string; user: User }> {
  const res = await fetch(`${AUTH_BASE}/api/auth/google/mobile`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept-Language': getCurrentLang(),
    },
    body: JSON.stringify({ code }),
  });
  const body = await res.json().catch(() => ({}));
  if (!res.ok || !body?.success) {
    throw new Error(body?.error?.message || translate('googleLoginFailed', { status: res.status }));
  }
  const data = body.data as { token: string; user: User };
  return { token: data.token, user: data.user };
}

/**
 * Telegram Mini App 免密登录。
 *
 * `initData` 由 Telegram 注入，服务端用 bot token 验 HMAC-SHA256
 * （`moyan-backend/src/controllers/auth.rs` 的 `telegram_login`）。bot token
 * 只在服务端，客户端拿不到也不需要。
 */
export async function telegramLogin(
  initData: string
): Promise<{ token: string; user: User }> {
  const res = await fetch(`${AUTH_BASE}/api/auth/telegram`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept-Language': getCurrentLang(),
    },
    body: JSON.stringify({ init_data: initData }),
  });
  const body = await res.json().catch(() => ({}));
  if (!res.ok || !body?.success) {
    throw new Error(body?.error?.message || translate('loginFailed'));
  }
  const data = body.data as { token: string; user: User };
  return { token: data.token, user: data.user };
}
