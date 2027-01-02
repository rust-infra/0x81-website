import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  deleteTypeResume,
  getTypeResume,
  getTypeStats,
  listDecks,
  listStudyCards,
  listTypeMistakes,
  putTypeResume,
  syncTypeMistakes,
  syncTypePractice,
  upsertCardProgress,
} from "./vocabularyApi";

class MemoryStorage {
  private data = new Map<string, string>();

  clear() {
    this.data.clear();
  }

  getItem(key: string) {
    return this.data.has(key) ? this.data.get(key)! : null;
  }

  key(index: number) {
    return Array.from(this.data.keys())[index] ?? null;
  }

  removeItem(key: string) {
    this.data.delete(key);
  }

  setItem(key: string, value: string) {
    this.data.set(key, value);
  }

  get length() {
    return this.data.size;
  }
}

function mockResponse(payload: unknown, status = 200) {
  const fn = vi.fn().mockResolvedValue({
    ok: status >= 200 && status < 300,
    status,
    json: async () => payload,
  });
  vi.stubGlobal("fetch", fn);
  return fn;
}

function firstRequest() {
  const calls = (fetch as ReturnType<typeof vi.fn>).mock.calls;
  const [url, options] = calls[calls.length - 1] as [string, RequestInit];
  return {
    url,
    method: options.method,
    headers: options.headers as Record<string, string>,
    body: JSON.parse(String(options.body)),
  };
}

describe("vocabularyApi over rust-micro gateway", () => {
  beforeEach(() => {
    Object.assign(globalThis, { localStorage: new MemoryStorage() });
    localStorage.setItem("moyan_token", "tok");
  });

  it("lists decks through VocabularyService.ListDecks", async () => {
    mockResponse({
      decks: [
        {
          id: "deck_1",
          ownerUserId: "usr_1",
          sourceKey: "core",
          name: "Core",
          description: "Core words",
          color: "#2563eb",
          version: "1",
          sortOrder: "2",
          isActive: true,
          cardCount: "3",
          createdAt: "2027-01-02T00:00:00Z",
          updatedAt: "2027-01-02T00:00:00Z",
        },
      ],
    });

    const decks = await listDecks();
    const request = firstRequest();
    expect(request.url).toMatch(/\/api\/v1$/);
    expect(request.method).toBe("POST");
    expect(request.headers["Micro-Service"]).toBe("micro-inkspeak-backend");
    expect(request.headers["Micro-Method"]).toBe("VocabularyService.ListDecks");
    expect(request.headers.Authorization).toBe("Bearer tok");
    expect(request.body).toEqual({});
    expect(decks[0]).toMatchObject({
      id: "deck_1",
      owner_user_id: "usr_1",
      source_key: "core",
      card_count: 3,
    });
  });

  it("maps study cards and progress requests to proto3 JSON", async () => {
    const fetchMock = mockResponse({
      cards: [
        {
          card: {
            id: "card_1",
            deckId: "deck_1",
            front: "keyboard",
            back: "键盘",
            tags: ["noun"],
            createdAt: "2027-01-02T00:00:00Z",
            updatedAt: "2027-01-02T00:00:00Z",
          },
          progress: {
            id: "progress_1",
            ownerUserId: "usr_1",
            cardId: "card_1",
            srsStatus: "new",
            easeFactor: 2.5,
            dueDate: "2027-01-03T00:00:00Z",
            createdAt: "2027-01-02T00:00:00Z",
            updatedAt: "2027-01-02T00:00:00Z",
          },
        },
      ],
    });

    const cards = await listStudyCards("deck_1");
    expect(firstRequest().body).toEqual({ deckId: "deck_1" });
    expect(cards[0].card.front).toBe("keyboard");
    expect(cards[0].progress?.srs_status).toBe("new");

    fetchMock.mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({
        progress: {
          id: "progress_1",
          ownerUserId: "usr_1",
          cardId: "card_1",
          srsStatus: "review",
          interval: "3",
          repetitions: "1",
          easeFactor: 2.5,
          dueDate: "2027-01-03T00:00:00Z",
          createdAt: "2027-01-02T00:00:00Z",
          updatedAt: "2027-01-02T00:00:00Z",
        },
      }),
    });
    const progress = await upsertCardProgress("card_1", {
      srs_status: "review",
      interval: 3,
      repetitions: 1,
      ease_factor: 2.5,
      due_date: "2027-01-03T00:00:00Z",
      last_reviewed_at: null,
    });
    const request = firstRequest();
    expect(request.headers["Micro-Method"]).toBe(
      "VocabularyService.UpsertCardProgress"
    );
    expect(request.body).toMatchObject({
      cardId: "card_1",
      srsStatus: "review",
      dueDate: "2027-01-03T00:00:00Z",
    });
    expect(request.body.lastReviewedAt).toBeUndefined();
    expect(progress.srs_status).toBe("review");
  });

  it("syncs typing practice and reads stats through TypeService", async () => {
    const fetchMock = mockResponse({ savedSession: true, savedEntries: "1" });
    const result = await syncTypePractice({
      session: {
        id: "ts_1",
        deck_id: null,
        deck_name: "全部词汇",
        mode: "word",
        total_cards: 1,
        completed: 1,
        skipped: 0,
        egregious_count: 0,
        avg_accuracy: 1,
        avg_wpm: 20,
        duration_ms: 10_000,
        created_at: "2026-08-01T08:00:00Z",
      },
      entries: [
        {
          id: "te_1",
          card_id: "card_1",
          deck_id: "all",
          mode: "word",
          correct_chars: 5,
          wrong_chars: 0,
          accuracy: 1,
          wpm: 20,
          duration_ms: 8_000,
          egregious: false,
          created_at: "2026-08-01T08:00:00Z",
        },
      ],
    });
    const syncRequest = firstRequest();
    expect(syncRequest.headers["Micro-Method"]).toBe("TypeService.Sync");
    expect(syncRequest.body.session).toMatchObject({
      id: "ts_1",
      totalCards: 1,
      avgAccuracy: 1,
      createdAt: "2026-08-01T08:00:00Z",
    });
    expect(syncRequest.body.entries[0]).toMatchObject({
      cardId: "card_1",
      correctChars: 5,
    });
    expect(result).toEqual({ saved_session: true, saved_entries: 1 });

    fetchMock.mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({
        recentSessions: [
          {
            id: "ts_1",
            mode: "word",
            totalCards: "1",
            completed: "1",
            createdAt: "2026-08-01T08:00:00Z",
          },
        ],
        dailyTrend: [
          {
            date: "2026-08-01",
            sessions: "1",
            avgAccuracy: 0.9,
            avgWpm: 20,
          },
        ],
        mastery: [
          {
            cardId: "card_1",
            accuracy: 0.9,
            egregiousCount: 0,
            score: 90,
            front: "keyboard",
            correctChars: "9",
            wrongChars: "1",
          },
        ],
        deckAccuracy: [
          {
            deckId: "deck_1",
            accuracy: 0.9,
            correctChars: "9",
            wrongChars: "1",
            entries: "1",
          },
        ],
      }),
    });

    const stats = await getTypeStats();
    expect(firstRequest().headers["Micro-Method"]).toBe("TypeService.GetStats");
    expect(stats.recent_sessions).toHaveLength(1);
    expect(stats.daily_trend[0].avg_accuracy).toBe(0.9);
    expect(stats.mastery[0].card_id).toBe("card_1");
    expect(stats.deck_accuracy?.[0].deck_id).toBe("deck_1");
  });

  it("puts, gets and deletes typing resume through TypeService", async () => {
    const fetchMock = mockResponse({});
    await putTypeResume({
      deck_id: "deck_a",
      deck_name: null,
      mode: "word",
      card_id: "card_a",
      target: "hello",
      char_index: 3,
      correct_chars: 2,
      wrong_chars: 1,
      typed_states: [{ state: "correct", input_char: "h" }],
      updated_at: "2026-08-01T08:30:00Z",
    });
    const request = firstRequest();
    expect(request.headers["Micro-Method"]).toBe("TypeService.PutResume");
    expect(request.body).toEqual({
      resume: {
        deckId: "deck_a",
        mode: "word",
        cardId: "card_a",
        target: "hello",
        charIndex: 3,
        correctChars: 2,
        wrongChars: 1,
        typedStates: [{ state: "correct", inputChar: "h" }],
        updatedAt: "2026-08-01T08:30:00Z",
      },
    });

    fetchMock.mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({
        resume: {
          deckId: "deck_a",
          mode: "word",
          cardId: "card_a",
          target: "hello",
          charIndex: "3",
          correctChars: "2",
          wrongChars: "1",
          typedStates: [{ state: "correct", inputChar: "h" }],
          updatedAt: "2026-08-01T08:30:00Z",
        },
      }),
    });
    const resume = await getTypeResume("deck_a");
    expect(firstRequest().body).toEqual({ deckId: "deck_a" });
    expect(resume?.card_id).toBe("card_a");
    expect(resume?.typed_states[0].input_char).toBe("h");

    fetchMock.mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({ deleted: true }),
    });
    await deleteTypeResume("deck_a");
    expect(firstRequest().headers["Micro-Method"]).toBe(
      "TypeService.DeleteResume"
    );
    expect(firstRequest().body).toEqual({ deckId: "deck_a" });
  });

  it("lists and syncs mistakes through TypeService", async () => {
    const fetchMock = mockResponse({
      items: [
        {
          cardId: "card_1",
          deckId: "deck_1",
          wrongCount: "2",
          createdAt: "2027-01-02T00:00:00Z",
          lastWrongAt: "2027-01-02T00:01:00Z",
          card: {
            id: "card_1",
            deckId: "deck_1",
            front: "keyboard",
            back: "键盘",
          },
          correctChars: "8",
          wrongChars: "2",
          accuracy: 0.8,
          egregiousCount: "1",
        },
      ],
    });
    const mistakes = await listTypeMistakes();
    expect(firstRequest().headers["Micro-Method"]).toBe(
      "TypeService.ListMistakes"
    );
    expect(mistakes.items[0].card_id).toBe("card_1");
    expect(mistakes.items[0].card.front).toBe("keyboard");
    expect(mistakes.items[0].progress).toBeNull();

    fetchMock.mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({ added: "1", removed: "0", total: "1" }),
    });
    const result = await syncTypeMistakes({
      add: [{ card_id: "card_1", deck_id: "deck_1", entry_id: "te_1" }],
      remove: [],
    });
    expect(firstRequest().headers["Micro-Method"]).toBe(
      "TypeService.SyncMistakes"
    );
    expect(firstRequest().body).toEqual({
      add: [{ cardId: "card_1", deckId: "deck_1", entryId: "te_1" }],
      remove: [],
    });
    expect(result).toEqual({ added: 1, removed: 0, total: 1, deduplicated: 0 });
  });

  it("surfaces gateway and domain errors", async () => {
    mockResponse({ code: 401, detail: "invalid user token" }, 401);
    await expect(listDecks()).rejects.toThrow("invalid user token");

    mockResponse({
      result: { errCode: 40000, message: "请求参数错误" },
    });
    await expect(getTypeStats()).rejects.toThrow("请求参数错误");
  });
});
