import {
  ApiError,
  downloadAdminFile,
  microCall,
  type MicroEnvelope,
} from "./client";

export { filenameFromContentDisposition } from "./client";

type Wire = Record<string, unknown>;

function asRecord(value: unknown): Wire {
  return value && typeof value === "object" ? (value as Wire) : {};
}

function asArray<T>(value: unknown): T[] {
  return Array.isArray(value) ? (value as T[]) : [];
}

function asString(value: unknown, fallback = ""): string {
  return typeof value === "string" ? value : fallback;
}

function asNullableString(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

function asNumber(value: unknown, fallback = 0): number {
  if (typeof value === "number") {
    return Number.isFinite(value) ? value : fallback;
  }
  if (typeof value === "string" && value.trim()) {
    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : fallback;
  }
  return fallback;
}

function asBoolean(value: unknown, fallback = false): boolean {
  return typeof value === "boolean" ? value : fallback;
}

function compact(record: Wire): Wire {
  return Object.fromEntries(
    Object.entries(record).filter(([, value]) => value !== undefined),
  );
}

export interface PageResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total: number;
}

export interface Deck {
  id: string;
  owner_user_id: string;
  source_key: string | null;
  name: string;
  description: string;
  color: string | null;
  version: number;
  sort_order: number;
  is_active: boolean;
  card_count: number;
  created_at: string;
  updated_at: string;
}

export interface CardExample {
  id: string;
  sentence_en: string;
  translation_zh: string;
}

export interface Card {
  id: string;
  deck_id: string;
  front: string;
  back: string;
  pronunciation: string | null;
  tags: string[];
  examples: CardExample[];
  created_at: string;
  updated_at: string;
}

export interface ListQuery {
  q?: string;
  page?: number;
  page_size?: number;
}

export interface CreateDeckInput {
  name: string;
  description?: string;
  color?: string;
  source_key?: string;
  is_active?: boolean;
  sort_order?: number;
}

export interface UpdateDeckInput {
  name?: string;
  description?: string;
  color?: string;
  source_key?: string;
  is_active?: boolean;
  sort_order?: number;
}

export interface CreateCardInput {
  front: string;
  back: string;
  pronunciation?: string;
  tags?: string[];
  examples?: CardExampleInput[];
}

export interface CardExampleInput {
  id?: string;
  sentence_en: string;
  translation_zh: string;
}

export interface UpdateCardInput {
  front?: string;
  back?: string;
  pronunciation?: string;
  tags?: string[];
  examples?: CardExampleInput[];
}

function deckFromWire(value: unknown): Deck {
  const raw = asRecord(value);
  return {
    id: asString(raw.id),
    owner_user_id: asString(raw.ownerUserId),
    source_key: asNullableString(raw.sourceKey),
    name: asString(raw.name),
    description: asString(raw.description),
    color: asNullableString(raw.color),
    version: asNumber(raw.version),
    sort_order: asNumber(raw.sortOrder),
    is_active: asBoolean(raw.isActive),
    card_count: asNumber(raw.cardCount),
    created_at: asString(raw.createdAt),
    updated_at: asString(raw.updatedAt),
  };
}

function exampleFromWire(value: unknown): CardExample {
  const raw = asRecord(value);
  return {
    id: asString(raw.id),
    sentence_en: asString(raw.sentenceEn),
    translation_zh: asString(raw.translationZh),
  };
}

function exampleInputToWire(value: CardExampleInput): Wire {
  return compact({
    id: value.id,
    sentenceEn: value.sentence_en,
    translationZh: value.translation_zh,
  });
}

function exampleInputFromWire(value: unknown): CardExampleInput {
  const raw = asRecord(value);
  const id = asNullableString(raw.id);
  return {
    ...(id !== null ? { id } : {}),
    sentence_en: asString(raw.sentenceEn),
    translation_zh: asString(raw.translationZh),
  };
}

function cardFromWire(value: unknown): Card {
  const raw = asRecord(value);
  return {
    id: asString(raw.id),
    deck_id: asString(raw.deckId),
    front: asString(raw.front),
    back: asString(raw.back),
    pronunciation: asNullableString(raw.pronunciation),
    tags: asArray<unknown>(raw.tags).filter(
      (tag): tag is string => typeof tag === "string",
    ),
    examples: asArray<unknown>(raw.examples).map(exampleFromWire),
    created_at: asString(raw.createdAt),
    updated_at: asString(raw.updatedAt),
  };
}

function toBase64(bytes: Uint8Array): string {
  let binary = "";
  const chunkSize = 0x8000;
  for (let index = 0; index < bytes.length; index += chunkSize) {
    binary += String.fromCharCode(
      ...bytes.subarray(index, index + chunkSize),
    );
  }
  return btoa(binary);
}

function fromBase64(value: string): Uint8Array<ArrayBuffer> {
  const binary = atob(value);
  const bytes = new Uint8Array(new ArrayBuffer(binary.length));
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  return bytes;
}

async function fileToBase64(file: File): Promise<string> {
  return toBase64(new Uint8Array(await file.arrayBuffer()));
}

function triggerBlobDownload(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}

function pageQuery(query: ListQuery): Wire {
  return compact({
    q: query.q,
    page: query.page,
    pageSize: query.page_size,
  });
}

export async function pingAdmin(token?: string): Promise<void> {
  await microCall("AdminService", "Ping", {}, {
    token,
    redirectOnUnauthorized: token ? false : undefined,
  });
}

export async function listDecks(
  query: ListQuery = {},
): Promise<PageResult<Deck>> {
  const response = await microCall<
    MicroEnvelope & { items?: unknown; page?: unknown; pageSize?: unknown; total?: unknown }
  >("VocabularyService", "ListDecks", pageQuery(query));
  return {
    items: asArray<unknown>(response.items).map(deckFromWire),
    page: asNumber(response.page, 1),
    page_size: asNumber(response.pageSize, 20),
    total: asNumber(response.total),
  };
}

export async function createDeck(input: CreateDeckInput): Promise<Deck> {
  const response = await microCall<MicroEnvelope & { deck?: unknown }>(
    "VocabularyService",
    "CreateDeck",
    compact({
      name: input.name,
      description: input.description,
      color: input.color,
      sourceKey: input.source_key,
      isActive: input.is_active,
      sortOrder: input.sort_order,
    }),
  );
  return deckFromWire(response.deck);
}

export async function updateDeck(
  deckId: string,
  input: UpdateDeckInput,
): Promise<Deck> {
  const response = await microCall<MicroEnvelope & { deck?: unknown }>(
    "VocabularyService",
    "UpdateDeck",
    compact({
      deckId,
      name: input.name,
      description: input.description,
      color: input.color,
      sourceKey: input.source_key,
      isActive: input.is_active,
      sortOrder: input.sort_order,
    }),
  );
  return deckFromWire(response.deck);
}

export async function deleteDeck(deckId: string): Promise<void> {
  await microCall("VocabularyService", "DeleteDeck", { deckId });
}

export async function listCards(
  deckId: string,
  query: ListQuery = {},
): Promise<PageResult<Card>> {
  const response = await microCall<
    MicroEnvelope & { items?: unknown; page?: unknown; pageSize?: unknown; total?: unknown }
  >("VocabularyService", "ListCards", {
    deckId,
    ...pageQuery(query),
  });
  return {
    items: asArray<unknown>(response.items).map(cardFromWire),
    page: asNumber(response.page, 1),
    page_size: asNumber(response.pageSize, 20),
    total: asNumber(response.total),
  };
}

export async function createCard(
  deckId: string,
  input: CreateCardInput,
): Promise<Card> {
  const response = await microCall<MicroEnvelope & { card?: unknown }>(
    "VocabularyService",
    "CreateCard",
    compact({
      deckId,
      front: input.front,
      back: input.back,
      pronunciation: input.pronunciation,
      tags: input.tags,
      examples: input.examples?.map(exampleInputToWire),
    }),
  );
  return cardFromWire(response.card);
}

export async function updateCard(
  cardId: string,
  input: UpdateCardInput,
): Promise<Card> {
  const response = await microCall<MicroEnvelope & { card?: unknown }>(
    "VocabularyService",
    "UpdateCard",
    compact({
      cardId,
      front: input.front,
      back: input.back,
      pronunciation: input.pronunciation,
      tags:
        input.tags !== undefined
          ? { items: input.tags }
          : undefined,
      examples:
        input.examples !== undefined
          ? { items: input.examples.map(exampleInputToWire) }
          : undefined,
    }),
  );
  return cardFromWire(response.card);
}

export async function deleteCard(cardId: string): Promise<void> {
  await microCall("VocabularyService", "DeleteCard", { cardId });
}

export interface ImportErrorItem {
  sheet: string;
  row: number;
  field: string;
  message: string;
}

export interface ImportResult {
  created_decks: number;
  updated_decks: number;
  created_cards: number;
  updated_cards: number;
}

export type ImportMode = "merge" | "replace_deck";

export class ImportValidationError extends Error {
  errors: ImportErrorItem[];
  errCode: number;
  fields: Record<string, string>;

  constructor(
    message: string,
    errors: ImportErrorItem[],
    errCode = 42200,
    fields: Record<string, string> = {},
  ) {
    super(message);
    this.name = "ImportValidationError";
    this.errors = errors;
    this.errCode = errCode;
    this.fields = fields;
  }
}

function importErrorFromWire(value: unknown): ImportErrorItem {
  const raw = asRecord(value);
  return {
    sheet: asString(raw.sheet),
    row: asNumber(raw.row),
    field: asString(raw.field),
    message: asString(raw.message),
  };
}

export interface AdminUser {
  id: string;
  email: string;
  name: string;
  provider: string;
  status: "active" | "disabled";
  role: "user" | "admin";
  created_at: string;
  last_login_at: string | null;
  last_sync_at: string | null;
}

export interface AdminDeckSummary {
  id: string;
  name: string;
  card_count: number;
  is_system: boolean;
}

export interface AdminSyncSummary {
  last_sync_at: string | null;
  recent_sync_count: number;
}

export interface AdminUserDetail {
  user: AdminUser;
  deck_summaries: AdminDeckSummary[];
  sync_summary: AdminSyncSummary;
}

export interface UserListQuery extends ListQuery {
  status?: AdminUser["status"];
  role?: AdminUser["role"];
}

export interface PatchUserInput {
  status?: AdminUser["status"];
  role?: AdminUser["role"];
}

function userFromWire(value: unknown): AdminUser {
  const raw = asRecord(value);
  return {
    id: asString(raw.id),
    email: asString(raw.email),
    name: asString(raw.name),
    provider: asString(raw.provider),
    status: asString(raw.status, "active") as AdminUser["status"],
    role: asString(raw.role, "user") as AdminUser["role"],
    created_at: asString(raw.createdAt),
    last_login_at: asNullableString(raw.lastLoginAt),
    last_sync_at: asNullableString(raw.lastSyncAt),
  };
}

export async function downloadVocabularyTemplate(): Promise<void> {
  const response = await microCall<
    MicroEnvelope & { content?: unknown; filename?: unknown; contentType?: unknown }
  >("VocabularyService", "DownloadTemplate", {});
  const blob = new Blob([fromBase64(asString(response.content))], {
    type: asString(response.contentType),
  });
  triggerBlobDownload(
    blob,
    asString(response.filename, "vocabulary-template.xlsx"),
  );
}

export async function exportVocabularyExcel(): Promise<void> {
  const response = await microCall<
    MicroEnvelope & { content?: unknown; filename?: unknown; contentType?: unknown }
  >("VocabularyService", "ExportVocabulary", { format: "xlsx" });
  const blob = new Blob([fromBase64(asString(response.content))], {
    type: asString(response.contentType),
  });
  triggerBlobDownload(
    blob,
    asString(response.filename, "vocabulary-export.xlsx"),
  );
}

export async function exportVocabularyJson(): Promise<void> {
  const response = await microCall<
    MicroEnvelope & { content?: unknown; filename?: unknown; contentType?: unknown }
  >("VocabularyService", "ExportVocabulary", { format: "json" });
  const blob = new Blob([fromBase64(asString(response.content))], {
    type: asString(response.contentType, "application/json"),
  });
  triggerBlobDownload(
    blob,
    asString(response.filename, "vocabulary-export.json"),
  );
}

export async function downloadCollectJobCaptions(jobId: string): Promise<void> {
  const response = await microCall<
    MicroEnvelope & { filename?: unknown; text?: unknown }
  >("CollectService", "GetJobCaptions", { id: jobId });
  const blob = new Blob([asString(response.text)], {
    type: "text/plain;charset=utf-8",
  });
  triggerBlobDownload(blob, asString(response.filename, `${jobId}.txt`));
}

export async function downloadCollectJobAudio(jobId: string): Promise<void> {
  const response = await microCall<
    MicroEnvelope & { filename?: unknown; downloadUrl?: unknown }
  >("CollectService", "GetJobAudio", { id: jobId });
  const downloadUrl = asString(response.downloadUrl);
  const fallback = asString(response.filename, `${jobId}.m4a`);
  const { blob, filename } = await downloadAdminFile(downloadUrl, fallback);
  triggerBlobDownload(blob, filename);
}

export async function importVocabulary(
  file: File,
  mode: ImportMode,
): Promise<ImportResult> {
  const content = await fileToBase64(file);
  try {
    const response = await microCall<
      MicroEnvelope & { data?: Wire; errors?: unknown }
    >("VocabularyService", "ImportVocabulary", { content, mode });
    const data = asRecord(response.data);
    return {
      created_decks: asNumber(data.createdDecks),
      updated_decks: asNumber(data.updatedDecks),
      created_cards: asNumber(data.createdCards),
      updated_cards: asNumber(data.updatedCards),
    };
  } catch (error) {
    if (error instanceof ApiError) {
      const payload = asRecord(error.payload);
      const errors = asArray<unknown>(payload.errors).map(importErrorFromWire);
      if (errors.length > 0) {
        throw new ImportValidationError(
          error.message,
          errors,
          error.errCode,
          error.fields,
        );
      }
    }
    throw error;
  }
}

export async function listUsers(
  query: UserListQuery = {},
): Promise<PageResult<AdminUser>> {
  const response = await microCall<
    MicroEnvelope & { items?: unknown; page?: unknown; pageSize?: unknown; total?: unknown }
  >(
    "UserService",
    "ListUsers",
    compact({
      q: query.q,
      page: query.page,
      pageSize: query.page_size,
      status: query.status,
      role: query.role,
    }),
  );
  return {
    items: asArray<unknown>(response.items).map(userFromWire),
    page: asNumber(response.page, 1),
    page_size: asNumber(response.pageSize, 20),
    total: asNumber(response.total),
  };
}

export async function getUser(userId: string): Promise<AdminUserDetail> {
  const response = await microCall<
    MicroEnvelope & {
      user?: unknown;
      deckSummaries?: unknown;
      syncSummary?: unknown;
    }
  >("UserService", "GetUser", { userId });
  const syncSummary = asRecord(response.syncSummary);
  return {
    user: userFromWire(response.user),
    deck_summaries: asArray<unknown>(response.deckSummaries).map((value) => {
      const raw = asRecord(value);
      return {
        id: asString(raw.id),
        name: asString(raw.name),
        card_count: asNumber(raw.cardCount),
        is_system: asBoolean(raw.isSystem),
      };
    }),
    sync_summary: {
      last_sync_at: asNullableString(syncSummary.lastSyncAt),
      recent_sync_count: asNumber(syncSummary.recentSyncCount),
    },
  };
}

export async function patchUser(
  userId: string,
  input: PatchUserInput,
): Promise<AdminUser> {
  const response = await microCall<MicroEnvelope & { user?: unknown }>(
    "UserService",
    "UpdateUser",
    compact({
      userId,
      status: input.status,
      role: input.role,
    }),
  );
  return userFromWire(response.user);
}

export interface LlmSettings {
  base_url: string;
  model: string;
  temperature: number;
  api_key_set: boolean;
  api_key_masked: string | null;
}

export interface UpdateLlmSettingsInput {
  base_url?: string;
  api_key?: string;
  model?: string;
  temperature?: number;
  clear_api_key?: boolean;
}

export interface SttSettings {
  provider: string;
  enabled: boolean;
  model: string;
  base_url: string;
  api_key_set: boolean;
  api_key_masked: string | null;
  configured: boolean;
}

export interface UpdateSttSettingsInput {
  provider?: string;
  enabled?: boolean;
  api_key?: string;
  base_url?: string;
  model?: string;
  clear_api_key?: boolean;
}

export interface TtsSettings {
  provider: string;
  enabled: boolean;
  model: string;
  base_url: string;
  voice: string;
  api_key_set: boolean;
  api_key_masked: string | null;
  configured: boolean;
}

export interface UpdateTtsSettingsInput {
  provider?: string;
  enabled?: boolean;
  api_key?: string;
  base_url?: string;
  model?: string;
  voice?: string;
  clear_api_key?: boolean;
}

export interface PodcastConfig {
  app_enabled: boolean;
  web_enabled: boolean;
  youtube_api_key: string;
}

export interface UpdatePodcastConfigInput {
  app_enabled?: boolean;
  web_enabled?: boolean;
  youtube_api_key?: string;
}

export interface YoutubeCaptionsResult {
  video_id: string;
  title: string;
  duration_sec: number | null;
  language: string;
  caption_text: string;
  source_url: string;
}

export interface DraftCard {
  front: string;
  back: string;
  pronunciation?: string | null;
  tags?: string[];
  examples?: CardExampleInput[];
}

export interface YoutubeExtractResult {
  draft_cards: DraftCard[];
  truncated: boolean;
}

export type CollectImportTarget =
  | {
      mode: "create";
      name: string;
      description?: string;
      source_key?: string;
    }
  | { mode: "merge"; deck_id: string };

export interface YoutubeImportResult {
  deck_id: string;
  created_cards: number;
  skipped_cards: number;
}

export type CollectJobStatus =
  | "queued"
  | "fetching_captions"
  | "extracting"
  | "ready"
  | "failed"
  | "paused";

export interface CollectJobListItem {
  id: string;
  url: string;
  proxy?: string | null;
  status: CollectJobStatus | string;
  step: string;
  error?: string | null;
  video_id?: string | null;
  title?: string | null;
  language?: string | null;
  source_url?: string | null;
  draft_card_count: number;
  truncated: boolean;
  cancel_requested: boolean;
  created_at: string;
  updated_at: string;
  started_at?: string | null;
  finished_at?: string | null;
  llm_started_at?: string | null;
  llm_chunk_done?: number;
  llm_chunk_total?: number;
}

export interface CollectJob extends CollectJobListItem {
  caption_text?: string | null;
  draft_cards: DraftCard[];
}

export interface CollectJobListResult {
  items: CollectJobListItem[];
  total: number;
  page: number;
  page_size: number;
}

export interface CoachSettings {
  daily_turn_limit: number;
  enabled: boolean;
}

export interface RehearseSettings {
  daily_turn_limit: number;
  enabled: boolean;
  base_url: string;
  model: string;
  temperature: number;
  api_key_set: boolean;
  api_key_masked: string | null;
}

export interface UpdateRehearseSettingsInput {
  daily_turn_limit?: number;
  enabled?: boolean;
  base_url?: string;
  api_key?: string;
  model?: string;
  temperature?: number;
  clear_api_key?: boolean;
}

function llmFromWire(value: unknown): LlmSettings {
  const raw = asRecord(value);
  return {
    base_url: asString(raw.baseUrl),
    model: asString(raw.model),
    temperature: asNumber(raw.temperature),
    api_key_set: asBoolean(raw.apiKeySet),
    api_key_masked: asNullableString(raw.apiKeyMasked),
  };
}

function sttFromWire(value: unknown): SttSettings {
  const raw = asRecord(value);
  return {
    provider: asString(raw.provider),
    enabled: asBoolean(raw.enabled),
    model: asString(raw.model),
    base_url: asString(raw.baseUrl),
    api_key_set: asBoolean(raw.apiKeySet),
    api_key_masked: asNullableString(raw.apiKeyMasked),
    configured: asBoolean(raw.configured),
  };
}

function ttsFromWire(value: unknown): TtsSettings {
  const raw = asRecord(value);
  return {
    provider: asString(raw.provider),
    enabled: asBoolean(raw.enabled),
    model: asString(raw.model),
    base_url: asString(raw.baseUrl),
    voice: asString(raw.voice),
    api_key_set: asBoolean(raw.apiKeySet),
    api_key_masked: asNullableString(raw.apiKeyMasked),
    configured: asBoolean(raw.configured),
  };
}

function podcastFromWire(value: unknown): PodcastConfig {
  const raw = asRecord(value);
  return {
    app_enabled: asBoolean(raw.appEnabled),
    web_enabled: asBoolean(raw.webEnabled),
    youtube_api_key: asString(raw.youtubeApiKey),
  };
}

function draftFromWire(value: unknown): DraftCard {
  const raw = asRecord(value);
  return {
    front: asString(raw.front),
    back: asString(raw.back),
    pronunciation: asNullableString(raw.pronunciation),
    tags: asArray<unknown>(raw.tags).filter(
      (tag): tag is string => typeof tag === "string",
    ),
    examples: asArray<unknown>(raw.examples).map(exampleInputFromWire),
  };
}

function draftToWire(value: DraftCard): Wire {
  return compact({
    front: value.front,
    back: value.back,
    pronunciation: value.pronunciation ?? undefined,
    tags: value.tags,
    examples: value.examples?.map(exampleInputToWire),
  });
}

function jobListItemFromWire(value: unknown): CollectJobListItem {
  const raw = asRecord(value);
  return {
    id: asString(raw.id),
    url: asString(raw.url),
    proxy: asNullableString(raw.proxy),
    status: asString(raw.status),
    step: asString(raw.step),
    error: asNullableString(raw.error),
    video_id: asNullableString(raw.videoId),
    title: asNullableString(raw.title),
    language: asNullableString(raw.language),
    source_url: asNullableString(raw.sourceUrl),
    draft_card_count: asNumber(raw.draftCardCount),
    truncated: asBoolean(raw.truncated),
    cancel_requested: asBoolean(raw.cancelRequested),
    created_at: asString(raw.createdAt),
    updated_at: asString(raw.updatedAt),
    started_at: asNullableString(raw.startedAt),
    finished_at: asNullableString(raw.finishedAt),
    llm_started_at: asNullableString(raw.llmStartedAt),
    llm_chunk_done: asNumber(raw.llmChunkDone),
    llm_chunk_total: asNumber(raw.llmChunkTotal),
  };
}

function jobFromWire(value: unknown): CollectJob {
  const raw = asRecord(value);
  return {
    ...jobListItemFromWire(raw.item),
    caption_text: asNullableString(raw.captionText),
    draft_cards: asArray<unknown>(raw.draftCards).map(draftFromWire),
  };
}

export async function getCoachSettings(): Promise<CoachSettings> {
  const response = await microCall<
    MicroEnvelope & { dailyTurnLimit?: unknown; enabled?: unknown }
  >("SettingsService", "GetCoachSettings", {});
  return {
    daily_turn_limit: asNumber(response.dailyTurnLimit),
    enabled: asBoolean(response.enabled, true),
  };
}

export async function updateCoachSettings(
  input: CoachSettings,
): Promise<CoachSettings> {
  const response = await microCall<
    MicroEnvelope & { dailyTurnLimit?: unknown; enabled?: unknown }
  >("SettingsService", "UpdateCoachSettings", {
    dailyTurnLimit: input.daily_turn_limit,
    enabled: input.enabled,
  });
  return {
    daily_turn_limit: asNumber(response.dailyTurnLimit),
    enabled: asBoolean(response.enabled, true),
  };
}

function rehearseFromWire(value: unknown): RehearseSettings {
  const raw = asRecord(value);
  return {
    daily_turn_limit: asNumber(raw.dailyTurnLimit),
    enabled: asBoolean(raw.enabled),
    base_url: asString(raw.baseUrl),
    model: asString(raw.model),
    temperature: asNumber(raw.temperature),
    api_key_set: asBoolean(raw.apiKeySet),
    api_key_masked: asNullableString(raw.apiKeyMasked),
  };
}

export async function getRehearseSettings(): Promise<RehearseSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "RehearseSettingsService",
    "GetSettings",
    {},
  );
  return rehearseFromWire(response.settings);
}

export async function updateRehearseSettings(
  input: UpdateRehearseSettingsInput,
): Promise<RehearseSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "RehearseSettingsService",
    "UpdateSettings",
    compact({
      dailyTurnLimit: input.daily_turn_limit,
      enabled: input.enabled,
      baseUrl: input.base_url,
      apiKey: input.api_key,
      model: input.model,
      temperature: input.temperature,
      clearApiKey: input.clear_api_key,
    }),
  );
  return rehearseFromWire(response.settings);
}

export async function getLlmSettings(): Promise<LlmSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "GetLlmSettings",
    {},
  );
  return llmFromWire(response.settings);
}

export async function updateLlmSettings(
  input: UpdateLlmSettingsInput,
): Promise<LlmSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "UpdateLlmSettings",
    compact({
      baseUrl: input.base_url,
      apiKey: input.api_key,
      model: input.model,
      temperature: input.temperature,
      clearApiKey: input.clear_api_key,
    }),
  );
  return llmFromWire(response.settings);
}

export async function getSttSettings(): Promise<SttSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "GetSttSettings",
    {},
  );
  return sttFromWire(response.settings);
}

export async function updateSttSettings(
  input: UpdateSttSettingsInput,
): Promise<SttSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "UpdateSttSettings",
    compact({
      provider: input.provider,
      enabled: input.enabled,
      apiKey: input.api_key,
      baseUrl: input.base_url,
      model: input.model,
      clearApiKey: input.clear_api_key,
    }),
  );
  return sttFromWire(response.settings);
}

export async function getTtsSettings(): Promise<TtsSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "GetTtsSettings",
    {},
  );
  return ttsFromWire(response.settings);
}

export async function updateTtsSettings(
  input: UpdateTtsSettingsInput,
): Promise<TtsSettings> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "UpdateTtsSettings",
    compact({
      provider: input.provider,
      enabled: input.enabled,
      apiKey: input.api_key,
      baseUrl: input.base_url,
      model: input.model,
      voice: input.voice,
      clearApiKey: input.clear_api_key,
    }),
  );
  return ttsFromWire(response.settings);
}

export async function getPodcastConfig(): Promise<PodcastConfig> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "GetPodcastSettings",
    {},
  );
  return podcastFromWire(response.settings);
}

export async function updatePodcastConfig(
  input: UpdatePodcastConfigInput,
): Promise<PodcastConfig> {
  const response = await microCall<MicroEnvelope & { settings?: unknown }>(
    "SettingsService",
    "UpdatePodcastSettings",
    compact({
      appEnabled: input.app_enabled,
      webEnabled: input.web_enabled,
      youtubeApiKey: input.youtube_api_key,
    }),
  );
  return podcastFromWire(response.settings);
}

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export interface ConfigEntry {
  key: string;
  value: JsonValue;
  updated_at: string;
}

export interface ConfigListResult {
  items: ConfigEntry[];
  total: number;
}

function configEntryFromWire(value: unknown): ConfigEntry {
  const raw = asRecord(value);
  let parsed: JsonValue = null;
  try {
    parsed = JSON.parse(asString(raw.valueJson, "null")) as JsonValue;
  } catch {
    parsed = null;
  }
  return {
    key: asString(raw.key),
    value: parsed,
    updated_at: asString(raw.updatedAt),
  };
}

export async function listConfigs(): Promise<ConfigListResult> {
  const response = await microCall<
    MicroEnvelope & { items?: unknown; total?: unknown }
  >("ConfigService", "ListConfigs", {});
  return {
    items: asArray<unknown>(response.items).map(configEntryFromWire),
    total: asNumber(response.total),
  };
}

export async function getConfig(key: string): Promise<ConfigEntry> {
  const response = await microCall<MicroEnvelope & { entry?: unknown }>(
    "ConfigService",
    "GetConfig",
    { key },
  );
  return configEntryFromWire(response.entry);
}

export async function upsertConfig(
  key: string,
  value: JsonValue,
): Promise<ConfigEntry> {
  const response = await microCall<MicroEnvelope & { entry?: unknown }>(
    "ConfigService",
    "UpsertConfig",
    { key, valueJson: JSON.stringify(value) },
  );
  return configEntryFromWire(response.entry);
}

export async function deleteConfig(key: string): Promise<void> {
  await microCall("ConfigService", "DeleteConfig", { key });
}

export async function collectYoutubeCaptions(
  url: string,
  proxy?: string,
): Promise<YoutubeCaptionsResult> {
  const response = await microCall<
    MicroEnvelope & {
      videoId?: unknown;
      title?: unknown;
      durationSec?: unknown;
      language?: unknown;
      captionText?: unknown;
      sourceUrl?: unknown;
    }
  >(
    "CollectService",
    "FetchCaptions",
    compact({
      url,
      proxy: proxy?.trim() ? proxy.trim() : undefined,
    }),
  );
  return {
    video_id: asString(response.videoId),
    title: asString(response.title),
    duration_sec:
      response.durationSec === undefined || response.durationSec === null
        ? null
        : asNumber(response.durationSec),
    language: asString(response.language),
    caption_text: asString(response.captionText),
    source_url: asString(response.sourceUrl),
  };
}

export async function collectYoutubeExtract(input: {
  video_id: string;
  title: string;
  caption_text: string;
  proxy?: string;
}): Promise<YoutubeExtractResult> {
  const response = await microCall<
    MicroEnvelope & { draftCards?: unknown; truncated?: unknown }
  >(
    "CollectService",
    "ExtractCards",
    compact({
      videoId: input.video_id,
      title: input.title,
      captionText: input.caption_text,
      proxy: input.proxy?.trim() ? input.proxy.trim() : undefined,
    }),
  );
  return {
    draft_cards: asArray<unknown>(response.draftCards).map(draftFromWire),
    truncated: asBoolean(response.truncated),
  };
}

function targetToWire(target: CollectImportTarget): Wire {
  if (target.mode === "create") {
    return compact({
      mode: "create",
      name: target.name,
      description: target.description,
      sourceKey: target.source_key,
    });
  }
  return { mode: "merge", deckId: target.deck_id };
}

export async function collectYoutubeImport(input: {
  target: CollectImportTarget;
  cards: DraftCard[];
}): Promise<YoutubeImportResult> {
  const response = await microCall<
    MicroEnvelope & {
      deckId?: unknown;
      createdCards?: unknown;
      skippedCards?: unknown;
    }
  >("CollectService", "ImportCards", {
    target: targetToWire(input.target),
    cards: input.cards.map(draftToWire),
  });
  return {
    deck_id: asString(response.deckId),
    created_cards: asNumber(response.createdCards),
    skipped_cards: asNumber(response.skippedCards),
  };
}

export async function listCollectJobs(params?: {
  q?: string;
  status?: string;
  page?: number;
  page_size?: number;
}): Promise<CollectJobListResult> {
  const response = await microCall<
    MicroEnvelope & {
      items?: unknown;
      total?: unknown;
      page?: unknown;
      pageSize?: unknown;
    }
  >(
    "CollectService",
    "ListJobs",
    compact({
      q: params?.q,
      status: params?.status,
      page: params?.page,
      pageSize: params?.page_size,
    }),
  );
  return {
    items: asArray<unknown>(response.items).map(jobListItemFromWire),
    total: asNumber(response.total),
    page: asNumber(response.page, 1),
    page_size: asNumber(response.pageSize, 20),
  };
}

export async function createCollectJob(input: {
  url: string;
  proxy?: string;
}): Promise<CollectJob> {
  const response = await microCall<MicroEnvelope & { job?: unknown }>(
    "CollectService",
    "CreateJob",
    compact({
      url: input.url,
      proxy: input.proxy?.trim() ? input.proxy.trim() : undefined,
    }),
  );
  return jobFromWire(response.job);
}

export async function getCollectJob(id: string): Promise<CollectJob> {
  const response = await microCall<MicroEnvelope & { job?: unknown }>(
    "CollectService",
    "GetJob",
    { id },
  );
  return jobFromWire(response.job);
}

export async function deleteCollectJob(id: string): Promise<void> {
  await microCall("CollectService", "DeleteJob", { id });
}

export async function pauseCollectJob(id: string): Promise<CollectJob> {
  const response = await microCall<MicroEnvelope & { job?: unknown }>(
    "CollectService",
    "PauseJob",
    { id },
  );
  return jobFromWire(response.job);
}

export async function copyCollectJob(id: string): Promise<CollectJob> {
  const response = await microCall<MicroEnvelope & { job?: unknown }>(
    "CollectService",
    "CopyJob",
    { id },
  );
  return jobFromWire(response.job);
}
