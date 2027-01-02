import type {
  Card,
  CardExample,
  CardProgress,
  Deck,
  StudyCard,
  TypeDailyTrend,
  TypeDeckAccuracy,
  TypeMastery,
  TypeMistake,
  TypeMistakeList,
  TypeMistakeSyncRequest,
  TypeMistakeSyncResponse,
  TypeResume,
  TypeSession,
  TypeStats,
  TypeSyncRequest,
  TypeSyncResponse,
  TypedCharState,
  UpsertCardProgressRequest,
} from "@/types/vocabulary";
import { fromWire, microRequest, toWire } from "./microApi";

export { hasBackend as hasVocabularyBackend } from "./backendMode";

const SERVICE = "micro-inkspeak-backend";

type JsonRecord = Record<string, unknown>;

function record(value: unknown): JsonRecord {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as JsonRecord)
    : {};
}

function list(value: unknown): unknown[] {
  return Array.isArray(value) ? value : [];
}

function text(value: unknown): string {
  return typeof value === "string" ? value : "";
}

function nullableText(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

function number(value: unknown): number {
  const parsed =
    typeof value === "number"
      ? value
      : typeof value === "string" && value.trim() !== ""
        ? Number(value)
        : Number.NaN;
  return Number.isFinite(parsed) ? parsed : 0;
}

function flag(value: unknown): boolean {
  return value === true;
}

function wireExample(value: unknown): CardExample {
  const raw = record(value);
  return {
    id: text(raw.id),
    sentence_en: text(raw.sentence_en),
    translation_zh: text(raw.translation_zh),
  };
}

function wireDeck(value: unknown): Deck {
  const raw = record(value);
  return {
    id: text(raw.id),
    owner_user_id: text(raw.owner_user_id),
    source_key: nullableText(raw.source_key),
    name: text(raw.name),
    description: text(raw.description),
    color: nullableText(raw.color),
    version: number(raw.version),
    sort_order: number(raw.sort_order),
    is_active: flag(raw.is_active),
    card_count: number(raw.card_count),
    created_at: text(raw.created_at),
    updated_at: text(raw.updated_at),
  };
}

function wireCard(value: unknown): Card {
  const raw = record(value);
  return {
    id: text(raw.id),
    deck_id: text(raw.deck_id),
    front: text(raw.front),
    back: text(raw.back),
    pronunciation: nullableText(raw.pronunciation),
    tags: list(raw.tags).map(text),
    examples: list(raw.examples).map(wireExample),
    created_at: text(raw.created_at),
    updated_at: text(raw.updated_at),
  };
}

function wireProgress(value: unknown): CardProgress {
  const raw = record(value);
  return {
    id: text(raw.id),
    owner_user_id: text(raw.owner_user_id),
    card_id: text(raw.card_id),
    srs_status: text(raw.srs_status) || "new",
    interval: number(raw.interval),
    repetitions: number(raw.repetitions),
    ease_factor: number(raw.ease_factor) || 2.5,
    due_date: text(raw.due_date),
    last_reviewed_at: nullableText(raw.last_reviewed_at),
    created_at: text(raw.created_at),
    updated_at: text(raw.updated_at),
  };
}

function wireStudyCard(value: unknown): StudyCard {
  const raw = record(value);
  return {
    card: wireCard(raw.card),
    progress:
      raw.progress === undefined || raw.progress === null
        ? null
        : wireProgress(raw.progress),
  };
}

function wireTypeSession(value: unknown): TypeSession {
  const raw = record(value);
  return {
    id: text(raw.id),
    deck_id: nullableText(raw.deck_id),
    deck_name: nullableText(raw.deck_name),
    mode: text(raw.mode) === "sentence" ? "sentence" : "word",
    total_cards: number(raw.total_cards),
    completed: number(raw.completed),
    skipped: number(raw.skipped),
    egregious_count: number(raw.egregious_count),
    avg_accuracy: number(raw.avg_accuracy),
    avg_wpm: number(raw.avg_wpm),
    duration_ms: number(raw.duration_ms),
    created_at: text(raw.created_at),
  };
}

function wireTypeDailyTrend(value: unknown): TypeDailyTrend {
  const raw = record(value);
  return {
    date: text(raw.date),
    sessions: number(raw.sessions),
    avg_accuracy: number(raw.avg_accuracy),
    avg_wpm: number(raw.avg_wpm),
  };
}

function wireTypeMastery(value: unknown): TypeMastery {
  const raw = record(value);
  return {
    card_id: text(raw.card_id),
    accuracy: number(raw.accuracy),
    egregious_count: number(raw.egregious_count),
    score: number(raw.score),
    last_practiced_at: nullableText(raw.last_practiced_at),
    front: nullableText(raw.front),
    correct_chars: number(raw.correct_chars),
    wrong_chars: number(raw.wrong_chars),
  };
}

function wireTypeDeckAccuracy(value: unknown): TypeDeckAccuracy {
  const raw = record(value);
  return {
    deck_id: text(raw.deck_id),
    accuracy: number(raw.accuracy),
    correct_chars: number(raw.correct_chars),
    wrong_chars: number(raw.wrong_chars),
    entries: number(raw.entries),
  };
}

function wireTypedCharState(value: unknown): TypedCharState {
  const raw = record(value);
  return {
    state: text(raw.state) === "wrong" ? "wrong" : "correct",
    input_char: nullableText(raw.input_char),
  };
}

function wireTypeResume(value: unknown): TypeResume {
  const raw = record(value);
  return {
    deck_id: text(raw.deck_id),
    deck_name: nullableText(raw.deck_name),
    mode: text(raw.mode) === "sentence" ? "sentence" : "word",
    card_id: text(raw.card_id),
    target: text(raw.target),
    char_index: number(raw.char_index),
    correct_chars: number(raw.correct_chars),
    wrong_chars: number(raw.wrong_chars),
    typed_states: list(raw.typed_states).map(wireTypedCharState),
    updated_at: text(raw.updated_at),
  };
}

function wireTypeMistake(value: unknown): TypeMistake {
  const raw = record(value);
  return {
    card_id: text(raw.card_id),
    deck_id: text(raw.deck_id),
    wrong_count: number(raw.wrong_count),
    created_at: text(raw.created_at),
    last_wrong_at: text(raw.last_wrong_at),
    card: wireCard(raw.card),
    progress:
      raw.progress === undefined || raw.progress === null
        ? null
        : wireProgress(raw.progress),
    correct_chars: number(raw.correct_chars),
    wrong_chars: number(raw.wrong_chars),
    accuracy: number(raw.accuracy),
    egregious_count: number(raw.egregious_count),
  };
}

function responseRecord(value: unknown): JsonRecord {
  return record(fromWire(value));
}

export async function listDecks(): Promise<Deck[]> {
  const response = await microRequest<unknown>(
    SERVICE,
    "VocabularyService.ListDecks"
  );
  return list(responseRecord(response).decks).map(wireDeck);
}

export async function listStudyCards(deckId: string): Promise<StudyCard[]> {
  const response = await microRequest<unknown>(
    SERVICE,
    "VocabularyService.ListStudyCards",
    { deckId }
  );
  return list(responseRecord(response).cards).map(wireStudyCard);
}

export async function upsertCardProgress(
  cardId: string,
  body: UpsertCardProgressRequest
): Promise<CardProgress> {
  const response = await microRequest<unknown>(
    SERVICE,
    "VocabularyService.UpsertCardProgress",
    { cardId, ...record(toWire(body)) }
  );
  return wireProgress(responseRecord(response).progress);
}

export async function syncTypePractice(
  body: TypeSyncRequest
): Promise<TypeSyncResponse> {
  const response = await microRequest<unknown>(
    SERVICE,
    "TypeService.Sync",
    toWire(body)
  );
  const raw = responseRecord(response);
  return {
    saved_session: flag(raw.saved_session),
    saved_entries: number(raw.saved_entries),
  };
}

export async function getTypeStats(): Promise<TypeStats> {
  const response = await microRequest<unknown>(SERVICE, "TypeService.GetStats");
  const raw = responseRecord(response);
  return {
    recent_sessions: list(raw.recent_sessions).map(wireTypeSession),
    daily_trend: list(raw.daily_trend).map(wireTypeDailyTrend),
    mastery: list(raw.mastery).map(wireTypeMastery),
    deck_accuracy: list(raw.deck_accuracy).map(wireTypeDeckAccuracy),
  };
}

export async function putTypeResume(body: TypeResume): Promise<void> {
  await microRequest<unknown>(SERVICE, "TypeService.PutResume", {
    resume: toWire(body),
  });
}

export async function getTypeResume(
  deckId: string | null
): Promise<TypeResume | null> {
  const response = await microRequest<unknown>(
    SERVICE,
    "TypeService.GetResume",
    { deckId: deckId ?? "" }
  );
  const resume = responseRecord(response).resume;
  return resume === undefined || resume === null
    ? null
    : wireTypeResume(resume);
}

export async function listTypeMistakes(): Promise<TypeMistakeList> {
  const response = await microRequest<unknown>(
    SERVICE,
    "TypeService.ListMistakes"
  );
  return {
    items: list(responseRecord(response).items).map(wireTypeMistake),
  };
}

export async function syncTypeMistakes(
  body: TypeMistakeSyncRequest
): Promise<TypeMistakeSyncResponse> {
  const response = await microRequest<unknown>(
    SERVICE,
    "TypeService.SyncMistakes",
    toWire(body)
  );
  const raw = responseRecord(response);
  return {
    added: number(raw.added),
    removed: number(raw.removed),
    total: number(raw.total),
    deduplicated: number(raw.deduplicated),
  };
}

export async function deleteTypeResume(deckId: string | null): Promise<void> {
  await microRequest<unknown>(SERVICE, "TypeService.DeleteResume", {
    deckId: deckId ?? "",
  });
}
